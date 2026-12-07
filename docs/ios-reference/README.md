# iPhone interface references

31 PNG files are kept unchanged in [`screenshots`](screenshots). Four more screenshots are kept in [`quick-capture`](quick-capture) under short names; the file contents were not changed. Each screenshot is 1206 × 2622 px. These files are the visual specification for the [iOS plan](../IOS_IMPLEMENTATION_PLAN.md); they are not app resources.

A detailed analysis of the fields, screens and logic differences not yet implemented is in **[mlo-vs-mlocraft-gap-analysis.md](mlo-vs-mlocraft-gap-analysis.md)**.

## Main interface

| File | State and elements to implement |
| --- | --- |
| [IMG_0212.PNG](screenshots/IMG_0212.PNG) | Dark slide-out menu, view groups, Inbox, favorites, counters, settings. |
| [IMG_0213.PNG](screenshots/IMG_0213.PNG) | The "All Tasks" tree, nesting, selection, inline entry and the keyboard. |
| [IMG_0214.PNG](screenshots/IMG_0214.PNG) | Separate note editor. |
| [IMG_0215.PNG](screenshots/IMG_0215.PNG) | Selected row and the horizontal task properties bar. |
| [IMG_0216.PNG](screenshots/IMG_0216.PNG) | Choosing contexts and the empty state. |
| [IMG_0217.PNG](screenshots/IMG_0217.PNG) | Start and due: calendar, time, date inheritance. |
| [IMG_0218.PNG](screenshots/IMG_0218.PNG) | Contextual operations on the selected task: copy, cut, paste. |
| [IMG_0219.PNG](screenshots/IMG_0219.PNG) | Reminder: quick intervals and going to an exact date. |
| [IMG_0220.PNG](screenshots/IMG_0220.PNG) | Top of the task editor: contexts, flag, dates, reminder, priorities. |
| [IMG_0221.PNG](screenshots/IMG_0221.PNG) | Bottom of the editor: project, subtask order, note, recurrence, dependencies, delete. |
| [IMG_0222.PNG](screenshots/IMG_0222.PNG) | Choosing a flag and the empty state. |
| [IMG_0223.PNG](screenshots/IMG_0223.PNG) | Project view: status, progress, path, move, Share Sheet. |
| [IMG_0224.PNG](screenshots/IMG_0224.PNG) | Task view: action status, path, move, Share Sheet. |
| [IMG_0225.PNG](screenshots/IMG_0225.PNG) | Editing the structure and visibility of views. |
| [IMG_0226.PNG](screenshots/IMG_0226.PNG) | The main settings screen and the grouping of sections. |
| [IMG_0227.PNG](screenshots/IMG_0227.PNG) | General settings: moving contexts, language, snooze. |
| [IMG_0228.PNG](screenshots/IMG_0228.PNG) | Choosing the context policy when moving a task. |
| [IMG_0229.PNG](screenshots/IMG_0229.PNG) | Choosing the app language. |
| [IMG_0230.PNG](screenshots/IMG_0230.PNG) | Choosing the snooze duration. |
| [IMG_0231.PNG](screenshots/IMG_0231.PNG) | List appearance: text size, property rows, progress, flags, preview. |
| [IMG_0232.PNG](screenshots/IMG_0232.PNG) | Quick actions and shortcuts; MLoCraft should use current iOS Quick Actions/App Intents. |
| [IMG_0233.PNG](screenshots/IMG_0233.PNG) | Widget configuration and the "Add" and "Open Inbox" actions. |
| [IMG_0234.PNG](screenshots/IMG_0234.PNG) | Integration with iOS Reminders as a separate future feature. |
| [IMG_0235.PNG](screenshots/IMG_0235.PNG) | Placement and structure of the synchronization settings; replace the content with MLoCraft's own Sync API. |
| [IMG_0236.PNG](screenshots/IMG_0236.PNG) | Protecting the profile with a passcode and biometrics as a separate future feature. |
| [IMG_0237.PNG](screenshots/IMG_0237.PNG) | Exporting the local profile and the contents of a backup. |
| [IMG_0238.PNG](screenshots/IMG_0238.PNG) | Archiving/cleanup: criteria, action and confirmation. |
| [IMG_0239.PNG](screenshots/IMG_0239.PNG) | Statistics and going to filtered sets of tasks. |
| [IMG_0240.PNG](screenshots/IMG_0240.PNG) | Settings of the "Today" block. |
| [IMG_0241.PNG](screenshots/IMG_0241.PNG) | View counters and choosing the set for each counter. |
| [IMG_0242.PNG](screenshots/IMG_0242.PNG) | Expanded grid of bottom actions: undo/redo, tree zoom, delete, filters, expand, multiple selection. |

## Quick actions and entry

The new screenshots show the menu on a long press of the app icon and the screens for creating a task/reminder. The icon menu is implemented with Home Screen Quick Actions; WidgetKit remains a separate feature.

| File in the project | Source name | State and elements to implement |
| --- | --- | --- |
| [01-icon-actions.png](quick-capture/01-icon-actions.png) | `Screenshot 2026-10-21 at 11.23.47.png` | Icon menu: "Add to Inbox", "Add Reminder", "Open Inbox". |
| [02-capture-form.png](quick-capture/02-capture-form.png) | `Screenshot 2026-10-21 at 11.24.09.png` | Quick entry form with focus on the text, Save/Cancel and a button to preview the parse. |
| [03-capture-syntax.png](quick-capture/03-capture-syntax.png) | `Screenshot 2026-10-21 at 11.24.18.png` | Hint on dates, times, contexts, star, importance and task type. |
| [04-reminder-presets.png](quick-capture/04-reminder-presets.png) | `Screenshot 2026-10-21 at 11.24.31.png` | Quickly setting the reminder date/time, relative intervals, star, additional properties, create. |

For comparisons, use the same data fixture, interface scale and device size. The task values in the references are arbitrary; reproduce the structure and states of the interface.
