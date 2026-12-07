# Handoff: creating tasks with plus at the Inbox level and quick entry with Enter

**Date:** October 22, 2026
**Branch:** `main`
**Directory:** the repository root
**Status:** implementation and checks are complete.

---

## 1. The problem (from the user's references)

The user pointed out two key differences from the original MyLifeOrganized (MLO iOS):

1. **Creating tasks at the level of the Inbox folder (root level tasks)**:
   - *MLO reference (picture 1)*: In the "All Tasks" view, tapping `+` in the bottom bar creates the new task at the root level, at the same height/level as the `<Inbox>` folder (as a sibling), not inside it.
   - *In our app (picture 2)*: When editing finished, the task "flew" into the `<Inbox>` folder, so the Inbox expanded and the tasks ended up inside it, indented.
2. **Entering a chain of tasks continuously with Enter (rapid entry)**:
   - *MLO reference*: After typing a task title and pressing `Enter` (Return), the task is created and input focus automatically moves to the next line for the second task; `Enter` again gives a third task, and so on. Pressing `Enter` on an empty title ends the entry.
   - *In our app*: Pressing `Enter` or `Save` saved one task and closed the creation row entirely.

---

## 2. What was done

### 2.1. Fixing the Inbox vs root level logic in the Rust bridge (`crates/mlocraft-ios-bridge`)
- **Removing the hard redirect to the Inbox**:
  `mlocraft_create` used to have this code:
  ```rust
  let parent = if parent == 0 && kind == TaskKind::Task {
      Some(ws.ensure_inbox())
  } else if parent == 0 {
      None
  } ...
  ```
  Because of this, any task with `parent == 0` was forced into `<Inbox>`, making it impossible to create root tasks (siblings of `<Inbox>`).
  Changed: `parent == 0` now means `None` (the root level of the tree, `ws.roots`). To add to the Inbox, the Inbox's explicit identifier is passed (`ws.ensure_inbox()` or `store.snapshot.inbox`).
- **Added the function `mlocraft_create_task`, which supports ordering (`after_id`) and returns the ID**:
  ```rust
  pub unsafe extern "C" fn mlocraft_create_task(
      handle: *mut Handle,
      parent: u64,
      kind: u32,
      title: *const c_char,
      after_id: u64,
      out_id: *mut u64,
      out_error: *mut *mut c_char,
  ) -> bool
  ```
  If `after_id > 0` is passed and it is not equal to `parent`, the new task is placed right after `after_id` through `ws.reorder_or_reparent_tasks(&[new_id], TaskId(after_id), DropPosition::After)`.
  It returns the created task's `out_id`.
- The old `mlocraft_create` function was kept for backward compatibility and calls `mlocraft_create_task(handle, parent, kind, title, 0, &mut out_id, out_error)`.
- The value `parent == UINT64_MAX` explicitly means creating inside the Inbox, even if the folder does not exist yet; `parent == 0` keeps meaning the root.
- Added the Rust test `test_create_task_root_and_sibling_ordering` (it checks the root level without landing in the Inbox, and that the sequential order through `after_id` is correct). All 13 unit tests of `crates/mlocraft-ios-bridge` pass (`cargo test -p mlocraft-ios-bridge`).

### 2.2. Updating the C header and the Swift store
- **`ios/MLoCraft/Bridge.h`**:
  - Declared `mlocraft_create_task`.
- **`ios/MLoCraft/WorkspaceStore.swift`**:
  - Added the method:
    ```swift
    @discardableResult
    func createTask(title: String, kind: TaskKind = .task, parent: UInt64? = nil, afterID: UInt64? = nil) -> UInt64?
    ```
  - Kept the method `create(title: String, kind: TaskKind = .task, parent: UInt64 = 0) -> Bool` for compatibility.

### 2.3. Implementing continuous task entry with Enter (`ios/MLoCraft/ContentView.swift`)
- **Handling `Enter` in the task creation row (`inlineTaskRow`)**:
  - `TextField("New task")` has `.submitLabel(.return)` and `.onSubmit { submitInlineTask() }`.
  - The "Save" button calls `saveInlineTask()`, which saves the current task and closes the entry (without breaking the existing UI tests that rely on `saveInlineTask`).
- **The `submitInlineTask()` method**:
  - If the title is not empty:
    1. Creates the task through `store.createTask(title: title, parent: inlineParent, afterID: inlineAfterID)`.
    2. Clears the input row: `inlineTitle = ""`.
    3. Updates `inlineAfterID = newID` (so the next row goes right after the one just created).
    4. Keeps `inlineAdding = true` and, asynchronously through `Task { inlineFocused = true }`, keeps keyboard focus on the new input field.
  - If the title is empty (the user pressed Enter on an empty field):
    - Ends the creation: `inlineAdding = false`, `inlineFocused = false`, `inlineAfterID = nil`.
- **Hierarchy and indentation**:
  - Calculating the `depth` indentation in `ForEach(rows)`:
    - For creating a subtask (`[++]`): `depth = inlineParent == row.id ? row.depth + 1 : row.depth`.
    - For a sibling task (`[+]`): `depth = row.depth`.

---

## 3. Check results

- The old unit tests were adapted to creating root tasks and to checking only visible tasks after deletion.
- On an empty workspace, the first addition from the Inbox creates the task inside the Inbox; adding from All Tasks creates the task next to the Inbox.
- Fixed the editor fields missing from the Rust command and the snapshot: the task type, text tags and the time estimate.
- Pasting a copy of a task under the selected task or after it is atomic, with one Undo step.
- Rust: `cargo test --locked -p mlocraft-core`, 84 tests; `cargo test --locked -p mlocraft-ios-bridge`, 13 tests.
- iOS Simulator (iPhone 17 Pro, iOS 26.0): `MLoCraftTests`, 25 tests; the full `MLoCraftUITests` suite, 12 tests. The scenarios of creating in the Inbox and continuous entry with Enter passed.

---

## 4. Main files touched

- `crates/mlocraft-core/src/lib.rs`
- `crates/mlocraft-ios-bridge/src/lib.rs`
- `ios/MLoCraft/Bridge.h`
- `ios/MLoCraft/WorkspaceStore.swift`
- `ios/MLoCraft/ContentView.swift`
- `ios/MLoCraft/Models.swift`
- `ios/MLoCraftTests/WorkspaceSnapshotTests.swift`
- `ios/MLoCraftUITests/MLoCraftUITests.swift`
- `HANDOFF_INLINE_TASK_CREATION.md` (this file)
