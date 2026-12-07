use super::*;

#[test]
fn import_export_and_backup_round_trip() {
    let base = std::env::temp_dir().join(format!("mlocraft-ios-files-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let active = base.join("active.json");
    let source = base.join("source.json");
    let exported = base.join("exported.json");
    let mut old = Workspace::new();
    old.create_task(None, TaskKind::Task, "Old task").unwrap();
    old.save_json(&active).unwrap();
    let mut incoming = Workspace::new();
    let id = incoming
        .create_task(None, TaskKind::Task, "Imported task")
        .unwrap();
    incoming.tasks.get_mut(&id).unwrap().importance = 91;
    incoming.save_json(&source).unwrap();

    let active_c = CString::new(active.to_str().unwrap()).unwrap();
    let source_c = CString::new(source.to_str().unwrap()).unwrap();
    let exported_c = CString::new(exported.to_str().unwrap()).unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(active_c.as_ptr(), &mut err);
        assert!(!handle.is_null());
        let preview = mlocraft_preview_file(source_c.as_ptr(), &mut err);
        assert!(!preview.is_null());
        let summary: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(preview).to_str().unwrap()).unwrap();
        assert_eq!(summary["tasks"], 1);
        mlocraft_string_free(preview);
        assert!(mlocraft_import_file(handle, source_c.as_ptr(), &mut err));
        assert!(mlocraft_export_file(handle, exported_c.as_ptr(), &mut err));
        std::fs::write(&source, b"damaged").unwrap();
        assert!(!mlocraft_import_file(handle, source_c.as_ptr(), &mut err));
        mlocraft_string_free(err);
        mlocraft_close(handle);
    }
    assert_eq!(
        Workspace::load_json(&active).unwrap().tasks[&id].importance,
        91
    );
    assert_eq!(
        Workspace::load_json(&exported).unwrap().tasks[&id].title,
        "Imported task"
    );
    assert_eq!(
        Workspace::load_json(base.join("active.json.bak"))
            .unwrap()
            .tasks[&id]
            .title,
        "Old task"
    );

    std::fs::write(&active, b"damaged").unwrap();
    unsafe {
        let restored = mlocraft_restore_backup(active_c.as_ptr(), &mut err);
        assert!(!restored.is_null());
        mlocraft_close(restored);
    }
    assert_eq!(
        Workspace::load_json(&active).unwrap().tasks[&id].title,
        "Old task"
    );
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn capture_preview_is_read_only_and_create_is_atomic() {
    let path =
        std::env::temp_dir().join(format!("mlocraft-ios-capture-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let raw = CString::new("Call \"due:2030-01-01\" @Office due:2026-10-23 !star imp:70").unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());
        let preview = mlocraft_capture_preview(handle, raw.as_ptr(), &mut err);
        assert!(!preview.is_null());
        let value: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(preview).to_str().unwrap()).unwrap();
        assert_eq!(value["title"], "Call due:2030-01-01");
        assert_eq!(value["due"], "2026-10-23");
        assert_eq!(value["contexts"][0], "Office");
        assert_eq!(value["importance"], 70);
        mlocraft_string_free(preview);
        assert!((*handle).workspace.contexts.is_empty());
        assert!(!path.exists());

        for invalid_input in ["!star due:2026-10-23", "Call \"unfinished"] {
            let input = CString::new(invalid_input).unwrap();
            let rejected = mlocraft_capture_preview(handle, input.as_ptr(), &mut err);
            assert!(rejected.is_null());
            mlocraft_string_free(err);
            err = std::ptr::null_mut();
        }
        assert!((*handle).workspace.contexts.is_empty());
        assert!(!path.exists());

        let invalid = CString::new(format!(
                r#"{{"raw":{:?},"title":"","parent":null,"start":null,"due":"2026-10-23","starred":true,"reminder_at":null}}"#,
                raw.to_str().unwrap()
            )).unwrap();
        assert!(!mlocraft_capture_create(handle, invalid.as_ptr(), &mut err));
        mlocraft_string_free(err);
        err = std::ptr::null_mut();
        assert!(!path.exists());

        let command = CString::new(format!(
                r#"{{"raw":{:?},"title":"Call due:2030-01-01","parent":null,"start":null,"due":"2026-10-23","starred":true,"reminder_at":"2026-10-22T09:30:00"}}"#,
                raw.to_str().unwrap()
            )).unwrap();
        assert!(mlocraft_capture_create(handle, command.as_ptr(), &mut err));
        mlocraft_close(handle);
    }
    let loaded = Workspace::load_json(&path).unwrap();
    let task = loaded
        .tasks
        .values()
        .find(|t| t.title == "Call due:2030-01-01")
        .unwrap();
    assert_eq!(task.dates.due, NaiveDate::from_ymd_opt(2026, 10, 23));
    assert!(task.starred);
    assert_eq!(task.importance, 70);
    assert_eq!(task.reminder_at.unwrap().to_string(), "2026-10-22 09:30:00");
    assert_eq!(loaded.contexts.len(), 1);
    std::fs::remove_file(&path).unwrap();
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn capture_preview_relative_dates_and_times_at_reference() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-ios-capture-ref-{}.json",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&path);
    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let raw = CString::new("Call Bob tomorrow 3:10 pm").unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());
        let preview =
            mlocraft_capture_preview_at(handle, raw.as_ptr(), 2026, 10, 21, 11, 24, 0, &mut err);
        assert!(!preview.is_null());
        let value: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(preview).to_str().unwrap()).unwrap();
        assert_eq!(value["title"], "Call Bob");
        assert_eq!(value["due"], "2026-10-22");
        assert_eq!(value["reminder_at"], "2026-10-22T15:10:00");
        mlocraft_string_free(preview);
        mlocraft_close(handle);
    }
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}

#[test]
fn recurrence_dependencies_scoring_and_views_round_trip() {
    let path =
        std::env::temp_dir().join(format!("mlocraft-ios-rec-dep-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let cpath = CString::new(path.to_str().unwrap()).unwrap();
    let mut err = std::ptr::null_mut();
    unsafe {
        let handle = mlocraft_open(cpath.as_ptr(), &mut err);
        assert!(!handle.is_null());

        // Create Task A and Project B
        let title_a = CString::new("Task A").unwrap();
        let title_b = CString::new("Project B").unwrap();
        assert!(mlocraft_create(handle, 0, 0, title_a.as_ptr(), &mut err));
        assert!(mlocraft_create(handle, 0, 1, title_b.as_ptr(), &mut err));

        let snap1 = mlocraft_snapshot(handle, 2026, 10, 21, &mut err);
        let val1: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(snap1).to_str().unwrap()).unwrap();
        mlocraft_string_free(snap1);

        let task_a_obj = val1["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["title"] == "Task A")
            .unwrap();
        let id_a = task_a_obj["id"].as_u64().unwrap();
        let proj_b_obj = val1["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["title"] == "Project B")
            .unwrap();
        let id_b = proj_b_obj["id"].as_u64().unwrap();

        // Update Task A with recurrence, dependency on B, effort points
        let edit_json = CString::new(format!(
            r#"{{
                    "title": "Task A recurring",
                    "notes": "recurring note",
                    "start": "2026-10-21",
                    "due": "2026-10-22",
                    "contexts": [],
                    "flag": null,
                    "effort_points": 50,
                    "recurrence": {{
                        "frequency": "daily",
                        "every": 2,
                        "end_type": "occurrences",
                        "end_occurrences": 5,
                        "end_date": null
                    }},
                    "dependencies": [{}],
                    "dependency_mode": "any",
                    "dependency_delay_days": 3
                }}"#,
            id_b
        ))
        .unwrap();
        if !mlocraft_update_task(handle, id_a, edit_json.as_ptr(), &mut err) {
            panic!(
                "mlocraft_update_task failed: {:?}",
                if err.is_null() {
                    "null"
                } else {
                    CStr::from_ptr(err).to_str().unwrap()
                }
            );
        }

        // Update Project B with sequential mode
        let edit_proj = CString::new(
            r#"{
                    "title": "Project B sequential",
                    "notes": "",
                    "start": null,
                    "due": null,
                    "contexts": [],
                    "flag": null,
                    "project_mode": "sequential"
                }"#,
        )
        .unwrap();
        assert!(mlocraft_update_task(
            handle,
            id_b,
            edit_proj.as_ptr(),
            &mut err
        ));

        // Verify in snapshot
        let snap2 = mlocraft_snapshot(handle, 2026, 10, 21, &mut err);
        let val2: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(snap2).to_str().unwrap()).unwrap();
        mlocraft_string_free(snap2);

        let task_a = val2["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] == id_a)
            .unwrap();
        assert_eq!(task_a["title"], "Task A recurring");
        assert_eq!(task_a["effort_points"], 50);
        assert_eq!(task_a["recurrence"]["frequency"], "daily");
        assert_eq!(task_a["recurrence"]["every"], 2);
        assert_eq!(task_a["recurrence"]["end_type"], "occurrences");
        assert_eq!(task_a["recurrence"]["end_occurrences"], 5);
        assert_eq!(task_a["dependencies"].as_array().unwrap()[0], id_b);
        assert_eq!(task_a["dependency_mode"], "any");
        assert_eq!(task_a["dependency_delay_days"], 3);

        let proj_b = val2["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] == id_b)
            .unwrap();
        assert_eq!(proj_b["project_mode"], "sequential");

        // Test saved view creation, update, and delete
        let view_create =
            CString::new(r#"{"name": "Focus View", "only_next_actions": true, "group": "Custom"}"#)
                .unwrap();
        let mut view_id = 0;
        assert!(mlocraft_save_view(
            handle,
            view_create.as_ptr(),
            &mut view_id,
            &mut err
        ));
        assert!(view_id > 0);

        let snap3 = mlocraft_snapshot(handle, 2026, 10, 21, &mut err);
        let val3: serde_json::Value =
            serde_json::from_str(CStr::from_ptr(snap3).to_str().unwrap()).unwrap();
        mlocraft_string_free(snap3);
        let created_view = val3["views"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["id"] == view_id)
            .unwrap();
        assert_eq!(created_view["name"], "Focus View");
        assert_eq!(created_view["only_next_actions"], true);
        assert_eq!(created_view["group"], "Custom");

        // Update saved view
        let view_update = CString::new(format!(
                r#"{{"id": {}, "name": "Focus View Renamed", "only_next_actions": false, "group": "Custom 2"}}"#,
                view_id
            )).unwrap();
        assert!(mlocraft_save_view(
            handle,
            view_update.as_ptr(),
            &mut view_id,
            &mut err
        ));

        // Delete saved view
        assert!(mlocraft_delete_saved_view(handle, view_id, &mut err));

        // Test trash and archive
        assert!(mlocraft_trash(handle, id_a, 2026, 10, 21, &mut err));
        let mut trash_count = 0;
        assert!(mlocraft_empty_trash(handle, &mut trash_count, &mut err));
        assert_eq!(trash_count, 1);

        assert!(mlocraft_complete(handle, id_b, 2026, 10, 21, &mut err));
        let mut archive_count = 0;
        assert!(mlocraft_archive_completed(
            handle,
            &mut archive_count,
            &mut err
        ));
        assert_eq!(archive_count, 1);

        mlocraft_close(handle);
    }
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_file(format!("{}.bak", path.display()));
}
