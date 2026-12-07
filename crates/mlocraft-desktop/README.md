# MLoCraft Desktop

Original Rust desktop client for the shared `mlocraft-core` model. It uses
`eframe`/`egui` and builds as a native application on Windows, macOS, and Linux.

Run from the workspace root with `cargo run -p mlocraft-desktop`.

The client currently provides an outline, an inbox for unfiled tasks, computed
active actions, project creation, child tasks, completion, notes, start and due dates,
contexts, and sequential or parallel project order. Tasks can be moved to the
root or another project and reordered with the up/down buttons. Changes are saved to a
versioned JSON workspace in the platform's application data directory. Set
`MLOCRAFT_DATA_FILE` to override the file path. If loading fails, the original
file is left untouched and editing is disabled. The UI reports whether a valid
`<data file>.bak` snapshot is available and previews its tasks. An explicit
restore action copies that snapshot to the primary file, replacing the damaged
primary. You can instead save the preview or a new workspace to a separate
recovery file; editing becomes available afterward.

Completing a task records the local calendar date. Reopening it clears that
completion date. Repeating tasks can use daily, weekly, monthly, yearly, or
completion-relative rules. The editor lets you choose an interval and short-month
policy, skip the current occurrence, and inspect recent completed or skipped
occurrences.

The navigation panel searches task titles and notes across the workspace. Saved
views can filter by text, one or more contexts, an inclusive due-date range,
and whether a task is a current next action. Saved definitions live in the
workspace; the selected saved view is remembered in a separate local
`<data file>.profile.json` profile and restored on restart when it still exists.
The desktop app groups edits before writing the workspace and flushes pending
edits when the window closes.

The task editor also shows prerequisite tasks and the computed reasons an action
is unavailable. You can add a dependency by searching an existing task's title
or numeric ID, remove it, choose whether all or any prerequisites suffice, and
set a delay after completion. The core model rejects dependency cycles.

Importance, urgency, and optional effort points can be edited in the task
inspector. Active actions are ordered by the core's documented score. Projects
show their weighted completion percentage and completed task count.

This is an early functional slice. The complete product scope and later stages
are documented in the repository's development specification.
