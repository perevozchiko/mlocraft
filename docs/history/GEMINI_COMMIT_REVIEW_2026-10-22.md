# Review of Gemini's latest commits — October 22, 2026

Commits `f8aa791`, `4d5e909`, `f76000b`, `d4e4095`, `a4b0ead` were reviewed, along with their state after the integration commit `97190f9`. The previous review and the fixes to the Widget Extension, Quick Actions, empty buttons and the deployment target are described in `HANDOFF_CODEX_2026-10-21.md`.

## Additionally found and fixed

1. **Lost widget changes (`a4b0ead`).** The Widget Extension opens `workspace.json` with its own Rust handle. The open app kept holding its earlier handle and, on the next edit, saved a stale state over the widget's write. `WorkspaceStore` now compares the file hash before editing, exporting, importing and synchronizing, and loads the changed file when the app returns to the foreground. The widget also rereads the file before looking up a task in the active app. Tests with two independent store instances were added.
2. **Notification actions on a cold launch (`f76000b`).** The Complete button sent the event only through `NotificationCenter`; if the screen had not been created yet, the action was lost. Completion now runs directly through `WidgetDataManager`. Going to the task on a plain tap on the notification is kept until the screen appears.
3. **False success of an App Intent (`a4b0ead`).** Creating a task through the widget returned `true` if core rejected the command without an error text. The result now depends on the actual `mlocraft_capture_create`.
4. **Crash on an invalid ID (`a4b0ead`).** `CompleteTaskIntent` converted a negative `Int` to `UInt64` and could crash. A check and a test were added.

## Checks

- iPhone 17 Simulator, iOS 26.0: 16 iOS unit tests passed, including the new tests for an external write and a negative ID.
- The Quick Action cold launch UI test passed.
- `git diff --check` passed.

## Remaining risk

The hash check detects an external write **before** the app's next operation. It does not serialize two processes writing at the same moment; a strict guarantee needs a shared inter-process lock around reading, applying the command and saving. This is part of the next work on the S3 edge cases.
