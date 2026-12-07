# Repository refactor progress

Updated: 2026-10-22. This file records the current implementation state so the work can be resumed without repeating source moves or assuming tests passed.

Post-refactoring follow-up (2026-10-23): the independent audit found no confirmed regression introduced by the refactoring. Its five inherited defects/architectural findings, evidence, development priorities, and implementation triggers are tracked in [Technical debt](technical-debt.md). Preserve the completed refactoring and continue unrelated prototype work; apply the relevant feature-readiness conditions when that work begins.

## Starting state

- Pre-existing user edits: `ios/MLoCraft/ContentView.swift`, `ios/MLoCraft/WorkspaceStore.swift`, and `ios/MLoCraftUITests/MLoCraftUITests.swift`. These were present before refactoring and must remain intact.
- Largest production files were desktop `main.rs` (23,773 lines), core `lib.rs` (14,400), iOS `ContentView.swift` (4,389), and bridge `lib.rs` (2,802).
- Baseline `cargo test --workspace --locked` compiled but one desktop sync test failed because the sandbox denied a local socket. The same test passed outside the sandbox.
- CI gates: pinned Rust 1.99.0, `cargo fmt --all -- --check`, Clippy with `-D warnings`, workspace tests, and release workspace build. iOS target is iPhone on iOS 26+.

## Completed implementation batches

1. Core: moved public model types into `model`, `views`, `dashboards`, `automations`, `formatting`, `errors`, and `sync_model`, with root re-exports preserving crate paths. Split `Workspace` methods by task tree, metadata, views, dashboards, automation, formatting, queries, inline capture, reports, storage, validation, recurrence, and sync operations. Split core tests into focused files. `CopiedTasks` internals are now `pub(crate)` so tree methods remain accessible without widening the external API.
2. Desktop: split application methods into state, selection, navigation, task rows and actions, inspector, editor sections, reports, dashboards, automation, dialogs, options, persistence, and sync modules. The editor's eight property sections now have separate methods and files. Split desktop tests into smaller modules.
   The task row's data preparation is now in `app_task_row_data.rs`; the renderer keeps interaction and painting. The data structure replaces a 22-element tuple.
   The navigation renderer now delegates its filter pane to `app_navigation_filters.rs`, leaving the Views pane in `app_navigation_ui.rs`.
   Moved table column preferences, layout, and cell rendering into `app_columns.rs`; moved serialized desktop profile, appearance/view preferences, and tab state/filter into `app_profile.rs`. `main.rs` is now 1,145 lines and remains the central application state and frame coordinator.
3. CLI: extracted command handlers into `command_*.rs` files without changing dispatch or output formats.
4. Server: separated SQLite and PostgreSQL implementations behind the unchanged `Storage` trait and kept `init_storage` at the original module path.
5. iOS bridge: moved C ABI functions into workspace, tasks, views, and sync modules; re-exported all exported functions. Split bridge tests. The 41 names declared in `Bridge.h` match the 41 Rust C ABI function names.
6. Swift: extracted capture, task editor/action/preview, view settings, app settings, calendar, statistics, notification management, and command DTOs into target-listed files. `WorkspaceStore` remains the sole serial owner of the Rust handle. Added new files to both app and widget targets where shared code requires them.
   Moved the UIKit tap/double-tap/long-press adapter into `TaskTitleGestureOverlay.swift` after the existing gesture UI test passed in the simulator suite; the new file is in the app target.
   Moved the main navigation sidebar into `WorkspaceSidebar.swift`, passing its selection, search, menu, and sheet state through bindings. The new sidebar-search UI characterization test passed before and after extraction; the generic simulator build also passed.

## Validation so far

- Before the row data extraction under the current instruction, added `tests/row_rendering.rs` with two characterization tests for child rendering and completed-row visibility; both passed. After extraction, added a focused action title test. `cargo test -p mlocraft-desktop --bin mlocraft-desktop row_rendering --locked`: 3 passed.
- After row data extraction, `cargo check --workspace --locked` and `cargo clippy -p mlocraft-desktop --all-targets --locked -- -D warnings`: passed.
- Before moving navigation filter-pane code, added `tests/nav_rendering.rs` to characterize both sidebar modes and filter-state preservation; it passed before and after extraction. `cargo check --workspace --locked`: passed after extraction.
- Final Rust validation after navigation extraction: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` outside the sandbox, and `cargo build --release --workspace --locked` all passed. The workspace test run passed 150 tests (CLI 4, core 84, desktop 45, bridge 13, server integration 4).
- Before moving desktop columns and profile state, added tests for minimum tree width/required columns and stale tab navigation/trash selection; both passed before and after their extractions. Existing column mode and appearance/profile round-trip tests also passed afterward. `cargo check --workspace --locked` and desktop Clippy with `-D warnings` passed after each batch. Final workspace gates must be rerun after these two batches.
- Final Rust validation after column and profile extraction: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` outside the sandbox, and `cargo build --release --workspace --locked` all passed. The final test count is 152 (CLI 4, core 84, desktop 47, bridge 13, server integration 4). `git diff --check` passed.
- `cargo check --workspace --locked`: passed after the first Rust extraction batches and subsequent desktop splits.
- `cargo test --workspace --locked` outside sandbox: 146 tests passed (CLI 4, core 84, desktop 41, bridge 13, server integration 4) **before the most recent editor section and bridge test-file moves**. Rerun after those moves.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed before the most recent editor section move. Rerun.
- `cargo fmt --all -- --check`: passed before the most recent editor section move. Rerun.
- `xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft -configuration Debug -destination 'generic/platform=iOS Simulator' -derivedDataPath /private/tmp/mlocraft-refactor-derived CODE_SIGNING_ALLOWED=NO build`: passed after the Swift view extraction and notification target fix.
- `xcodebuild -quiet -project ios/MLoCraft.xcodeproj -scheme MLoCraft -configuration Debug -destination 'platform=iOS Simulator,id=9DE9827C-B807-4FE6-98BB-14D03B5FC9D9' -derivedDataPath /private/tmp/mlocraft-refactor-derived CODE_SIGNING_ALLOWED=NO test`: passed after Swift command DTO extraction. Result bundle reports 40 passed, 0 failed, 0 skipped on iPhone 17 Pro, iOS 26.0.1.
- A later full simulator rerun completed successfully before the gesture adapter move: 40 passed, 0 failed, 0 skipped, result bundle `Test-MLoCraft-2026.10.22_19-48-03-+0200.xcresult`.
- After the gesture adapter move, `plutil -lint` and generic simulator build passed. Full simulator tests also passed: 40 passed, 0 failed, 0 skipped, result bundle `Test-MLoCraft-2026.10.22_20-13-33-+0200.xcresult`.
- `testSidebarSearchOpensAllTasksWithMatchingResult` passed against the old sidebar (1 passed, result bundle `Test-MLoCraft-2026.10.22_20-27-07-+0200.xcresult`) and after extraction (xcodebuild exit 0).
- Final full iOS simulator suite after sidebar extraction: 41 passed, 0 failed, 0 skipped on iPhone 17 Pro, iOS 26.0.1; result bundle `Test-MLoCraft-2026.10.22_20-28-50-+0200.xcresult`. `plutil -lint` and generic simulator build passed after the last new Swift files were added.
- `plutil -lint ios/MLoCraft.xcodeproj/project.pbxproj`: passed.
- Final integration audit: `Bridge.h` declares 41 `mlocraft_*` functions and the extracted Rust FFI modules define the same 41 names, with no missing or additional names. A declaration-name comparison against `HEAD` found no missing public names in the core or bridge source. Xcode builds include the new Swift files in their required app or widget source phases.

## Next steps under the current user instruction

1. Final audit complete: the core and bridge public declaration-name sets contain every original name, all 41 C header names match Rust FFI definitions, Xcode target membership compiles, `git diff --check` passes, and the three pre-existing edited files remain modified without being reset.
2. Platform limits: local validation covers macOS arm64 and the iOS simulator. CI also targets Linux, Windows, and Intel macOS; those runners have not been executed locally.

## Current risks and boundaries

- The largest remaining production files are desktop `app_task_row.rs` (1,191 lines), iOS `ContentView.swift` (1,181), and desktop `main.rs` (1,145). The row renderer still contains tightly connected drawing and interaction code; ContentView owns the root SwiftUI navigation and transient state; main owns the desktop state and frame lifecycle. More extraction here would require focused interaction characterization before implementation moves.
- `WorkspaceStore.swift` (864 lines) remains the serial Swift owner of the Rust FFI handle. This boundary must remain single-owner unless a future refactor changes the concurrency design with additional tests.
- The iOS simulator test bundle is under `/private/tmp/mlocraft-refactor-derived/Logs/Test/`. Simulator access requires running outside the filesystem sandbox.
- Do not edit generated bindings: this project uses a handwritten C header and Rust `extern "C"` functions.
