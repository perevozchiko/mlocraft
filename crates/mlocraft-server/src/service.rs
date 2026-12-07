use crate::models::{
    CreateWorkspaceRequest, OperationEntry, PullQuery, PullResponse, PushRequest, PushResponse,
    SnapshotRecord, SnapshotResponse, WorkspaceDto, WorkspaceRecord,
};
use crate::storage::{DynStorage, StorageError};
use chrono::Utc;
use mlocraft_core::Workspace;
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum ServiceError {
    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),
    #[error("Workspace not found: {0}")]
    WorkspaceNotFound(Uuid),
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    #[error("Core error: {0}")]
    Core(#[from] mlocraft_core::CoreError),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Bad request: {0}")]
    BadRequest(String),
}

pub struct SyncService {
    storage: DynStorage,
    /// One lock per workspace: pushes to a workspace read its latest snapshot
    /// and write the next one, so they must not interleave. Pushes to other
    /// workspaces do not wait for them.
    push_locks: std::sync::Mutex<HashMap<Uuid, Arc<Mutex<()>>>>,
    /// Operations kept per workspace for pulls; see
    /// [`crate::config::ServerConfig::operations_kept`].
    operations_kept: u64,
}

impl SyncService {
    pub fn new(storage: DynStorage, operations_kept: u64) -> Self {
        Self {
            storage,
            push_locks: std::sync::Mutex::new(HashMap::new()),
            operations_kept: operations_kept.max(1),
        }
    }

    fn push_lock(&self, workspace_id: Uuid) -> Arc<Mutex<()>> {
        let mut locks = self
            .push_locks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        locks.entry(workspace_id).or_default().clone()
    }

    pub async fn create_workspace(
        &self,
        account_id: Uuid,
        req: CreateWorkspaceRequest,
    ) -> Result<WorkspaceDto, ServiceError> {
        let mut ws = req.initial_workspace.unwrap_or_default();
        ws.ensure_v2_migration();
        // The uploaded snapshot is already authoritative. Its local queue must not
        // become a queue owned by the server or by a newly paired device.
        ws.sync_state.pending_operations.clear();
        // The server finds pushed duplicates in its operation log, and a device
        // joining from a snapshot keeps its own set, so a stored snapshot needs
        // no applied operation IDs.
        ws.sync_state.applied_operation_ids.clear();
        ws.validate()?;

        let workspace_id = ws.workspace_id;
        let ws_record = WorkspaceRecord {
            id: workspace_id,
            account_id,
            name: req.name,
            created_at: Utc::now(),
        };

        self.storage.create_workspace(&ws_record).await?;

        // Save initial snapshot at revision 1, server_cursor 0
        let snapshot_data = serde_json::to_string(&ws)?;
        let snapshot = SnapshotRecord {
            workspace_id,
            revision: 1,
            server_cursor: 0,
            snapshot_data,
            created_at: Utc::now(),
        };
        self.storage.save_snapshot(&snapshot).await?;

        Ok(WorkspaceDto {
            workspace_id,
            name: ws_record.name,
            created_at: ws_record.created_at,
        })
    }

    pub async fn list_workspaces(
        &self,
        account_id: Uuid,
    ) -> Result<Vec<WorkspaceDto>, ServiceError> {
        let records = self.storage.list_workspaces(account_id).await?;
        Ok(records
            .into_iter()
            .map(|r| WorkspaceDto {
                workspace_id: r.id,
                name: r.name,
                created_at: r.created_at,
            })
            .collect())
    }

    pub async fn get_snapshot(
        &self,
        account_id: Uuid,
        workspace_id: Uuid,
    ) -> Result<SnapshotResponse, ServiceError> {
        let ws_record = self
            .storage
            .find_workspace(workspace_id)
            .await?
            .ok_or(ServiceError::WorkspaceNotFound(workspace_id))?;

        if ws_record.account_id != account_id {
            return Err(ServiceError::Unauthorized(
                "Access to workspace denied".into(),
            ));
        }

        let snapshot = self
            .storage
            .get_latest_snapshot(workspace_id)
            .await?
            .ok_or_else(|| ServiceError::BadRequest("No snapshot exists for workspace".into()))?;

        let workspace: Workspace = serde_json::from_str(&snapshot.snapshot_data)?;

        Ok(SnapshotResponse {
            workspace_id,
            revision: snapshot.revision,
            server_cursor: snapshot.server_cursor,
            workspace,
        })
    }

    pub async fn push(
        &self,
        account_id: Uuid,
        workspace_id: Uuid,
        req: PushRequest,
    ) -> Result<PushResponse, ServiceError> {
        let lock = self.push_lock(workspace_id);
        let _guard = lock.lock().await;
        let ws_record = self
            .storage
            .find_workspace(workspace_id)
            .await?
            .ok_or(ServiceError::WorkspaceNotFound(workspace_id))?;

        if ws_record.account_id != account_id {
            return Err(ServiceError::Unauthorized(
                "Access to workspace denied".into(),
            ));
        }

        let latest_snapshot = self.storage.get_latest_snapshot(workspace_id).await?;
        let (mut workspace, mut revision, mut current_cursor) = match latest_snapshot {
            Some(s) => {
                let ws: Workspace = serde_json::from_str(&s.snapshot_data)?;
                (ws, s.revision, s.server_cursor)
            }
            None => {
                let ws = Workspace::new();
                (ws, 0, 0)
            }
        };

        let mut applied_op_ids = Vec::new();
        let mut rejected_op_ids = Vec::new();
        let mut new_entries = Vec::new();

        if req.base_cursor > current_cursor {
            return Err(ServiceError::BadRequest(
                "Client cursor is ahead of the server".into(),
            ));
        }

        for op in req.operations {
            // 1. Idempotency check: if operation was already recorded in database, mark applied and skip
            if self.storage.is_operation_applied(op.op_id).await? {
                applied_op_ids.push(op.op_id);
                continue;
            }

            // 2. Validate and apply to in-memory workspace
            let mut candidate = workspace.clone();
            let apply_res = candidate.apply_remote_operation(&op);
            match apply_res {
                Ok(true) => {
                    workspace = candidate;
                    current_cursor += 1;
                    let command_json = serde_json::to_string(&op.command)?;
                    let entry = OperationEntry {
                        op_id: op.op_id,
                        workspace_id,
                        device_id: op.device_id,
                        server_cursor: current_cursor,
                        client_lamport_clock: op.lamport_clock,
                        timestamp: op.timestamp.to_string(),
                        command_json,
                        created_at: Utc::now(),
                    };

                    new_entries.push(entry);
                    applied_op_ids.push(op.op_id);
                }
                Ok(false) => applied_op_ids.push(op.op_id),
                Err(e) => {
                    tracing::warn!(op_id = %op.op_id, error = %e, "Rejected operation during push");
                    rejected_op_ids.push(op.op_id);
                }
            }
        }

        // 3. Save updated snapshot if operations were applied
        if !new_entries.is_empty() {
            revision += 1;
            // Duplicates are found in the operation log, so the stored
            // snapshot keeps no applied IDs; earlier versions kept them all.
            workspace.sync_state.applied_operation_ids.clear();
            let snapshot_data = serde_json::to_string(&workspace)?;
            let new_snapshot = SnapshotRecord {
                workspace_id,
                revision,
                server_cursor: current_cursor,
                snapshot_data,
                created_at: Utc::now(),
            };
            self.storage
                .commit_sync_batch(&new_entries, &new_snapshot)
                .await?;
            self.compact(workspace_id, current_cursor).await;
        }

        Ok(PushResponse {
            server_cursor: current_cursor,
            applied_op_ids,
            rejected_op_ids,
        })
    }

    /// Compacts the operations of a workspace beyond the latest
    /// `operations_kept`. The push is already committed, so a failure here is
    /// logged and retried by the next push.
    async fn compact(&self, workspace_id: Uuid, latest_cursor: u64) {
        let Some(cursor) = latest_cursor.checked_sub(self.operations_kept) else {
            return;
        };
        if cursor == 0 {
            return;
        }
        if let Err(error) = self.storage.compact_operations(workspace_id, cursor).await {
            tracing::warn!(%workspace_id, %error, "Could not compact the operation log");
        }
    }

    pub async fn pull(
        &self,
        account_id: Uuid,
        workspace_id: Uuid,
        query: PullQuery,
    ) -> Result<PullResponse, ServiceError> {
        let ws_record = self
            .storage
            .find_workspace(workspace_id)
            .await?
            .ok_or(ServiceError::WorkspaceNotFound(workspace_id))?;

        if ws_record.account_id != account_id {
            return Err(ServiceError::Unauthorized(
                "Access to workspace denied".into(),
            ));
        }

        let latest_cursor = self.storage.get_latest_cursor(workspace_id).await?;

        // Operations up to the compacted cursor are no longer kept: a device
        // behind it takes the latest snapshot, which contains them.
        if query.cursor < self.storage.get_compacted_cursor(workspace_id).await? {
            return Ok(PullResponse {
                server_cursor: latest_cursor,
                operations: Vec::new(),
                has_more: false,
                requires_snapshot: true,
            });
        }

        let limit = query.limit.clamp(1, 500);
        let entries = self
            .storage
            .get_operations_after(workspace_id, query.cursor, limit + 1)
            .await?;

        let has_more = entries.len() > limit;
        let taken = if has_more {
            &entries[..limit]
        } else {
            &entries[..]
        };

        let mut operations = Vec::with_capacity(taken.len());
        for entry in taken {
            operations.push(entry.to_operation_record()?);
        }

        Ok(PullResponse {
            server_cursor: latest_cursor,
            operations,
            has_more,
            requires_snapshot: false,
        })
    }
}
