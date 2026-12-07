use chrono::{DateTime, Utc};
use mlocraft_core::{OperationRecord, Workspace, WorkspaceCommand};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Uuid,
    pub username: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Device {
    pub id: Uuid,
    pub account_id: Uuid,
    pub device_name: String,
    pub token_hash: String,
    pub paired_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    pub id: Uuid,
    pub account_id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotRecord {
    pub workspace_id: Uuid,
    pub revision: u64,
    pub server_cursor: u64,
    pub snapshot_data: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationEntry {
    pub op_id: Uuid,
    pub workspace_id: Uuid,
    pub device_id: Uuid,
    pub server_cursor: u64,
    pub client_lamport_clock: u64,
    pub timestamp: String,
    pub command_json: String,
    pub created_at: DateTime<Utc>,
}

impl OperationEntry {
    pub fn to_operation_record(&self) -> Result<OperationRecord, serde_json::Error> {
        let command: WorkspaceCommand = serde_json::from_str(&self.command_json)?;
        let naive_ts =
            chrono::NaiveDateTime::parse_from_str(&self.timestamp, "%Y-%m-%d %H:%M:%S%.f")
                .or_else(|_| {
                    chrono::NaiveDateTime::parse_from_str(&self.timestamp, "%Y-%m-%dT%H:%M:%S%.fZ")
                })
                .or_else(|_| {
                    chrono::NaiveDateTime::parse_from_str(&self.timestamp, "%Y-%m-%dT%H:%M:%S")
                })
                .map_err(|_| {
                    // Not the current time: that would reorder the operation.
                    serde::de::Error::custom(format!(
                        "invalid stored operation timestamp {:?}",
                        self.timestamp
                    ))
                })?;

        Ok(OperationRecord {
            op_id: self.op_id,
            device_id: self.device_id,
            timestamp: naive_ts,
            lamport_clock: self.client_lamport_clock,
            command,
        })
    }
}

// --- API Request and Response DTOs ---

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    /// The device signing in. When given, the returned token belongs to this
    /// device (created, or its token replaced); otherwise a new session
    /// device is created.
    #[serde(default)]
    pub device_id: Option<Uuid>,
    #[serde(default)]
    pub device_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    /// The device signing in. When given, the returned token belongs to this
    /// device (created, or its token replaced); otherwise a new session
    /// device is created.
    #[serde(default)]
    pub device_id: Option<Uuid>,
    #[serde(default)]
    pub device_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub account_id: Uuid,
    pub device_id: Uuid,
    pub username: String,
    pub token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairDeviceRequest {
    pub device_id: Uuid,
    pub device_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairDeviceResponse {
    pub device_id: Uuid,
    pub device_name: String,
    pub device_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceDto {
    pub device_id: Uuid,
    pub device_name: String,
    pub paired_at: DateTime<Utc>,
    pub last_seen_at: DateTime<Utc>,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkspaceRequest {
    pub name: String,
    #[serde(default)]
    pub initial_workspace: Option<Workspace>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceDto {
    pub workspace_id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushRequest {
    pub device_id: Uuid,
    pub base_cursor: u64,
    pub operations: Vec<OperationRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushResponse {
    pub server_cursor: u64,
    pub applied_op_ids: Vec<Uuid>,
    pub rejected_op_ids: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullQuery {
    #[serde(default)]
    pub cursor: u64,
    #[serde(default = "default_pull_limit")]
    pub limit: usize,
}

fn default_pull_limit() -> usize {
    500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PullResponse {
    pub server_cursor: u64,
    pub operations: Vec<OperationRecord>,
    pub has_more: bool,
    pub requires_snapshot: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotResponse {
    pub workspace_id: Uuid,
    pub revision: u64,
    pub server_cursor: u64,
    pub workspace: Workspace,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(timestamp: &str) -> OperationEntry {
        OperationEntry {
            op_id: Uuid::new_v4(),
            workspace_id: Uuid::new_v4(),
            device_id: Uuid::new_v4(),
            server_cursor: 1,
            client_lamport_clock: 1,
            timestamp: timestamp.into(),
            command_json: serde_json::to_string(&WorkspaceCommand::EnsureInbox {
                task_uuid: Uuid::new_v4(),
            })
            .unwrap(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn stored_timestamps_parse_and_damaged_ones_are_errors() {
        let time = chrono::NaiveDate::from_ymd_opt(2026, 12, 7)
            .unwrap()
            .and_hms_milli_opt(10, 30, 0, 250)
            .unwrap();
        // The format push stores.
        let record = entry(&time.to_string()).to_operation_record().unwrap();
        assert_eq!(record.timestamp, time);
        assert!(entry("not a time").to_operation_record().is_err());
    }
}
