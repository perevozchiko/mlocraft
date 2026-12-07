use crate::models::Device;
use crate::storage::DynStorage;
use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header::AUTHORIZATION, request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use ring::pbkdf2;
use sha2::{Digest, Sha256};
use std::num::NonZeroU32;
use std::sync::Arc;
use tokio::sync::Semaphore;
use uuid::Uuid;

/// A well-formed hash that matches no password. Verifying against it costs
/// as much as a real check, so unknown usernames are not faster to reject.
const DUMMY_PASSWORD_HASH: &str =
    "pbkdf2-sha256-600000$0000000000000000000000000000000000000000000000000000000000000000";

/// Runs PBKDF2 on the blocking thread pool, a bounded number at a time.
///
/// A password check takes hundreds of milliseconds of CPU. Run directly in a
/// handler it would stall an async worker, and a burst of login attempts
/// would stop the server from answering sync requests.
#[derive(Clone)]
pub struct PasswordHasher {
    permits: Arc<Semaphore>,
}

impl PasswordHasher {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            permits: Arc::new(Semaphore::new(max_concurrent.max(1))),
        }
    }

    /// One concurrent check per available CPU.
    pub fn for_available_cpus() -> Self {
        Self::new(std::thread::available_parallelism().map_or(2, |n| n.get()))
    }

    pub async fn hash(&self, password: String, salt: String) -> String {
        self.run(move || hash_password(&password, &salt)).await
    }

    /// Verifies `password`; with no stored hash (unknown user) it still does
    /// the full amount of work and returns false.
    pub async fn verify(
        &self,
        password: String,
        salt: String,
        expected_hash: Option<String>,
    ) -> bool {
        self.run(move || match expected_hash {
            Some(hash) => verify_password(&password, &salt, &hash),
            None => {
                verify_password(&password, &salt, DUMMY_PASSWORD_HASH);
                false
            }
        })
        .await
    }

    async fn run<T: Send + 'static>(&self, work: impl FnOnce() -> T + Send + 'static) -> T {
        let _permit = self
            .permits
            .acquire()
            .await
            .expect("password hasher semaphore is never closed");
        tokio::task::spawn_blocking(work)
            .await
            .expect("password hashing task panicked")
    }
}

pub fn hash_password(password: &str, salt: &str) -> String {
    let mut key = [0u8; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        salt.as_bytes(),
        password.as_bytes(),
        &mut key,
    );
    format!("pbkdf2-sha256-600000${}", hex::encode(key))
}

pub fn verify_password(password: &str, salt: &str, expected_hash: &str) -> bool {
    let Some(encoded) = expected_hash.strip_prefix("pbkdf2-sha256-600000$") else {
        return false;
    };
    let Ok(key) = hex::decode(encoded) else {
        return false;
    };
    pbkdf2::verify(
        pbkdf2::PBKDF2_HMAC_SHA256,
        NonZeroU32::new(600_000).unwrap(),
        salt.as_bytes(),
        password.as_bytes(),
        &key,
    )
    .is_ok()
}

pub fn generate_token() -> String {
    let u1 = Uuid::new_v4().to_string().replace('-', "");
    let u2 = Uuid::new_v4().to_string().replace('-', "");
    format!("{u1}{u2}")
}

pub fn hash_token(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

#[derive(Clone)]
pub struct AuthContext {
    pub storage: DynStorage,
    /// Tokens of devices idle for longer than this are rejected.
    pub token_idle_timeout: std::time::Duration,
}

#[derive(Debug, Clone)]
pub struct AuthenticatedDevice {
    pub device: Device,
    pub account_id: Uuid,
}

pub struct AuthError(pub StatusCode, pub &'static str);

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let body = Json(serde_json::json!({
            "error": self.1
        }));
        (self.0, body).into_response()
    }
}

impl<S> FromRequestParts<S> for AuthenticatedDevice
where
    S: Send + Sync,
    AuthContext: FromRef<S>,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|val| val.to_str().ok())
            .ok_or(AuthError(
                StatusCode::UNAUTHORIZED,
                "Missing Authorization header",
            ))?;

        let token = if let Some(stripped) = auth_header.strip_prefix("Bearer ") {
            stripped.trim()
        } else {
            return Err(AuthError(
                StatusCode::UNAUTHORIZED,
                "Invalid Authorization scheme",
            ));
        };

        if token.is_empty() {
            return Err(AuthError(StatusCode::UNAUTHORIZED, "Empty token"));
        }

        let token_hash = hash_token(token);
        let auth_ctx = AuthContext::from_ref(state);

        let device = auth_ctx
            .storage
            .find_device_by_token_hash(&token_hash)
            .await
            .map_err(|_| AuthError(StatusCode::INTERNAL_SERVER_ERROR, "Database error"))?
            .ok_or(AuthError(
                StatusCode::UNAUTHORIZED,
                "Device token not found or invalid",
            ))?;

        if device.revoked {
            return Err(AuthError(
                StatusCode::UNAUTHORIZED,
                "Device access has been revoked",
            ));
        }

        let idle = chrono::Utc::now().signed_duration_since(device.last_seen_at);
        if idle
            .to_std()
            .is_ok_and(|idle| idle > auth_ctx.token_idle_timeout)
        {
            return Err(AuthError(
                StatusCode::UNAUTHORIZED,
                "Device token expired after inactivity; sign in again",
            ));
        }

        let account_id = device.account_id;
        let device_id = device.id;

        // Update last_seen_at in background
        let storage = auth_ctx.storage.clone();
        tokio::spawn(async move {
            let _ = storage.touch_device(device_id).await;
        });

        Ok(AuthenticatedDevice { device, account_id })
    }
}
