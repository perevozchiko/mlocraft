use mlocraft_core::{OperationRecord, Uuid, Workspace};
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
struct PairResponse {
    device_token: String,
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
        let auth: AuthResponse = self.post(
            auth_path,
            None,
            &serde_json::json!({"username": username, "password": password}),
        )?;
        let pair: PairResponse = self.post(
            "/api/v1/devices/pair",
            Some(&auth.token),
            &serde_json::json!({"device_id":local.device_id(), "device_name": "MLoCraft Desktop"}),
        )?;
        let workspaces: Vec<WorkspaceSummary> =
            self.get("/api/v1/workspaces", &pair.device_token)?;
        if workspaces.is_empty() {
            let _: WorkspaceSummary = self.post(
                "/api/v1/workspaces",
                Some(&pair.device_token),
                &serde_json::json!({"name":"My Workspace", "initial_workspace": local}),
            )?;
            return Ok(Bootstrap {
                workspace: None,
                token: pair.device_token,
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
                token: pair.device_token,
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
            &pair.device_token,
        )?;
        response.workspace.set_device_id(local.device_id());
        response.workspace.set_server_cursor(response.server_cursor);
        response.workspace.sync_state.pending_operations.clear();
        response.workspace.validate().map_err(|e| e.to_string())?;
        Ok(Bootstrap {
            workspace: Some(response.workspace),
            token: pair.device_token,
            acknowledged: vec![],
        })
    }

    pub fn sync(&self, token: &str, local: &Workspace) -> Result<SyncDelta, String> {
        let prefix = format!("/api/v1/workspaces/{}", local.workspace_id());
        let mut acknowledged = Vec::new();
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
            if !response.rejected_op_ids.is_empty() {
                return Err(format!(
                    "Server rejected {} local changes; they remain queued",
                    response.rejected_op_ids.len()
                ));
            }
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
            operations,
            cursor,
            snapshot: None,
        })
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
        server.abort();
    }
}
