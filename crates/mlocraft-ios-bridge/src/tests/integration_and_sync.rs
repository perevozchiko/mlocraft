use super::*;

#[test]
fn desktop_ios_fixture_round_trip_preserves_desktop_metadata() {
    let fixture_source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../ios/Fixtures/demo-workspace.fixture.json");
    assert!(fixture_source.exists(), "fixture file must exist");

    let temp_dir = std::env::temp_dir();
    let path = temp_dir.join(format!(
        "mlocraft-desktop-ios-fixture-{}.json",
        std::process::id()
    ));
    std::fs::copy(&fixture_source, &path).unwrap();

    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let mut err = std::ptr::null_mut();

    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());

        // 1. Initial snapshot checks
        let snap_ptr = mlocraft_snapshot(handle, 2026, 10, 21, &mut err);
        assert!(!snap_ptr.is_null());
        let snap_str = CStr::from_ptr(snap_ptr).to_str().unwrap();
        let snap_val: serde_json::Value = serde_json::from_str(snap_str).unwrap();
        mlocraft_string_free(snap_ptr);

        assert_eq!(snap_val["tasks"].as_array().unwrap().len(), 2);
        assert_eq!(snap_val["inbox"], 1);

        // 2. Perform iOS edits: edit task 2, add task 3, add a saved view
        let update_json = CString::new(
            r#"{
                "title": "Mobile demo task updated on iOS",
                "notes": "Updated notes with Unicode 🚀",
                "start": "2026-10-21",
                "due": "2026-10-25",
                "contexts": [],
                "flag": null,
                "importance": 90,
                "urgency": 80,
                "starred": true,
                "effort_points": 7,
                "recurrence": {
                    "frequency": "daily",
                    "every": 3,
                    "end_type": "none"
                }
            }"#,
        )
        .unwrap();

        assert!(mlocraft_update_task(
            handle,
            2,
            update_json.as_ptr(),
            &mut err
        ));

        // Create a new task under inbox (task 1)
        let new_title = CString::new("Created on mobile").unwrap();
        assert!(mlocraft_create(handle, 1, 0, new_title.as_ptr(), &mut err));

        // Save a view
        let view_json = CString::new(
            r#"{
                "name": "Focus Actions",
                "only_next_actions": true,
                "group": "Focus"
            }"#,
        )
        .unwrap();
        let mut view_id: u64 = 0;
        assert!(mlocraft_save_view(
            handle,
            view_json.as_ptr(),
            &mut view_id,
            &mut err
        ));
        assert!(view_id > 0);

        mlocraft_close(handle);
    }

    // 3. Load with core Workspace::load_json (desktop loader) and verify preservation of Desktop structures
    let loaded = Workspace::load_json(&path).unwrap();

    // Check edited and created tasks
    let task2 = &loaded.tasks[&TaskId(2)];
    assert_eq!(task2.title, "Mobile demo task updated on iOS");
    assert_eq!(task2.notes, "Updated notes with Unicode 🚀");
    assert_eq!(task2.importance, 90);
    assert_eq!(task2.urgency, 80);
    assert!(task2.starred);
    assert_eq!(task2.effort_points, Some(7));
    assert!(task2.recurrence.is_some());
    assert_eq!(
        task2.dates.start,
        Some(NaiveDate::from_ymd_opt(2026, 10, 21).unwrap())
    );
    assert_eq!(
        task2.dates.due,
        Some(NaiveDate::from_ymd_opt(2026, 10, 25).unwrap())
    );

    let task3 = &loaded.tasks[&TaskId(3)];
    assert_eq!(task3.title, "Created on mobile");
    assert_eq!(task3.parent, Some(TaskId(1)));

    // Verify Desktop-only metadata is 100% intact
    // Dashboards
    assert_eq!(loaded.dashboards.len(), 3);
    assert!(loaded
        .dashboards
        .values()
        .any(|d| d.name == "Daily Overview" && d.columns == 2 && d.panes.len() == 2));
    assert!(loaded
        .dashboards
        .values()
        .any(|d| d.name == "Kanban Board" && d.columns == 3 && d.panes.len() == 3));
    assert!(loaded
        .dashboards
        .values()
        .any(|d| d.name == "Eisenhower Matrix" && d.columns == 2 && d.panes.len() == 2));

    // Automations
    assert_eq!(loaded.automations.len(), 2);
    assert!(loaded
        .automations
        .values()
        .any(|a| a.name == "Celebrate Project Completion" && a.actions.len() == 2));
    assert!(loaded
        .automations
        .values()
        .any(|a| a.name == "Notify on Task Review" && a.actions.len() == 2));

    // Formatting rules
    assert_eq!(loaded.formatting_rules.len(), 4);
    assert_eq!(loaded.formatting_rules[0].name, "Overdue Tasks");
    assert_eq!(loaded.formatting_rules[1].name, "Due Today");
    assert_eq!(loaded.formatting_rules[2].name, "Starred Tasks");
    assert_eq!(loaded.formatting_rules[3].name, "Completed Tasks");
    assert!(loaded.formatting_rules[0].style.bold);
    assert_eq!(
        loaded.formatting_rules[0].style.color_rgb,
        Some([239, 68, 68])
    );

    // Saved views
    assert_eq!(loaded.views.len(), 1);
    let view = loaded.views.values().next().unwrap();
    assert_eq!(view.name, "Focus Actions");
    assert_eq!(view.group.as_deref(), Some("Focus"));
    assert!(view.filter.only_next_actions);

    // Check persisted raw JSON file preserves schema version and next counters
    let raw: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(raw["format"], "mlocraft-workspace");
    assert_eq!(raw["version"], mlocraft_core::FILE_VERSION);
    assert_eq!(raw["workspace"]["inbox"], 1);
    assert_eq!(raw["workspace"]["next_dashboard_id"], 4);
    assert_eq!(raw["workspace"]["next_automation_id"], 3);
    assert_eq!(raw["workspace"]["next_formatting_rule_id"], 5);

    // Clean up
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn sync_c_abi_lifecycle_round_trip() {
    let temp_dir = std::env::temp_dir();
    let path_a = temp_dir.join(format!("mlocraft-sync-abi-a-{}.json", std::process::id()));
    let path_b = temp_dir.join(format!("mlocraft-sync-abi-b-{}.json", std::process::id()));
    let cpath_a = CString::new(path_a.to_str().unwrap()).unwrap();
    let cpath_b = CString::new(path_b.to_str().unwrap()).unwrap();
    let mut err = std::ptr::null_mut();

    unsafe {
        // 1. Open Device A
        let handle_a = mlocraft_open(cpath_a.as_ptr(), &mut err);
        assert!(!handle_a.is_null());

        // Check sync info
        let info_ptr = mlocraft_sync_info(handle_a, &mut err);
        assert!(!info_ptr.is_null());
        let info_str = CStr::from_ptr(info_ptr).to_str().unwrap();
        let info_val: serde_json::Value = serde_json::from_str(info_str).unwrap();
        mlocraft_string_free(info_ptr);
        assert_eq!(info_val["server_cursor"], 0);
        assert_eq!(info_val["pending_operations_count"], 0);

        // Create a task on Device A
        let title = CString::new("Local sync task").unwrap();
        assert!(mlocraft_create(handle_a, 0, 0, title.as_ptr(), &mut err));

        // Check pending operations: the Inbox folder and the root task
        let pending_ptr = mlocraft_pending_operations(handle_a, &mut err);
        assert!(!pending_ptr.is_null());
        let pending_str = CStr::from_ptr(pending_ptr).to_str().unwrap();
        let pending_ops: Vec<OperationRecord> = serde_json::from_str(pending_str).unwrap();
        mlocraft_string_free(pending_ptr);
        assert_eq!(pending_ops.len(), 2);

        let op_ids: Vec<Uuid> = pending_ops.iter().map(|o| o.op_id).collect();

        // Acknowledge operations on Device A as if pushed to server
        let ack_json = CString::new(serde_json::to_string(&op_ids).unwrap()).unwrap();
        assert!(mlocraft_acknowledge_operations(
            handle_a,
            ack_json.as_ptr(),
            2,
            &mut err
        ));

        // Verify pending operations is now empty and cursor is 2
        let pending2_ptr = mlocraft_pending_operations(handle_a, &mut err);
        let pending2_ops: Vec<OperationRecord> =
            serde_json::from_str(CStr::from_ptr(pending2_ptr).to_str().unwrap()).unwrap();
        mlocraft_string_free(pending2_ptr);
        assert!(pending2_ops.is_empty());

        // 2. Open Device B
        let handle_b = mlocraft_open(cpath_b.as_ptr(), &mut err);
        assert!(!handle_b.is_null());

        // Apply the operation from Device A to Device B
        let ops_to_apply = CString::new(serde_json::to_string(&pending_ops).unwrap()).unwrap();
        let mut skipped = u64::MAX;
        assert!(mlocraft_apply_remote_operations(
            handle_b,
            ops_to_apply.as_ptr(),
            2,
            true,
            &mut skipped,
            &mut err
        ));
        assert_eq!(skipped, 0);

        // Verify Device B now has the task in snapshot
        let snap_ptr = mlocraft_snapshot(handle_b, 2026, 10, 21, &mut err);
        assert!(!snap_ptr.is_null());
        let snap_str = CStr::from_ptr(snap_ptr).to_str().unwrap();
        let snap_val: serde_json::Value = serde_json::from_str(snap_str).unwrap();
        mlocraft_string_free(snap_ptr);
        let tasks = snap_val["tasks"].as_array().unwrap();
        assert!(tasks.iter().any(|t| t["title"] == "Local sync task"));

        // Remote op on Device B must NOT be recorded as pending
        let pending_b_ptr = mlocraft_pending_operations(handle_b, &mut err);
        let pending_b_ops: Vec<OperationRecord> =
            serde_json::from_str(CStr::from_ptr(pending_b_ptr).to_str().unwrap()).unwrap();
        mlocraft_string_free(pending_b_ptr);
        assert!(pending_b_ops.is_empty());

        // Test export and replace snapshot
        let export_ptr = mlocraft_export_snapshot(handle_a, &mut err);
        assert!(!export_ptr.is_null());
        let export_str = CStr::from_ptr(export_ptr).to_str().unwrap().to_owned();
        mlocraft_string_free(export_ptr);

        let c_export = CString::new(export_str).unwrap();
        assert!(mlocraft_replace_snapshot(
            handle_b,
            c_export.as_ptr(),
            2,
            &mut err
        ));

        mlocraft_close(handle_a);
        mlocraft_close(handle_b);
    }

    let _ = std::fs::remove_file(&path_a);
    let _ = std::fs::remove_file(format!("{}.bak", path_a.display()));
    let _ = std::fs::remove_file(&path_b);
    let _ = std::fs::remove_file(format!("{}.bak", path_b.display()));
}

#[test]
fn undo_and_redo_emit_replayable_sync_operations() {
    let path = std::env::temp_dir().join(format!("mlocraft-undo-sync-{}.json", Uuid::new_v4()));
    let initial = Workspace::new();
    let mut handle = Handle {
        path: path.clone(),
        workspace: initial.clone(),
        history: UndoHistory::default(),
    };
    commit(&mut handle, |workspace| {
        let inbox = workspace.ensure_inbox();
        workspace
            .create_task(Some(inbox), TaskKind::Task, "Undo me")
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
    .unwrap();
    assert_eq!(handle.workspace.inbox_tasks().len(), 1);

    travel_history(&mut handle, false).unwrap();
    assert!(handle.workspace.inbox_id().is_some());
    assert!(handle.workspace.inbox_tasks().is_empty());
    let mut replica = initial;
    for operation in handle.workspace.pending_operations() {
        replica.apply_remote_operation(operation).unwrap();
    }
    assert!(replica.inbox_id().is_some());
    assert!(replica.inbox_tasks().is_empty());

    travel_history(&mut handle, true).unwrap();
    assert_eq!(handle.workspace.inbox_tasks().len(), 1);
    for operation in handle.workspace.pending_operations() {
        replica.apply_remote_operation(operation).unwrap();
    }
    assert_eq!(replica.inbox_tasks().len(), 1);
    replica.validate().unwrap();

    let task = handle.workspace.inbox_tasks()[0];
    commit(&mut handle, |workspace| {
        workspace
            .trash_task(task, NaiveDate::from_ymd_opt(2026, 10, 21).unwrap())
            .map_err(|error| error.to_string())
    })
    .unwrap();
    assert!(handle.workspace.inbox_tasks().is_empty());
    travel_history(&mut handle, false).unwrap();
    assert_eq!(handle.workspace.inbox_tasks().len(), 1);

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn test_create_task_root_and_sibling_ordering() {
    let path = std::env::temp_dir().join(format!("mlocraft-ios-create-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let inbox = workspace.ensure_inbox();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    unsafe {
        let mut id_a: u64 = 0;
        let mut id_b: u64 = 0;
        let mut id_c: u64 = 0;
        let title_a = CString::new("Task 1").unwrap();
        let title_b = CString::new("Task 2").unwrap();
        let title_c = CString::new("Task 3").unwrap();

        // Create Task 1 at root level (parent = 0)
        assert!(mlocraft_create_task(
            &mut handle,
            0,
            0,
            title_a.as_ptr(),
            0,
            &mut id_a,
            &mut error
        ));
        assert_ne!(id_a, 0);
        assert_eq!(handle.workspace.tasks[&TaskId(id_a)].parent, None);
        assert!(handle.workspace.inbox_tasks().is_empty());
        assert_eq!(handle.workspace.roots, vec![inbox, TaskId(id_a)]);

        // Create Task 2 at root level after Task 1
        assert!(mlocraft_create_task(
            &mut handle,
            0,
            0,
            title_b.as_ptr(),
            id_a,
            &mut id_b,
            &mut error
        ));
        assert_ne!(id_b, 0);
        assert_eq!(
            handle.workspace.roots,
            vec![inbox, TaskId(id_a), TaskId(id_b)]
        );

        // Create Task 3 at root level after Task 1 (insert between Task 1 and Task 2)
        assert!(mlocraft_create_task(
            &mut handle,
            0,
            0,
            title_c.as_ptr(),
            id_a,
            &mut id_c,
            &mut error
        ));
        assert_ne!(id_c, 0);
        assert_eq!(
            handle.workspace.roots,
            vec![inbox, TaskId(id_a), TaskId(id_c), TaskId(id_b)]
        );

        // Create subtask under Task 1
        let title_sub = CString::new("Subtask 1").unwrap();
        let mut id_sub: u64 = 0;
        assert!(mlocraft_create_task(
            &mut handle,
            id_a,
            0,
            title_sub.as_ptr(),
            id_a,
            &mut id_sub,
            &mut error
        ));
        assert_ne!(id_sub, 0);
        assert_eq!(
            handle.workspace.tasks[&TaskId(id_sub)].parent,
            Some(TaskId(id_a))
        );
        assert_eq!(
            handle.workspace.tasks[&TaskId(id_a)].children,
            vec![TaskId(id_sub)]
        );

        let inbox_title = CString::new("Inbox entry").unwrap();
        let mut inbox_entry_id = 0;
        assert!(mlocraft_create_task(
            &mut handle,
            u64::MAX,
            0,
            inbox_title.as_ptr(),
            0,
            &mut inbox_entry_id,
            &mut error
        ));
        assert_eq!(
            handle.workspace.tasks[&TaskId(inbox_entry_id)].parent,
            Some(inbox)
        );
        assert_eq!(handle.workspace.inbox_tasks(), vec![TaskId(inbox_entry_id)]);

        let roots_before = handle.workspace.roots.clone();
        let mut rejected_id = 0;
        let rejected_title = CString::new("Should not be created").unwrap();
        assert!(!mlocraft_create_task(
            &mut handle,
            0,
            0,
            rejected_title.as_ptr(),
            id_sub,
            &mut rejected_id,
            &mut error
        ));
        assert_eq!(rejected_id, 0);
        assert_eq!(handle.workspace.roots, roots_before);
        assert!(!handle
            .workspace
            .tasks
            .values()
            .any(|task| task.title == "Should not be created"));
        mlocraft_string_free(error);

        let task_count_before = handle.workspace.tasks.len();
        let mut rejected_duplicate = 0;
        let mut duplicate_error = std::ptr::null_mut();
        assert!(!mlocraft_duplicate_task_at(
            &mut handle,
            id_a,
            u64::MAX - 1,
            false,
            &mut rejected_duplicate,
            &mut duplicate_error
        ));
        assert_eq!(rejected_duplicate, 0);
        assert_eq!(handle.workspace.tasks.len(), task_count_before);
        mlocraft_string_free(duplicate_error);
    }

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn a_pulled_operation_that_cannot_apply_is_skipped_and_the_cursor_advances() {
    let path = std::env::temp_dir().join(format!("mlocraft-skip-pulled-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    workspace.ensure_inbox();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };

    let remote_device = Uuid::new_v4();
    let created = Uuid::new_v4();
    let page = vec![
        // Another Inbox identity: this workspace cannot apply it.
        OperationRecord {
            op_id: Uuid::new_v4(),
            device_id: remote_device,
            timestamp: chrono::Utc::now().naive_utc(),
            lamport_clock: 1,
            command: mlocraft_core::WorkspaceCommand::EnsureInbox {
                task_uuid: Uuid::new_v4(),
            },
        },
        OperationRecord {
            op_id: Uuid::new_v4(),
            device_id: remote_device,
            timestamp: chrono::Utc::now().naive_utc(),
            lamport_clock: 2,
            command: mlocraft_core::WorkspaceCommand::CreateTask {
                task_uuid: created,
                parent_uuid: None,
                kind: TaskKind::Task,
                title: "Pulled after the bad one".into(),
                initial_dates: None,
                contexts: Vec::new(),
                flag_uuid: None,
            },
        },
    ];
    let json = CString::new(serde_json::to_string(&page).unwrap()).unwrap();
    let mut skipped = 0;
    let mut err = std::ptr::null_mut();
    let ok = unsafe {
        mlocraft_apply_remote_operations(
            &mut handle,
            json.as_ptr(),
            7,
            false,
            &mut skipped,
            &mut err,
        )
    };
    assert!(ok, "the page must apply even with a failing operation");
    assert!(err.is_null());
    assert_eq!(skipped, 1);
    assert_eq!(handle.workspace.server_cursor(), 7);
    assert!(handle.workspace.task_id_by_uuid(created).is_some());

    let reopened = Workspace::load_json(&path).unwrap();
    assert_eq!(reopened.server_cursor(), 7);
    assert!(reopened.task_id_by_uuid(created).is_some());

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn the_last_pulled_page_forgets_ids_no_pull_can_return() {
    let path = std::env::temp_dir().join(format!("mlocraft-forget-ids-{}.json", Uuid::new_v4()));
    let create = |title: &str| mlocraft_core::WorkspaceCommand::CreateTask {
        task_uuid: Uuid::new_v4(),
        parent_uuid: None,
        kind: TaskKind::Task,
        title: title.into(),
        initial_dates: None,
        contexts: Vec::new(),
        flag_uuid: None,
    };
    let mut workspace = Workspace::new();
    let queued = workspace.apply_command(create("Queued")).unwrap();
    // An ID an earlier version kept after pulling it.
    workspace
        .sync_state
        .applied_operation_ids
        .insert(Uuid::new_v4());
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut remote = Workspace::new();
    let mut apply = |cursor: u64, pull_complete: bool| {
        let page = vec![remote.apply_command(create("Remote")).unwrap()];
        let json = CString::new(serde_json::to_string(&page).unwrap()).unwrap();
        let mut skipped = 0;
        let mut err = std::ptr::null_mut();
        assert!(unsafe {
            mlocraft_apply_remote_operations(
                &mut handle,
                json.as_ptr(),
                cursor,
                pull_complete,
                &mut skipped,
                &mut err,
            )
        });
        handle.workspace.sync_state.applied_operation_ids.len()
    };

    assert_eq!(apply(1, false), 3, "a page with more to come keeps the IDs");
    assert_eq!(apply(2, true), 1);
    assert!(handle.workspace.is_operation_applied(&queued.op_id));
    let reopened = Workspace::load_json(&path).unwrap();
    assert_eq!(reopened.sync_state.applied_operation_ids.len(), 1);
    assert_eq!(reopened.pending_operations().len(), 1);

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn queued_changes_are_described_for_the_user() {
    let mut workspace = Workspace::new();
    let kept = workspace.create_task(None, TaskKind::Task, "Kept").unwrap();
    let gone = workspace.create_task(None, TaskKind::Task, "Gone").unwrap();
    let before = workspace.clone();
    workspace.remove_task(gone).unwrap();
    workspace.set_starred(kept, true).unwrap();
    let home = workspace.create_context("Home").unwrap();
    workspace.add_dashboard("Board", 2, Vec::new()).unwrap();
    workspace.record_diff_operations(&before);
    workspace.rename_context(home, "House").unwrap();
    let handle = Handle {
        path: PathBuf::new(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let changes: Vec<serde_json::Value> = unsafe {
        let json = mlocraft_pending_changes(&handle, &mut error);
        assert!(!json.is_null());
        let value = serde_json::from_str(CStr::from_ptr(json).to_str().unwrap()).unwrap();
        mlocraft_string_free(json);
        value
    };
    let described: Vec<_> = changes
        .iter()
        .map(|change| (&change["action"], &change["subject"], &change["title"]))
        .map(|(action, subject, title)| format!("{action} {subject} {title}").replace('"', ""))
        .collect();
    assert_eq!(
        described,
        [
            // The name the context has now.
            "create context House",
            "edit task Kept",
            "delete task null",
            "create dashboard Board",
        ]
    );
    let queued = handle.workspace.pending_operations();
    assert_eq!(changes[0]["op_id"], queued[0].op_id.to_string());
}
