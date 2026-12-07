use super::*;

pub struct PostgresStorage {
    pool: PgPool,
}

impl PostgresStorage {
    pub async fn new(pool: PgPool) -> Result<Self, StorageError> {
        let storage = Self { pool };
        storage.init_tables().await?;
        Ok(storage)
    }

    pub async fn connect(url: &str) -> Result<Self, StorageError> {
        let pool = PgPool::connect(url).await?;
        Self::new(pool).await
    }

    async fn init_tables(&self) -> Result<(), StorageError> {
        // `raw_sql` sends the batch as a simple query: PostgreSQL rejects
        // several commands in one prepared statement, which `sqlx::query` uses.
        sqlx::raw_sql(
            r#"
            CREATE TABLE IF NOT EXISTS accounts (
                id TEXT PRIMARY KEY,
                username TEXT UNIQUE NOT NULL,
                password_hash TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS devices (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id),
                device_name TEXT NOT NULL,
                token_hash TEXT NOT NULL,
                paired_at TEXT NOT NULL,
                last_seen_at TEXT NOT NULL,
                revoked BOOLEAN NOT NULL DEFAULT FALSE
            );

            CREATE TABLE IF NOT EXISTS workspaces (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id),
                name TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS snapshots (
                workspace_id TEXT NOT NULL REFERENCES workspaces(id),
                revision BIGINT NOT NULL,
                server_cursor BIGINT NOT NULL,
                snapshot_data TEXT NOT NULL,
                created_at TEXT NOT NULL,
                PRIMARY KEY (workspace_id, revision)
            );

            CREATE TABLE IF NOT EXISTS operations (
                op_id TEXT PRIMARY KEY,
                workspace_id TEXT NOT NULL REFERENCES workspaces(id),
                device_id TEXT NOT NULL,
                server_cursor BIGINT NOT NULL,
                client_lamport_clock BIGINT NOT NULL,
                timestamp TEXT NOT NULL,
                command_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_pg_ops_ws_cursor ON operations (workspace_id, server_cursor);

            -- Operations dropped from the log: their IDs keep pushes
            -- idempotent and their highest cursor is where pulls start
            -- needing the snapshot.
            CREATE TABLE IF NOT EXISTS compacted_operations (
                op_id TEXT PRIMARY KEY,
                workspace_id TEXT NOT NULL REFERENCES workspaces(id),
                server_cursor BIGINT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_pg_compacted_ws_cursor ON compacted_operations (workspace_id, server_cursor);
            CREATE INDEX IF NOT EXISTS idx_pg_devices_token ON devices (token_hash);
            "#,
        )
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

#[async_trait::async_trait]
impl Storage for PostgresStorage {
    async fn create_account(&self, account: &Account) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO accounts (id, username, password_hash, created_at) VALUES ($1, $2, $3, $4)"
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
            "SELECT id, username, password_hash, created_at FROM accounts WHERE username = $1",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(r) = row {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let username: String = r.get(1);
            let password_hash: String = r.get(2);
            let created_at = parse_time(&r.get::<String, _>(3))?;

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
            "SELECT id, username, password_hash, created_at FROM accounts WHERE id = $1",
        )
        .bind(id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        if let Some(r) = row {
            let id = parse_uuid(&r.get::<String, _>(0))?;
            let username: String = r.get(1);
            let password_hash: String = r.get(2);
            let created_at = parse_time(&r.get::<String, _>(3))?;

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
            "INSERT INTO devices (id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT(id) DO UPDATE SET device_name = EXCLUDED.device_name, token_hash = EXCLUDED.token_hash, paired_at = EXCLUDED.paired_at, last_seen_at = EXCLUDED.last_seen_at, revoked = EXCLUDED.revoked WHERE devices.account_id = EXCLUDED.account_id"
        )
        .bind(device.id.to_string())
        .bind(device.account_id.to_string())
        .bind(&device.device_name)
        .bind(&device.token_hash)
        .bind(device.paired_at.to_rfc3339())
        .bind(device.last_seen_at.to_rfc3339())
        .bind(device.revoked)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn find_device(&self, id: Uuid) -> Result<Option<Device>, StorageError> {
        let row = sqlx::query("SELECT id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked FROM devices WHERE id = $1")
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
            let revoked: bool = r.get(6);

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
        let row = sqlx::query("SELECT id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked FROM devices WHERE token_hash = $1")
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
            let revoked: bool = r.get(6);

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
        sqlx::query("UPDATE devices SET last_seen_at = $1 WHERE id = $2")
            .bind(Utc::now().to_rfc3339())
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn list_devices(&self, account_id: Uuid) -> Result<Vec<Device>, StorageError> {
        let rows = sqlx::query("SELECT id, account_id, device_name, token_hash, paired_at, last_seen_at, revoked FROM devices WHERE account_id = $1 ORDER BY paired_at DESC")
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
            let revoked: bool = r.get(6);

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
        sqlx::query("UPDATE devices SET revoked = TRUE WHERE id = $1")
            .bind(id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn create_workspace(&self, ws: &WorkspaceRecord) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO workspaces (id, account_id, name, created_at) VALUES ($1, $2, $3, $4)",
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
        let rows = sqlx::query("SELECT id, account_id, name, created_at FROM workspaces WHERE account_id = $1 ORDER BY created_at ASC")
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
            sqlx::query("SELECT id, account_id, name, created_at FROM workspaces WHERE id = $1")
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
        let row = sqlx::query("SELECT workspace_id, revision, server_cursor, snapshot_data, created_at FROM snapshots WHERE workspace_id = $1 ORDER BY revision DESC LIMIT 1")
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
            r#"
            INSERT INTO snapshots (workspace_id, revision, server_cursor, snapshot_data, created_at)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (workspace_id, revision)
            DO UPDATE SET server_cursor = EXCLUDED.server_cursor,
                          snapshot_data = EXCLUDED.snapshot_data,
                          created_at = EXCLUDED.created_at
            "#,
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
            "SELECT revision FROM snapshots WHERE workspace_id = $1 ORDER BY revision ASC",
        )
        .bind(workspace_id.to_string())
        .fetch_all(&self.pool)
        .await?;
        Ok(revisions.into_iter().map(|r| r as u64).collect())
    }

    async fn append_operation(&self, op: &OperationEntry) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO operations (op_id, workspace_id, device_id, server_cursor, client_lamport_clock, timestamp, command_json, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)"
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
            sqlx::query("INSERT INTO operations (op_id, workspace_id, device_id, server_cursor, client_lamport_clock, timestamp, command_json, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)")
                .bind(op.op_id.to_string()).bind(op.workspace_id.to_string()).bind(op.device_id.to_string())
                .bind(op.server_cursor as i64).bind(op.client_lamport_clock as i64)
                .bind(&op.timestamp).bind(&op.command_json).bind(op.created_at.to_rfc3339())
                .execute(&mut *tx).await?;
        }
        sqlx::query("INSERT INTO snapshots (workspace_id, revision, server_cursor, snapshot_data, created_at) VALUES ($1, $2, $3, $4, $5)")
            .bind(snapshot.workspace_id.to_string()).bind(snapshot.revision as i64)
            .bind(snapshot.server_cursor as i64).bind(&snapshot.snapshot_data)
            .bind(snapshot.created_at.to_rfc3339()).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM snapshots WHERE workspace_id = $1 AND revision <= $2")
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
            "SELECT op_id, workspace_id, device_id, server_cursor, client_lamport_clock, timestamp, command_json, created_at FROM operations WHERE workspace_id = $1 AND server_cursor > $2 ORDER BY server_cursor ASC LIMIT $3"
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
            "SELECT MAX(c) FROM (SELECT MAX(server_cursor) AS c FROM operations WHERE workspace_id = $1 \
             UNION ALL SELECT MAX(server_cursor) AS c FROM compacted_operations WHERE workspace_id = $2) AS cursors",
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
            "SELECT 1 FROM operations WHERE op_id = $1 \
             UNION ALL SELECT 1 FROM compacted_operations WHERE op_id = $2",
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
             WHERE workspace_id = $1 AND server_cursor <= $2",
        )
        .bind(workspace_id.to_string())
        .bind(cursor as i64)
        .execute(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM operations WHERE workspace_id = $1 AND server_cursor <= $2")
            .bind(workspace_id.to_string())
            .bind(cursor as i64)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn get_compacted_cursor(&self, workspace_id: Uuid) -> Result<u64, StorageError> {
        let row = sqlx::query(
            "SELECT MAX(server_cursor) FROM compacted_operations WHERE workspace_id = $1",
        )
        .bind(workspace_id.to_string())
        .fetch_one(&self.pool)
        .await?;
        let val: Option<i64> = row.get(0);
        Ok(val.unwrap_or(0) as u64)
    }
}
