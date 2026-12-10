use super::*;

#[test]
fn project_conversion_applies_order_after_kind_and_preserves_edits() {
    let path = std::env::temp_dir().join(format!("mlocraft-project-kind-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Convert")
        .unwrap();
    workspace.set_text_tags(id, vec!["keep".into()]).unwrap();
    workspace.set_starred(id, true).unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let base = serde_json::json!({"title":"Convert", "notes":"keep notes", "start":null, "due":null, "contexts":[], "flag":null});
    let mut error = std::ptr::null_mut();
    for (kind, mode, expected_mode) in [
        (TaskKind::Project, "sequential", ProjectMode::Sequential),
        (TaskKind::Project, "parallel", ProjectMode::Parallel),
        (TaskKind::Folder, "sequential", ProjectMode::Parallel),
        (TaskKind::Project, "sequential", ProjectMode::Sequential),
        (TaskKind::Task, "parallel", ProjectMode::Sequential),
        (TaskKind::Project, "parallel", ProjectMode::Parallel),
    ] {
        let mut edit = base.clone();
        edit["kind"] = serde_json::to_value(kind).unwrap();
        edit["project_mode"] = serde_json::json!(mode);
        let json = CString::new(edit.to_string()).unwrap();
        assert!(unsafe { mlocraft_update_task(&mut handle, id.0, json.as_ptr(), &mut error) });
        // An unrelated edit must preserve even an empty project's explicit type.
        let unrelated = CString::new(base.to_string()).unwrap();
        assert!(unsafe { mlocraft_update_task(&mut handle, id.0, unrelated.as_ptr(), &mut error) });
        let saved = Workspace::load_json(&path).unwrap();
        let task = &saved.tasks[&id];
        assert_eq!(task.kind, kind);
        assert_eq!(task.project_mode, expected_mode);
        assert_eq!(task.notes, "keep notes");
        assert_eq!(task.text_tags, vec!["keep"]);
        assert!(task.starred);
        assert!(error.is_null());
    }

    let child = handle
        .workspace
        .create_task(Some(id), TaskKind::Task, "Child")
        .unwrap();
    handle.workspace.save_json(&path).unwrap();
    let before = std::fs::read(&path).unwrap();
    let mut invalid = base;
    invalid["kind"] = serde_json::json!("task");
    invalid["notes"] = serde_json::json!("must roll back");
    invalid["project_mode"] = serde_json::json!("sequential");
    let json = CString::new(invalid.to_string()).unwrap();
    assert!(!unsafe { mlocraft_update_task(&mut handle, id.0, json.as_ptr(), &mut error) });
    assert_eq!(handle.workspace.tasks[&id].kind, TaskKind::Project);
    assert_eq!(
        handle.workspace.tasks[&id].project_mode,
        ProjectMode::Parallel
    );
    assert_eq!(handle.workspace.tasks[&id].notes, "keep notes");
    assert_eq!(handle.workspace.tasks[&id].children, vec![child]);
    assert_eq!(std::fs::read(&path).unwrap(), before);
    unsafe { mlocraft_string_free(error) };
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn trash_many_is_atomic_and_one_undo_step() {
    let path = std::env::temp_dir().join(format!("mlocraft-batch-trash-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let inbox = workspace.ensure_inbox();
    let first = workspace
        .create_task(Some(inbox), TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(Some(inbox), TaskKind::Task, "Second")
        .unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let ids = [first.0, second.0];
    unsafe {
        assert!(!mlocraft_can_undo(&handle));
        assert!(!mlocraft_can_redo(&handle));
        assert!(mlocraft_trash_many(
            &mut handle,
            ids.as_ptr(),
            ids.len(),
            2026,
            10,
            22,
            &mut error
        ));
        assert!(handle.workspace.inbox_tasks().is_empty());
        assert!(mlocraft_can_undo(&handle));
        assert!(!mlocraft_can_redo(&handle));
        assert!(mlocraft_undo(&mut handle, &mut error));
        assert_eq!(handle.workspace.inbox_tasks(), ids.map(TaskId));
        assert!(mlocraft_can_redo(&handle));
        assert!(mlocraft_redo(&mut handle, &mut error));
        assert!(handle.workspace.inbox_tasks().is_empty());
        assert!(mlocraft_can_undo(&handle));
        assert!(mlocraft_undo(&mut handle, &mut error));

        let invalid = [first.0, u64::MAX];
        assert!(!mlocraft_trash_many(
            &mut handle,
            invalid.as_ptr(),
            invalid.len(),
            2026,
            10,
            22,
            &mut error
        ));
        assert_eq!(handle.workspace.inbox_tasks(), ids.map(TaskId));
        mlocraft_string_free(error);
    }
    assert_eq!(
        Workspace::load_json(&path).unwrap().inbox_tasks(),
        ids.map(TaskId)
    );
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn exposes_new_context_and_flags_to_the_mobile_snapshot() {
    let path =
        std::env::temp_dir().join(format!("mlocraft-ios-pickers-{}.json", std::process::id()));
    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let name = CString::new("Office").unwrap();
    let mut err = std::ptr::null_mut();
    let mut context_id = 0;
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());
        assert!(mlocraft_create_context(
            handle,
            name.as_ptr(),
            &mut context_id,
            &mut err
        ));
        assert!(mlocraft_add_default_flags(handle, &mut err));
        let snapshot = mlocraft_snapshot(handle, 2026, 10, 21, &mut err);
        assert!(!snapshot.is_null());
        let json: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(snapshot).to_str().unwrap()).unwrap();
        assert_eq!(json["contexts"][0]["id"], context_id);
        assert_eq!(json["contexts"][0]["name"], "Office");
        assert_eq!(json["flags"].as_array().unwrap().len(), 7);
        mlocraft_string_free(snapshot);
        mlocraft_close(handle);
    }
    let loaded = Workspace::load_json(&path).unwrap();
    assert_eq!(loaded.contexts[&ContextId(context_id)].name, "Office");
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn updates_mobile_fields_atomically_and_moves_a_branch() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-ios-task-update-{}.json",
        std::process::id()
    ));
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let task = workspace
        .create_task(None, TaskKind::Task, "Original")
        .unwrap();
    let sibling = workspace
        .create_task(Some(project), TaskKind::Task, "Sibling")
        .unwrap();
    workspace.tasks.get_mut(&task).unwrap().importance = 77;
    let context = workspace.create_context("Office").unwrap();
    let flag = workspace
        .create_flag("Blue", mlocraft_core::FlagColor::Blue)
        .unwrap();
    workspace.save_json(&path).unwrap();

    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let edit = CString::new(format!(
            r#"{{"title":"Changed","notes":"Mobile note","start":"2026-10-20","due":"2026-10-22","contexts":[{}],"flag":{},"goal":"week","hide_in_actions":true}}"#,
            context.0, flag.0
        ))
        .unwrap();
    let invalid = CString::new(format!(
            r#"{{"title":"Should not persist","notes":"","start":"2026-10-23","due":"2026-10-22","contexts":[{}],"flag":{}}}"#,
            context.0, flag.0
        ))
        .unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());
        assert!(mlocraft_update_task(
            handle,
            task.0,
            edit.as_ptr(),
            &mut err
        ));
        assert!(!mlocraft_update_task(
            handle,
            task.0,
            invalid.as_ptr(),
            &mut err
        ));
        mlocraft_string_free(err);
        err = std::ptr::null_mut();
        assert!(mlocraft_move_task(handle, task.0, project.0, &mut err));
        assert!(mlocraft_reorder_task(
            handle, task.0, sibling.0, true, &mut err
        ));
        assert!(!mlocraft_move_task(handle, project.0, task.0, &mut err));
        mlocraft_string_free(err);
        mlocraft_close(handle);
    }
    let loaded = Workspace::load_json(&path).unwrap();
    let saved = &loaded.tasks[&task];
    assert_eq!(saved.title, "Changed");
    assert_eq!(saved.notes, "Mobile note");
    assert_eq!(saved.dates.start, NaiveDate::from_ymd_opt(2026, 10, 20));
    assert_eq!(saved.dates.due, NaiveDate::from_ymd_opt(2026, 10, 22));
    assert!(saved.contexts.contains(&context));
    assert_eq!(saved.flag, Some(flag));
    assert_eq!(saved.importance, 77);
    assert_eq!(saved.goal, GoalKind::Week);
    assert!(saved.hide_in_actions);
    assert_eq!(saved.parent, Some(project));
    assert_eq!(loaded.tasks[&project].children, vec![task, sibling]);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn persists_and_rejects_corrupt_primary() {
    let path =
        std::env::temp_dir().join(format!("mlocraft-ios-bridge-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let title = CString::new("Mobile task").unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());
        assert!(mlocraft_create(handle, 0, 0, title.as_ptr(), &mut err));
        let snapshot = mlocraft_snapshot(handle, 2026, 10, 20, &mut err);
        let json: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(snapshot).to_str().unwrap()).unwrap();
        assert_eq!(json["tasks"].as_array().unwrap().len(), 2);
        assert_eq!(json["roots"].as_array().unwrap().len(), 2);
        assert_eq!(json["inbox_tasks"].as_array().unwrap().len(), 0);
        mlocraft_string_free(snapshot);
        mlocraft_close(handle);
        let reopened = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!reopened.is_null());
        mlocraft_close(reopened);
        std::fs::write(&path, b"broken").unwrap();
        assert!(mlocraft_open(cpath.as_ptr(), &mut err).is_null());
        mlocraft_string_free(err);
    }
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn editing_from_ios_preserves_fields_outside_mobile_editor() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-ios-roundtrip-{}.json",
        std::process::id()
    ));
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Original")
        .unwrap();
    let task = workspace.tasks.get_mut(&id).unwrap();
    task.importance = 83;
    task.dates.start = Some(NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
    task.dates.due = Some(NaiveDate::from_ymd_opt(2026, 10, 20).unwrap());
    workspace.save_json(&path).unwrap();

    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let title = CString::new("Changed on iOS").unwrap();
    let notes = CString::new("Mobile note").unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());
        assert!(mlocraft_edit_details(
            handle,
            id.0,
            title.as_ptr(),
            notes.as_ptr(),
            true,
            2026,
            10,
            21,
            &mut err
        ));
        let invalid = CString::new("Should not persist").unwrap();
        assert!(!mlocraft_edit_details(
            handle,
            id.0,
            invalid.as_ptr(),
            notes.as_ptr(),
            true,
            2026,
            10,
            19,
            &mut err
        ));
        mlocraft_string_free(err);
        mlocraft_close(handle);
    }
    let loaded = Workspace::load_json(&path).unwrap();
    let task = &loaded.tasks[&id];
    assert_eq!(task.title, "Changed on iOS");
    assert_eq!(task.importance, 83);
    assert_eq!(
        task.dates.due,
        Some(NaiveDate::from_ymd_opt(2026, 10, 21).unwrap())
    );
    assert_eq!(task.notes, "Mobile note");
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn nullable_mobile_fields_preserve_replace_clear_and_persist() {
    let path = std::env::temp_dir().join(format!("mlocraft-nullable-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace.create_task(None, TaskKind::Task, "Task").unwrap();
    workspace.set_text_tags(id, vec!["keep".into()]).unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let base = serde_json::json!({"title":"Task", "notes":"", "start":null, "due":"2026-10-25", "contexts":[], "flag":null});
    let mut error = std::ptr::null_mut();
    let apply_edit = |handle: &mut Handle, value: &serde_json::Value, error: &mut *mut c_char| {
        let json = CString::new(value.to_string()).unwrap();
        assert!(unsafe { mlocraft_update_task(handle, id.0, json.as_ptr(), error) });
    };
    for (effort, every) in [(5, 1), (9, 2)] {
        let mut edit = base.clone();
        edit["reminder_at"] = serde_json::json!("2026-10-25T09:00:00");
        edit["effort_points"] = serde_json::json!(effort);
        edit["recurrence"] = serde_json::json!({"frequency":"daily", "every":every, "subtask_reset_mode":"reset_all", "trigger":"on_all_subtasks_completed", "create_completed_copy":true});
        edit["review_date"] = serde_json::json!("2026-10-24");
        edit["review_interval_days"] = serde_json::json!(14);
        apply_edit(&mut handle, &edit, &mut error);
        apply_edit(&mut handle, &base, &mut error); // Omitted fields preserve the supplied values.
        let saved = Workspace::load_json(&path).unwrap();
        let task = &saved.tasks[&id];
        assert_eq!(task.effort_points, Some(effort));
        assert!(task.reminder_at.is_some());
        assert_eq!(task.review_date, NaiveDate::from_ymd_opt(2026, 10, 24));
        assert_eq!(task.review_interval_days, Some(14));
        let recurrence = task.recurrence.unwrap();
        assert_eq!(recurrence.rule, RecurrenceRule::Daily { every });
        assert_eq!(recurrence.subtask_reset_mode, SubtaskResetMode::ResetAll);
        assert_eq!(
            recurrence.trigger,
            RecurrenceTrigger::OnAllSubtasksCompleted
        );
        assert!(recurrence.create_completed_copy);
    }
    let mut clear = base.clone();
    for key in [
        "reminder_at",
        "effort_points",
        "recurrence",
        "review_date",
        "review_interval_days",
    ] {
        clear[key] = serde_json::Value::Null;
    }
    apply_edit(&mut handle, &clear, &mut error);
    let saved = Workspace::load_json(&path).unwrap();
    let task = &saved.tasks[&id];
    assert!(task.reminder_at.is_none());
    assert!(task.effort_points.is_none());
    assert!(task.recurrence.is_none());
    assert!(task.review_date.is_none());
    assert!(task.review_interval_days.is_none());
    assert_eq!(task.text_tags, vec!["keep"]);
    assert!(error.is_null());
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn reordering_or_renaming_views_preserves_hidden_filter_and_hotkey() {
    let path = std::env::temp_dir().join(format!("mlocraft-view-order-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let filter = ViewFilter {
        text: Some("needle".into()),
        starred: Some(true),
        include_projects: true,
        ..Default::default()
    };
    let id = workspace
        .create_saved_view_full(
            "View",
            filter.clone(),
            Some("Group".into()),
            7,
            Some("ctrl+1".into()),
        )
        .unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    for order in [Some(3), None] {
        let mut value = serde_json::json!({"id":id.0, "name":"Renamed", "only_next_actions":false, "group":"Group"});
        if let Some(order) = order {
            value["order"] = serde_json::json!(order);
        }
        let json = CString::new(value.to_string()).unwrap();
        let mut error = std::ptr::null_mut();
        assert!(unsafe {
            mlocraft_save_view(&mut handle, json.as_ptr(), std::ptr::null_mut(), &mut error)
        });
        let saved = Workspace::load_json(&path).unwrap();
        let view = &saved.views[&id];
        assert_eq!(view.filter, filter);
        assert_eq!(view.order, 3);
        assert_eq!(view.hotkey.as_deref(), Some("ctrl+1"));
        assert_eq!(view.name, "Renamed");
    }
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn a_branch_is_cloned_from_a_template_with_its_dates_moved() {
    let path = std::env::temp_dir().join(format!("mlocraft-template-{}.json", Uuid::new_v4()));
    let day = |d| NaiveDate::from_ymd_opt(2026, 3, d).unwrap();
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Trip")
        .unwrap();
    let step = workspace
        .create_task(Some(project), TaskKind::Task, "Pack")
        .unwrap();
    for (id, due) in [(project, 10), (step, 8)] {
        let dates = TaskDates {
            due: Some(day(due)),
            ..TaskDates::default()
        };
        workspace.set_dates(id, dates).unwrap();
    }
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let mut id = 0;
    let mut clone = |handle: &mut Handle, anchor, day, id: &mut u64| unsafe {
        mlocraft_clone_from_template(handle, project.0, anchor, 2026, 3, day, id, &mut error)
    };
    assert!(clone(&mut handle, 1, 20, &mut id));
    let copy = &handle.workspace.tasks[&TaskId(id)];
    assert_eq!(copy.title, "Trip");
    assert_eq!(copy.dates.due, Some(day(20)));
    assert_eq!(
        handle.workspace.tasks[&copy.children[0]].dates.due,
        Some(day(18))
    );
    assert_eq!(handle.workspace.tasks[&project].dates.due, Some(day(10)));
    // Without the date to count from, with an unknown one or a wrong day, nothing is added.
    let count = handle.workspace.tasks.len();
    for (anchor, day) in [(0, 20), (3, 20), (1, 32)] {
        let mut rejected = 0;
        assert!(!clone(&mut handle, anchor, day, &mut rejected));
        assert_eq!(rejected, 0);
    }
    assert_eq!(handle.workspace.tasks.len(), count);
    unsafe { mlocraft_string_free(error) };
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn dashboards_are_edited_and_move_tasks_between_their_panes() {
    let path = std::env::temp_dir().join(format!("mlocraft-dash-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace.create_task(None, TaskKind::Task, "Task").unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let mut dashboard = 0;
    let mut save = |handle: &mut Handle, value: &serde_json::Value, out: &mut u64| {
        let json = CString::new(value.to_string()).unwrap();
        unsafe { mlocraft_save_dashboard(handle, json.as_ptr(), out, &mut error) }
    };
    let snapshot = |handle: &Handle| {
        let mut error = std::ptr::null_mut();
        let json = unsafe { mlocraft_snapshot(handle, 2026, 3, 1, &mut error) };
        let value: serde_json::Value =
            serde_json::from_str(unsafe { CStr::from_ptr(json) }.to_str().unwrap()).unwrap();
        unsafe { mlocraft_string_free(json) };
        value["dashboards"].clone()
    };
    let mut value = serde_json::json!({"id": 0, "name": "Board", "columns": 2, "panes": [
        {"id": 1, "title": "All", "target": "outline"},
        {"id": 2, "title": "Stars", "target": "starred"},
        {"id": 3, "title": "View", "target": {"saved": 7}}
    ]});
    assert!(save(&mut handle, &value, &mut dashboard));
    assert_ne!(dashboard, 0);
    let panes = snapshot(&handle)[0]["panes"].clone();
    assert_eq!(panes[0]["task_ids"], serde_json::json!([id.0]));
    assert_eq!(panes[1]["task_ids"], serde_json::json!([]));
    assert_eq!(panes[2]["target"], serde_json::json!({"saved": 7}));

    let mut error_2 = std::ptr::null_mut();
    assert!(unsafe { mlocraft_move_task_to_pane(&mut handle, id.0, dashboard, 1, &mut error_2) });
    assert_eq!(
        snapshot(&handle)[0]["panes"][1]["task_ids"],
        serde_json::json!([id.0])
    );
    assert!(!unsafe { mlocraft_move_task_to_pane(&mut handle, id.0, dashboard, 9, &mut error_2) });
    unsafe { mlocraft_string_free(error_2) };

    // Editing keeps the identity and the hotkey, which the editor does not show.
    let key = DashboardId(dashboard);
    handle.workspace.dashboard_mut(key).unwrap().hotkey = Some("F1".into());
    handle.workspace.save_json(&path).unwrap();
    let uuid = handle.workspace.dashboard(key).unwrap().uuid;
    value["id"] = dashboard.into();
    value["name"] = "Renamed".into();
    let mut same = 0;
    assert!(save(&mut handle, &value, &mut same));
    assert_eq!(same, dashboard);
    let saved = handle.workspace.dashboard(key).unwrap();
    assert_eq!((saved.uuid, saved.hotkey.as_deref()), (uuid, Some("F1")));
    assert_eq!(saved.name, "Renamed");
    let mut error_3 = std::ptr::null_mut();
    assert!(unsafe { mlocraft_delete_dashboard(&mut handle, dashboard, &mut error_3) });
    assert!(handle.workspace.dashboards.is_empty());
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn automations_are_edited_as_a_list_and_run_when_a_task_is_completed() {
    let path = std::env::temp_dir().join(format!("mlocraft-autom-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Call Anna")
        .unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let rules = serde_json::json!([
        {"id": 0, "name": "Praise", "enabled": true, "event": "task_completed",
         "condition": {"title_contains": "call"}, "actions": [
            {"set_starred": {"starred": true}},
            {"set_flag": {}},
            {"show_notification": {"message": "Done: {title}"}},
            {"execute_command": {"command": "say hi"}}
        ]},
        {"id": 0, "name": "Off", "enabled": false, "event": "task_completed", "actions": []}
    ]);
    let json = CString::new(rules.to_string()).unwrap();
    assert!(unsafe { mlocraft_set_automations(&mut handle, json.as_ptr(), &mut error) });
    let mut saved: Vec<_> = handle.workspace.automations.values().cloned().collect();
    assert_eq!(saved.len(), 2);
    assert!(saved[0].enabled && !saved[1].enabled);
    assert_eq!(saved[0].actions.len(), 4);

    let mut actions = std::ptr::null_mut();
    assert!(unsafe {
        mlocraft_complete_with_actions(&mut handle, id.0, 2026, 3, 1, &mut actions, &mut error)
    });
    let executed: serde_json::Value =
        serde_json::from_str(unsafe { CStr::from_ptr(actions) }.to_str().unwrap()).unwrap();
    unsafe { mlocraft_string_free(actions) };
    assert_eq!(executed.as_array().unwrap().len(), 4);
    assert_eq!(
        executed[2]["action"],
        serde_json::json!({"show_notification": {"message": "Done: Call Anna"}})
    );
    assert!(handle.workspace.tasks[&id].starred);

    // Leaving a rule out removes it; a wrong list changes nothing.
    saved.remove(0);
    let json = CString::new(serde_json::to_string(&saved).unwrap()).unwrap();
    assert!(unsafe { mlocraft_set_automations(&mut handle, json.as_ptr(), &mut error) });
    assert_eq!(handle.workspace.automations.len(), 1);
    saved[0].id = mlocraft_core::AutomationRuleId(99);
    let json = CString::new(serde_json::to_string(&saved).unwrap()).unwrap();
    assert!(!unsafe { mlocraft_set_automations(&mut handle, json.as_ptr(), &mut error) });
    assert_eq!(handle.workspace.automations.len(), 1);
    unsafe { mlocraft_string_free(error) };
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn formatting_rules_are_edited_as_a_list_and_style_the_tasks() {
    let path = std::env::temp_dir().join(format!("mlocraft-format-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Call Anna")
        .unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let mut set = |handle: &mut Handle, rules: &serde_json::Value| {
        let json = CString::new(rules.to_string()).unwrap();
        unsafe { mlocraft_set_formatting_rules(handle, json.as_ptr(), &mut error) }
    };
    let snapshot = |handle: &Handle| {
        let mut error = std::ptr::null_mut();
        let json = unsafe { mlocraft_snapshot(handle, 2026, 3, 1, &mut error) };
        let value: serde_json::Value =
            serde_json::from_str(unsafe { CStr::from_ptr(json) }.to_str().unwrap()).unwrap();
        unsafe { mlocraft_string_free(json) };
        value
    };
    assert!(set(
        &mut handle,
        &serde_json::json!([
            {"id": 0, "name": "Calls", "enabled": true, "condition": {"title_contains": "call"},
             "style": {"bold": true, "color_rgb": [1, 2, 3]}},
            {"id": 0, "name": "Off", "enabled": false, "style": {"italic": true}}
        ])
    ));
    let before = snapshot(&handle);
    let rules = before["formatting_rules"].as_array().unwrap().clone();
    assert_eq!(rules.len(), 2);
    let task = |snapshot: &serde_json::Value| snapshot["tasks"][0].clone();
    assert_eq!(task(&before)["id"], id.0);
    assert_eq!(
        task(&before)["style"],
        serde_json::json!({"bold": true, "italic": false, "strikethrough": false, "color_rgb": [1, 2, 3]})
    );
    // Reordering keeps the rules; leaving one out removes it.
    assert!(set(
        &mut handle,
        &serde_json::json!([rules[1].clone(), rules[0].clone()])
    ));
    assert_eq!(
        snapshot(&handle)["formatting_rules"],
        serde_json::json!([rules[1], rules[0]])
    );
    assert!(set(&mut handle, &serde_json::json!([rules[1]])));
    assert_eq!(task(&snapshot(&handle)).get("style"), None);
    // A wrong list changes nothing.
    assert!(!set(&mut handle, &serde_json::json!([rules[1], rules[1]])));
    assert!(!set(&mut handle, &serde_json::json!([rules[0]])));
    assert!(!set(
        &mut handle,
        &serde_json::json!([{"id": 0, "name": " "}])
    ));
    assert_eq!(
        snapshot(&handle)["formatting_rules"],
        serde_json::json!([rules[1]])
    );
    if !error.is_null() {
        unsafe { mlocraft_string_free(error) };
    }
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn a_task_inherits_dates_until_it_is_given_its_own() {
    let path = std::env::temp_dir().join(format!("mlocraft-inherit-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let parent = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let id = workspace
        .create_task(Some(parent), TaskKind::Task, "Task")
        .unwrap();
    let due = NaiveDate::from_ymd_opt(2026, 3, 2);
    workspace
        .set_dates(
            parent,
            TaskDates {
                due,
                ..Default::default()
            },
        )
        .unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut edit = serde_json::json!({
        "title": "Task", "notes": "", "start": null, "due": null, "contexts": [],
        "flag": null, "inherit_dates": true
    });
    let mut dates_after = |edit: &serde_json::Value| {
        let json = CString::new(edit.to_string()).unwrap();
        let mut error = std::ptr::null_mut();
        assert!(unsafe { mlocraft_update_task(&mut handle, id.0, json.as_ptr(), &mut error) });
        let dates = Workspace::load_json(&path).unwrap().tasks[&id].dates;
        (dates.inherit, dates.due)
    };
    assert_eq!(dates_after(&edit), (true, due));
    // An edit of something else keeps it; a new date ends it.
    edit.as_object_mut().unwrap().remove("inherit_dates");
    edit["due"] = "2026-03-02".into();
    assert_eq!(dates_after(&edit), (true, due));
    edit["due"] = "2026-03-05".into();
    assert_eq!(
        dates_after(&edit),
        (false, NaiveDate::from_ymd_opt(2026, 3, 5))
    );
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn task_times_can_be_set_kept_and_cleared() {
    let path = std::env::temp_dir().join(format!("mlocraft-times-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace.create_task(None, TaskKind::Task, "Call").unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut edit = serde_json::json!({
        "title": "Call", "notes": "", "start": "2026-03-01", "due": "2026-03-02",
        "start_time": "09:30:00", "due_time": "18:05:00", "contexts": [], "flag": null
    });
    let mut times_after = |edit: &serde_json::Value| {
        let json = CString::new(edit.to_string()).unwrap();
        let mut error = std::ptr::null_mut();
        assert!(unsafe { mlocraft_update_task(&mut handle, id.0, json.as_ptr(), &mut error) });
        let dates = Workspace::load_json(&path).unwrap().tasks[&id].dates;
        (dates.start_time, dates.due_time)
    };
    let (start, due) = (
        NaiveTime::from_hms_opt(9, 30, 0),
        NaiveTime::from_hms_opt(18, 5, 0),
    );
    assert_eq!(times_after(&edit), (start, due));
    // Left out, the times stay; null clears one; removing a date removes its time.
    edit.as_object_mut().unwrap().remove("start_time");
    edit.as_object_mut().unwrap().remove("due_time");
    assert_eq!(times_after(&edit), (start, due));
    edit["start_time"] = serde_json::Value::Null;
    assert_eq!(times_after(&edit), (None, due));
    edit["due"] = serde_json::Value::Null;
    assert_eq!(times_after(&edit), (None, None));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn saving_a_task_keeps_the_schedule_of_its_unchanged_recurrence() {
    let path = std::env::temp_dir().join(format!("mlocraft-schedule-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Monthly")
        .unwrap();
    let day = |month, day| NaiveDate::from_ymd_opt(2026, month, day).unwrap();
    workspace
        .set_dates(
            id,
            TaskDates {
                due: Some(day(1, 31)),
                ..Default::default()
            },
        )
        .unwrap();
    let rule = RecurrenceRule::Monthly {
        every: 1,
        policy: InvalidDatePolicy::ClampToLastDay,
    };
    workspace.set_recurrence(id, Some(rule)).unwrap();
    workspace.complete_task_at(id, day(1, 31)).unwrap();
    assert_eq!(workspace.tasks[&id].dates.due, Some(day(2, 28)));
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let recurrence = recurrence_to_dto(handle.workspace.tasks[&id].recurrence.as_ref().unwrap());
    let edit = serde_json::json!({
        "title": "Renamed", "notes": "", "start": null, "due": "2026-02-28",
        "contexts": [], "flag": null, "recurrence": recurrence
    });
    let edit = CString::new(edit.to_string()).unwrap();
    let mut error = std::ptr::null_mut();
    assert!(unsafe { mlocraft_update_task(&mut handle, id.0, edit.as_ptr(), &mut error) });
    handle.workspace.complete_task_at(id, day(2, 28)).unwrap();
    assert_eq!(handle.workspace.tasks[&id].title, "Renamed");
    assert_eq!(
        handle.workspace.tasks[&id].dates.due,
        Some(day(3, 31)),
        "the schedule stays on the 31st"
    );
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn weekly_days_round_trip_between_the_editor_and_the_core() {
    let dto: RecurrenceDTO =
        serde_json::from_str(r#"{"frequency":"weekly","every":2,"weekdays":[5,1]}"#).unwrap();
    let (rule, ..) = dto_to_recurrence(&dto);
    assert_eq!(
        serde_json::to_value(rule).unwrap(),
        serde_json::json!({"weekly": {"every": 2, "days": [1, 5]}})
    );
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Weekly")
        .unwrap();
    workspace
        .set_dates(
            id,
            TaskDates {
                due: NaiveDate::from_ymd_opt(2026, 1, 5),
                ..Default::default()
            },
        )
        .unwrap();
    workspace.set_recurrence(id, Some(rule)).unwrap();
    let sent = recurrence_to_dto(workspace.tasks[&id].recurrence.as_ref().unwrap());
    assert_eq!(
        serde_json::to_value(&sent).unwrap()["weekdays"],
        serde_json::json!([1, 5])
    );
    // Clients that do not know the days leave them out; wrong ones are refused.
    assert!(serde_json::from_str::<RecurrenceDTO>(r#"{"frequency":"weekly","every":1}"#).is_ok());
    assert!(serde_json::from_str::<RecurrenceDTO>(
        r#"{"frequency":"weekly","every":1,"weekdays":[0]}"#
    )
    .is_err());
}

#[test]
fn view_filters_can_be_edited_and_grouped_without_losing_other_fields() {
    let path = std::env::temp_dir().join(format!("mlocraft-view-edit-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let home = workspace.create_context("Home").unwrap();
    let tagged = workspace
        .create_task(None, TaskKind::Task, "needle at home")
        .unwrap();
    workspace
        .set_task_contexts(tagged, BTreeSet::from([home]))
        .unwrap();
    let plain = workspace
        .create_task(None, TaskKind::Task, "needle anywhere")
        .unwrap();
    let hidden_field = ViewFilter {
        include_closed_contexts: true,
        ..Default::default()
    };
    let id = workspace
        .create_saved_view_full("View", hidden_field, None, 0, None)
        .unwrap();
    workspace.save_json(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut save = |filter: serde_json::Value| {
        let json = serde_json::json!({
            "id": id.0, "name": "View", "only_next_actions": false, "group": null, "filter": filter
        });
        let json = CString::new(json.to_string()).unwrap();
        let mut error = std::ptr::null_mut();
        let saved = unsafe {
            mlocraft_save_view(&mut handle, json.as_ptr(), std::ptr::null_mut(), &mut error)
        };
        unsafe { mlocraft_string_free(error) };
        saved
    };

    assert!(save(
        serde_json::json!({"text": "needle", "group_by": "context", "starred": false})
    ));
    // Null clears an optional field; fields left out keep their values.
    assert!(save(serde_json::json!({"starred": null})));
    // Invalid changes are refused and leave the view as it was.
    assert!(!save(serde_json::json!({"no_such_field": 1})));
    assert!(!save(serde_json::json!({"group_by": "no_such_group"})));
    assert!(!save(serde_json::json!({"contexts": [9999]})));

    let filter = &Workspace::load_json(&path).unwrap().views[&id].filter;
    assert_eq!(filter.text.as_deref(), Some("needle"));
    assert_eq!(filter.group_by, ViewGroup::Context);
    assert_eq!(filter.starred, None);
    assert!(filter.include_closed_contexts);

    let mut error = std::ptr::null_mut();
    let json = unsafe { mlocraft_snapshot(&handle, 2026, 10, 21, &mut error) };
    let snapshot: serde_json::Value =
        serde_json::from_str(unsafe { CStr::from_ptr(json) }.to_str().unwrap()).unwrap();
    unsafe { mlocraft_string_free(json) };
    let view = &snapshot["views"][0];
    assert_eq!(view["filter"]["group_by"], "context");
    assert_eq!(
        view["groups"],
        serde_json::json!([
            {"title": null, "task_ids": [plain.0]},
            {"title": "@Home", "task_ids": [tagged.0]}
        ])
    );
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn archive_preview_matches_core_selection_and_actual_removal_without_writes() {
    let path =
        std::env::temp_dir().join(format!("mlocraft-archive-preview-{}.json", Uuid::new_v4()));
    let mut workspace = Workspace::new();
    let completed = NaiveDate::from_ymd_opt(2026, 10, 1).unwrap();
    let parent = workspace
        .create_task(None, TaskKind::Project, "Completed branch")
        .unwrap();
    let child = workspace
        .create_task(Some(parent), TaskKind::Task, "Active descendant")
        .unwrap();
    workspace
        .set_status(parent, mlocraft_core::TaskStatus::Completed)
        .unwrap();
    let mut dates = workspace.tasks[&parent].dates;
    dates.completed = Some(completed);
    workspace.set_dates(parent, dates).unwrap();
    let open = workspace
        .create_task(None, TaskKind::Project, "Open project")
        .unwrap();
    let protected = workspace
        .create_task(Some(open), TaskKind::Task, "Completed subtask")
        .unwrap();
    workspace
        .set_status(protected, mlocraft_core::TaskStatus::Completed)
        .unwrap();
    let excluded = workspace
        .create_task(None, TaskKind::Task, "Do not archive")
        .unwrap();
    workspace
        .set_status(excluded, mlocraft_core::TaskStatus::Completed)
        .unwrap();
    workspace.set_do_not_archive(excluded, true).unwrap();
    workspace.save_json(&path).unwrap();
    let before = std::fs::read(&path).unwrap();
    let mut handle = Handle {
        path: path.clone(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    let mut count = u64::MAX;
    for (strict, expected) in [(true, 0), (false, 2)] {
        let json = CString::new(serde_json::json!({"completed_before":"2026-10-10", "require_all_subtasks_completed":strict,"purge_permanently":true}).to_string()).unwrap();
        assert!(unsafe {
            mlocraft_archive_preview(&handle, json.as_ptr(), &mut count, &mut error)
        });
        assert_eq!(count, expected);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(!handle.history.can_undo());
        if !strict {
            assert!(unsafe {
                mlocraft_archive_with_options(&mut handle, json.as_ptr(), &mut count, &mut error)
            });
            assert_eq!(count, expected);
        }
    }
    let saved = Workspace::load_json(&path).unwrap();
    assert!(!saved.tasks.contains_key(&parent));
    assert!(!saved.tasks.contains_key(&child));
    assert!(saved.tasks.contains_key(&protected));
    assert!(saved.tasks.contains_key(&excluded));
    assert!(unsafe { mlocraft_undo(&mut handle, &mut error) });
    assert!(handle.workspace.tasks.contains_key(&child));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(path.with_extension("json.bak"));
}

#[test]
fn snapshot_exposes_core_action_blockers_from_ancestors_and_review_query() {
    let mut workspace = Workspace::new();
    let parent = workspace
        .create_task(None, TaskKind::Project, "Ancestor")
        .unwrap();
    let child = workspace
        .create_task(Some(parent), TaskKind::Task, "Action")
        .unwrap();
    workspace.set_hide_in_actions(parent, true).unwrap();
    workspace
        .set_review(parent, NaiveDate::from_ymd_opt(2026, 10, 20), Some(14))
        .unwrap();
    let handle = Handle {
        path: PathBuf::new(),
        workspace,
        history: UndoHistory::default(),
    };
    let mut error = std::ptr::null_mut();
    unsafe {
        let raw = mlocraft_snapshot(&handle, 2026, 10, 23, &mut error);
        assert!(!raw.is_null());
        let snapshot: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(raw).to_str().unwrap()).unwrap();
        mlocraft_string_free(raw);
        let task = snapshot["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] == child.0)
            .unwrap();
        assert_eq!(
            task["action_blockers"],
            serde_json::json!(["hidden_ancestor"])
        );
        assert_eq!(snapshot["active_actions"], serde_json::json!([]));
        assert_eq!(snapshot["pending_reviews"], serde_json::json!([parent.0]));
        assert!(error.is_null());
    }
}
