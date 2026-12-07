use crate::auth::{generate_token, hash_token, AuthenticatedDevice, PasswordHasher};
use crate::config::{RegistrationPolicy, ServerConfig};
use crate::models::{
    Account, AuthResponse, CreateWorkspaceRequest, Device, DeviceDto, ErrorResponse, LoginRequest,
    PairDeviceRequest, PairDeviceResponse, PullQuery, PushRequest, RegisterRequest,
};
use crate::service::{ServiceError, SyncService};
use crate::storage::DynStorage;
use crate::throttle::LoginThrottle;
use axum::{
    extract::{Path, Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub storage: DynStorage,
    pub sync_service: Arc<SyncService>,
    pub config: Arc<ServerConfig>,
    /// Serialises the registration policy check with account creation, so
    /// two concurrent requests cannot both become the first account.
    pub registration_lock: Arc<tokio::sync::Mutex<()>>,
    pub password_hasher: PasswordHasher,
    pub login_throttle: Arc<LoginThrottle>,
}

pub async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "service": "mlocraft-sync-server",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let username = req.username.trim();
    if username.is_empty() || req.password.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Username and password cannot be empty".into(),
            }),
        ));
    }

    let _registration = state.registration_lock.lock().await;
    let registration_allowed = match state.config.registration {
        RegistrationPolicy::Open => true,
        RegistrationPolicy::Closed => false,
        RegistrationPolicy::FirstAccountOnly => {
            let accounts = state
                .storage
                .count_accounts()
                .await
                .map_err(internal_error)?;
            accounts == 0
        }
    };
    if !registration_allowed {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "Registration is closed on this server".into(),
            }),
        ));
    }

    if let Ok(Some(_)) = state.storage.find_account_by_username(username).await {
        return Err((
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "Username already exists".into(),
            }),
        ));
    }
    // A new account owns no devices yet, so the device must be new too.
    if let Some(device_id) = req.device_id {
        if state
            .storage
            .find_device(device_id)
            .await
            .map_err(internal_error)?
            .is_some()
        {
            return Err(device_of_another_account());
        }
    }

    let account_id = Uuid::new_v4();
    let salt = account_id.to_string();
    let password_hash = state.password_hasher.hash(req.password.clone(), salt).await;

    let account = Account {
        id: account_id,
        username: username.to_string(),
        password_hash,
        created_at: Utc::now(),
    };

    state
        .storage
        .create_account(&account)
        .await
        .map_err(internal_error)?;

    let device_id = req.device_id.unwrap_or_else(Uuid::new_v4);
    let device_name = device_name_or(req.device_name, "Primary Device");
    let token = issue_device_token(&state.storage, account_id, device_id, device_name)
        .await
        .map_err(DeviceTokenError::into_api_error)?;

    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            account_id,
            device_id,
            username: account.username,
            token,
        }),
    ))
}

type ApiError = (StatusCode, Json<ErrorResponse>);

fn device_of_another_account() -> ApiError {
    api_error(StatusCode::FORBIDDEN, "Device belongs to another account")
}

fn device_name_or(name: Option<String>, default: &str) -> String {
    name.map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| default.to_owned())
}

enum DeviceTokenError {
    OtherAccount,
    Storage(crate::storage::StorageError),
}

impl DeviceTokenError {
    fn into_api_error(self) -> ApiError {
        match self {
            Self::OtherAccount => device_of_another_account(),
            Self::Storage(error) => internal_error(error),
        }
    }
}

/// Issues a new token for `device_id` of the account: creates the device, or
/// replaces the token of an existing one (signing in again on the same device
/// does not add another device). Refuses a device of another account.
async fn issue_device_token(
    storage: &DynStorage,
    account_id: Uuid,
    device_id: Uuid,
    device_name: String,
) -> Result<String, DeviceTokenError> {
    if let Some(existing) = storage
        .find_device(device_id)
        .await
        .map_err(DeviceTokenError::Storage)?
    {
        if existing.account_id != account_id {
            return Err(DeviceTokenError::OtherAccount);
        }
    }
    let token = generate_token();
    let now = Utc::now();
    let device = Device {
        id: device_id,
        account_id,
        device_name,
        token_hash: hash_token(&token),
        paired_at: now,
        last_seen_at: now,
        revoked: false,
    };
    storage
        .create_device(&device)
        .await
        .map_err(DeviceTokenError::Storage)?;
    Ok(token)
}

fn api_error(status: StatusCode, message: impl Into<String>) -> ApiError {
    (
        status,
        Json(ErrorResponse {
            error: message.into(),
        }),
    )
}

/// Logs the details and answers with a generic 500, so database and
/// serialization internals are not sent to clients.
fn internal_error(error: impl std::fmt::Display) -> ApiError {
    tracing::error!(%error, "request failed");
    api_error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
}

fn service_error(error: ServiceError) -> ApiError {
    match error {
        // Another account's workspace is reported like a missing one, so
        // workspace IDs of other accounts cannot be probed.
        ServiceError::WorkspaceNotFound(_) | ServiceError::Unauthorized(_) => {
            api_error(StatusCode::NOT_FOUND, "Workspace not found")
        }
        ServiceError::BadRequest(message) => api_error(StatusCode::BAD_REQUEST, message),
        ServiceError::Core(core) => api_error(StatusCode::BAD_REQUEST, core.to_string()),
        ServiceError::Storage(_) | ServiceError::Serialization(_) => internal_error(error),
    }
}

pub enum LoginError {
    Throttled(std::time::Duration),
    InvalidCredentials,
    DeviceOfAnotherAccount,
    Internal,
}

impl LoginError {
    fn internal(error: impl std::fmt::Display) -> Self {
        tracing::error!(%error, "login failed");
        Self::Internal
    }
}

impl IntoResponse for LoginError {
    fn into_response(self) -> Response {
        let body = |error: String| Json(ErrorResponse { error });
        match self {
            Self::Throttled(wait) => (
                StatusCode::TOO_MANY_REQUESTS,
                [(header::RETRY_AFTER, wait.as_secs().max(1).to_string())],
                body("Too many failed login attempts; try again later".into()),
            )
                .into_response(),
            Self::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                body("Invalid username or password".into()),
            )
                .into_response(),
            Self::DeviceOfAnotherAccount => device_of_another_account().into_response(),
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                body("Internal server error".into()),
            )
                .into_response(),
        }
    }
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, LoginError> {
    let username = req.username.trim();
    if let Some(wait) = state.login_throttle.retry_after(username) {
        return Err(LoginError::Throttled(wait));
    }

    let account = state
        .storage
        .find_account_by_username(username)
        .await
        .map_err(LoginError::internal)?;

    // Unknown usernames take the same path and time as wrong passwords.
    let salt = account
        .as_ref()
        .map_or_else(|| Uuid::nil().to_string(), |a| a.id.to_string());
    let stored_hash = account.as_ref().map(|a| a.password_hash.clone());
    let password_ok = state
        .password_hasher
        .verify(req.password.clone(), salt, stored_hash)
        .await;
    let Some(account) = account.filter(|_| password_ok) else {
        state.login_throttle.record_failure(username);
        return Err(LoginError::InvalidCredentials);
    };
    state.login_throttle.reset(username);

    let device_id = req.device_id.unwrap_or_else(Uuid::new_v4);
    let device_name = device_name_or(req.device_name, "Web/API Session");
    let token = issue_device_token(&state.storage, account.id, device_id, device_name)
        .await
        .map_err(|error| match error {
            DeviceTokenError::OtherAccount => LoginError::DeviceOfAnotherAccount,
            DeviceTokenError::Storage(error) => LoginError::internal(error),
        })?;

    Ok(Json(AuthResponse {
        account_id: account.id,
        device_id,
        username: account.username,
        token,
    }))
}

pub async fn pair_device(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
    Json(req): Json<PairDeviceRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let token = issue_device_token(
        &state.storage,
        auth.account_id,
        req.device_id,
        req.device_name.clone(),
    )
    .await
    .map_err(DeviceTokenError::into_api_error)?;

    Ok((
        StatusCode::CREATED,
        Json(PairDeviceResponse {
            device_id: req.device_id,
            device_name: req.device_name,
            device_token: token,
        }),
    ))
}

pub async fn list_devices(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let devices = state
        .storage
        .list_devices(auth.account_id)
        .await
        .map_err(internal_error)?;

    let dtos: Vec<DeviceDto> = devices
        .into_iter()
        .map(|d| DeviceDto {
            device_id: d.id,
            device_name: d.device_name,
            paired_at: d.paired_at,
            last_seen_at: d.last_seen_at,
            revoked: d.revoked,
        })
        .collect();

    Ok(Json(dtos))
}

pub async fn revoke_device(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
    Path(device_id): Path<Uuid>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let device = state
        .storage
        .find_device(device_id)
        .await
        .map_err(internal_error)?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "Device not found".into(),
                }),
            )
        })?;

    if device.account_id != auth.account_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "Cannot revoke device belonging to another account".into(),
            }),
        ));
    }

    state
        .storage
        .revoke_device(device_id)
        .await
        .map_err(internal_error)?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_workspaces(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let list = state
        .sync_service
        .list_workspaces(auth.account_id)
        .await
        .map_err(service_error)?;

    Ok(Json(list))
}

pub async fn create_workspace(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
    Json(req): Json<CreateWorkspaceRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let ws = state
        .sync_service
        .create_workspace(auth.account_id, req)
        .await
        .map_err(service_error)?;

    Ok((StatusCode::CREATED, Json(ws)))
}

pub async fn get_snapshot(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
    Path(workspace_id): Path<Uuid>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let snap = state
        .sync_service
        .get_snapshot(auth.account_id, workspace_id)
        .await
        .map_err(service_error)?;

    Ok(Json(snap))
}

pub async fn push_operations(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
    Path(workspace_id): Path<Uuid>,
    Json(req): Json<PushRequest>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    if req.device_id != auth.device.id
        || req
            .operations
            .iter()
            .any(|op| op.device_id != auth.device.id)
    {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse {
                error: "Operation device does not match the authenticated device".into(),
            }),
        ));
    }
    let resp = state
        .sync_service
        .push(auth.account_id, workspace_id, req)
        .await
        .map_err(service_error)?;

    Ok(Json(resp))
}

pub async fn pull_operations(
    auth: AuthenticatedDevice,
    State(state): State<AppState>,
    Path(workspace_id): Path<Uuid>,
    Query(query): Query<PullQuery>,
) -> Result<impl IntoResponse, (StatusCode, Json<ErrorResponse>)> {
    let resp = state
        .sync_service
        .pull(auth.account_id, workspace_id, query)
        .await
        .map_err(service_error)?;

    Ok(Json(resp))
}
