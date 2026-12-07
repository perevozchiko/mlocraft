# Plan for the native MLoCraft iOS app and later synchronization

Status as of 2026-10-21: iOS implementation has started; the Sync API has not. There is an Xcode project, a SwiftUI shell, a Rust bridge, local saving, JSON import/export, explicit `.bak` recovery, a project tree and basic task editing. I2a has started: the bottom tabs were replaced by a side menu and a single list with search, tree expansion, selection and inline entry. I2b added the start date, due date, choosing and creating contexts, choosing a flag and moving branches; the editor's fields are saved in one core transaction. I3 has started: the quick entry form shows a side-effect-free preview of the core tokens and atomically saves the task with contexts, dates, priority and reminder time; there are time presets. Three static Home Screen Quick Actions open quick entry into the Inbox, reminder entry, or the Inbox itself; the intent is kept until the store is ready. Local notifications and relative dates are not implemented yet. Unit and UI tests cover these routes. The target iPhone interface is defined by 35 screenshots in the [reference catalog](ios-reference/README.md); visual polish and the remaining P0 features are still ahead.

## 1. Goal and scope

Build a native app for iPhone only (target OS iOS 18+) with the same task data and rules as Desktop, but with mobile navigation, quick entry and touch-friendly editing. iPad is not relevant and is out of the project's scope (`TARGETED_DEVICE_FAMILY = 1`). The first working release is fully standalone: tasks are stored on the device, and data is exchanged with Desktop by explicitly importing and exporting MLoCraft's own file. Once the local version is proven, add two-way offline synchronization through the home MacBook Air M1.

"The same functionality" means the same behavior of the domain model and the ability to read all Desktop data. On a small screen, complex features may open on separate screens instead of repeating the layout of the Desktop panels. Saving must never drop fields of a supported record that the mobile screen does not know about.

Out of scope for the current stage: automatic synchronization with MLO Cloud, import of the closed MLO format, calendar integrations and multi-user collaboration. None of them is needed to connect MLoCraft's own iOS client to MLoCraft Desktop.

## 2. Starting point and conclusions from the code

| Now | Consequence for the plan |
| --- | --- |
| `crates/mlocraft-core` holds the tree, contexts, dependencies, recurrence, view queries, invariant checks and versioned JSON (`FILE_VERSION = 1`). | iOS must call the shared rules; reimplementing them in Swift is risky. |
| Desktop is `egui` in `crates/mlocraft-desktop`; a separate `DesktopProfile` stores tabs, columns, theme and local settings. | The iOS interface is built separately. Desktop tabs and layout do not become a shared synchronized entity. |
| Data is saved as one whole `workspace.json` with a `.bak` next to it; nothing prevents two writers of the same file. | iOS needs a single owner of local storage. The file must not be synchronized through a shared folder or written by two clients at once. |
| `TaskId`, `ContextId`, `ViewId`, `FlagId` and the other IDs are local `u64`s; `Workspace` stores `next_*_id` counters. | Before two devices create objects independently, globally stable IDs and a migration of all internal references are needed. |
| `modified_at` is local time without a time zone; `stamp_modified` compares snapshots, and there is no operation log. | These stamps cannot serve as versions for resolving conflicts. Server revisions and explicit operations are needed. |
| The settings of views, dashboards, formatting and automations live in `Workspace`; some automation actions depend on the OS (`ExecuteCommand`, `OpenUrl`, sound). | Shared definitions are synchronized later together with tasks; running actions on iOS is limited to what the platform allows. |
| Core already has `parse_inline_task_tokens` for `@Context`, `due:YYYY-MM-DD`, `start:YYYY-MM-DD`, `!star`, importance/urgency and task type. The method can currently create a context while parsing, and it does not understand natural phrases, times or the reminder from the new screenshots. | The quick entry preview must parse the line without changing the active workspace; the task and new contexts may be created only after confirmation. The new grammar and time handling belong in core, not in Swift. |

The original documents are in a separate private working directory: `docs/TECHNICAL_SPECIFICATION.md`, `IMPLEMENTATION_STATUS.md`, `REFERENCE_FEATURES.md`; examples of mobile scenarios are in `mlo_pages/pages/`. The provided screenshots and their [per-screen catalog](ios-reference/README.md) are kept in the repository as the visual specification. The interface uses MLoCraft's own name, icons and data; the screenshots are not included in the app bundle.

## 3. Interface from the screenshots

### 3.1. Overall iPhone shell

The reference shows one workspace with a slide-out menu, a task tree and contextual actions. Replace the current `TabView` with this shell. At launch the screen opens the last selected view; by default, "All Tasks". The view's title is centered in the top bar, with the menu button on the left and the current view's action on the right. Below the title is a filter/search row. The white task list uses thin separators, indentation by tree level, branch expansion, a completion checkbox, and a flag and star on the right. The selected row has a light blue background. A creation/action bar is pinned to the bottom; its contents depend on the selection and mode, and the keyboard does not cover it. This can be seen in `IMG_0212`, `IMG_0213`, `IMG_0215`, `IMG_0218`, `IMG_0242`.

A dark side panel opens on the left: quick "Inbox", "Favorites", "Nearby" (only if a matching feature appears), a "Today" block, the "Structure", "Actions" and "Recent" groups, contexts and flags, and at the bottom adding to the Inbox and settings. Custom views are shown in the same hierarchy. Views that MLoCraft does not have do not become empty buttons. The visible counter comes from core. Editing which views are shown and their order is a separate mode, as in `IMG_0225`.

Important list states: the plain tree, an expanded branch, a selected task, inline entry of a new task with the keyboard, the properties bar of the selected row, the clipboard/operations bar and the expanded action grid. Tapping the title selects the row; a second tap or a separate command opens the view/editor; the checkbox completes the task, the arrow expands the branch, and the flag and star toggle separately. For VoiceOver, all of these actions are available as separate elements and row actions. Swipes and keyboard commands complement the visible buttons.

Visual guidelines: a light background for the list and forms, a light gray top bar, a dark menu, a green accent for active buttons and switches, thin gray separators, and a small system font with a distinct task title. Keep the list density, the relative sizes of the panels, the tree indentation and the placement of controls on iPhone. Take exact sizes and colors from the screenshots when implementing the design tokens; check them on the same screen size and separately with Dynamic Type. Do not copy another product's logo or image files from the screenshots into the app's resources.

### 3.2. Screens and transitions

| Scenario | References | Planned MLoCraft behavior |
| --- | --- | --- |
| Menu, views and tree | `0212`, `0213`, `0215`, `0225`, `0242` | Side navigation → selected view → tree; selecting a row opens the contextual bar; a separate mode changes the order/visibility of views. Search and filter are above the tree. |
| Quick entry and actions | `0213`, `0215`, `0218`, `0242` | A new task is created directly in the tree, under the selected parent or in the Inbox. The bar offers adding a sibling/child task, complete, go back, copy/cut/paste, move, delete, expand/collapse and multiple selection. Unavailable commands are visibly disabled. |
| Viewing and editing a task | `0214`, `0220`, `0221`, `0223`, `0224` | The view shows the action/project status, progress, creation/modification dates, the full path, moving and the system Share Sheet. The editor has the title and groups of properties; the note opens on a separate screen. Saving and canceling are explicit. |
| Task properties | `0216`, `0217`, `0219`, `0222` | Separate pickers for contexts and the flag, a calendar for start/due with a time setting, a reminder with quick intervals and an exact date. The chosen values are visible in the editor rows. Recurrence, dependencies, subtask sequencing and importance/urgency are added to the same structure as core gains the commands. |
| Settings and data | `0226`–`0231`, `0236`–`0241` | Grouped system forms: general options, list appearance, language, snooze duration, actions on postponing, export/backup, archive/trash, statistics, "Today" and counter settings. Show only settings that work; keep workspace data and local interface settings separate. |
| System features and synchronization | `0232`–`0235`, `quick-capture/01`–`04` | Icon menu → Home Screen Quick Actions leading to quick entry or the Inbox; a separate widget → WidgetKit; system Reminders are a separate integration after local notifications; the synchronization screen applies only to MLoCraft's own future server. |

The full catalog describing each file: [`ios-reference/README.md`](ios-reference/README.md). The screenshots are of an iPhone; adapt iPad as a permanently open side column of views, a central tree and a task inspector. Keep the same actions and field order. Check portrait and landscape orientation, the keyboard, drag-and-drop of branches and multiple selection.

### 3.3. Icon quick actions and the entry form

Four additional screenshots in [`ios-reference/quick-capture`](ios-reference/quick-capture) show a connected route:

1. Long-pressing the MLoCraft icon opens three actions: "Add to Inbox", "Add Reminder", "Open Inbox" (`01-icon-actions`). Register them as static Home Screen Quick Actions so that they are available before the first launch. The first two open one form with a different initial mode; the third opens the Inbox view directly. The route works both on a cold launch and when the app is already open. If the workspace is still loading, the intent is kept until the store is ready and performed once.
2. The form (`02-capture-form`) shows a title, Cancel/Save, a field focused immediately, and a "Parse and show task" button available when there is text. An empty line cannot be saved. The preview shows the final title, parent, contexts, start/due date, star, importance/urgency and reminder; the user can adjust the properties before saving.
3. The hint (`03-capture-syntax`) describes the supported commands. The first stage uses the tokens core already has; the next stage adds localized relative dates/times and a reminder phrase. Quoted text is kept literally. Ambiguous dates and unknown commands stay visible in the preview and must be corrected, instead of changing the task unnoticed.
4. The quick time bar (`04-reminder-presets`) shows the chosen date and time, removing each value, the presets "+1 day", "+1 week", "+1 hour", "+4 hours", "+5 minutes", "+10 minutes", the star and additional properties. The create button saves one task; the sequential-add mode clears the input and keeps the form open. For "Add Reminder" the time is required and must be in the future.

The preview runs on a copy of `Workspace` or through a side-effect-free DTO parser: the existing `parse_inline_task_tokens` can create contexts, so it must not be called on the active store before confirmation. Saving goes through one core command, validation and the sequential `WorkspaceStore`; after success the list, the counters and the local notification are updated. On an error the form and the text stay open. Times are interpreted in the device's current time zone, with the chosen date and time shown explicitly. The icon quick actions and WidgetKit share the route that opens the app but have different system implementations.

### 3.4. Coverage and priority

| Priority | Features | Interface criterion |
| --- | --- | --- |
| P0: first local release | Side menu; Inbox, All Tasks, projects, active actions, recent and saved views; tree, inline entry, search, selection, contextual bar; viewing and editing the title, note, dates, contexts, flag and star; completing, moving, trash; local saving and import/export. | The end-to-end scenarios `0212`–`0218`, `0220`, `0222`–`0224`, `0242` work without a network. Unimplemented properties do not look active. |
| P1: functional coverage of Desktop | Sequential/parallel projects, dependencies, recurrence, reminders and snooze, review, goals and priority, filters and the view editor, grouping/sorting, batch editing, templates, links between tasks, archive/restore, statistics and dashboards; in-app quick entry with a parse preview and time presets. | Properties and settings open in the order and hierarchy of `0219`–`0221`, `0225`–`0231`, `0238`–`0241`; the `quick-capture/02`–`04` form produces the same result as the manual editor; the data handling rules match Desktop. |
| P2: iOS integration | Local notifications, three Home Screen Quick Actions, a WidgetKit widget, App Intents, a Share Extension, universal links to a task; if separately decided, integration with iOS Reminders and profile protection. | Long-pressing the icon reproduces the `quick-capture/01`–`04` route on a cold and a warm launch; the separate widget and system screens match `0232`–`0234`, `0236`. |
| After the local release | Synchronization of tasks, contexts, flags, saved views, dashboards, formatting rules and automation definitions. | The status screen of MLoCraft's own Sync API uses the settings hierarchy of `0235`; local changes are available immediately. |

**Offline by default.** Creating, completing, searching, computing actions, reminders and viewing all local data work without a network. Synchronization status, errors and conflicts are shown separately and do not block input. View counters are computed locally through the shared core. `ExecuteCommand` cannot run on iOS; the other automations need a separate mapping to system actions. A rule's definition is saved without loss even when a particular action runs only on Desktop. The current model has no attachments: storing and transferring them will be a separate task after basic synchronization.

## 4. Architecture of the local app

1. **UI:** a separate Xcode project `ios/MLoCraft.xcodeproj`, SwiftUI, an iPhone screen (`TARGETED_DEVICE_FAMILY = 1`), RU/EN localization, Dynamic Type, VoiceOver, light/dark theme. The target system is iOS 18+ (iPad is out of the development scope).
2. **Shared core:** build `mlocraft-core` as a Rust static library for the device and the simulator and wrap it in a narrow C ABI/Swift adapter. Expose commands (`create`, `edit`, `move`, `complete`, `query`, `load`, `save`) and typed DTOs, not free mutation of `Workspace` from Swift. For quick entry, add a side-effect-free `parse/preview` and an atomic `create_from_preview` command. The caller passes the time and time zone. Rust resources are freed by explicit ABI functions.
3. **Local storage:** a separate workspace file in Application Support, saved through the existing validating `save_json`, with `.bak` loading checked without automatically overwriting a damaged main file. One sequential `WorkspaceStore` serializes all commands and writes. Several workspaces are opened as separate local documents, without shared access to one file.
4. **First transfer from Desktop:** import through Files with a prior check of the version and invariants, showing the number of tasks and warning about replacing or creating a copy; export of valid native JSON through the Share Sheet. Before importing, keep the source file and the current local snapshot. Check the Desktop → iOS → Desktop round trip on a copy, including fields that have no mobile editor yet.
5. **Reminders:** core determines dates and statuses; the iOS subsystem schedules and cancels local notifications after each confirmed edit or load. Notification permission is requested in the context of turning the feature on. When the time zone changes, scheduled notifications are recalculated; a task date without a time must not implicitly become a UTC instant.

SwiftUI handles presentation, navigation and platform features. The model, the computation of views, dependencies and recurrence, and validation stay in Rust. This makes it possible to check that Desktop and iOS give the same answers on one fixture.

## 5. iOS implementation stages

| Stage | Work | Done when |
| --- | --- | --- |
| I0. Contract and shell — started | Fix the field/screen matrix, the iPhone/iPad scenarios and the bridge DTOs; check the Rust build for iOS and launching the SwiftUI project. | The shell launches on the simulator, and a demo `workspace.json` is loaded and validated through the bridge. |
| I1. Local core and data — partly done | Sequential store, opening/saving, backup, explicit import/export, tests of an old file and a damaged file. | Nothing is lost after closing/relaunching; the source and `.bak` are not overwritten on an error; Desktop reads the export. |
| I2a. Visual iPhone shell | Replace the bottom `TabView` with a slide-out menu and a single view screen; implement the list with tree indentation, selection, a top filter, a bottom contextual bar, inline entry and an action grid. Set up shared colors, sizes and components. | On the same iPhone and with the same data, the states `0212`, `0213`, `0215`, `0218`, `0242` are recognizable side by side: the structure, row density, button placement and keyboard behavior match. |
| I2b. Main routes — partly done | Connect the menu to core queries; build the view/editor, note, contexts, flags, dates, search, moving and basic actions. Choosing/creating a context, the flag, the start date and moving are already available; full polish of the reference screens and scenarios remains. | US-01–06 and US-08 from the specification pass; the scenarios `0214`, `0216`, `0217`, `0220`, `0222`–`0224` can be completed on iPhone without a network; all operations persist after relaunch. |
| I3. Complex features and settings | Recurrence, dependencies, the view editor, reminders, review, templates, batch actions, archive/trash, statistics, list settings; adapting dashboards and automations. Add the in-app `quick-capture/02`–`04` form, a side-effect-free preview in core, and creation with relative dates and a reminder. | The same fixtures give the same tree, active actions, recurrence and filters on Desktop and iOS; all fields survive a round trip. The scenarios `0219`, `0221`, `0225`–`0231`, `0238`–`0241` are reachable through real functionality. The preview does not change the workspace; saving creates exactly one task and one notification. |
| I4. System integration and quality | Notifications, three Home Screen Quick Actions with cold/warm launch handling, App Intents, a Share Extension, a separate WidgetKit widget, VoiceOver/Dynamic Type, localization, performance on a large profile, testing on a real iPhone with iOS 18+. | `quick-capture/01` opens the right form/view without losing the intent; canceling creates nothing, and reopening does not duplicate the task. The main scenarios are available by touch and with VoiceOver; a notification opens the right task; the app withstands losing the network and being force-quit. The comparison with the references is done for regular and large text, light and dark theme. |

The I2/I3 order allows an early test build after I2b, but full functional coverage is judged by the P0/P1 matrix. Before closing each screen stage, take simulator screenshots with the demo fixture and compare them side by side with the matching reference: structure, alignment, contrast, spacing, the selected row's state, the keyboard appearing and the safe area. Record visual differences as tasks, and functional differences as separate scenarios. A public build additionally needs signing, a distribution method and a check on a real device.

## 6. Preparing the data for synchronization

Start this work after the local app is stable and before a second writing client is connected.

1. Add a stable UUID for the workspace and for all shared entities: tasks, contexts, flags, views, dashboards, rules. Perform a v1 → v2 migration that rewrites references and keeps the order of children/roots, links from notes and rules. Do not reuse the old `u64`s as network IDs. The migration runs on a copy and replaces the active document only after a successful check; exporting the old source stays available.
2. Make all changes through core commands/transactions. A command carries the operation UUID, the device UUID, the workspace UUID, the action type and the necessary data; applying it checks the invariants. Desktop, CLI and iOS use one contract. Separate the Desktop Undo history from the network log: undoing after a sync is a new inverse operation.
3. Keep the local queue of unacknowledged operations and the server cursor together with a consistent snapshot. A task edit and its entry in the queue are committed as one local transaction; after a crash there can be no new task without an outgoing operation, and no operation without its task. The implementation may use SQLite as the local log while keeping JSON as the export format.
4. Separate time fields by meaning: task dates stay calendar dates, reminder instants have explicit time zone/UTC semantics, and the version of a change is the server revision. The current `modified_at` remains an informational field, not a "last writer wins" rule.

## 7. Synchronization through the home MacBook Air M1

Taken as given from the infrastructure description: the MacBook Air M1 runs permanently, OrbStack/Docker, Caddy and Cloudflare Tunnel are already available, and there is a custom domain, a private Tailscale network and Kopia. **The Sync API is not deployed yet.** At first, one account with several devices belonging to it is enough; the server needs its own API and authorization without interactive Cloudflare Access.

### Deployment and data

- A separate Rust Sync API container that uses `mlocraft-core` to validate operations and the resulting state. This prevents the rules of the server and the clients from diverging. PostgreSQL in a separate container stores the account, devices, workspaces, operations, revisions and snapshots. For a first prototype SQLite is acceptable only after backups and concurrent requests have been checked; the main plan is PostgreSQL.
- A public HTTPS route (for example, `sync.example.com`) through the existing Tunnel and Caddy once authorization is set up; Tailscale remains the administration path. Limit request size, login rate and the number of devices, and log errors without task titles or notes.
- Native sign-in: initial device pairing through a one-time code/QR from a trusted Desktop or an owner panel, then a short-lived access token and a rotating refresh token. Secrets are kept in the Keychain on iOS and in the system's secure storage on Desktop. A lost device can be revoked. Choose the exact method of initial registration and recovery before implementing the server.
- In the first version the server stores task contents in plain form inside a protected container; transfer goes over HTTPS, and disks and backups are protected separately. If end-to-end encryption is required, the design must change before the Sync API starts: the server will not be able to validate task contents, and client-side key management will be needed. This is a separate product decision; the E2EE promise in the current README refers to plans, not to an existing feature.
- Kopia receives a consistent PostgreSQL snapshot (a dump or the database's backup mechanism) and the service configuration, not a copy of the live database directory. Periodically check restoring onto a clean instance. Start the first synchronization only after a verified backup and a test restore.

### Protocol and conflict model

1. The client sends a batch of operations with `operation_id`, `device_id`, `base_revision` and the schema number; resending is safe. In one transaction, the server checks permissions, applies the operations through core, assigns a monotonic revision and returns an acknowledgment or a structured conflict.
2. The client receives the changes after its last cursor, applies them locally in order and atomically saves the new cursor with the snapshot. If its cursor is too old, it loads a verified snapshot and reapplies its unacknowledged operations. Network retries and restarts do not duplicate the completion of a recurring task.
3. Edits to different fields of one task can be merged if they were made against the same base revision and do not break invariants. Concurrent edits to the same field return a conflict with both versions; the user chooses the value. Moving in the tree, deleting/restoring, changing dependencies and completing a recurring task are handled as atomic operations: the server creates no cycles, orphaned branches or duplicate occurrences. For an unresolved conflict, the local edit stays in the queue and is visible to the user.
4. Trash and permanent deletions are transferred as tombstone operations; the server keeps them until all active devices have acknowledged them or until a documented retention period ends. The archive is a separate object/operation with an integrity check; archiving must not turn into a silent deletion on another device.
5. Synchronized scope: tasks and recurrence history, the tree and order, contexts, flags, dependencies, saved views, dashboards, formatting rules and automation definitions. Local scope: the Desktop theme, layout and tabs, the current iOS screen and gestures, OS permissions, tokens, the notification cache. The run status of a platform-specific automation is not transferred as a task change without an explicit core command.
6. iOS synchronizes at launch, on returning to the app, after a saved edit and on a manual command. Background refresh is a way to speed up delivery, not a guarantee of exact timing: iOS itself schedules the task's launch and may delay it for hours. Without separate push infrastructure, a remote edit may appear only at the next opening or background launch.

Fix the minimal HTTP contract before writing code: device registration/refresh/revocation; the list of workspaces; uploading a verified snapshot; sending a batch of operations; receiving changes by cursor; the codes `401`, `409`, `410`, `413` with machine-readable errors. The request format must be versioned and have test fixtures for an old client.

## 8. Synchronization stages and acceptance

| Stage | Result | Check |
| --- | --- | --- |
| S0. Model and migration | UUIDs, commands, log, transactional local store, v1 → v2 migration. | An old file opens without loss; two offline clients create different IDs; references and order are kept. |
| S1. Server in a test environment | API, PostgreSQL, account, device pairing/revocation, snapshots, backups. | On test data, restoring from Kopia gives a readable database and the same cursor. |
| S2. Two clients | iOS and Desktop adapters, operation queue, pull/push, status screen. | Create on iPhone → see it on Desktop; change on Desktop → see it on iPhone; after the network drops, both sides converge. |
| S3. Conflicts and failures | Field and structure conflicts, tombstones, repeated requests, an old cursor, the server going down. | Offline edits are not lost; a conflict is explainable and resolvable; core invariants hold after any delivery order. |
| S4. Pilot on the home server | HTTPS domain, monitoring, access restriction, restore, client/server updates. | A check with a real iPhone outside the home network, Desktop and two client versions; a confirmed rollback procedure. |

Key S2–S3 tests: concurrent task creation; editing different fields and the same field; moving one branch from two devices; deleting a parent while a child is edited; a dependency cycle; completing a recurring task from two devices; a time zone change; resending after a network timeout; restoring the server from a backup; opening a file of an old version.

## 9. First development tasks

1. Finish the end-to-end test "SwiftUI → Rust core → local file → relaunch" on the iPhone and iPad simulators and fix the matrix of serialized `Workspace` fields.
2. Make a fixture for visual comparison: a nested project, several tasks, a selected row, a note, a context, a flag, dates, a star, a completed task and a saved view. Fix the sequence of transitions across `0212`–`0242`.
3. Do I2a: replace `TabView` with the side menu and a single tree, and implement the states of the row and the bottom bar. Take simulator screenshots next to `0212`, `0213`, `0215`, `0242`.
4. Do I2b: extend the Rust bridge commands for properties and moving, add the forms and the task view, and check the full Desktop ↔ iOS import/export round trip without losing fields.
5. Add the quick entry form, the side-effect-free preview, reminder presets and parsing tests for existing and new expressions. Check canceling, a failed save, repeated creation and a time zone change.
6. Connect the three icon actions and check cold/warm launch against `quick-capture/01`–`04`; then implement a separate WidgetKit widget. Show a working local build on a physical iPhone. Once the local UX is stable, start S0; then design and deploy S1–S4 on the home server.

## Platform references

- Apple: [Background Tasks](https://developer.apple.com/documentation/BackgroundTasks) and [limits on launching background tasks](https://developer.apple.com/documentation/backgroundtasks/starting-and-terminating-tasks-during-development).
- Apple: [local notifications](https://developer.apple.com/documentation/usernotifications/scheduling-a-notification-locally-from-your-app) and [App Intents for Shortcuts](https://developer.apple.com/documentation/appintents/creating-your-first-app-intent).
- Apple: [Home Screen Quick Actions](https://developer.apple.com/documentation/uikit/add-home-screen-quick-actions) and [WidgetKit interactivity](https://developer.apple.com/documentation/widgetkit/adding-interactivity-to-widgets-and-live-activities) are different mechanisms of system access to the app.
