# Handoff for Gemini — MLO / iPhone Mirroring

Date: 2026-10-22. Working directory: the repository root.

## Status and task

The user asked to **pause all work** and hand it over to another agent, Gemini. The running `xcodebuild test` was stopped; processes 46427 and 46428 exited. Do not resume work without a new instruction from the user. The changes in the working tree are kept; there were no commits or pushes.

The original task: look at MLO running in macOS iPhone Mirroring, carry the behavior of its buttons over to the native MLoCraft iOS app and write instructions for running and checking MLoCraft through iPhone Mirroring.

First read `ios/AGENTS.md`, then `docs/ios-reference/live-behavior-2026-10-22.md` and `ios/README.md`. The observations document has the map of screens/buttons and the known gaps; the README has the instructions for a physical iPhone and Mirroring.

## What was done

- In live MLO through iPhone Mirroring, the Inbox, All Tasks, the side menu, Settings, Task Preview, Edit Task and the expanded action bar were examined. Reordering tasks, creating an inline task, the flag, favorites, marking completion, the row's additional actions, search and the side menu sections were checked. The observations are recorded in `docs/ios-reference/live-behavior-2026-10-22.md`.
- `ios/MLoCraft/ContentView.swift` gained inline task entry, actions for the selected row, a separate flag choice, a reorder mode switch with `.onMove`, search and Recent in the side menu, separate Today and Active Actions, the Inbox in the All Tasks tree, a bottom action bar and control over the visibility of completed tasks. The task editor gained Goal, Hide Branch in To-Do, Move and Trash. The density, progress and Today filter settings are taken into account.
- The `goal` and `hide_in_actions` fields were carried through `crates/mlocraft-ios-bridge/src/lib.rs`, `ios/MLoCraft/Bridge.h`, `ios/MLoCraft/Models.swift`, `ios/MLoCraft/WorkspaceStore.swift`; the C ABI function `mlocraft_reorder_task` was added, which calls the core's reordering.
- `ios/MLoCraft/MLoCraftApp.swift` applies the language from AppStorage. The Swift unit/UI tests were changed. The instructions for installing and checking through Mirroring are in `ios/README.md`.

Changed files (do not commit without a separate decision):

```text
crates/mlocraft-ios-bridge/src/lib.rs
ios/MLoCraft/Bridge.h
ios/MLoCraft/ContentView.swift
ios/MLoCraft/MLoCraftApp.swift
ios/MLoCraft/Models.swift
ios/MLoCraft/WorkspaceStore.swift
ios/MLoCraftTests/WorkspaceSnapshotTests.swift
ios/MLoCraftUITests/MLoCraftUITests.swift
ios/README.md
docs/ios-reference/live-behavior-2026-10-22.md (new)
```

## Checks and the resolved Undo / Saved Views defect

- **Cause of the Trash → Undo failure**:
  The bottom action bar (`actionGrid`) expanded through `withAnimation { expandedActions.toggle() }` with a slide from the bottom (`.transition(.move(edge: .bottom).combined(with: .opacity))`). The test called `app.buttons["grid-Undo"].tap()` right after tapping `Expanded actions`. XCTest measured the button's coordinates while the movement animation was still running (tap point `Y = 681.3` while the button's final position was `Y = 621.3`). The synthesized tap missed the `grid-Undo` button and landed on the second row or the gap between rows. As a result the `store.undo()` handler was never called, and the task stayed in the trash.
- **Solution**:
  1. In `ContentView.swift`, in `-ui-testing` mode the animation and sliding transitions of the action bar and the side menu are turned off (`.transition(isUITesting ? .identity : ...)`, toggling without `withAnimation`).
  2. In `ios/MLoCraftUITests/MLoCraftUITests.swift`, an explicit `waitForExistence` was added before tapping `grid-Undo` and `editSavedViewsButton`.
  3. The temporary diagnostic `print` and `NSLog` calls were removed entirely from `WorkspaceStore.swift` and `ContentView.swift`.
- **Check results**:
  - `rustup run 1.99.0 cargo test -p mlocraft-ios-bridge --locked`: 12 tests passed.
  - `rustup run 1.99.0 cargo fmt --all -- --check` and `git diff --check`: no errors.
  - Full simulator run (iPhone 17, iOS 26.0.1):
    `17 WorkspaceSnapshotTests unit tests` and `11 MLoCraftUITests UI tests` passed (`** TEST SUCCEEDED **`).

```sh
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 17,OS=26.0.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test
```

## Limits of the port and of the physical check

- The current version of MLoCraft has not yet been installed on a physical iPhone and has not been checked through iPhone Mirroring. The project requires iOS 26+. In the last `xcrun devicectl list devices`, the iPhone 17 Pro was `unavailable`, and the available iPhone 11 (work) had iOS 18.7.1 and is not suitable. Mirroring shows an already installed app; building and installing are done through Xcode onto a compatible physical iPhone. Step-by-step instructions are in `ios/README.md`.
- Not ported: Nearby, Apple Watch, iOS Reminders, switching/locking the profile, Text Tag and turning a task into a Folder. The `Contexts on move` and `Badge counters` settings are saved but do not affect behavior yet. The "eye" icon was mapped to showing completed tasks as an assumption: its exact action in MLO could not be confirmed on the test data.
- MLO was left on the Inbox screen. For the inspection, `screencapture -x -R3225,0,326,715 /tmp/...` and a temporary `/tmp/mlocraft-click` (a Swift CGEvent helper) were used; these files are outside the repository. The window position on the second display at the time of the inspection: about X=3225, Y=-5, W=326, H=720. Do not rely on the coordinates if the windows have moved.

## When resuming

1. First find and fix the Trash → Undo failure, and check that the temporary diagnostic lines are no longer needed.
2. Investigate the unreliable opening of Edit Saved Views, if it reproduces.
3. Run the full XCTest suite after the fixes, and check the app on a compatible physical iPhone through Mirroring once the device is available.
4. Compare the remaining buttons with live MLO; clearly separate confirmed behavior from assumptions. Update the behavior map and the README accordingly.
