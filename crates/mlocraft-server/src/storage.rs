use crate::models::{Account, Device, OperationEntry, SnapshotRecord, WorkspaceRecord};
use chrono::{DateTime, Utc};
use sqlx::{postgres::PgPool, sqlite::SqlitePool, Row};
use std::sync::Arc;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Not found: {0}")]
    NotFound(String),
    #[error("Stored value is invalid: {0}")]
    Corrupt(String),
}

/// Parses a stored UUID. A damaged value is an error rather than the nil UUID.
fn parse_uuid(value: &str) -> Result<Uuid, StorageError> {
    Uuid::parse_str(value).map_err(|_| StorageError::Corrupt(format!("UUID {value:?}")))
}

/// Parses a stored RFC 3339 time. A damaged value is an error rather than the
/// current time, which would, for one, keep an idle device token alive.
fn parse_time(value: &str) -> Result<DateTime<Utc>, StorageError> {
    DateTime::parse_from_rfc3339(value)
        .map(|time| time.with_timezone(&Utc))
        .map_err(|_| StorageError::Corrupt(format!("time {value:?}")))
}

#[async_trait::async_trait]
pub trait Storage: Send + Sync + 'static {
    async fn create_account(&self, account: &Account) -> Result<(), StorageError>;
    async fn find_account_by_username(
        &self,
        username: &str,
    ) -> Result<Option<Account>, StorageError>;
    async fn find_account_by_id(&self, id: Uuid) -> Result<Option<Account>, StorageError>;
    async fn count_accounts(&self) -> Result<u64, StorageError>;

    async fn create_device(&self, device: &Device) -> Result<(), StorageError>;
    async fn find_device(&self, id: Uuid) -> Result<Option<Device>, StorageError>;
    async fn find_device_by_token_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<Device>, StorageError>;
    async fn touch_device(&self, id: Uuid) -> Result<(), StorageError>;
    async fn list_devices(&self, account_id: Uuid) -> Result<Vec<Device>, StorageError>;
    async fn revoke_device(&self, id: Uuid) -> Result<(), StorageError>;

    async fn create_workspace(&self, ws: &WorkspaceRecord) -> Result<(), StorageError>;
    async fn list_workspaces(&self, account_id: Uuid)
        -> Result<Vec<WorkspaceRecord>, StorageError>;
    async fn find_workspace(&self, id: Uuid) -> Result<Option<WorkspaceRecord>, StorageError>;

    async fn get_latest_snapshot(
        &self,
        workspace_id: Uuid,
    ) -> Result<Option<SnapshotRecord>, StorageError>;
    async fn save_snapshot(&self, snapshot: &SnapshotRecord) -> Result<(), StorageError>;
    /// Revisions of the stored snapshots of a workspace, oldest first.
    async fn list_snapshot_revisions(&self, workspace_id: Uuid) -> Result<Vec<u64>, StorageError>;

    async fn append_operation(&self, op: &OperationEntry) -> Result<(), StorageError>;
    async fn commit_sync_batch(
        &self,
        operations: &[OperationEntry],
        snapshot: &SnapshotRecord,
    ) -> Result<(), StorageError>;
    async fn get_operations_after(
        &self,
        workspace_id: Uuid,
        cursor: u64,
        limit: usize,
    ) -> Result<Vec<OperationEntry>, StorageError>;
    /// The latest cursor of a workspace, of kept or compacted operations.
    async fn get_latest_cursor(&self, workspace_id: Uuid) -> Result<u64, StorageError>;
    /// Whether an operation was committed, kept or compacted. A device whose
    /// push reply was lost pushes the same operation again, even after it
    /// was compacted.
    async fn is_operation_applied(&self, op_id: Uuid) -> Result<bool, StorageError>;
    /// Drops the bodies of the operations of a workspace at or below `cursor`,
    /// keeping their IDs and cursors, in one transaction.
    async fn compact_operations(&self, workspace_id: Uuid, cursor: u64)
        -> Result<(), StorageError>;
    /// The highest compacted cursor of a workspace, or 0. Pulls from below it
    /// cannot be answered from the log and need the snapshot.
    async fn get_compacted_cursor(&self, workspace_id: Uuid) -> Result<u64, StorageError>;
}

pub type DynStorage = Arc<dyn Storage>;

/// Snapshots kept per workspace. Each push that changes a workspace stores a
/// full copy of it; only the latest is read, so older ones are deleted when a
/// new one is committed.
pub const SNAPSHOTS_KEPT: u64 = 3;

mod postgres;
mod sqlite;

pub use postgres::PostgresStorage;
pub use sqlite::SqliteStorage;

pub async fn init_storage(db_url: &str) -> Result<DynStorage, StorageError> {
    if db_url.starts_with("postgres://") || db_url.starts_with("postgresql://") {
        let storage = PostgresStorage::connect(db_url).await?;
        Ok(Arc::new(storage))
    } else {
        let storage = SqliteStorage::connect(db_url).await?;
        Ok(Arc::new(storage))
    }
}
