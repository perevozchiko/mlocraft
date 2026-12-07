pub mod auth;
pub mod config;
pub mod handlers;
pub mod models;
pub mod service;
pub mod storage;
pub mod throttle;

use auth::AuthContext;
use axum::{
    extract::{DefaultBodyLimit, FromRef},
    routing::{delete, get, post},
    Router,
};
use config::ServerConfig;
use handlers::AppState;
use service::SyncService;
use std::sync::Arc;
use storage::DynStorage;
use tower_http::trace::TraceLayer;

impl FromRef<AppState> for AuthContext {
    fn from_ref(state: &AppState) -> Self {
        AuthContext {
            storage: state.storage.clone(),
            token_idle_timeout: state.config.token_idle_timeout,
        }
    }
}

/// Builds the router with the default [`ServerConfig`].
pub fn create_app(storage: DynStorage) -> Router {
    create_app_with_config(storage, ServerConfig::default())
}

pub fn create_app_with_config(storage: DynStorage, config: ServerConfig) -> Router {
    let sync_service = Arc::new(SyncService::new(storage.clone(), config.operations_kept));
    let login_throttle = Arc::new(throttle::LoginThrottle::new(
        config.login_max_failures,
        config.login_lockout,
    ));
    let max_body_bytes = config.max_body_bytes;
    let state = AppState {
        storage,
        sync_service,
        config: Arc::new(config),
        registration_lock: Arc::new(tokio::sync::Mutex::new(())),
        password_hasher: auth::PasswordHasher::for_available_cpus(),
        login_throttle,
    };

    // Workspace uploads and pushes may be large; every other request keeps
    // axum's default limit. These routes authenticate before reading the body.
    let workspace_routes = Router::new()
        .route(
            "/api/v1/workspaces",
            get(handlers::list_workspaces).post(handlers::create_workspace),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/snapshot",
            get(handlers::get_snapshot),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/push",
            post(handlers::push_operations),
        )
        .route(
            "/api/v1/workspaces/{workspace_id}/pull",
            get(handlers::pull_operations),
        )
        .layer(DefaultBodyLimit::max(max_body_bytes));

    Router::new()
        .route("/health", get(handlers::health_check))
        .route("/api/v1/auth/register", post(handlers::register))
        .route("/api/v1/auth/login", post(handlers::login))
        .route("/api/v1/devices/pair", post(handlers::pair_device))
        .route("/api/v1/devices", get(handlers::list_devices))
        .route(
            "/api/v1/devices/{device_id}",
            delete(handlers::revoke_device),
        )
        .merge(workspace_routes)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
