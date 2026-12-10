# MyLifeOrganized and MLoCraft for iPhone: parity status

Updated on December 10, 2026. The references are in the [screenshot catalog](README.md); observations through iPhone Mirroring are in the [behavior log](live-behavior-2026-10-22.md). Checking the code and the Simulator does not confirm an exact visual match with MLO on a physical device.

## Implemented in the current change

- Horizontal swipes open and close the menu and the full-screen Task Preview of the selected task, including swipes over empty space. Navigation gestures are disabled during entry, reordering and multiple selection.
- The row properties bar contains Notes, Contexts, Dates, Clipboard, Reminder and More; pasting at the same level and as a subtask are separate.
- The bottom grid contains ten actions. Whether Undo/Redo is available is decided by the Rust history, and Delete by the current selection; the UI tests use the same logic.
- The "Eye" filter switches between active tasks, adding completed ones and showing future tasks. The exact criterion of the reference MLO remains unconfirmed; this is the semantics MLoCraft chose.
- Row appearance sets the number of title and note lines, the properties and the progress indicator; the settings have a live preview.
- Importance/Urgency have sliders with seven levels. Existing numeric values are kept without rounding until the user moves the slider.
- The editor saves the review date and interval, the subtask reset mode, the recurrence trigger and creating a completed copy. The Review view gets the list of tasks awaiting review from Rust.
- Start and Due and the editor support Lock Period. "Copy ancestor dates" copies the nearest available date of each type once.
- Task Preview shows the reasons for inactivity from `Workspace.action_blockers`, including ancestors, sequencing, contexts and dependency delays.
- The view manager supports creating groups and views, hiding, deleting and reordering items within a group. The order also applies in the menu. Reordering and renaming keep the hidden filter fields, the hotkey and the order. Deleting a custom group moves its views to Outline.
- Individual counters support Default/Active/All/None for the eight main views; None hides the number on the tiles too. Active uses the core's actions, All the items of the matching view.
- Today shows the load of tasks and calendar events. The task calculation does not depend on search or collapsing the list; events are limited to the current day, and all-day events are excluded. Settings control the Today tile, showing events and counting them in the chart.
- Statistics open task lists. Archiving uses the same Rust criteria for the preview and the deletion: completion date, the whole branch, subtask restrictions, dependencies and `do_not_archive`. The number counts all records to be deleted, including descendants. With the subtask restriction off, a branch may contain active or deleted descendants; this is stated explicitly before confirmation.
- Start and due dates can have a time of day. Tasks due on the same day sort by it; it does not change when a task becomes available or overdue.
- Weekly recurrence repeats on chosen days of the week. Saving a task without changing its recurrence keeps its schedule.
- A task can inherit its dates from the nearest ancestors that have them, until it gets dates of its own or a recurrence. The one-time copying is still there.
- The view editor edits every filter of a saved view: actions, status, text, dates, contexts, flags, goal, star, sorting, grouping and hierarchy.
- Formatting rules style the titles in the task list, and have a screen in Settings. So do automations; notifications and sounds run on the phone, links and commands only on Desktop.
- Other apps share text and links to the Inbox through the share sheet.
- Reminders that are not completed can be copied to the Inbox from Settings. The import is one-way and on request.
- A task or a template can be copied with its subtasks, and its dates moved.
- A context can have a place. Nearby, in the menu, lists the actions whose context has a place where the device is.
- Dashboards open from the menu as a list of panes. A task can be moved between the panes that change it.
- Clearing nullable fields (M1) is fixed, including canceling the scheduled notification after a reminder is removed.

## Remaining differences

| Capability | Status |
| --- | --- |
| Groups of views | There is no gesture for reordering the groups themselves or moving views between groups. |
| Counters for all custom views | The default mode applies; individual settings are available only for the eight main views. |
| Full appearance parity | No check of an exact match with MLO, of text and icon overlap, or of slider haptics. |
| Arrival reminders | Nearby is a list. Nothing notifies on arrival, as the app has no access to the location in the background. |
| Several profiles | One workspace is used. App lock through LocalAuthentication already exists; there is no protection of individual profiles. |
| Apple Watch | There is no separate target. An App Group does not share one local file between the iPhone and the watch; exchange needs a separate transport. |
| Synchronization | Experimental custom HTTP Sync API. The settings list the changes that the server refused. Of concurrent edits to the same thing the last one stays, without asking; S3 was not implemented in this check. |

The triggers for deferred changes and the required regression checks are described in [technical-debt.md](../technical-debt.md).
