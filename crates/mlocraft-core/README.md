# mlocraft-core

An interface-independent library for the tree of tasks, projects, contexts,
dependencies and saved views. The implementation was written from scratch; it
uses no code, interface text or graphics of third-party products.

## Task semantics

- A root plain `TaskKind::Task` is in the Inbox. A root `TaskKind::Project` is
  a project. Only projects can have children.
- The order in `roots` and `Task.children` sets the order of display and
  traversal. `move_task` changes the position without losing the ID or the
  linked contexts.
- `ProjectMode::Sequential` makes actions available only for the first active
  child. If that child is waiting for a start date or a dependency, later
  children wait too. `Parallel` considers all active children.
- `next_actions(today)` returns the IDs of plain active tasks in tree order. A
  future start date, an uncompleted dependency or an inactive ancestor excludes
  a task. The `due` date does not block it.
- `add_dependency(task, prerequisite)` means that the prerequisite must have the
  status `Completed`. Direct and transitive cycles are rejected. The
  `dependency_rule` field defaults to `All` with no delay: all listed tasks must
  be completed. `Any` makes the action available once at least one of them is
  completed. `set_dependency_rule` can set a delay in whole days. For `All` it
  counts from the latest completion date, for `Any` from the earliest. With a
  non-zero delay, a completion without a date cannot be used in the
  calculation; the API returns the reason `MissingCompletionDate`.
- `action_blockers(id, today)` returns typed reasons why a task is unavailable:
  a future start date, uncompleted dependencies, waiting for the date after
  completion, a missing completion date, an earlier sibling in a sequential
  project, and an inactive ancestor. An empty list means that the plain task is
  in `next_actions(today)`. Both functions use one calculation; the reasons come
  in a stable order from the ancestors to the task.
- `set_status_at` takes the date from the caller and stores it on completion.
  `set_status` does not read the system clock; returning to the active or
  cancelled state clears the completion date.
- `set_recurrence` sets recurrence on an active plain task. The options are
  every N days, weeks, months or years, or N days after completion. The
  interval must be at least one. The calendar options need a `due` date, which
  becomes the start date of the series.
- For the 31st of a month and February 29, the rule sets an explicit
  `InvalidDatePolicy`: `ClampToLastDay` uses the last day of a short month,
  `SkipInvalidDates` skips such a month or year. The original day does not
  change: after February 28 comes March 31 again, and after February 28 of a
  non-leap year comes February 29 of the next leap year.
- `complete_task_at(id, date)` completes the current occurrence of a recurring
  task, records it in `occurrences` and keeps the task active with the next due
  date. For a plain task it sets the status `Completed`. `skip_occurrence_at`
  records a skip and schedules the next occurrence. The history stores the
  original due date, the actual date, the outcome and a snapshot of the title.
  If a calendar task was completed late, the next due date is the nearest date
  of the series strictly after the actual completion; the dates missed in
  between are not added to the history automatically. For the "N days after"
  rule, both completion and skipping count the due date from the given date.
- For a recurring task `set_status(Completed)` is rejected, because the next due
  date cannot be calculated without a date. `set_status_at(Completed, date)`
  runs the same logic as `complete_task_at`. Changing `due` through `set_dates`
  starts a new calendar series from that date; the old history is kept.
- In a `ViewFilter`, the conditions that are set are combined with AND, and all
  selected contexts must be present. `query` returns the result in tree order;
  projects are excluded by default.

## Ranking and progress

`set_scoring` sets importance and urgency in the range 0–100 and an abstract
effort `effort_points` in the range 0–1,000,000. Effort does not mean minutes or
an estimate of duration. The ranges are checked when set and when loaded.
`ranked_actions(today)` sorts exactly the tasks that `next_actions(today)`
returned, in descending order of MLoCraft's own, openly documented formula:

```text
score = 3×importance + 2×urgency + ancestor_bonus + due_bonus − effort_penalty
ancestor_bonus = Σ floor((2×importance_ancestor + urgency_ancestor) / 2^distance)
effort_penalty = min(floor(effort_points / 10), 60); no estimate = 0
```

The nearest ancestor has `distance = 1`. For a task due today `due_bonus = 80`,
for an overdue task `80 + 2×min(days_overdue, 30)`, for a task due in 1–7 days
`70 − 10×days_until_due`, and for a later or missing due date `0`. Equal scores
keep the tree order. This is MLoCraft's formula, not presented as the
MyLifeOrganized algorithm; it does not take into account resource
availability, the time of day or user preferences beyond the listed fields.

`project_progress(id)` recursively counts the plain tasks inside a project.
Cancelled tasks and all children of a cancelled subproject are excluded. A
task's weight is `effort_points` if it is set; no estimate (`None`) gives weight
`1`, and an explicit `Some(0)` gives weight `0`. The percentage is the weight of
the completed tasks divided by the total weight, multiplied by 100. If the total
weight is zero (including for an empty project), `percentage()` returns `None`,
while the task counters remain available. The project's own effort is not part
of the calculation; the project's status does not replace the statuses of its
leaf tasks.

## Saving and recovery

`save_json(path)` first validates the model, creates a unique temporary file
next to the file and calls `sync_all` on its contents. If the main file already
exists and is valid, its exact bytes are likewise written and synced to
`<path>.bak`; only then is the temporary file renamed to the main one. On Unix
the directory is synced after the rename. On Windows the standard library
offers no portable way to sync a directory; the files themselves are synced.

[`std::fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html) is
documented as replacing an existing target file, including on Windows. If the
file system or a file lock does not allow replacing the target, the method
returns an error; the main file does not change before a successful rename.
Full atomicity on power loss depends on the file system. If syncing the
directory fails after the rename, `DurabilityUncertain` is returned: the new
main file may have been put in place, and the backup has been saved. The
library does not coordinate concurrent writes from several processes.

`save_json` does not overwrite a damaged main file. `load_json` reads only the
main file and reports the error. `load_json_or_backup` can return a valid
backup together with `LoadSource::Backup` without changing anything on disk.
`restore_from_backup` explicitly installs the synced backup as the main file.
`load_or_default` creates an empty model only when the file is missing, not
when it is damaged.

The JSON format contains the marker `mlocraft-workspace` and the version number
`1`. Unknown versions are rejected; migrations will be added separately. The
recurrence and history fields have `serde(default)`, so existing version 1 JSON
without these fields still loads. The `dependency_rule` field also has
`serde(default)`: old files get the `All` mode with no delay. The `importance`,
`urgency` and `effort_points` fields have `serde(default)` and are `0`, `0` and
`None` respectively in old files.
