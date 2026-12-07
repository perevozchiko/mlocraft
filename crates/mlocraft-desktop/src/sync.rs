use mlocraft_core::{OperationRecord, SkippedOperation, Uuid, Workspace};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::time::Duration;

const KEYRING_SERVICE: &str = "org.mlocraft.desktop.sync";

#[derive(Clone)]
pub struct SyncClient {
    base_url: String,
    agent: ureq::Agent,
}

#[derive(Deserialize)]
struct AuthResponse {
    token: String,
}

#[derive(Deserialize)]
struct WorkspaceSummary {
    workspace_id: Uuid,
}

#[derive(Deserialize)]
struct SnapshotResponse {
    workspace: Workspace,
    server_cursor: u64,
}

#[derive(Deserialize)]
struct PushResponse {
    applied_op_ids: Vec<Uuid>,
    rejected_op_ids: Vec<Uuid>,
}

#[derive(Deserialize)]
struct PullResponse {
    server_cursor: u64,
    operations: Vec<OperationRecord>,
    has_more: bool,
    requires_snapshot: bool,
}

#[derive(Serialize)]
struct PushRequest<'a> {
    device_id: Uuid,
    base_cursor: u64,
    operations: &'a [OperationRecord],
}

pub struct Bootstrap {
    pub workspace: Option<Workspace>,
    pub token: String,
    pub acknowledged: Vec<Uuid>,
}

pub struct SyncDelta {
    pub acknowledged: Vec<Uuid>,
    /// Local operations the server rejected. They stay queued.
    pub rejected: Vec<Uuid>,
    pub operations: Vec<OperationRecord>,
    pub cursor: u64,
    pub snapshot: Option<Workspace>,
}

impl SyncClient {
    pub fn new(base_url: &str) -> Result<Self, String> {
        let base_url = base_url.trim().trim_end_matches('/');
        let safe = base_url.starts_with("https://")
            || base_url.starts_with("http://localhost:")
            || base_url.starts_with("http://127.0.0.1:");
        if !safe {
            return Err("Use HTTPS, or HTTP on localhost for development".into());
        }
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(25)))
            .build();
        Ok(Self {
            base_url: base_url.into(),
            agent: config.into(),
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn get<T: DeserializeOwned>(&self, path: &str, token: &str) -> Result<T, String> {
        self.agent
            .get(self.url(path))
            .header("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_json()
            .map_err(|e| e.to_string())
    }

    fn post<B: Serialize, T: DeserializeOwned>(
        &self,
        path: &str,
        token: Option<&str>,
        body: &B,
    ) -> Result<T, String> {
        let mut request = self.agent.post(self.url(path));
        if let Some(token) = token {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
        request
            .send_json(body)
            .map_err(|e| e.to_string())?
            .body_mut()
            .read_json()
            .map_err(|e| e.to_string())
    }

    pub fn connect(
        &self,
        username: &str,
        password: &str,
        register: bool,
        local: &Workspace,
    ) -> Result<Bootstrap, String> {
        let auth_path = if register {
            "/api/v1/auth/register"
        } else {
            "/api/v1/auth/login"
        };
        // Signing in with the device ID returns this device's own token, so no
        // separate session device is left behind on the server.
        let auth: AuthResponse = self.post(
            auth_path,
            None,
            &serde_json::json!({
                "username": username,
                "password": password,
                "device_id": local.device_id(),
                "device_name": "MLoCraft Desktop",
            }),
        )?;
        let device_token = auth.token;
        let workspaces: Vec<WorkspaceSummary> = self.get("/api/v1/workspaces", &device_token)?;
        if workspaces.is_empty() {
            let _: WorkspaceSummary = self.post(
                "/api/v1/workspaces",
                Some(&device_token),
                &serde_json::json!({"name":"My Workspace", "initial_workspace": local}),
            )?;
            return Ok(Bootstrap {
                workspace: None,
                token: device_token,
                acknowledged: local
                    .pending_operations()
                    .iter()
                    .map(|op| op.op_id)
                    .collect(),
            });
        }

        if workspaces
            .iter()
            .any(|item| item.workspace_id == local.workspace_id())
        {
            return Ok(Bootstrap {
                workspace: None,
                token: device_token,
                acknowledged: vec![],
            });
        }
        let has_user_data = local
            .tasks
            .values()
            .any(|task| Some(task.id) != local.inbox_id())
            || !local.contexts.is_empty()
            || !local.views.is_empty();
        if has_user_data {
            return Err(
                "This account has another workspace. Export the local data before joining it."
                    .into(),
            );
        }
        let remote_id = workspaces[0].workspace_id;
        let mut response: SnapshotResponse = self.get(
            &format!("/api/v1/workspaces/{remote_id}/snapshot"),
            &device_token,
        )?;
        response.workspace.set_device_id(local.device_id());
        response.workspace.set_server_cursor(response.server_cursor);
        response.workspace.sync_state.pending_operations.clear();
        response.workspace.validate().map_err(|e| e.to_string())?;
        Ok(Bootstrap {
            workspace: Some(response.workspace),
            token: device_token,
            acknowledged: vec![],
        })
    }

    pub fn sync(&self, token: &str, local: &Workspace) -> Result<SyncDelta, String> {
        let prefix = format!("/api/v1/workspaces/{}", local.workspace_id());
        let mut acknowledged = Vec::new();
        let mut rejected = Vec::new();
        if !local.pending_operations().is_empty() {
            let response: PushResponse = self.post(
                &format!("{prefix}/push"),
                Some(token),
                &PushRequest {
                    device_id: local.device_id(),
                    base_cursor: local.server_cursor(),
                    operations: local.pending_operations(),
                },
            )?;
            acknowledged = response.applied_op_ids;
            // Rejected changes stay queued, but must not stop this device from
            // receiving the changes of other devices: pull anyway and report them.
            rejected = response.rejected_op_ids;
        }
        let mut cursor = local.server_cursor();
        let mut operations = Vec::new();
        loop {
            let page: PullResponse =
                self.get(&format!("{prefix}/pull?cursor={cursor}&limit=500"), token)?;
            if page.requires_snapshot {
                let mut snap: SnapshotResponse = self.get(&format!("{prefix}/snapshot"), token)?;
                snap.workspace.set_device_id(local.device_id());
                snap.workspace.set_server_cursor(snap.server_cursor);
                return Ok(SyncDelta {
                    acknowledged,
                    rejected,
                    operations: vec![],
                    cursor: snap.server_cursor,
                    snapshot: Some(snap.workspace),
                });
            }
            if page.has_more && page.operations.is_empty() {
                return Err("Empty sync page from server".into());
            }
            cursor = if page.has_more {
                cursor + page.operations.len() as u64
            } else {
                page.server_cursor
            };
            operations.extend(page.operations);
            if !page.has_more {
                break;
            }
        }
        Ok(SyncDelta {
            acknowledged,
            rejected,
            operations,
            cursor,
            snapshot: None,
        })
    }
}

/// Applies the result of [`SyncClient::sync`] to `local`, the workspace as it
/// is now, which may hold edits made while the sync ran. Returns the new
/// workspace and the pulled operations that could not be applied.
pub fn apply_delta(local: &Workspace, delta: SyncDelta) -> (Workspace, Vec<SkippedOperation>) {
    let mut workspace = local.clone();
    workspace.acknowledge_operations_up_to(&delta.acknowledged, workspace.server_cursor());
    if let Some(snapshot) = delta.snapshot {
        // The server no longer keeps the operations after this device's
        // cursor. The queued edits are re-applied on top of its snapshot.
        return (
            workspace.rebased_onto_snapshot(snapshot, delta.cursor),
            Vec::new(),
        );
    }
    let skipped = workspace.apply_remote_operations(&delta.operations);
    workspace.set_server_cursor(delta.cursor);
    // The pull reached the server's latest cursor.
    workspace.forget_pulled_operation_ids();
    (workspace, skipped)
}

/// Status line after a sync, naming changes that could not be exchanged.
pub fn status_after_sync(rejected: usize, skipped: usize) -> String {
    let mut parts = Vec::new();
    if rejected > 0 {
        parts.push(if rejected == 1 {
            "the server rejected 1 local change; it remains queued".to_string()
        } else {
            format!("the server rejected {rejected} local changes; they remain queued")
        });
    }
    if skipped > 0 {
        parts.push(if skipped == 1 {
            "1 change from another device could not be applied and was skipped".to_string()
        } else {
            format!("{skipped} changes from other devices could not be applied and were skipped")
        });
    }
    if parts.is_empty() {
        "Up to date".into()
    } else {
        format!("Synced with warnings: {}", parts.join("; "))
    }
}

fn token_account(base_url: &str, username: &str, workspace_id: Uuid) -> String {
    format!(
        "{}|{}|{workspace_id}",
        base_url.trim_end_matches('/'),
        username.trim()
    )
}

pub fn token_for(base_url: &str, username: &str, workspace_id: Uuid) -> Option<String> {
    keyring::Entry::new(
        KEYRING_SERVICE,
        &token_account(base_url, username, workspace_id),
    )
    .ok()?
    .get_password()
    .ok()
}

pub fn save_token(
    base_url: &str,
    username: &str,
    workspace_id: Uuid,
    token: &str,
) -> Result<(), String> {
    keyring::Entry::new(
        KEYRING_SERVICE,
        &token_account(base_url, username, workspace_id),
    )
    .map_err(|e| e.to_string())?
    .set_password(token)
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mlocraft_core::{TaskKind, WorkspaceCommand};
    use mlocraft_server::{create_app, storage::SqliteStorage};
    use std::sync::Arc;

    #[test]
    fn rejects_non_tls_remote_endpoints() {
        assert!(SyncClient::new("http://example.com").is_err());
        assert!(SyncClient::new("https://example.com").is_ok());
        assert!(SyncClient::new("http://localhost:8080").is_ok());
    }

    #[test]
    fn client_connects_and_exchanges_changes_with_server() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let storage = runtime.block_on(SqliteStorage::connect_memory()).unwrap();
        let app = create_app(Arc::new(storage));
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let address = listener.local_addr().unwrap();
        let server = runtime.spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = SyncClient::new(&format!("http://{address}")).unwrap();

        let mut first = Workspace::new();
        let first_bootstrap = client
            .connect("sync_test", "a-long-test-password", true, &first)
            .unwrap();
        first.acknowledge_operations_up_to(&first_bootstrap.acknowledged, first.server_cursor());
        let task_uuid = Uuid::new_v4();
        first
            .apply_command(WorkspaceCommand::CreateTask {
                task_uuid,
                parent_uuid: None,
                kind: TaskKind::Task,
                title: "From Desktop A".into(),
                initial_dates: None,
                contexts: vec![],
                flag_uuid: None,
            })
            .unwrap();
        let pushed = client.sync(&first_bootstrap.token, &first).unwrap();
        first.acknowledge_operations_up_to(&pushed.acknowledged, first.server_cursor());
        for operation in &pushed.operations {
            first.apply_remote_operation(operation).unwrap();
        }
        first.set_server_cursor(pushed.cursor);

        let empty_second = Workspace::new();
        let second_bootstrap = client
            .connect("sync_test", "a-long-test-password", false, &empty_second)
            .unwrap();
        let mut second = second_bootstrap
            .workspace
            .expect("server snapshot for second device");
        assert_eq!(
            second.task_by_uuid(task_uuid).unwrap().title,
            "From Desktop A"
        );
        second
            .apply_command(WorkspaceCommand::SetTaskNotes {
                task_uuid,
                notes: "Edited on Desktop B".into(),
            })
            .unwrap();
        let second_delta = client.sync(&second_bootstrap.token, &second).unwrap();
        assert_eq!(second_delta.acknowledged.len(), 1);

        let first_delta = client.sync(&first_bootstrap.token, &first).unwrap();
        for operation in &first_delta.operations {
            first.apply_remote_operation(operation).unwrap();
        }
        assert_eq!(
            first.task_by_uuid(task_uuid).unwrap().notes,
            "Edited on Desktop B"
        );

        // Each connection registered its own device and nothing else.
        let devices: Vec<serde_json::Value> = client
            .get("/api/v1/devices", &first_bootstrap.token)
            .unwrap();
        let mut ids: Vec<&str> = devices
            .iter()
            .map(|d| d["device_id"].as_str().unwrap())
            .collect();
        ids.sort();
        let first_id = first.device_id().to_string();
        let second_id = empty_second.device_id().to_string();
        let mut expected = vec![first_id.as_str(), second_id.as_str()];
        expected.sort();
        assert_eq!(ids, expected);
        server.abort();
    }

    #[test]
    fn rejected_local_changes_do_not_stop_pulling_remote_changes() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let storage = runtime.block_on(SqliteStorage::connect_memory()).unwrap();
        let app = create_app(Arc::new(storage));
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let address = listener.local_addr().unwrap();
        let server = runtime.spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = SyncClient::new(&format!("http://{address}")).unwrap();

        let mut first = Workspace::new();
        first.ensure_inbox();
        let first_bootstrap = client
            .connect("sync_test", "a-long-test-password", true, &first)
            .unwrap();
        first.acknowledge_operations_up_to(&first_bootstrap.acknowledged, first.server_cursor());

        let mut second = client
            .connect(
                "sync_test",
                "a-long-test-password",
                false,
                &Workspace::new(),
            )
            .unwrap();
        let second_token = second.token.clone();
        let mut second_ws = second.workspace.take().expect("server snapshot");
        // An operation the server cannot apply: another Inbox identity.
        let bad = OperationRecord {
            op_id: Uuid::new_v4(),
            device_id: second_ws.device_id(),
            timestamp: chrono::Utc::now().naive_utc(),
            lamport_clock: second_ws.lamport_clock() + 1,
            command: WorkspaceCommand::EnsureInbox {
                task_uuid: Uuid::new_v4(),
            },
        };
        second_ws.sync_state.pending_operations.push(bad.clone());

        let task_uuid = Uuid::new_v4();
        first
            .apply_command(WorkspaceCommand::CreateTask {
                task_uuid,
                parent_uuid: None,
                kind: TaskKind::Task,
                title: "From Desktop A".into(),
                initial_dates: None,
                contexts: vec![],
                flag_uuid: None,
            })
            .unwrap();
        client.sync(&first_bootstrap.token, &first).unwrap();

        let delta = client.sync(&second_token, &second_ws).unwrap();
        assert_eq!(delta.rejected, vec![bad.op_id]);
        assert!(delta.acknowledged.is_empty());
        assert!(
            delta.operations.iter().any(|op| matches!(
                op.command,
                WorkspaceCommand::CreateTask { task_uuid: uuid, .. } if uuid == task_uuid
            )),
            "changes from other devices were not pulled after a rejection"
        );
        assert!(status_after_sync(delta.rejected.len(), 0).contains("rejected 1 local change"));
        server.abort();
    }

    #[test]
    fn a_device_behind_the_kept_operations_takes_the_snapshot_and_keeps_its_edits() {
        use mlocraft_server::{config::ServerConfig, create_app_with_config};
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let storage = runtime.block_on(SqliteStorage::connect_memory()).unwrap();
        let config = ServerConfig {
            operations_kept: 1,
            ..ServerConfig::default()
        };
        let app = create_app_with_config(Arc::new(storage), config);
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let address = listener.local_addr().unwrap();
        let server = runtime.spawn(async move { axum::serve(listener, app).await.unwrap() });
        let client = SyncClient::new(&format!("http://{address}")).unwrap();
        let create = |title: &str| WorkspaceCommand::CreateTask {
            task_uuid: Uuid::new_v4(),
            parent_uuid: None,
            kind: TaskKind::Task,
            title: title.into(),
            initial_dates: None,
            contexts: vec![],
            flag_uuid: None,
        };

        let mut first = Workspace::new();
        let first_bootstrap = client
            .connect("sync_test", "a-long-test-password", true, &first)
            .unwrap();
        first.acknowledge_operations_up_to(&first_bootstrap.acknowledged, first.server_cursor());
        let second_bootstrap = client
            .connect(
                "sync_test",
                "a-long-test-password",
                false,
                &Workspace::new(),
            )
            .unwrap();
        let mut second = second_bootstrap.workspace.expect("server snapshot");

        for n in 0..3 {
            first.apply_command(create(&format!("From A {n}"))).unwrap();
            let delta = client.sync(&first_bootstrap.token, &first).unwrap();
            first = apply_delta(&first, delta).0;
        }
        assert!(first.pending_operations().is_empty());
        assert!(
            first.sync_state.applied_operation_ids.is_empty(),
            "pulled and acknowledged IDs are forgotten"
        );

        second.apply_command(create("Pushed by B")).unwrap();
        let delta = client.sync(&second_bootstrap.token, &second).unwrap();
        assert!(delta.snapshot.is_some(), "B is behind the kept operations");
        // An edit made on B while the sync ran.
        let during = second.apply_command(create("Made during sync")).unwrap();
        let (second, skipped) = apply_delta(&second, delta);
        assert!(skipped.is_empty());
        let titles: Vec<&str> = second.tasks.values().map(|t| t.title.as_str()).collect();
        for title in ["From A 0", "From A 2", "Pushed by B", "Made during sync"] {
            assert!(titles.contains(&title), "{title} missing from {titles:?}");
        }
        assert_eq!(second.pending_operations(), std::slice::from_ref(&during));
        assert_eq!(second.server_cursor(), 4);
        second.validate().unwrap();

        // The edit is pushed with the next sync and reaches A.
        let delta = client.sync(&second_bootstrap.token, &second).unwrap();
        assert_eq!(delta.acknowledged, vec![during.op_id]);
        let delta = client.sync(&first_bootstrap.token, &first).unwrap();
        let first = apply_delta(&first, delta).0;
        assert!(first.tasks.values().any(|t| t.title == "Made during sync"));
        server.abort();
    }

    #[test]
    fn sync_status_names_rejected_and_skipped_changes() {
        assert_eq!(status_after_sync(0, 0), "Up to date");
        assert_eq!(
            status_after_sync(2, 1),
            "Synced with warnings: the server rejected 2 local changes; they remain queued; \
             1 change from another device could not be applied and was skipped"
        );
    }
}
