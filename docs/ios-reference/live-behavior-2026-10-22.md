# MLO behavior in iPhone Mirroring, October 22, 2026

The live Inbox, All Tasks, side menu, Settings, Task Preview and Edit Task screens were checked. The states of other screens are recorded in the [screenshot catalog](README.md). MLO and MLoCraft use different data, so for a visual comparison the same tasks have to be created by hand.

| MLO element | Observed action | MLoCraft |
| --- | --- | --- |
| ☰ | Opens the menu of views and settings | Side menu with search, Inbox, Starred, Today, All Tasks, Projects, Active Actions, Recent, contexts and flags |
| Arrows at the top right | Turn on row drag mode | Reorder tasks mode, with the order saved through core |
| Checkmark in a row | Completes the task | Completion through core |
| Flag and star in a row | Choosing a flag and toggling the favorite | Separate flag choice and star toggle |
| `+` at the bottom | Starts entering a task directly in the list | Inline row, saved with Return or Save |
| Two squares with `+` | Creates an item next to the selected one or inside the project | Creating a task in the selected branch; separate project creation without a selection |
| Arrow at the bottom | Expands the action grid | Undo/Redo, zoom, delete, filters, collapse, multiple selection |
| Top icons of the selected task | Note, contexts, dates, reminder, full editor | The same transitions |
| Task Preview | Status, path, move and Share Sheet | Preview, Move and Share Sheet |
| Edit Task | Task properties, Goal, hiding the branch in To-Do, project and delete | The editor saves the supported properties through the iOS bridge; move and delete are available inside |

On the reference phone the eye button was seen switching state, but MLO's exact filter criterion was not confirmed by a change in the list. MLoCraft implements its own cycle: active without future tasks, adding completed ones, showing future tasks without completed ones.

The current state of features and the remaining limitations are given in the [differences matrix](mlo-vs-mlocraft-gap-analysis.md). In particular, start/due times and automatic date inheritance are not there yet; copying the dates of ancestors is a one-time action. App lock already exists; there is no profile switching.

## Folder icon, October 23, 2026

In live MLO through iPhone Mirroring, on the Starred screen, folders, including `<Inbox>`, show a light gray folder with a thin gray outline and a raised tab on top to the left of the title. MLoCraft uses the same motif for `folder` items instead of a stack of squares: `folder.fill` with a `folder` outline and system gray colors that adapt to the light and dark themes. The icon is shared by the task list, Task Preview, the statistics list and the folders in the Move window; Inbox keeps its own inbox icon in Move.

Check: three existing regression tests each for the Folder type, moving and Task Preview passed on iOS 18.3.1 and iOS 26.0.1. The final Simulator build passed; the icon with a demo Inbox folder was checked visually in the light and dark themes on iOS 18.3.1.

## Turning a task into a project, October 23, 2026

In live MLO through iPhone Mirroring, this path was confirmed: selected task → Task Preview → Edit → Project → turn on Is Project → Save → Done in the editor. Project opens a separate screen with Cancel/Save. Is Project is a standalone switch; Subtasks in Order is in the main editor and does not turn on the project flag. When Is Project is turned on, the MLO screen also shows the statuses Not Started, In Progress, Suspended and Completed; they do not map directly to the current core statuses and are not added by this change. The switch check was canceled with Cancel; the type of the original task did not change.

In MLoCraft, the editor gained a separate Project screen with Is Project, canceling, and keeping the choice in the draft. Then Save in the main editor saves the task through core. Move became a separate button. The type is no longer derived from the subtask order: an empty project stays a project when edited again, and switching between sequential and parallel order does not change the type. The bridge applies the new type before the subtask order, so turning a plain task or folder into a sequential project saves both values in one pass.

A limitation of the current core: a plain task cannot have subtasks. So for a project with subtasks, turning off Is Project is unavailable, with an explanation; the subtasks must be moved first or the Folder type chosen. For an empty project the switch can be turned off, turning it back into a plain task. Inbox remains a system folder.

## Additional gesture check, October 23, 2026

Horizontal swipes in MLO were checked in iPhone Mirroring: left to right across the list, including empty space, opens the side menu; right to left opens Task Preview of the selected task. A swipe over empty space also opens the selected task. On the Task Preview screen, the Edit button leads to the full editor. A left swipe with the side menu open closes the menu and returns to the list without going to Task Preview.

MLoCraft gained these transitions. Task Preview is used for properties: a full-screen panel slides in from the right and closes with a right swipe or the back button. The task selection is kept when the menu and the properties panel open and close. Short and mostly vertical movements do not trigger navigation, and navigation swipes are disabled during inline entry, title editing, search entry, reordering and multiple selection.

## Side menu and task menu gestures, October 24, 2026

Following the notes from the Vault, the side menu now follows the finger while opening and closing; it then smoothly settles in the open or closed position based on the direction and speed of the movement. An incomplete slow swipe to the middle returns the panel. The background dimming changes with the panel's position, and tapping the background closes the menu.

A single tap on a title selects the task without the bottom action bar. The Notes / Contexts / Dates / Clipboard / Reminder / More bar appears only on a long press and hides when another task is selected. A double tap starts editing the title in the row; Done on the keyboard saves the change through core.
