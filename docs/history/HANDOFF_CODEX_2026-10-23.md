# Review of Gemini's changes — October 23, 2026

Repository: `mlocraft-public-staging`, branch `main`. Target: iPhone, iOS 26+, Rust 1.99.0. Codex reviewed and fixed Gemini's changes; the working tree was not reset.

## Features kept

Horizontal navigation swipes and the full-screen Task Preview, the extended row properties bar and the action grid, list appearance with a preview, GTD Review and extended recurrence options, the view manager, counter settings, the Today load and the archiving criteria.

## Fixes from the review

- Removed the start/due time and recurrence weekday settings that were never saved: the Rust model has no fields for them.
- Instead of a switch for automatic date inheritance, explicit one-time copying of the available ancestor dates is used. Dates of each type are looked up separately; the traversal is protected against cycles.
- Lock Period shifts the second date through a Binding on user input, without the mutual `onChange` handlers that caused repeated shifting.
- The archiving preview uses the core's `find_archivable_tasks`: it no longer substitutes the modification date for the completion date and takes into account choosing whole branches, descendants, dependencies and the archiving ban. The preview does not save the file and does not change the history. The subtask completion restriction is on by default. The confirmation explains that the number includes all records of the chosen branch.
- Reordering and renaming views keep the other filter criteria, the hotkey and the order. The order and groups are used both in the editor and in the menu; deleting a group moves its views to Outline. All Tasks is protected from deletion/hiding.
- None really hides the number on the tiles; Active uses the core's actions. The view settings test uses a separate UserDefaults suite and checks restoring in a new instance.
- The review date is parsed as a local calendar date; non-standard intervals are kept. Review uses the list of tasks awaiting review from Rust.
- The Action Status reasons come from Rust instead of an incomplete repetition of the rules in Swift.
- Removed the `isUITesting` workarounds for the availability of Undo/Redo/Delete; added a test of the real change history.
- A plain tap really expands the row properties bar. The task button's accessibility name stays the task title, and the extra properties are passed separately; this fixes a regression in finding tasks with contexts in Quick Capture.
- The Today chart stays available without tasks; archiving from Settings also uses the criteria dialog.
- The Today load does not depend on the search filter or collapsing the list, does not duplicate tasks and counts only the part of a calendar event within the current day.
- M1: added preserve/replace/clear tests and reopening the workspace for reminder, effort, recurrence and review. Removing a reminder now cancels the already scheduled notification.

## Limitations

Full P0/P1 parity is not confirmed. Start/due times, weekly recurrence days, automatic inheritance, the full view filter UI and reordering groups remain unfinished. Details: [differences matrix](../ios-reference/mlo-vs-mlocraft-gap-analysis.md).

There are no multiple profiles, Nearby, Apple Reminders import or watchOS target. Locking the whole app through LocalAuthentication already existed before this review. An App Group does not give an Apple Watch direct access to the iPhone's local file.

Synchronization, PostgreSQL and their deferred defects were not changed. Before working on them, read the [technical debt](../technical-debt.md), especially H1/H2/M2.

## Verification

- `cargo test --workspace`: 156 tests, no failures.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cargo fmt --all -- --check` and `git diff --check`: passed.
- Xcode Simulator: 33 Swift unit tests, including the notification cancellation, with no failures or skips.
- UI: 22 scenarios checked. In the full run 21 passed; one earlier gesture test had two expectations that contradicted expanding the bar on a plain tap. The expectations were updated; a separate rerun of that test passed. Quick Capture, removing a reminder after a relaunch, and an empty Today with the new archiving dialog pass.
- The initial run revealed a regression in the accessibility name of a task with a context; after the fix, Quick Capture passed in the full rerun.

Simulator used: iPhone 17 Pro, iOS 26.0, `9DE9827C-B807-4FE6-98BB-14D03B5FC9D9`. The UDID from the original handoff does not match the currently running simulator. A check on a physical phone and a new comparison with MLO through Mirroring were not done.

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,id=9DE9827C-B807-4FE6-98BB-14D03B5FC9D9' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test
```

The Xcode build phase builds and links the Rust bridge for the Simulator automatically.
