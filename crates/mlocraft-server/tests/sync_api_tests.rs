use axum::{
    body::Body,
    http::{header, Method, Request, StatusCode},
};
use http_body_util::BodyExt;
use mlocraft_core::{OperationRecord, TaskKind, Workspace, WorkspaceCommand};
use mlocraft_server::{
    config::{RegistrationPolicy, ServerConfig},
    create_app, create_app_with_config,
    storage::{DynStorage, PostgresStorage, SqliteStorage},
};
use serde_json::Value;
use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

const POSTGRES_URL_VAR: &str = "MLOCRAFT_TEST_POSTGRES_URL";

/// In-memory SQLite by default. Set `MLOCRAFT_TEST_POSTGRES_URL` to run the
/// same API tests against PostgreSQL.
async fn test_storage() -> DynStorage {
    match std::env::var(POSTGRES_URL_VAR) {
        Ok(url) => Arc::new(
            PostgresStorage::new(postgres_test_pool(&url).await)
                .await
                .unwrap(),
        ),
        Err(_) => Arc::new(SqliteStorage::connect_memory().await.unwrap()),
    }
}

/// A pool bound to a fresh schema, so PostgreSQL tests can run in parallel
/// without seeing each other's tables.
async fn postgres_test_pool(url: &str) -> PgPool {
    let schema = format!("test_{}", Uuid::new_v4().simple());
    let admin = PgPool::connect(url).await.unwrap();
    sqlx::raw_sql(&format!("CREATE SCHEMA {schema}"))
        .execute(&admin)
        .await
        .unwrap();
    admin.close().await;
    let options = url
        .parse::<PgConnectOptions>()
        .unwrap()
        .options([("search_path", schema.as_str())]);
    PgPoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await
        .unwrap()
}

async fn post_json(app: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn setup_test_app() -> (axum::Router, String, Uuid) {
    let app = create_app(test_storage().await);

    // Register a test user
    let register_payload = serde_json::json!({
        "username": format!("user_{}", Uuid::new_v4()),
        "password": "secret_password_123"
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/register")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&register_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let auth: Value = serde_json::from_slice(&body_bytes).unwrap();
    let token = auth["token"].as_str().unwrap().to_string();
    let device_id = Uuid::parse_str(auth["device_id"].as_str().unwrap()).unwrap();

    (app, token, device_id)
}

#[tokio::test]
async fn test_health_check() {
    let app = create_app(test_storage().await);

    let req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .body(Body::empty())
        .unwrap();

    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(json["status"], "ok");
}

#[tokio::test]
async fn test_bootstrap_snapshot_does_not_expose_local_pending_queue() {
    let (app, token, device_id) = setup_test_app().await;
    let mut local = Workspace::new();
    local.set_device_id(device_id);
    local
        .apply_command(WorkspaceCommand::CreateTask {
            task_uuid: Uuid::new_v4(),
            parent_uuid: None,
            kind: TaskKind::Task,
            title: "Existing local task".into(),
            initial_dates: None,
            contexts: vec![],
            flag_uuid: None,
        })
        .unwrap();
    assert_eq!(local.pending_operations().len(), 1);
    let workspace_id = local.workspace_id();
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/workspaces")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({"name":"Imported","initial_workspace":local}))
                .unwrap(),
        ))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(request).await.unwrap().status(),
        StatusCode::CREATED
    );

    let request = Request::builder()
        .uri(format!("/api/v1/workspaces/{workspace_id}/snapshot"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let snapshot: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        snapshot["workspace"]["sync_state"]["pending_operations"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert!(snapshot["workspace"]["tasks"]
        .as_object()
        .unwrap()
        .values()
        .any(|task| task["title"] == "Existing local task"));
}

#[tokio::test]
async fn test_auth_device_pairing_and_revocation() {
    let (app, token, _account_id) = setup_test_app().await;

    // 1. Pair a new device (iPhone)
    let iphone_id = Uuid::new_v4();
    let pair_payload = serde_json::json!({
        "device_id": iphone_id,
        "device_name": "iPhone 17 Pro"
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/devices/pair")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&pair_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let pair_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    let iphone_token = pair_res["device_token"].as_str().unwrap().to_string();

    // Re-pairing after an interrupted setup rotates the token without a duplicate device.
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/devices/pair")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&pair_payload).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let renewed: Value = serde_json::from_slice(&body_bytes).unwrap();
    let renewed_token = renewed["device_token"].as_str().unwrap().to_string();
    assert_ne!(iphone_token, renewed_token);
    let old_token_request = Request::builder()
        .uri("/api/v1/devices")
        .header(header::AUTHORIZATION, format!("Bearer {iphone_token}"))
        .body(Body::empty())
        .unwrap();
    assert_eq!(
        app.clone()
            .oneshot(old_token_request)
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let iphone_token = renewed_token;

    // 2. List devices using iPhone token
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/devices")
        .header(header::AUTHORIZATION, format!("Bearer {iphone_token}"))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let devices: Vec<Value> = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(devices.len(), 2); // Primary device + iPhone

    // 3. Revoke iPhone device using primary token
    let req = Request::builder()
        .method(Method::DELETE)
        .uri(format!("/api/v1/devices/{iphone_id}"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    // 4. Try to access with revoked iPhone token -> 401 Unauthorized
    let req = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/devices")
        .header(header::AUTHORIZATION, format!("Bearer {iphone_token}"))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_two_device_sync_push_pull_and_snapshot_convergence() {
    let (app, token_a, dev_a_id) = setup_test_app().await;

    // Device B pairs
    let dev_b_id = Uuid::new_v4();
    let pair_payload = serde_json::json!({
        "device_id": dev_b_id,
        "device_name": "MacBook Air Desktop"
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/devices/pair")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&pair_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let pair_b: Value = serde_json::from_slice(&body_bytes).unwrap();
    let token_b = pair_b["device_token"].as_str().unwrap().to_string();

    // 1. Create a workspace on server
    let initial_ws = Workspace::new();
    let ws_id = initial_ws.workspace_id;

    let create_payload = serde_json::json!({
        "name": "Personal Tasks",
        "initial_workspace": initial_ws
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/workspaces")
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // 2. Device A applies a local command and pushes to server
    let mut local_ws_a = initial_ws.clone();
    local_ws_a.set_device_id(dev_a_id);
    let task1_uuid = Uuid::new_v4();
    let op1 = local_ws_a
        .apply_command(WorkspaceCommand::CreateTask {
            task_uuid: task1_uuid,
            parent_uuid: None,
            kind: TaskKind::Task,
            title: "Task created on Device A".into(),
            initial_dates: None,
            contexts: Vec::new(),
            flag_uuid: None,
        })
        .unwrap();

    let push_payload = serde_json::json!({
        "device_id": local_ws_a.device_id(),
        "base_cursor": 0,
        "operations": [op1]
    });

    let forged = serde_json::json!({
        "device_id": dev_b_id,
        "base_cursor": 0,
        "operations": push_payload["operations"]
    });
    let forged_request = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/workspaces/{ws_id}/push"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&forged).unwrap()))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(forged_request).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );

    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/workspaces/{ws_id}/push"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&push_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let push_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(push_res["server_cursor"], 1);
    assert_eq!(push_res["applied_op_ids"].as_array().unwrap().len(), 1);

    // Idempotent duplicate push: push again, should succeed without re-incrementing cursor
    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/workspaces/{ws_id}/push"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&push_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let push_res2: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(push_res2["server_cursor"], 1);

    // 3. Device B pulls changes from server
    let req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/workspaces/{ws_id}/pull?cursor=0"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let pull_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(pull_res["server_cursor"], 1);

    let pulled_ops: Vec<OperationRecord> =
        serde_json::from_value(pull_res["operations"].clone()).unwrap();
    assert_eq!(pulled_ops.len(), 1);

    // Apply pulled operation on Device B
    let mut local_ws_b = initial_ws.clone();
    local_ws_b.set_device_id(dev_b_id);
    let applied = local_ws_b.apply_remote_operation(&pulled_ops[0]).unwrap();
    assert!(applied);

    // Verify task exists on Device B
    assert_eq!(
        local_ws_b.task_by_uuid(task1_uuid).unwrap().title,
        "Task created on Device A"
    );

    // 4. Device B now modifies the task and pushes to server
    let op2 = local_ws_b
        .apply_command(WorkspaceCommand::SetTaskNotes {
            task_uuid: task1_uuid,
            notes: "Note added by Device B".into(),
        })
        .unwrap();

    let push_b_payload = serde_json::json!({
        "device_id": dev_b_id,
        "base_cursor": 1,
        "operations": [op2]
    });

    let req = Request::builder()
        .method(Method::POST)
        .uri(format!("/api/v1/workspaces/{ws_id}/push"))
        .header(header::AUTHORIZATION, format!("Bearer {token_b}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&push_b_payload).unwrap()))
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let push_b_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(push_b_res["server_cursor"], 2);

    // 5. Device A pulls cursor=1 and receives the note modification
    let req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/workspaces/{ws_id}/pull?cursor=1"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let pull_a_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(pull_a_res["server_cursor"], 2);

    let pulled_ops_a: Vec<OperationRecord> =
        serde_json::from_value(pull_a_res["operations"].clone()).unwrap();
    assert_eq!(pulled_ops_a.len(), 1);

    local_ws_a.apply_remote_operation(&pulled_ops_a[0]).unwrap();
    assert_eq!(
        local_ws_a.task_by_uuid(task1_uuid).unwrap().notes,
        "Note added by Device B"
    );

    // 6. Test full snapshot retrieval: matches converged state
    let req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/workspaces/{ws_id}/snapshot"))
        .header(header::AUTHORIZATION, format!("Bearer {token_a}"))
        .body(Body::empty())
        .unwrap();

    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let snap_res: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(snap_res["server_cursor"], 2);
    let snap_ws: Workspace = serde_json::from_value(snap_res["workspace"].clone()).unwrap();
    assert_eq!(
        snap_ws.task_by_uuid(task1_uuid).unwrap().title,
        "Task created on Device A"
    );
    assert_eq!(
        snap_ws.task_by_uuid(task1_uuid).unwrap().notes,
        "Note added by Device B"
    );
}

/// Starting the server initialises the schema every time; a restart against
/// an existing PostgreSQL schema must succeed and keep the stored data.
#[tokio::test]
async fn test_postgres_schema_init_is_repeatable_and_keeps_data() {
    let Ok(url) = std::env::var(POSTGRES_URL_VAR) else {
        eprintln!("skipped: set {POSTGRES_URL_VAR} to run against PostgreSQL");
        return;
    };
    let pool = postgres_test_pool(&url).await;
    let credentials = serde_json::json!({
        "username": format!("user_{}", Uuid::new_v4()),
        "password": "secret_password_123"
    });

    let first = create_app(Arc::new(PostgresStorage::new(pool.clone()).await.unwrap()));
    let (status, _) = post_json(&first, "/api/v1/auth/register", credentials.clone()).await;
    assert_eq!(status, StatusCode::CREATED);

    // Simulated restart: initialise again on the same, already populated schema.
    let restarted = create_app(Arc::new(PostgresStorage::new(pool).await.unwrap()));
    let (status, body) = post_json(&restarted, "/api/v1/auth/login", credentials).await;
    assert_eq!(status, StatusCode::OK, "login after restart failed: {body}");
    assert!(body["token"].as_str().is_some_and(|t| !t.is_empty()));
}

fn new_credentials() -> Value {
    serde_json::json!({
        "username": format!("user_{}", Uuid::new_v4()),
        "password": "secret_password_123"
    })
}

async fn app_with_registration(policy: RegistrationPolicy) -> axum::Router {
    let config = ServerConfig {
        registration: policy,
        ..ServerConfig::default()
    };
    create_app_with_config(test_storage().await, config)
}

#[tokio::test]
async fn test_registration_first_account_only_by_default() {
    let app = create_app(test_storage().await);
    let (status, _) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "the owner creates the first account"
    );

    let (status, body) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "second account: {body}");
}

#[tokio::test]
async fn test_registration_open_and_closed_policies() {
    let open = app_with_registration(RegistrationPolicy::Open).await;
    for _ in 0..2 {
        let (status, _) = post_json(&open, "/api/v1/auth/register", new_credentials()).await;
        assert_eq!(status, StatusCode::CREATED);
    }

    let closed = app_with_registration(RegistrationPolicy::Closed).await;
    let (status, _) = post_json(&closed, "/api/v1/auth/register", new_credentials()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn test_concurrent_first_registrations_create_one_account() {
    let app = create_app(test_storage().await);
    // Collect first: spawning lazily inside the loop would run them one by one.
    let attempts: Vec<_> = (0..8)
        .map(|_| {
            let app = app.clone();
            tokio::spawn(async move {
                post_json(&app, "/api/v1/auth/register", new_credentials())
                    .await
                    .0
            })
        })
        .collect();
    let mut created = 0;
    for attempt in attempts {
        if attempt.await.unwrap() == StatusCode::CREATED {
            created += 1;
        }
    }
    assert_eq!(created, 1);
}

#[tokio::test]
async fn test_repeated_failed_logins_lock_the_username() {
    let config = ServerConfig {
        login_max_failures: 2,
        ..ServerConfig::default()
    };
    let app = create_app_with_config(test_storage().await, config);
    let credentials = new_credentials();
    let (status, _) = post_json(&app, "/api/v1/auth/register", credentials.clone()).await;
    assert_eq!(status, StatusCode::CREATED);

    let mut wrong = credentials.clone();
    wrong["password"] = "wrong password".into();
    for _ in 0..2 {
        let (status, _) = post_json(&app, "/api/v1/auth/login", wrong.clone()).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    // Locked now: even the right password is refused, with Retry-After.
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&credentials).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry_after: u64 = resp.headers()[header::RETRY_AFTER]
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(retry_after > 0);

    // Other usernames, known or not, are unaffected.
    let (status, _) = post_json(&app, "/api/v1/auth/login", new_credentials()).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_successful_login_resets_failed_attempts() {
    let config = ServerConfig {
        login_max_failures: 2,
        ..ServerConfig::default()
    };
    let app = create_app_with_config(test_storage().await, config);
    let credentials = new_credentials();
    post_json(&app, "/api/v1/auth/register", credentials.clone()).await;
    let mut wrong = credentials.clone();
    wrong["password"] = "wrong password".into();

    post_json(&app, "/api/v1/auth/login", wrong.clone()).await;
    let (status, _) = post_json(&app, "/api/v1/auth/login", credentials.clone()).await;
    assert_eq!(status, StatusCode::OK);
    // The earlier failure no longer counts towards the lockout.
    post_json(&app, "/api/v1/auth/login", wrong).await;
    let (status, _) = post_json(&app, "/api/v1/auth/login", credentials).await;
    assert_eq!(status, StatusCode::OK);
}

/// Stores a device for a fresh account whose last request was `idle_days` ago
/// and returns its bearer token.
async fn device_token_idle_for(storage: &DynStorage, idle_days: i64) -> String {
    use mlocraft_server::{
        auth::{generate_token, hash_token},
        models::{Account, Device},
    };
    let now = chrono::Utc::now();
    let account = Account {
        id: Uuid::new_v4(),
        username: format!("user_{}", Uuid::new_v4()),
        password_hash: String::new(),
        created_at: now,
    };
    storage.create_account(&account).await.unwrap();
    let token = generate_token();
    let device = Device {
        id: Uuid::new_v4(),
        account_id: account.id,
        device_name: "Old phone".into(),
        token_hash: hash_token(&token),
        paired_at: now - chrono::Duration::days(idle_days),
        last_seen_at: now - chrono::Duration::days(idle_days),
        revoked: false,
    };
    storage.create_device(&device).await.unwrap();
    token
}

async fn get_with_token(app: &axum::Router, uri: &str, token: &str) -> StatusCode {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn test_idle_device_tokens_expire() {
    let storage = test_storage().await;
    let config = ServerConfig {
        token_idle_timeout: std::time::Duration::from_secs(30 * 24 * 60 * 60),
        ..ServerConfig::default()
    };
    let app = create_app_with_config(storage.clone(), config);

    let recent = device_token_idle_for(&storage, 29).await;
    assert_eq!(
        get_with_token(&app, "/api/v1/devices", &recent).await,
        StatusCode::OK
    );

    let stale = device_token_idle_for(&storage, 31).await;
    assert_eq!(
        get_with_token(&app, "/api/v1/devices", &stale).await,
        StatusCode::UNAUTHORIZED
    );
}

#[tokio::test]
async fn test_other_accounts_workspace_looks_missing() {
    let app = app_with_registration(RegistrationPolicy::Open).await;
    let (_, owner) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let (_, stranger) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let owner_token = owner["token"].as_str().unwrap();
    let stranger_token = stranger["token"].as_str().unwrap();

    let workspace = Workspace::new();
    let workspace_id = workspace.workspace_id;
    let req = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/workspaces")
        .header(header::AUTHORIZATION, format!("Bearer {owner_token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            serde_json::to_vec(&serde_json::json!({
                "name": "Private",
                "initial_workspace": workspace
            }))
            .unwrap(),
        ))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(req).await.unwrap().status(),
        StatusCode::CREATED
    );

    let snapshot = format!("/api/v1/workspaces/{workspace_id}/snapshot");
    let pull = format!("/api/v1/workspaces/{workspace_id}/pull?cursor=0");
    assert_eq!(
        get_with_token(&app, &snapshot, owner_token).await,
        StatusCode::OK
    );
    for uri in [&snapshot, &pull] {
        assert_eq!(
            get_with_token(&app, uri, stranger_token).await,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
    let missing = format!("/api/v1/workspaces/{}/snapshot", Uuid::new_v4());
    assert_eq!(
        get_with_token(&app, &missing, owner_token).await,
        StatusCode::NOT_FOUND
    );
}

async fn send_json(app: &axum::Router, uri: &str, token: &str, body: Value) -> (StatusCode, Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn test_pushes_keep_only_the_latest_snapshots() {
    use mlocraft_server::storage::SNAPSHOTS_KEPT;
    let storage = test_storage().await;
    let app = create_app(storage.clone());
    let (_, auth) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let token = auth["token"].as_str().unwrap();
    let device_id = Uuid::parse_str(auth["device_id"].as_str().unwrap()).unwrap();

    let mut local = Workspace::new();
    local.set_device_id(device_id);
    let workspace_id = local.workspace_id();
    let (status, _) = send_json(
        &app,
        "/api/v1/workspaces",
        token,
        serde_json::json!({"name": "Busy", "initial_workspace": local}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let pushes = 6;
    for n in 0..pushes {
        let op = local
            .apply_command(WorkspaceCommand::CreateTask {
                task_uuid: Uuid::new_v4(),
                parent_uuid: None,
                kind: TaskKind::Task,
                title: format!("Task {n}"),
                initial_dates: None,
                contexts: vec![],
                flag_uuid: None,
            })
            .unwrap();
        let (status, body) = send_json(
            &app,
            &format!("/api/v1/workspaces/{workspace_id}/push"),
            token,
            serde_json::json!({
                "device_id": device_id,
                "base_cursor": n,
                "operations": [op],
            }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    // Revision 1 is the uploaded workspace; each push adds one.
    let latest = 1 + pushes;
    let expected: Vec<u64> = (latest - SNAPSHOTS_KEPT + 1..=latest).collect();
    assert_eq!(
        storage.list_snapshot_revisions(workspace_id).await.unwrap(),
        expected
    );
    let snapshot = storage
        .get_latest_snapshot(workspace_id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(snapshot.revision, latest);
    assert_eq!(snapshot.server_cursor, pushes);
}

/// Uploads a workspace whose JSON is larger than `bytes`.
async fn upload_workspace_larger_than(app: &axum::Router, token: &str, bytes: usize) -> StatusCode {
    let mut workspace = Workspace::new();
    let task = workspace
        .create_task(None, TaskKind::Task, "Long notes")
        .unwrap();
    workspace.set_notes(task, "x".repeat(bytes)).unwrap();
    let (status, _) = send_json(
        app,
        "/api/v1/workspaces",
        token,
        serde_json::json!({"name": "Large", "initial_workspace": workspace}),
    )
    .await;
    status
}

#[tokio::test]
async fn test_large_workspace_uploads_are_accepted_up_to_the_limit() {
    const MIB: usize = 1024 * 1024;
    // axum's own default would refuse this upload.
    let app = create_app(test_storage().await);
    let (_, auth) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let token = auth["token"].as_str().unwrap();
    assert_eq!(
        upload_workspace_larger_than(&app, token, 3 * MIB).await,
        StatusCode::CREATED
    );

    // Requests other than workspace data keep the 2 MiB limit.
    let (status, _) = post_json(
        &app,
        "/api/v1/auth/login",
        serde_json::json!({"username": "owner", "password": "x".repeat(3 * MIB)}),
    )
    .await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);

    let config = ServerConfig {
        max_body_bytes: MIB,
        ..ServerConfig::default()
    };
    let app = create_app_with_config(test_storage().await, config);
    let (_, auth) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let token = auth["token"].as_str().unwrap();
    assert_eq!(
        upload_workspace_larger_than(&app, token, 2 * MIB).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
}

async fn device_names(app: &axum::Router, token: &str) -> Vec<String> {
    let req = Request::builder()
        .uri("/api/v1/devices")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let devices: Vec<Value> = serde_json::from_slice(&bytes).unwrap();
    let mut names: Vec<String> = devices
        .iter()
        .map(|d| d["device_name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    names
}

#[tokio::test]
async fn test_signing_in_with_a_device_issues_its_token_without_session_devices() {
    let app = app_with_registration(RegistrationPolicy::Open).await;
    let credentials = new_credentials();
    let laptop = Uuid::new_v4();
    let mut register = credentials.clone();
    register["device_id"] = serde_json::json!(laptop);
    register["device_name"] = serde_json::json!("Laptop");
    let (status, registered) = post_json(&app, "/api/v1/auth/register", register).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(registered["device_id"], serde_json::json!(laptop));
    let laptop_token = registered["token"].as_str().unwrap().to_owned();

    let phone = Uuid::new_v4();
    let mut login = credentials.clone();
    login["device_id"] = serde_json::json!(phone);
    login["device_name"] = serde_json::json!("Phone");
    let (status, first) = post_json(&app, "/api/v1/auth/login", login.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["device_id"], serde_json::json!(phone));
    let first_phone_token = first["token"].as_str().unwrap().to_owned();

    // Signing in again on the same phone replaces its token.
    let (status, second) = post_json(&app, "/api/v1/auth/login", login).await;
    assert_eq!(status, StatusCode::OK);
    let phone_token = second["token"].as_str().unwrap().to_owned();
    assert_eq!(
        get_with_token(&app, "/api/v1/devices", &first_phone_token).await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(device_names(&app, &phone_token).await, ["Laptop", "Phone"]);

    // Another account cannot take over these devices.
    let other = new_credentials();
    post_json(&app, "/api/v1/auth/register", other.clone()).await;
    let mut takeover = other.clone();
    takeover["device_id"] = serde_json::json!(phone);
    let (status, _) = post_json(&app, "/api/v1/auth/login", takeover).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let mut takeover = new_credentials();
    takeover["device_id"] = serde_json::json!(laptop);
    let (status, _) = post_json(&app, "/api/v1/auth/register", takeover).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(
        get_with_token(&app, "/api/v1/devices", &laptop_token).await,
        StatusCode::OK
    );

    // Without a device, login still creates a session device as before.
    let (status, _) = post_json(&app, "/api/v1/auth/login", credentials).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        device_names(&app, &phone_token).await,
        ["Laptop", "Phone", "Web/API Session"]
    );
}

#[tokio::test]
async fn test_damaged_stored_values_are_errors_not_defaults() {
    let pool = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    let storage: DynStorage = Arc::new(SqliteStorage::new(pool.clone()).await.unwrap());
    let app = create_app(storage.clone());
    // A fresh token. No request is made before the damage below: the
    // last-seen update it triggers runs in the background and could undo it.
    let token = device_token_idle_for(&storage, 0).await;

    // A damaged last-seen time used to read as "now", which kept the token
    // alive however long the device had been idle.
    sqlx::query("UPDATE devices SET last_seen_at = 'damaged'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        get_with_token(&app, "/api/v1/devices", &token).await,
        StatusCode::INTERNAL_SERVER_ERROR
    );
}

#[tokio::test]
async fn test_concurrent_pushes_to_one_workspace_get_distinct_cursors() {
    let app = create_app(test_storage().await);
    let (_, auth) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let token = auth["token"].as_str().unwrap().to_owned();
    let device_id = Uuid::parse_str(auth["device_id"].as_str().unwrap()).unwrap();

    let mut local = Workspace::new();
    local.set_device_id(device_id);
    let workspace_id = local.workspace_id();
    let (status, _) = send_json(
        &app,
        "/api/v1/workspaces",
        &token,
        serde_json::json!({"name": "Shared", "initial_workspace": local}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let pushes = 8;
    let mut tasks = tokio::task::JoinSet::new();
    for n in 0..pushes {
        let op = local
            .apply_command(WorkspaceCommand::CreateTask {
                task_uuid: Uuid::new_v4(),
                parent_uuid: None,
                kind: TaskKind::Task,
                title: format!("Concurrent {n}"),
                initial_dates: None,
                contexts: vec![],
                flag_uuid: None,
            })
            .unwrap();
        let app = app.clone();
        let token = token.clone();
        tasks.spawn(async move {
            send_json(
                &app,
                &format!("/api/v1/workspaces/{workspace_id}/push"),
                &token,
                serde_json::json!({"device_id": device_id, "base_cursor": 0, "operations": [op]}),
            )
            .await
        });
    }
    let mut cursors = Vec::new();
    while let Some(result) = tasks.join_next().await {
        let (status, body) = result.unwrap();
        assert_eq!(status, StatusCode::OK, "{body}");
        cursors.push(body["server_cursor"].as_u64().unwrap());
    }
    cursors.sort();
    assert_eq!(cursors, (1..=pushes).collect::<Vec<u64>>());

    let req = Request::builder()
        .uri(format!("/api/v1/workspaces/{workspace_id}/snapshot"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    let snapshot: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(snapshot["server_cursor"], serde_json::json!(pushes));
    assert_eq!(
        snapshot["workspace"]["tasks"].as_object().unwrap().len(),
        pushes as usize
    );
}

async fn get_json(app: &axum::Router, uri: &str, token: &str) -> (StatusCode, Value) {
    let req = Request::builder()
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::empty())
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = resp.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn test_old_operations_are_compacted_and_late_pulls_get_the_snapshot() {
    let kept = 2;
    let config = ServerConfig {
        operations_kept: kept,
        ..ServerConfig::default()
    };
    let app = create_app_with_config(test_storage().await, config);
    let (_, auth) = post_json(&app, "/api/v1/auth/register", new_credentials()).await;
    let token = auth["token"].as_str().unwrap();
    let device_id = Uuid::parse_str(auth["device_id"].as_str().unwrap()).unwrap();

    let mut local = Workspace::new();
    local.set_device_id(device_id);
    let workspace_id = local.workspace_id();
    let (status, _) = send_json(
        &app,
        "/api/v1/workspaces",
        token,
        serde_json::json!({"name": "Long history", "initial_workspace": local}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let pushes: u64 = 5;
    let mut ops = Vec::new();
    for n in 0..pushes {
        let op = local
            .apply_command(WorkspaceCommand::CreateTask {
                task_uuid: Uuid::new_v4(),
                parent_uuid: None,
                kind: TaskKind::Task,
                title: format!("Task {n}"),
                initial_dates: None,
                contexts: vec![],
                flag_uuid: None,
            })
            .unwrap();
        let (status, body) = send_json(
            &app,
            &format!("/api/v1/workspaces/{workspace_id}/push"),
            token,
            serde_json::json!({"device_id": device_id, "base_cursor": n, "operations": [op]}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        ops.push(op);
    }
    let pull = |cursor: u64| format!("/api/v1/workspaces/{workspace_id}/pull?cursor={cursor}");

    // A device at or above the compacted cursor still pulls operations.
    let compacted = pushes - kept;
    let (status, body) = get_json(&app, &pull(compacted), token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["requires_snapshot"], false);
    assert_eq!(body["operations"].as_array().unwrap().len(), kept as usize);
    assert_eq!(body["server_cursor"], pushes);

    // A device below it gets the snapshot, which contains every operation.
    for cursor in [0, compacted - 1] {
        let (status, body) = get_json(&app, &pull(cursor), token).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["requires_snapshot"], true, "cursor {cursor}");
        assert!(body["operations"].as_array().unwrap().is_empty());
        assert_eq!(body["server_cursor"], pushes);
    }
    let (_, snapshot) = get_json(
        &app,
        &format!("/api/v1/workspaces/{workspace_id}/snapshot"),
        token,
    )
    .await;
    assert_eq!(snapshot["server_cursor"], pushes);
    assert_eq!(
        snapshot["workspace"]["tasks"].as_object().unwrap().len(),
        pushes as usize
    );
    // The server snapshot does not accumulate applied operation IDs.
    assert_eq!(
        snapshot["workspace"]["sync_state"]["applied_operation_ids"],
        serde_json::json!([])
    );

    // A compacted operation pushed again, after a lost reply, is recognised
    // and not applied a second time.
    let (status, body) = send_json(
        &app,
        &format!("/api/v1/workspaces/{workspace_id}/push"),
        token,
        serde_json::json!({"device_id": device_id, "base_cursor": 0, "operations": [ops[0]]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["applied_op_ids"], serde_json::json!([ops[0].op_id]));
    assert_eq!(body["server_cursor"], pushes);
}
