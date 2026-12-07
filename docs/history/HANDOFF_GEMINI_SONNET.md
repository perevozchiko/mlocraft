# MLoCraft — handoff for Gemini / Claude Sonnet

State as of **October 21, 2026**. Working directory: the repository root. This is the standalone staging repository of the public version. The current branch is `main`.

## What is already implemented

### Rust: core, Desktop and CLI

- `mlocraft-core` stores and validates the versioned workspace JSON (`FILE_VERSION = 1`): the tree of tasks and projects, the Inbox, contexts, flags, dependencies, recurrence, reminders, filters and saved views, sorting, formatting rules, dashboards, automations, reports, archive/trash and backups. Writes go through validation and an atomic save.
- `mlocraft-desktop` is a working `egui` app with a tree, tabs, an inspector, keyboard actions, views, dashboards and editors for the main core features.
- `mlocraft-cli` supports listing, searching, creating, completing, reopening, deleting, exporting and archiving, including JSON output and inline syntax.
- Cross-platform Rust CI is set up in `.github/workflows/ci.yml` for macOS (Apple Silicon and Intel), Linux and Windows. macOS Apple Silicon was checked locally.

### iOS client (P0, P1 and the start of I4)

- `ios/MLoCraft.xcodeproj` is a SwiftUI app for iPhone (target OS **iOS 26+**, `TARGETED_DEVICE_FAMILY = 1`; iPad is out of the development scope and not relevant); `crates/mlocraft-ios-bridge` is a static Rust library with a C ABI to the shared core. `WorkspaceStore` owns one handle, serializes changes and gets a DTO snapshot for SwiftUI. SwiftUI does not reimplement the domain model's rules.
- Local `Application Support/workspace.json`: loading, validated atomic saves, `.bak`; a damaged main file is not silently replaced. There is a preliminary check and confirmation of JSON import, export through the Share Sheet and explicit `.bak` recovery.
- **UI and navigation:** a side menu (`All Tasks`, `Inbox`, `Today`, `Projects`, saved views), a tree with expandable branches, a search filter, row selection, a contextual bottom bar and sheet editors following the references `0212`–`0242`.
- **Task editor (P0 + P1):**
  - Title, note, start and due dates.
  - Contexts (multiple selection, adding a new context on the fly).
  - Flags (choosing, adding the standard flags).
  - Importance (0–100), urgency (0–100), star, effort points.
  - Project mode: Sequential vs Parallel.
  - Recurrence editor: Daily, Weekly, Monthly, Yearly, After-completion; intervals; end conditions (never, N times, until a date).
  - Dependencies editor: choosing blocking tasks, Any/All mode, delay days.
- **Saved views editor (`SavedViewsSheet` following `IMG_0225.PNG`):**
  - List of views, creating a new view, editing the name/group/"only next actions" mode (`only_next_actions`), deleting.
- **Settings hierarchy (`SettingsSheet` following `IMG_0226`–`IMG_0231`, `IMG_0237`–`IMG_0241`):**
  - General (interface language, context policy when moving, choosing the Snooze interval 5–1440 min).
  - Views & Appearance (settings of the "Today" block, "Active / Total" view counters, list appearance).
  - Data & Maintenance (task statistics, emptying the trash, archiving completed tasks, export, backup and restore).
- **Quick Capture and parsing relative dates:**
  - A quick entry form with a side-effect-free preview through the core DTO.
  - Support for inline tokens (`@Context`, `due:YYYY-MM-DD`, `start:YYYY-MM-DD`, `!star`, importance/urgency) and relative expressions (`today`, `tomorrow`, `mon`..`sun`, `in N days`, `15:30`, `5pm`).
  - Quick reminder time presets (+5m, +10m, +1h, +4h, +1d, +1w).
- **System notification integration (I4):**
  - Local reminders through `UNUserNotificationCenter`.
  - Registration of the `TASK_REMINDER` category with the interactive `Complete` and `Snooze` actions.
  - The `TaskNotificationManager` delegate handles `SNOOZE_ACTION` (schedules a repeat with the duration from the settings), `COMPLETE_ACTION` (completes the task) and opening the task on a tap.
- **Home Screen Quick Actions & 3D Touch settings (`IMG_0232.PNG`):**
  - Three static actions: "Add to Inbox", "Add Reminder", "Open Inbox", supporting cold and warm launch.
  - A `3D Touch` screen in the app settings with the list of actions, a description and an Edit button.
- **WidgetKit & interactive widgets (`IMG_0233.PNG`):**
  - `WidgetDataManager`: prepares a lightweight `WidgetData` snapshot (`todayTasks`, `inboxTasks`, counters of active, overdue and completed tasks, contexts, flags). The snapshot is updated automatically, and `WidgetCenter.shared.reloadAllTimelines()` is called on every change in `WorkspaceStore`.
  - Home Screen and Lock Screen widget families:
    - `.systemSmall`: a large Today counter, an overdue indicator and the next action with its context.
    - `.systemMedium`: a header with badges, interactive `Button(intent: CompleteTaskIntent)` checkboxes for completing tasks instantly from the widget, context labels and stars.
    - `.systemLarge`: an extended agenda with notes and interactive completion.
    - Lock Screen `.accessoryCircular`, `.accessoryRectangular`, `.accessoryInline`: quick progress and the next task on the lock screen.
    - The `Inbox` widget (`.systemSmall`, `.systemMedium`) and the `QuickActionsWidget` quick actions widget with round buttons following the reference `IMG_0233.PNG`.
  - A `Widget` screen in the settings with round action buttons, a live switchable widget preview (Today / Inbox / Quick Actions) and a button that forces a timeline reload.
- **App Intents and Siri Shortcuts:**
  - `AddTaskIntent`: creating a task from Siri and Shortcuts with parameters (title, note, due date, star, reminder).
  - `CompleteTaskIntent`: interactive task completion from widgets and shortcuts.
  - `OpenInboxIntent`, `OpenTodayIntent`, `QuickCaptureIntent`: quickly going to the matching sections.
  - `MLoCraftShortcuts`: a system `AppShortcutsProvider` with natural Siri voice phrases in Russian and English.
  - Support for the `mlocraft://` URL scheme (`mlocraft://inbox`, `mlocraft://today`, `mlocraft://quick-capture`).
- **Desktop ↔ iOS fixture round-trip validation:**
  - End-to-end tests were written and checked (in Rust `desktop_ios_fixture_round_trip_preserves_desktop_metadata` and in Swift `testDesktopIOSFixtureRoundTripPreservesDesktopMetadata`) on `ios/Fixtures/demo-workspace.fixture.json`.
  - Confirmed: editing from iOS keeps 100% of the Desktop metadata (dashboards, automations, formatting rules, ID counters) without loss.

## Target platform and limitations

> [!IMPORTANT]
> **Target device:** **iPhone** only (phone form factor). iPad support is not relevant and is out of the project's scope (`TARGETED_DEVICE_FAMILY = 1`).
> **Target OS version:** **iOS 26+** (building and testing target iOS 26+ / the `iPhone 17` simulator, `OS: 26.0.1`).

## Current limitations and the next order of work

1. **Checking on a physical iPhone:**
   - Check the local build and UX on a real iPhone with iOS 26+ (setting up the signing profile and running).
2. **Preparing for synchronization (S0–S4):**
   - Moving to UUIDs (the v1 → v2 migration), the operation log and the Sync API on the home server (start only after the local UX on iPhone is fully stable).

## Checking the current build

- `cargo test --workspace --locked`: **passed**, 128 tests: core 76, desktop 39, CLI 4, iOS bridge 9.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`: **passed**.
- `xcodebuild ... test`: **passed**, 15 Swift unit and UI tests (10 `MLoCraftTests` unit tests, including snapshot generation, optimistic completion and App Intents metadata; 5 `MLoCraftUITests` UI tests, including widget navigation and 3D Touch) on the `iPhone 17` simulator (iOS 26.0.1).

## Test commands

```sh
# Rust tests and checks
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Xcode tests on iPhone 17 (iOS 26.0.1)
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 17,OS=26.0.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test

# Xcode tests on iPhone 16 Pro (iOS 18.3.1)
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 16 Pro,OS=18.3.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test
```
