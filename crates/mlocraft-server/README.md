# MLoCraft Sync Server

Synchronization is still experimental. Known defects and open questions are listed in the [technical debt register](../../docs/technical-debt.md): H1, H2, M1 and M2 from the audit and R1–R10 from the 2026-12-07 review are resolved.

MLoCraft's own lightweight synchronization backend, written in Rust (Axum, SQLx). It reuses `mlocraft-core` to validate operations and keep the workspace consistent, so the logic of the server and the clients (iOS / Desktop / CLI) cannot diverge.

## Features

- **Integration with `mlocraft-core`**: operations are validated and applied through the canonical core engine (`Workspace::apply_remote_operation`).
- **Two-way offline synchronization (Push / Pull / Snapshot)**:
  - Idempotency: sending the same batch of operations again is safe and does not duplicate data.
  - A monotonically increasing `server_cursor` orders the operations.
  - Automatic versioning and storage of the current v2 snapshots (`WorkspaceSnapshot`).
- **Device management and security**:
  - Device pairing that generates unique cryptographic tokens.
  - Account passwords are hashed with a salt using PBKDF2; device tokens can be reissued by pairing again.
  - Tokens are stored as SHA-256 hashes.
  - A compromised device can be revoked remotely (`DELETE /api/v1/devices/{device_id}`).
- **Data storage**:
  - PostgreSQL for production deployment in Docker.
  - Built-in SQLite / in-memory SQLite for instant local tests without external dependencies.

---

## API endpoints

### 1. Service
- `GET /health`: checks that the service is running.

### 2. Authentication and devices
- `POST /api/v1/auth/register`: registers an account (`username`, `password`, optionally `device_id` and `device_name`).
- `POST /api/v1/auth/login`: signs in (`username`, `password`, optionally `device_id` and `device_name`). With `device_id` it returns the token of that device: the device is created, and signing in from it again replaces its token, so no extra devices appear. Without `device_id` a separate "Web/API Session" device is created.
- `POST /api/v1/devices/pair`: pairs a new device (`device_id`, `device_name`).
- `GET /api/v1/devices`: lists the active devices of the current account.
- `DELETE /api/v1/devices/:device_id`: revokes a device's access.

### 3. Workspaces and synchronization
- `GET /api/v1/workspaces`: lists the user's workspaces.
- `POST /api/v1/workspaces`: creates a new workspace (optionally with an initial v2 Workspace).
- `GET /api/v1/workspaces/:workspace_id/snapshot`: returns the current full v2 snapshot.
- `POST /api/v1/workspaces/:workspace_id/push`: sends a batch of local operations (`OperationRecord`).
- `GET /api/v1/workspaces/:workspace_id/pull?cursor=...&limit=...`: returns the changes after the given cursor.

For pulls, the server keeps the latest `MLOCRAFT_OPERATIONS_KEPT` operations of each workspace. The bodies of older operations are deleted but their IDs are kept, so sending such an operation again is still recognized as a duplicate. If a device's cursor is below the deleted operations, pull answers `requires_snapshot: true`. The client then loads the current snapshot and applies its own changes that have not been sent yet on top of it.

---

## Running and testing locally

```bash
# Run the tests (uses in-memory SQLite, needs no running PostgreSQL)
cargo test -p mlocraft-server

# The same API tests on PostgreSQL (each test creates its own schema)
MLOCRAFT_TEST_POSTGRES_URL="postgres://user:pass@localhost:5432/db" \
  cargo test -p mlocraft-server --test sync_api_tests

# Run the server locally with a local SQLite database
DATABASE_URL="sqlite://mlocraft_sync.db?mode=rwc" PORT=8080 cargo run -p mlocraft-server
```

---

## Settings

| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `DATABASE_URL` | `sqlite://mlocraft_sync.db?mode=rwc` | SQLite or PostgreSQL (`postgres://...`) |
| `PORT` | `8080` | HTTP server port |
| `MLOCRAFT_REGISTRATION` | `first-account` | Who may register: `first-account`, only while the server has no accounts (the owner creates theirs, then registration closes); `open`, anyone; `closed`, no one |
| `MLOCRAFT_LOGIN_MAX_FAILURES` | `5` | How many failed logins in a row are allowed for one username before login is locked |
| `MLOCRAFT_TOKEN_IDLE_DAYS` | `90` | A device token stops working if the device has not contacted the server for longer than this; each request extends it. After it expires, sign in again |
| `MLOCRAFT_LOGIN_LOCKOUT_MINUTES` | `15` | The period over which failed logins are counted and how long a lockout lasts; the server answers `429` with a `Retry-After` header |
| `MLOCRAFT_MAX_BODY_MB` | `64` | The largest request carrying workspace data (first upload, push), in megabytes. The first upload sends the whole workspace in one request. Other requests are limited to 2 MB |
| `MLOCRAFT_OPERATIONS_KEPT` | `10000` | How many of the latest operations of each workspace are kept for pulls. A device that is further behind gets the full snapshot instead of operations |

An invalid value of any of these variables stops the server from starting, so a typo cannot weaken protection. The failed login counter is kept in memory and is reset on restart. Password checks (PBKDF2) run in a separate thread pool, at most one per CPU core at a time, so a stream of login attempts does not hold up synchronization.

---

## Deploying in Docker on the home server (MacBook Air M1)

The service is ready to run with PostgreSQL 16 in Docker/OrbStack behind Caddy or Cloudflare Tunnel (for example, `sync.example.com`):

```bash
# Build and start the Sync API + PostgreSQL containers
export MLOCRAFT_DB_PASSWORD='replace-with-a-long-random-password'
docker compose -f docker-compose.sync.yml up -d --build

# View the logs
docker compose -f docker-compose.sync.yml logs -f
```

The API container listens on `127.0.0.1:8080` on the host. Set up HTTPS in Caddy or Cloudflare Tunnel and point it at this port. iOS and Desktop accept HTTP only for `localhost` during local development. In Desktop, open Options → Synchronization, enter the server address, username and password, then click Connect this device. On iPhone, open Settings → Synchronization and sign in to the same account. If you already have different workspaces, export the local data first: automatic merging of separate workspaces is not implemented yet.
