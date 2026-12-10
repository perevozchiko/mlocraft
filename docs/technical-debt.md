# Technical debt

Updated: 2026-12-07.

## Development context and prioritization

MLoCraft is experimental and remains in early development and testing. Synchronization is unfinished and is not an actively used, completed feature; PostgreSQL support may not be needed yet. Continue prototype development and preserve the completed Rust and Swift architectural refactoring.

This is the single tracker for known defects: the five findings from the independent post-refactoring audit and the [findings of the 2026-12-07 synchronization review](#synchronization-review-2026-12-07). No regression introduced by the refactoring was confirmed. H1, H2, M1, and M2 are inherited functional defects; L1 is an architectural concern, not a confirmed functional defect.

Original severity describes potential impact. Current priority and implementation triggers reflect the present development stage. The audit recommended changes before unconditional merge approval; the current project decision is to defer the feature-specific work below. These entries do not block unrelated prototype development or require undoing the refactoring. Resolve each defect before the relevant operational milestone. An **Open** entry records outstanding work without authorizing an immediate fix; a **Deferred** entry waits for its stated trigger. Update these entries rather than creating duplicate trackers.

| Stable ID | Finding | Original severity | Current priority | Status | Implementation trigger |
| --- | --- | --- | --- | --- | --- |
| [H1](#h1-ios-bootstrap-synchronization-race) | iOS bootstrap synchronization race | High | High | Resolved | Fixed by acknowledging only the operations in the uploaded snapshot |
| [H2](#h2-postgresql-initialization) | PostgreSQL initialization | High | High | Resolved | Fixed via `sqlx::raw_sql` for the schema batch; covered by the PostgreSQL CI job |
| [M1](#m1-nullable-fields-cannot-be-cleared) | Nullable fields cannot be cleared | Medium | Medium | Resolved | Fixed via `deserialize_nullable_option` for `reminder_at`, `effort_points`, `recurrence`, `review_date`, `review_interval_days` |
| [M2](#m2-cli-mutations-bypass-synchronization) | CLI mutations bypass synchronization | Medium | Medium | Resolved | `save_workspace` records sync operations against the loaded workspace |
| [L1](#l1-desktop-shared-state-coupling) | Desktop shared-state coupling | Low | Low | Deferred | Related feature work demonstrates a concrete benefit from a narrower interface |

## Refactoring and audit evidence

See [refactor progress](refactor-progress.md) for the completed module extractions, preservation constraints, and validation history. The independent audit compared the uncommitted refactoring, including untracked extracted files, against committed baseline `aa0d9f360b23d1a7af424fd70a68e354c8fe8074`.

The audit independently verified 152 passing Rust tests and 41 passing existing iOS tests; Rust formatting, workspace check, Clippy, and release build; iOS Simulator and unsigned iPhone device builds; and compatible signatures for all 41 Rust–Swift FFI functions. The pinned Rust release build succeeded with local `rust-objcopy`/`libLLVM.dylib` stripping warnings. These results support the refactoring but do not establish feature completeness: additional audit probes exposed defects missed by the existing suites. Windows, Linux, and Intel macOS were not compiled or tested during the audit. Exact preservation of the previously uncommitted Swift starting state could not be certified because that snapshot was unavailable.

The original independent audit report, with its reproduction details and verification limits, was a local temporary file and is not part of this repository. The entries below preserve the actionable findings in the repository. Source line numbers are audit-time references and may move during later development. Validation results are historical audit results; this documentation update does not rerun builds or tests.

## H1: iOS bootstrap synchronization race

- **Original severity:** High.
- **Current development priority:** High; completed.
- **Status:** Resolved.
- **Affected components:** iOS synchronization, `WorkspaceStore`, and bootstrap acknowledgment; [ios/MLoCraft/WorkspaceStore.swift](../ios/MLoCraft/WorkspaceStore.swift), audit-time lines 757–761.
- **Classification:** Confirmed inherited runtime defect. See audit finding H1.
- **Resolution:** On 2026-12-07 `connectSync` was changed to export the snapshot and read the IDs of the pending operations together, before the upload suspends, and to acknowledge only those IDs. Operations created during the upload stay queued and are pushed by the following `syncNow`. `WorkspaceStore.makeSyncTransport` lets tests substitute the HTTP session. Regression test `testInitialUploadKeepsEditsMadeDuringTheUploadQueued` holds the upload response, creates a task meanwhile and requires a non-empty queue afterwards; it fails on the previous code and passes with the fix on the iOS 27 simulator. The desktop client was not affected: it uploads a clone of the workspace and acknowledges the operation IDs of that clone.

**Problem and potential impact:** The initial workspace upload serializes a snapshot and then awaits the server response. After the response, the store reads the current pending-operation queue and acknowledges all of it. Operations created during the await can therefore be acknowledged even though they were absent from the uploaded snapshot. The local changes remain, but their synchronization operations are lost and other devices may never receive them. Main-actor isolation does not prevent this logical race across an asynchronous suspension.

**Evidence and verification status:** An isolated simulator XCTest called the actual built `WorkspaceStore.connectSync` with a mock transport that created a task while the initial POST was pending. The task existed locally, was absent from the upload, and its pending queue ended at zero; the assertion requiring the unsent operation to remain queued failed. A compiled C ABI interleaving reproduced the same outcome. The isolated Swift host encountered a Keychain save error after acknowledgment, limiting subsequent connection verification without affecting the demonstrated queue deletion. Equivalent code existed in the committed baseline.

**Implementation trigger:** Must be fixed before synchronization is enabled for real multi-device use. It does not block local prototype development while synchronization remains experimental.

**Recommended future fix:** Capture a consistent snapshot and the corresponding operation IDs together before awaiting the upload. On a successful response, acknowledge only IDs included in that upload. Preserve later edits in the pending queue. Review disk reloads, failure handling, and retry behavior around that boundary.

**Required regression tests:**

- Delay an initial upload response and create, edit, and delete tasks during the await; verify later operations remain queued or are subsequently pushed and applied on a peer.
- Reject, time out, or cancel the upload; verify no unconfirmed operation is acknowledged.
- Retry after a failure or a lost response; verify eventual consistency without missing or duplicate effects.

## H2: PostgreSQL initialization

- **Original severity:** High.
- **Current development priority:** High; completed.
- **Status:** Resolved.
- **Affected components:** Server PostgreSQL storage and schema initialization; [crates/mlocraft-server/src/storage/postgres.rs](../crates/mlocraft-server/src/storage/postgres.rs), audit-time lines 19–71.
- **Classification:** Inherited defect, confirmed at runtime on 2026-12-07. See audit finding H2.
- **Resolution:** On 2026-12-07 the server was started against PostgreSQL 16 and failed with `cannot insert multiple commands into a prepared statement` (SQLSTATE 42601). `init_tables` now sends the unchanged schema batch with `sqlx::raw_sql`, a simple query. The sync API tests run against PostgreSQL when `MLOCRAFT_TEST_POSTGRES_URL` is set, each in its own schema; the `postgres` CI job runs them on every push. `test_postgres_schema_init_is_repeatable_and_keeps_data` covers a restart against an existing, populated schema. All five tests fail without the fix and pass with it.

**Problem and potential impact:** Schema initialization passes multiple table and index statements through one prepared `sqlx::query(...).execute(...)` call. PostgreSQL's extended query protocol does not support multiple statements in a prepared Parse message. Initialization can fail before the PostgreSQL-backed server starts, even when tables already exist. Passing SQLite tests do not establish PostgreSQL compatibility.

**Evidence and verification status:** The audit inspected the extracted initialization, the installed SQLx 0.8.6 prepared-query implementation, and the [PostgreSQL extended-query protocol](https://www.postgresql.org/docs/current/protocol-flow.html#PROTOCOL-FLOW-EXT-QUERY). The implementation matched the pre-refactoring baseline. No live PostgreSQL instance was available, so startup failure was not reproduced against a database.

**Implementation trigger:** Must be fixed before PostgreSQL backend support is used or considered operational. Defer while PostgreSQL is outside the required prototype scope.

**Recommended future fix:** Use `sqlx::raw_sql` for the fixed statement batch, execute individual statements, or introduce migrations when justified. Preserve the existing schema and data compatibility, repeated startup behavior, and SQLite support.

**Required regression tests:**

- Initialize a clean, real PostgreSQL instance and verify all expected tables and indexes.
- Initialize again and restart against the existing schema; verify success and preservation of stored data.
- Exercise account, device, workspace, and synchronization operations on PostgreSQL; retain SQLite coverage.

## M1: Nullable fields cannot be cleared

- **Original severity:** Medium.
- **Current development priority:** Medium; completed.
- **Status:** Resolved.
- **Affected components:** iOS editing, command JSON deserialization, and Rust bridge updates; [crates/mlocraft-ios-bridge/src/lib.rs](../crates/mlocraft-ios-bridge/src/lib.rs), audit-time lines 158–171, and [crates/mlocraft-ios-bridge/src/ffi_views.rs](../crates/mlocraft-ios-bridge/src/ffi_views.rs), lines 39–95.
- **Classification:** Confirmed inherited runtime defect. See audit finding M1.
- **Resolution:** Updated `TaskEdit` in `mlocraft-ios-bridge` to use `deserialize_nullable_option` for `reminder_at`, `effort_points`, `recurrence`, `review_date`, and `review_interval_days`. Omitted keys preserve existing values, while explicit JSON `null` maps to `Some(None)` clearing the stored values. Swift commands encode `nil` explicitly when clearing. `WorkspaceStore.syncNotifications` cancels notifications when the reminder is cleared or expired. Regression coverage: Rust `nullable_mobile_fields_preserve_replace_clear_and_persist`, Swift `testNullableEditsPreserveReplaceClearAndReopen`, and `testClearingReminderRemovesScheduledNotification` (requires simulator notification scheduling). These exercise preserve/replace/clear, reopening, unrelated metadata and notification cancellation.

**Original problem and potential impact:** Explicit JSON `null` does not clear `reminder_at`, `effort_points`, or `recurrence`. Default deserialization of their nested options collapses an omitted field and explicit `null` into outer `None`, which the updater treats as preserve. Swift clear commands can report success while the old values remain saved, including an unwanted recurrence or reminder.

**Original audit evidence:** A compiled C ABI probe set a reminder, effort of 5, daily recurrence, and time required of 30, then sent `null` for all four. Reminder, effort, and recurrence remained unchanged; time required cleared correctly through the existing `deserialize_nullable_option` mechanism. The same DTO and update behavior existed before refactoring.

**Resolution scope:** Fixed while reviewing and stabilizing the iOS editor on 2026-10-23. H1, H2 and M2 were resolved on 2026-12-07.

**Implemented behavior:** Omitted fields preserve values, explicit `null` clears them, and supplied values replace them without changing unrelated metadata.

**Required regression tests:**

- For reminder, effort, and recurrence, separately verify omitted/preserve, `null`/clear, and value/replace behavior.
- Exercise the corresponding Swift editing controls and verify their encoded commands and visible results.
- Reopen the workspace and verify cleared and replaced values persist, unrelated metadata remains intact, and a cleared reminder is not rescheduled.

## M2: CLI mutations bypass synchronization

- **Original severity:** Medium.
- **Current development priority:** Medium; completed.
- **Status:** Resolved.
- **Affected components:** CLI mutation handlers, workspace saves, and synchronization operation recording; [crates/mlocraft-cli/src/main.rs](../crates/mlocraft-cli/src/main.rs), audit-time lines 138–149, and `crates/mlocraft-cli/src/command_*.rs` (for example [command_add.rs](../crates/mlocraft-cli/src/command_add.rs), line 207).
- **Classification:** Confirmed inherited runtime defect. See audit finding M2.
- **Resolution:** On 2026-12-07 `save_workspace` in the CLI was changed to take the workspace as loaded and to call `record_diff_operations` against it before saving, as the desktop and iOS clients do. All five mutating commands (add, complete, reopen, delete, archive) save through it, so a new command cannot save without recording operations. Integration test `cli_changes_are_queued_and_replay_on_another_device` runs the CLI binary through all of them, checks that earlier queued operations are kept, that `complete` records operations only for its task and that read-only commands leave the queue unchanged, then replays the queue on a second workspace and compares every task by UUID. It fails on the previous code and passes with the fix.

**Problem and potential impact:** CLI mutations save locally without generating pending synchronization operations. Core setters do not automatically enqueue operations; the CLI save path does not record a diff. Ordinary later synchronization can therefore omit CLI changes from other devices.

**Evidence and verification status:** The audit created a workspace, acknowledged its existing queue, added a task through the compiled release CLI, and reopened it through the bridge. The task was durable, but the pending queue remained empty. The original command bodies and save helper had the same behavior.

**Implementation trigger:** Must be fixed before CLI changes are expected to synchronize across devices. Local-only CLI prototype work can continue.

**Recommended future fix:** Record appropriate operations against the pre-command workspace before saving each mutating command, covering add, complete, reopen, delete, and archive paths. Avoid recording the same mutation twice, preserve existing queued operations, and keep read-only commands free of operation recording.

**Required regression tests:**

- Run mutating CLI commands, push their operations, and replay them on a peer; verify task state, hierarchy, and relevant archive/source state remain consistent.
- Verify each mutation records only its intended operations and preserves previously pending changes.
- Retry/replay operations and verify idempotent results; verify read-only commands leave the queue unchanged.

## L1: Desktop shared-state coupling

- **Original severity:** Low.
- **Current development priority:** Low.
- **Status:** Deferred.
- **Affected components:** `DesktopApp` in [crates/mlocraft-desktop/src/main.rs](../crates/mlocraft-desktop/src/main.rs), audit-time lines 206–235, and extracted `app_*.rs` modules, such as [app_editor_general.rs](../crates/mlocraft-desktop/src/app_editor_general.rs).
- **Classification:** Architectural concern; not a confirmed functional defect. See audit finding L1.

**Problem and potential impact:** Several modules remain `impl DesktopApp` blocks with wildcard parent imports and access to the complete application state. Extraction improved navigation, but changes to selection, editor drafts, persistence, and history can still require coordinated reasoning across modules. Some renderer tests still construct the entire application. This affects maintainability and isolated testability; no functional failure was attributed to it.

**Evidence and verification status:** Static architectural inspection established the remaining coupling. It was retained from the original application aggregate, and the audit found no extraction-specific ownership or synchronization failure here.

**Implementation trigger:** Revisit incrementally while modifying a related feature, only when a narrower boundary provides a concrete benefit. Do not start another repository-wide refactoring or split files solely because of line count.

**Recommended future work:** Preserve the current architecture and narrow interfaces locally where they protect a specific invariant or improve testing. Prefer explicit dependencies and focused read inputs/action methods when useful; existing `TaskRowData` and `EditorSnapshot` provide examples.

**Required regression tests:** Preserve affected task-row rendering/interactions, selection, tab/profile restoration, and undo/redo behavior when changing a boundary. Add focused tests for the actual behavior or invariant being isolated; avoid tests that merely mirror module layout.

## Synchronization review (2026-12-07)

A code review of the sync server, the core sync logic, the iOS bridge and both sync clients after H1–M2 were resolved. Each resolved entry was fixed in its own commit with regression tests; the commit messages carry the details.

| Stable ID | Finding | Status | Resolution or trigger |
| --- | --- | --- | --- |
| R1 | A local operation the server rejects stops the device from pulling, on every later sync | Resolved | Clients pull after a rejection and report it; rejected operations stay queued |
| R2 | A pulled operation that fails to apply locally refuses the whole page, on every later sync | Resolved | `Workspace::apply_remote_operations` skips it and reports it; the cursor moves past it |
| R3 | The server keeps a full snapshot per push forever | Resolved | Only the last `SNAPSHOTS_KEPT` (3) snapshots are kept |
| R4 | `sync_state.applied_operation_ids` grows by one ID per operation, in local files and every server snapshot | Resolved | Clients keep only the IDs of queued operations after a complete pull; server snapshots keep none |
| R5 | Workspace uploads over axum's 2 MiB default are refused | Resolved | Workspace routes accept `MLOCRAFT_MAX_BODY_MB` (64 MiB) |
| R6 | Each client connection leaves a "Web/API Session" device with a live token | Resolved | Register and login issue the token of the given `device_id` |
| R7 | Damaged stored UUIDs and times read as nil UUID and the current time | Resolved | `StorageError::Corrupt` |
| R8 | No graceful shutdown; the container runs as root | Resolved | SIGTERM handling; unprivileged `mlocraft` user |
| R9 | `requires_snapshot` is always false; the operation log is never compacted | Resolved | The server keeps the last `MLOCRAFT_OPERATIONS_KEPT` (10,000) operations; older cursors get `requires_snapshot` |
| R10 | One server-wide push lock | Resolved | One lock per workspace |
| R11 | A synced view carries the context and flag IDs of the device that saved it, so it filters by other ones elsewhere or fails to apply; its group, order and hotkey are not synced | Resolved (2026-12-10) | `ViewDetails` carries them by UUID |
| R12 | Dashboards, automations and formatting rules are not synced: `record_diff_operations` never emits the commands of the first two, and formatting rules have none | Resolved (2026-12-10) | Their commands carry what they refer to by UUID in `EntityLinks`. Update the server and every device together: earlier versions cannot read the new commands. One made before this version that other devices do not have stays on its device |
| R13 | Two devices that edit the same thing at the same time end up different: a device skips its own pulled operations, so an earlier edit of another device overwrites its later one, only there | Resolved (2026-12-10) | A pull carries out the device's own operations again in the server's order, then the queued ones |
| R14 | A task's text tags, time required and "hide in actions" are not synced: no command carries them, and a synced copy loses them | Resolved (2026-12-10) | Each has its command |

The iOS unit tests passed on the iPhone 17 simulator (iOS 27.0) after R1–R10: 36 passed and 2 skipped out of 38. The R1 sync test needs the Keychain, so it skips in an unsigned build. It passed in a build signed for local runs (`CODE_SIGN_IDENTITY=-`). The other skipped test needs notification permission on the simulator. The R8 Docker image was not rebuilt.

**R4: applied operation IDs.** The set makes applying a pulled operation idempotent. An ID is needed only while its operation can still arrive in a pull. A pull that reaches the server's latest cursor passes every operation this device had acknowledged, because each was committed before that pull started. After such a pull, `Workspace::forget_pulled_operation_ids` keeps only the IDs of queued operations, which a lost push reply can leave on the server. Desktop calls it after every sync. iOS passes `pull_complete` with the last page to `mlocraft_apply_remote_operations`, and that change to the C function needs the matching `Bridge.h`. The server finds duplicate pushes in its operation log, so stored snapshots keep no IDs. Files and snapshots written by earlier versions shrink at their next complete pull or push.

**R9: snapshot fallback and log compaction.** After each push that adds operations, the server compacts the operations of the workspace beyond the latest `MLOCRAFT_OPERATIONS_KEPT`. Their bodies are deleted and their IDs and cursors move to `compacted_operations`, in one transaction, so a compacted operation pushed again is still a duplicate. A pull from below the highest compacted cursor answers `requires_snapshot`. The client then takes the latest snapshot and re-applies its queued operations with `Workspace::rebased_onto_snapshot`, which desktop and iOS share. Desktop used to refuse a snapshot while edits were queued; it now accepts it. Kept snapshots stay independent of compaction: a fallback always uses the latest one. The `compacted_operations` table still grows by one ID per operation, much less than the bodies; bounding it would need a limit on how long a lost push reply can be retried.

