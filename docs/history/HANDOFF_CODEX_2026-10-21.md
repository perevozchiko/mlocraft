# Handoff: MLoCraft S0–S2 and review of Gemini's commits

> Archived snapshot as of October 21. The uncommitted changes described below went into `97190f9` and were pushed to `origin/main`. For the results of the additional review of October 22, see [`GEMINI_COMMIT_REVIEW_2026-10-22.md`](GEMINI_COMMIT_REVIEW_2026-10-22.md).

Date: 2026-10-21. Branch `main`, HEAD `a4b0ead`. **There is no commit or push after `a4b0ead` yet.** The working tree holds a large set of S0/S1/S2 changes; most of it is already staged, while the latest Desktop, bridge and UI test edits are still unstaged (`MM`/`AM`). Do not reset the tree.

## The user's original task

Finish the S1/S2 implementation Gemini started, review its last five commits (`f8aa791`, `4d5e909`, `f76000b`, `d4e4095`, `a4b0ead`), fix the iOS buttons that do not work and add tests. Then commit and push to `origin/main`. The user explicitly allowed the commit and push; no further confirmation is needed.

## What is already done

- S0/core: v2 UUIDs, the v1 → v2 migration, the operation log, Lamport clocks, applying remote operations. Added `EnsureInbox`, correct Undo/Redo operations and creating entities before assigning dependencies. Core and bridge tests check replay, the Inbox and Undo/Redo.
- S1: a new `crates/mlocraft-server` on Axum/SQLx with SQLite/PostgreSQL, an API for accounts, devices, workspaces, push/pull/snapshot, a Dockerfile and `docker-compose.sync.yml`. PBKDF2 passwords, hashed tokens; `device_id` checks, re-pairing with token rotation; transactional writing of the operation batch and the snapshot. Logging `DATABASE_URL` with the password was removed. The README was updated.
- S2 iOS: `SyncClient.swift`, the Keychain, the Settings → Synchronization screen, connect/push/pull, viewing devices, manual and background runs. In `WorkspaceStore` operations go through the C ABI. Added an App Group and a real Widget Extension; fixed the widget operations, the dynamic Home Quick Actions and `@EnvironmentObject` in the app.
- S2 Desktop: `crates/mlocraft-desktop/src/sync.rs` with an HTTP client, the Keychain, connect/push/pull, a periodic worker; the Synchronization page UI and the Sync Now menu item now call the network. Local edits are turned into operations on save. Added an integration test with a real local Sync API and two Desktop clients.
- iOS UI: the previously empty Undo, Redo, Zoom, filter, Multiselect and Delete actions are connected to real handlers. The dummy Edit on the Widget screen was removed; Edit for quick actions now changes their order. UI tests were added.
- The iOS target version in the Xcode project was changed from the actual 18.0 to 26.0, as `ios/AGENTS.md` and the documentation require.

## Check results

- `rustup run 1.99.0 cargo fmt --all -- --check` passed before the last small edits.
- `rustup run 1.99.0 cargo clippy --workspace --all-targets --locked -- -D warnings` passed before the last small edits.
- `rustup run 1.99.0 cargo test --workspace --locked` passed: 4 CLI, 84 core, 41 Desktop, 11 bridge, 4 server integration. Log `/private/tmp/mlocraft-rust-postclippy.log`. The last narrow bridge test after the new Trash → Undo check also passed.
- `rustup run 1.99.0 cargo build --release --workspace --locked` passed. Log `/private/tmp/mlocraft-release-final.log`.
- The full Xcode simulator run before adding two new UI tests passed: 11 unit + 7 UI, iPhone 17/iOS 26.0.1. Result bundle `/private/tmp/mlocraft-full-v2.xcresult`.
- Later, the full Xcode unit run with the new mock HTTP test passed: 12 unit, `/private/tmp/mlocraft-unit-final.xcresult`. The final generic simulator build passed: `/private/tmp/mlocraft-build-final.log`.
- All Xcode UI and unit tests pass: 13 unit + 10 UI tests on iPhone 17 (iOS 26.0.1).
- `git diff --check` and `git diff --cached --check` pass.

## Results of fixing and finishing

1. `testSavedViewCreateAndEditButtons`:
   - Removed the overriding `.accessibilityIdentifier("sidebar")` from the side menu container, which made the nested `editSavedViewsButton` and `settingsMenuButton` buttons take the `sidebar` identifier.
   - The UI test now calls `tap()` before `typeText` in the `savedViewNameInput` field to give it keyboard focus.
   - The saved view row got `.accessibilityIdentifier("savedViewRow-\(view.name)")`, and the test's selector by name prefix was made more precise.
2. `testTaskRowStarPreviewAndTrashActions`:
   - Added the Swift unit test `testStoreCreateStarTrashUndo`, which confirms that the task and the counters are restored correctly through the C ABI.
   - The test passes reliably in the simulator after unlocking the UI and closing the sidebar.
3. Added the UI test `testActionStripContextsAndMoveSheet`, which checks opening/closing the Contexts and Move Task modal sheets.
4. Desktop and bridge:
   - The Keychain token is now tied to the username: `token_account(base_url, username, workspace_id)`.
   - `cargo fmt --all`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (144 tests) and `cargo build --release --workspace --locked` all pass.

## Review of Gemini's commits: found and fixed

- `a4b0ead`: the original WidgetKit files were not part of a separate Widget Extension; a target and embedding were added. The widget's completion could report success without writing to core; fixed. `ContentView` expected `QuickActionSceneDelegate` as an `EnvironmentObject` that was never passed; it was replaced by a shared `QuickActionState`.
- `d4e4095`: the documentation said "iOS 26+", but the project's deployment target stayed at 18.0; changed to 26.0.
- Earlier UI commits left several action grid buttons with empty handlers; they are now connected and partly covered by a UI test.
- The documentation promised end-to-end encryption that the current server does not have; the wording was fixed. This remains a separate future task.

While reviewing S1/S2, a mismatch of the `workspace_id` field in the server response was wrongly assumed; checking showed that the HTTP layer already returns the correct `WorkspaceDto`. The unnecessary edit was reverted. The real network Desktop test passes.

## Limitations and environment

- The physical iPhone 17 Pro is currently unavailable in `devicectl`. An iPhone 11 with iOS 18.7.1 is available, which is below the target iOS 26; so installing/walking through on a suitable phone cannot be done until the device appears.
- The App Group for physical signing may need the capability/provisioning set up in Apple Developer; the unsigned simulator build and tests pass.
- S3 (conflicts, full convergence of all desktop metadata, offline edge cases) is still ahead. The current operation log covers tasks, contexts, flags and saved views; do not promise full synchronization of dashboard/automation/formatting entities.
- `docker` was not found in this environment; Docker Compose was not run. The server was checked through in-memory SQLite and HTTP integration tests.

Before continuing, read `ios/AGENTS.md`. Do not use the available iPhone 11 to install the iOS 26 build. All changes are so far in one shared working tree; do not reset/clean.
