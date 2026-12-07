use super::*;

pub struct SqliteStorage {
    pool: SqlitePool,
}

impl SqliteStorage {
    pub async fn new(pool: SqlitePool) -> Result<Self, StorageError> {
        let storage = Self { pool };
        storage.init_tables().await?;
        Ok(storage)
    }

    pub async fn connect_memory() -> Result<Self, StorageError> {
        let pool = SqlitePool::connect("sqlite::memory:").await?;
        Self::new(pool).await
    }

    pub async fn connect(url: &str) -> Result<Self, StorageError> {
        let pool = SqlitePool::connect(url).await?;
        Self::new(pool).await
    }

    async fn init_tables(&self) -> Result<(), StorageError> {
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                username TEXT UNIQUE NOT NULL,
                password_hash TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS devices (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                device_name TEXT NOT NULL,
                token_hash TEXT NOT NULL,
                paired_at TEXT NOT NULL,
                last_seen_at TEXT NOT NULL,
                revoked INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (account_id) REFERENCES accounts(id)
            );

            CREATE TABLE IF NOT EXISTS workspaces (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL,
                name TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (account_id) REFERENCES accounts(id)
            );

            CREATE TABLE IF NOT EXISTS snapshots (
                workspace_id TEXT NOT NULL,
                revision INTEGER NOT NULL,
                server_cursor INTEGER NOT NULL,
                snapshot_data TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY (workspace_id, revision),
                FOREIGN KEY (workspace_id) REFERENCES workspaces(id)
            );

            CREATE TABLE IF NOT EXISTS operations (
                op_id TEXT PRIMARY KEY,
                workspace_id TEXT NOT NULL,
                device_id TEXT NOT NULL,
                server_cursor INTEGER NOT NULL,
                client_lamport_clock INTEGER NOT NULL,
                timestamp TEXT NOT NULL,
                command_json TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY (workspace_id) REFERENCES workspaces(id)
            );

            CREATE INDEX IF NOT EXISTS idx_ops_ws_cursor ON operations (workspace_id, server_cursor);

            -- Operations dropped from the log: their IDs keep pushes
            -- idempotent and their highest cursor is where pulls start
            -- needing the snapshot.
            CREATE TABLE IF NOT EXISTS compacted_operations (
                op_id TEXT PRIMARY KEY,
                workspace_id TEXT NOT NULL,
                server_cursor INTEGER NOT NULL,
                FOREIGN KEY (workspace_id) REFERENCES workspaces(id)
            );
            CREATE INDEX IF NOT EXISTS idx_compacted_ws_cursor ON compacted_operations (workspace_id, server_cursor);
            CREATE INDEX IF NOT EXISTS idx_devices_token ON devices (token_hash);
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[async_trait::async_trait]
impl Storage for SqliteStorage {
    async fn create_account(&self, account: &Account) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO accounts (id, username, password_hash, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(account.id.to_string())
        .bind(&account.username)
        .bind(&account.password_hash)
        .bind(account.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn find_account_by_username(
        &self,
        username: &str,
    ) -> Result<Option<Account>, StorageError> {
        let row = sqlx::query(
            "SELECT id, username, password_hash, created_at FROM accounts WHERE username = ?",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(r) = row {
            let id_str: String = r.get(0);
            let id = parse_uuid(&id_str)?;
            let username: String = r.get(1);
            let password_hash: String = r.get(2);
            let created_at_str: String = r.get(3);
            let created_at = parse_time(&created_at_str)?;

            Ok(Some(Account {
                id,
                username,
                password_hash,
                created_at,
            }))
        } else {
            Ok(None)
        }
    }

    async fn count_accounts(&self) -> Result<u64, StorageError> {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM accounts")
            .fetch_one(&self.pool)
            .await?;
        Ok(u64::try_from(count).unwrap_or(0))
    }

    async fn find_account_by_id(&self, id: Uuid) -> Result<Option<Account>, StorageError> {
        let row = sqlx::query(
            "SELECT id, username, password_hash, created_at FROM accounts WHERE id = ?",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        if let Some(r) = row {
            let id_str: String = r.get(0);
            let id = parse_uuid(&id_str)?;
            let username: String = r.get(1);
            let password_hash: String = r.get(2);
            let created_at_str: String = r.get(3);
            let created_at = parse_time(&created_at_str)?;

            Ok(Some(Account {
                id,
                username,
                password_hash,
                created_at,
            }))
        } else {
            Ok(None)
        }
    }

    async fn create_device(&self, device: &Device) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO devices (id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET device_name = excluded.device_name, token_hash = excluded.token_hash, paired_at = excluded.paired_at, last_seen_at = excluded.last_seen_at, revoked = excluded.revoked WHERE devices.account_id = excluded.account_id"
        )
        .bind(device.id.to_string())
        .bind(device.account_id.to_string())
        .bind(&device.device_name)
        .bind(&device.token_hash)
        .bind(device.paired_at.to_rfc3339())
        .bind(device.last_seen_at.to_rfc3339())
        .bind(if device.revoked { 1 } else { 0 })
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn find_device(&self, id: Uuid) -> Result<Option<Device>, StorageError> {
        let row = sqlx::query("SELECT id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked FROM devices WHERE id = ?")
            .bind(id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        if let Some(r) = row {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let account_id = parse_uuid(&r.get::<String, _>(1))?;
            let device_name: String = r.get(2);
            let token_hash: String = r.get(3);
            let paired_at = parse_time(&r.get::<String, _>(4))?;
            let last_seen_at = parse_time(&r.get::<String, _>(5))?;
            let revoked = r.get::<i32, _>(6) != 0;

            Ok(Some(Device {
                id,
                account_id,
                device_name,
                token_hash,
                paired_at,
                last_seen_at,
                revoked,
            }))
        } else {
            Ok(None)
        }
    }

    async fn find_device_by_token_hash(
        &self,
        token_hash: &str,
    ) -> Result<Option<Device>, StorageError> {
        let row = sqlx::query("SELECT id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked FROM devices WHERE token_hash = ?")
            .bind(token_hash)
            .fetch_optional(&self.pool)
            .await?;

        if let Some(r) = row {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let account_id = parse_uuid(&r.get::<String, _>(1))?;
            let device_name: String = r.get(2);
            let token_hash: String = r.get(3);
            let paired_at = parse_time(&r.get::<String, _>(4))?;
            let last_seen_at = parse_time(&r.get::<String, _>(5))?;
            let revoked = r.get::<i32, _>(6) != 0;

            Ok(Some(Device {
                id,
                account_id,
                device_name,
                token_hash,
                paired_at,
                last_seen_at,
                revoked,
            }))
        } else {
            Ok(None)
        }
    }

    async fn touch_device(&self, id: Uuid) -> Result<(), StorageError> {
        sqlx::query("UPDATE devices SET last_seen_at = ? WHERE id = ?")
            .bind(Utc::now().to_rfc3339())
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_devices(&self, account_id: Uuid) -> Result<Vec<Device>, StorageError> {
        let rows = sqlx::query("SELECT id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked FROM devices WHERE account_id = ? ORDER BY paired_at DESC")
            .bind(account_id.to_string())
            .fetch_all(&self.pool)
            .await?;

        let mut devices = Vec::new();
        for r in rows {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let account_id = parse_uuid(&r.get::<String, _>(1))?;
            let device_name: String = r.get(2);
            let token_hash: String = r.get(3);
            let paired_at = parse_time(&r.get::<String, _>(4))?;
            let last_seen_at = parse_time(&r.get::<String, _>(5))?;
            let revoked = r.get::<i32, _>(6) != 0;

            devices.push(Device {
                id,
                account_id,
                device_name,
                token_hash,
                paired_at,
                last_seen_at,
                revoked,
            });
        }
        Ok(devices)
    }

    async fn revoke_device(&self, id: Uuid) -> Result<(), StorageError> {
        sqlx::query("UPDATE devices SET revoked = 1 WHERE id = ?")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn create_workspace(&self, ws: &WorkspaceRecord) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO workspaces (id, account_id, name, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(ws.id.to_string())
        .bind(ws.account_id.to_string())
        .bind(&ws.name)
        .bind(ws.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn list_workspaces(
        &self,
        account_id: Uuid,
    ) -> Result<Vec<WorkspaceRecord>, StorageError> {
        let rows = sqlx::query("SELECT id, account_id, name, created_at FROM workspaces WHERE account_id = ? ORDER BY created_at ASC")
            .bind(account_id.to_string())
            .fetch_all(&self.pool)
            .await?;

        let mut list = Vec::new();
        for r in rows {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let account_id = parse_uuid(&r.get::<String, _>(1))?;
            let name: String = r.get(2);
            let created_at = parse_time(&r.get::<String, _>(3))?;

            list.push(WorkspaceRecord {
                id,
                account_id,
                name,
                created_at,
            });
        }
        Ok(list)
    }

    async fn find_workspace(&self, id: Uuid) -> Result<Option<WorkspaceRecord>, StorageError> {
        let row =
            sqlx::query("SELECT id, account_id, name, created_at FROM workspaces WHERE id = ?")
                .bind(id.to_string())
                .fetch_optional(&self.pool)
                .await?;

        if let Some(r) = row {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let account_id = parse_uuid(&r.get::<String, _>(1))?;
            let name: String = r.get(2);
            let created_at = parse_time(&r.get::<String, _>(3))?;

            Ok(Some(WorkspaceRecord {
                id,
                account_id,
                name,
                created_at,
            }))
        } else {
            Ok(None)
        }
    }

    async fn get_latest_snapshot(
        &self,
        workspace_id: Uuid,
    ) -> Result<Option<SnapshotRecord>, StorageError> {
        let row = sqlx::query("SELECT workspace_id, revision, server_cursor, snapshot_data, created_at FROM snapshots WHERE workspace_id = ? ORDER BY revision DESC LIMIT 1")
            .bind(workspace_id.to_string())
            .fetch_optional(&self.pool)
            .await?;

        if let Some(r) = row {
            let workspace_id = parse_uuid(&r.get::<String, _>(0))?;
            let revision = r.get::<i64, _>(1) as u64;
            let server_cursor = r.get::<i64, _>(2) as u64;
            let snapshot_data: String = r.get(3);
            let created_at = parse_time(&r.get::<String, _>(4))?;

            Ok(Some(SnapshotRecord {
                workspace_id,
                revision,
                server_cursor,
                snapshot_data,
                created_at,
            }))
        } else {
            Ok(None)
        }
    }

    async fn save_snapshot(&self, snapshot: &SnapshotRecord) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT OR REPLACE INTO snapshots (workspace_id, revision, server_cursor, snapshot_data, created_at) VALUES (?, ?, ?, ?, ?)"
        )
        .bind(snapshot.workspace_id.to_string())
        .bind(snapshot.revision as i64)
        .bind(snapshot.server_cursor as i64)
        .bind(&snapshot.snapshot_data)
        .bind(snapshot.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn list_snapshot_revisions(&self, workspace_id: Uuid) -> Result<Vec<u64>, StorageError> {
        let revisions: Vec<i64> = sqlx::query_scalar(
            "SELECT revision FROM snapshots WHERE workspace_id = ? ORDER BY revision ASC",
        )
        .bind(workspace_id.to_string())
        .fetch_all(&self.pool)
        .await?;
        Ok(revisions.into_iter().map(|r| r as u64).collect())
    }

    async fn append_operation(&self, op: &OperationEntry) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO operations (op_id, workspace_id, device_id, server_cursor, client_lamport_clock, timestamp, command_json, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(op.op_id.to_string())
        .bind(op.workspace_id.to_string())
        .bind(op.device_id.to_string())
        .bind(op.server_cursor as i64)
        .bind(op.client_lamport_clock as i64)
        .bind(&op.timestamp)
        .bind(&op.command_json)
        .bind(op.created_at.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn commit_sync_batch(
        &self,
        operations: &[OperationEntry],
        snapshot: &SnapshotRecord,
    ) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        for op in operations {
            sqlx::query("INSERT INTO operations (op_id, workspace_id, device_id, server_cursor, client_lamport_clock, timestamp, command_json, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(op.op_id.to_string()).bind(op.workspace_id.to_string()).bind(op.device_id.to_string())
                .bind(op.server_cursor as i64).bind(op.client_lamport_clock as i64)
                .bind(&op.timestamp).bind(&op.command_json).bind(op.created_at.to_rfc3339())
                .execute(&mut *tx).await?;
        }
        sqlx::query("INSERT OR REPLACE INTO snapshots (workspace_id, revision, server_cursor, snapshot_data, created_at) VALUES (?, ?, ?, ?, ?)")
            .bind(snapshot.workspace_id.to_string()).bind(snapshot.revision as i64)
            .bind(snapshot.server_cursor as i64).bind(&snapshot.snapshot_data)
            .bind(snapshot.created_at.to_rfc3339()).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM snapshots WHERE workspace_id = ? AND revision <= ?")
            .bind(snapshot.workspace_id.to_string())
            .bind(snapshot.revision.saturating_sub(SNAPSHOTS_KEPT) as i64)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn get_operations_after(
        &self,
        workspace_id: Uuid,
        cursor: u64,
        limit: usize,
    ) -> Result<Vec<OperationEntry>, StorageError> {
        let rows = sqlx::query(
            "SELECT op_id, workspace_id, device_id, server_cursor, client_lamport_clock, timestamp, command_json, created_at FROM operations WHERE workspace_id = ? AND server_cursor > ? ORDER BY server_cursor ASC LIMIT ?"
        )
        .bind(workspace_id.to_string())
        .bind(cursor as i64)
        .bind(limit as i64)
        .fetch_all(&self.pool)
        .await?;

        let mut list = Vec::new();
        for r in rows {
            let op_id = parse_uuid(&r.get::<String, _>(0))?;
            let workspace_id = parse_uuid(&r.get::<String, _>(1))?;
            let device_id = parse_uuid(&r.get::<String, _>(2))?;
            let server_cursor = r.get::<i64, _>(3) as u64;
            let client_lamport_clock = r.get::<i64, _>(4) as u64;
            let timestamp: String = r.get(5);
            let command_json: String = r.get(6);
            let created_at = parse_time(&r.get::<String, _>(7))?;

            list.push(OperationEntry {
                op_id,
                workspace_id,
                device_id,
                server_cursor,
                client_lamport_clock,
                timestamp,
                command_json,
                created_at,
            });
        }
        Ok(list)
    }

    async fn get_latest_cursor(&self, workspace_id: Uuid) -> Result<u64, StorageError> {
        let row = sqlx::query(
            "SELECT MAX(c) FROM (SELECT MAX(server_cursor) AS c FROM operations WHERE workspace_id = ? \
             UNION ALL SELECT MAX(server_cursor) AS c FROM compacted_operations WHERE workspace_id = ?) AS cursors",
        )
            .bind(workspace_id.to_string())
            .bind(workspace_id.to_string())
            .fetch_one(&self.pool)
            .await?;

        let val: Option<i64> = row.get(0);
        Ok(val.unwrap_or(0) as u64)
    }

    async fn is_operation_applied(&self, op_id: Uuid) -> Result<bool, StorageError> {
        let row = sqlx::query(
            "SELECT 1 FROM operations WHERE op_id = ? \
             UNION ALL SELECT 1 FROM compacted_operations WHERE op_id = ?",
        )
        .bind(op_id.to_string())
        .bind(op_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.is_some())
    }

    async fn compact_operations(
        &self,
        workspace_id: Uuid,
        cursor: u64,
    ) -> Result<(), StorageError> {
        let mut tx = self.pool.begin().await?;
        sqlx::query(
            "INSERT INTO compacted_operations (op_id, workspace_id, server_cursor) \
             SELECT op_id, workspace_id, server_cursor FROM operations \
             WHERE workspace_id = ? AND server_cursor <= ?",
        )
        .bind(workspace_id.to_string())
        .bind(cursor as i64)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM operations WHERE workspace_id = ? AND server_cursor <= ?")
            .bind(workspace_id.to_string())
            .bind(cursor as i64)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn get_compacted_cursor(&self, workspace_id: Uuid) -> Result<u64, StorageError> {
        let row = sqlx::query(
            "SELECT MAX(server_cursor) FROM compacted_operations WHERE workspace_id = ?",
        )
        .bind(workspace_id.to_string())
        .fetch_one(&self.pool)
        .await?;
        let val: Option<i64> = row.get(0);
        Ok(val.unwrap_or(0) as u64)
    }
}
