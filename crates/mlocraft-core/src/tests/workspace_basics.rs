use super::*;

#[test]
fn inbox_adopts_loose_root_tasks_and_is_protected() {
    let mut ws = Workspace::new();
    let loose = ws.create_task(None, TaskKind::Task, "Loose").unwrap();
    let project = ws.create_task(None, TaskKind::Project, "P").unwrap();
    let inbox = ws.ensure_inbox();
    assert_eq!(ws.ensure_inbox(), inbox, "idempotent");
    assert_eq!(ws.tasks[&loose].parent, Some(inbox));
    assert_eq!(ws.tasks[&project].parent, None);
    assert_eq!(ws.inbox_tasks(), vec![loose]);
    let item = ws.create_task(Some(inbox), TaskKind::Task, "New").unwrap();
    assert_eq!(ws.inbox_tasks(), vec![loose, item]);
    assert!(matches!(
        ws.remove_task(inbox),
        Err(CoreError::InboxProtected)
    ));
    assert!(matches!(
        ws.trash_task(inbox, date(2026, 1, 1)),
        Err(CoreError::InboxProtected)
    ));
    assert!(matches!(
        ws.move_task(inbox, Some(project), 0),
        Err(CoreError::InboxProtected)
    ));
    assert!(matches!(
        ws.set_task_kind(inbox, TaskKind::Project),
        Err(CoreError::InboxProtected)
    ));
    ws.validate().unwrap();
}

#[test]
fn stamp_modified_sets_created_and_modified_and_old_json_loads() {
    let t1 = date(2026, 1, 1).and_hms_opt(9, 0, 0).unwrap();
    let t2 = date(2026, 1, 2).and_hms_opt(9, 0, 0).unwrap();
    let mut ws = Workspace::new();
    let before = ws.clone();
    let a = ws.create_task(None, TaskKind::Task, "A").unwrap();
    let b = ws.create_task(None, TaskKind::Task, "B").unwrap();
    ws.stamp_modified(&before, t1);
    assert_eq!(ws.tasks[&a].created_at, Some(t1));

    let before = ws.clone();
    ws.set_title(b, "B2").unwrap();
    ws.stamp_modified(&before, t2);
    assert_eq!(ws.tasks[&a].modified_at, Some(t1));
    assert_eq!(ws.tasks[&b].modified_at, Some(t2));
    assert_eq!(ws.tasks[&b].created_at, Some(t1));
    assert_eq!(ws.recently_modified(1), vec![b]);

    let mut value = serde_json::to_value(&ws).unwrap();
    for task in value["tasks"].as_object_mut().unwrap().values_mut() {
        let task = task.as_object_mut().unwrap();
        task.remove("created_at");
        task.remove("modified_at");
    }
    value.as_object_mut().unwrap().remove("inbox");
    let old: Workspace = serde_json::from_value(value).unwrap();
    assert!(old.tasks[&a].modified_at.is_none());
    assert!(old.inbox_id().is_none());
}

#[test]
fn context_management_and_closed_context_blocking() {
    let mut ws = Workspace::new();
    let home = ws.create_context("Home").unwrap();
    let calls = ws.create_context("HomeCalls").unwrap();
    ws.add_context_inclusion(home, calls).unwrap();
    assert_eq!(ws.context_included_by(calls), vec![home]);

    ws.rename_context(home, "House").unwrap();
    ws.set_context_notes(home, "Evening tasks").unwrap();
    ws.set_context_hours(home, true, "18:00-22:00").unwrap();
    assert_eq!(ws.contexts[&home].name, "House");
    assert_eq!(ws.contexts[&home].notes, "Evening tasks");
    assert!(ws.contexts[&home].always_closed);

    let task = ws.create_task(None, TaskKind::Task, "Fix lamp").unwrap();
    ws.set_task_contexts(task, [home].into_iter().collect())
        .unwrap();
    assert_eq!(ws.context_task_count(home), 1);
    let blockers = ws.action_blockers(task, date(2026, 3, 1)).unwrap();
    assert!(blockers.contains(&ActionBlocker::ClosedContexts {
        task,
        contexts: vec![home],
    }));

    ws.set_context_hours(home, false, "18:00-22:00").unwrap();
    assert!(ws
        .action_blockers(task, date(2026, 3, 1))
        .unwrap()
        .is_empty());
}

#[test]
fn flags_lifecycle_and_filtering() {
    let mut ws = Workspace::new();
    ws.ensure_default_flags();
    assert_eq!(ws.flags.len(), 7);
    let red = *ws.flags.keys().next().unwrap();
    ws.rename_flag(red, "Urgent Red").unwrap();
    ws.set_flag_properties(red, FlagColor::Orange, true)
        .unwrap();
    assert_eq!(ws.flags[&red].name, "Urgent Red");
    assert_eq!(ws.flags[&red].color, FlagColor::Orange);
    assert!(ws.flags[&red].hide_in_selector);

    let t1 = ws.create_task(None, TaskKind::Task, "Flagged").unwrap();
    let _t2 = ws.create_task(None, TaskKind::Task, "Plain").unwrap();
    ws.set_task_flag(t1, Some(red)).unwrap();
    assert_eq!(ws.flag_task_count(red), 1);

    let filter = ViewFilter {
        flag: Some(red),
        ..ViewFilter::default()
    };
    assert_eq!(ws.query(&filter, date(2026, 3, 1)), vec![t1]);

    ws.remove_flag(red).unwrap();
    assert_eq!(ws.tasks[&t1].flag, None);
    ws.validate().unwrap();
}

#[test]
fn saved_views_filter_start_dates_and_multiple_or_missing_flags() {
    let mut ws = Workspace::new();
    let red = ws.create_flag("Red", FlagColor::Red).unwrap();
    let blue = ws.create_flag("Blue", FlagColor::Blue).unwrap();
    let early = ws.create_task(None, TaskKind::Task, "Early").unwrap();
    let later = ws.create_task(None, TaskKind::Task, "Later").unwrap();
    let unflagged = ws.create_task(None, TaskKind::Task, "Unflagged").unwrap();
    let undated = ws.create_task(None, TaskKind::Task, "Undated").unwrap();
    ws.set_task_flag(early, Some(red)).unwrap();
    ws.set_task_flag(later, Some(blue)).unwrap();
    for (id, day) in [(early, 1), (later, 3), (unflagged, 2)] {
        ws.set_dates(
            id,
            TaskDates {
                start: Some(date(2026, 3, day)),
                ..Default::default()
            },
        )
        .unwrap();
    }

    let filter = ViewFilter {
        start_from: Some(date(2026, 3, 2)),
        start_to: Some(date(2026, 3, 3)),
        flags: BTreeSet::from([red, blue]),
        ..Default::default()
    };
    let saved = ws.create_saved_view("Recent flagged", filter).unwrap();
    assert_eq!(
        ws.query_saved_view(saved, date(2026, 3, 4)).unwrap(),
        vec![later]
    );

    let no_flag = ViewFilter {
        flag_none: true,
        hide_undated: true,
        ..Default::default()
    };
    assert_eq!(ws.query(&no_flag, date(2026, 3, 4)), vec![unflagged]);
    assert_eq!(
        ws.query(
            &ViewFilter {
                flag_none: true,
                ..Default::default()
            },
            date(2026, 3, 4)
        ),
        vec![unflagged, undated]
    );

    let mut legacy = serde_json::to_value(ViewFilter::default()).unwrap();
    for name in [
        "start_from",
        "start_to",
        "hide_undated",
        "action_mode",
        "text_scope",
        "context_none",
        "sort_by",
        "group_by",
        "flags",
        "flag_none",
    ] {
        legacy.as_object_mut().unwrap().remove(name);
    }
    let restored: ViewFilter = serde_json::from_value(legacy).unwrap();
    assert_eq!(restored, ViewFilter::default());
    let mut old_field_json = serde_json::to_value(ViewFilter::default()).unwrap();
    old_field_json
        .as_object_mut()
        .unwrap()
        .remove("hide_undated");
    old_field_json
        .as_object_mut()
        .unwrap()
        .insert("hide_undated_start".into(), serde_json::json!(true));
    let old_field: ViewFilter = serde_json::from_value(old_field_json).unwrap();
    assert!(old_field.hide_undated);

    ws.remove_flag(red).unwrap();
    assert_eq!(ws.views[&saved].filter.flags, BTreeSet::from([blue]));
    ws.validate().unwrap();
}

#[test]
fn saved_view_statuses_select_any_chosen_status() {
    let mut ws = Workspace::new();
    let active = ws.create_task(None, TaskKind::Task, "Active").unwrap();
    let completed = ws.create_task(None, TaskKind::Task, "Completed").unwrap();
    let suspended = ws.create_task(None, TaskKind::Task, "Suspended").unwrap();
    ws.set_status(completed, TaskStatus::Completed).unwrap();
    ws.set_status(suspended, TaskStatus::Canceled).unwrap();
    let view = ws
        .create_saved_view(
            "Open or done",
            ViewFilter {
                statuses: Some(BTreeSet::from([TaskStatus::Active, TaskStatus::Completed])),
                ..ViewFilter::default()
            },
        )
        .unwrap();
    assert_eq!(
        ws.query_saved_view(view, date(2026, 3, 1)).unwrap(),
        vec![active, completed]
    );
}

#[test]
fn saved_view_action_modes_distinguish_active_from_next() {
    let today = date(2026, 3, 1);
    let mut ws = Workspace::new();
    let project = ws.create_task(None, TaskKind::Project, "Project").unwrap();
    let first = ws
        .create_task(Some(project), TaskKind::Task, "First")
        .unwrap();
    let second = ws
        .create_task(Some(project), TaskKind::Task, "Second")
        .unwrap();
    let due_only = ws.create_task(None, TaskKind::Task, "Due only").unwrap();
    ws.set_dates(
        due_only,
        TaskDates {
            due: Some(today),
            ..Default::default()
        },
    )
    .unwrap();
    let active = ViewFilter {
        action_mode: Some(ActionQueryMode::Active),
        ..Default::default()
    };
    let next = ViewFilter {
        action_mode: Some(ActionQueryMode::Next),
        ..Default::default()
    };
    assert_eq!(ws.query(&active, today), vec![first, second, due_only]);
    assert_eq!(ws.query(&next, today), vec![first, due_only]);
    assert_eq!(
        ws.query(
            &ViewFilter {
                only_next_actions: true,
                ..Default::default()
            },
            today
        ),
        vec![first, due_only]
    );
    let hide_undated = ViewFilter {
        hide_undated: true,
        ..Default::default()
    };
    assert_eq!(ws.query(&hide_undated, today), vec![due_only]);
}

#[test]
fn saved_view_text_scope_and_empty_context_follow_selected_mode() {
    let today = date(2026, 3, 1);
    let mut ws = Workspace::new();
    let office = ws.create_context("Needle Office").unwrap();
    let no_context = ws.create_task(None, TaskKind::Task, "Paper").unwrap();
    let in_title = ws.create_task(None, TaskKind::Task, "Needle").unwrap();
    let in_notes = ws.create_task(None, TaskKind::Task, "Report").unwrap();
    ws.set_notes(no_context, "needle in notes").unwrap();
    ws.set_notes(in_notes, "needle in notes").unwrap();
    ws.set_task_contexts(in_title, BTreeSet::from([office]))
        .unwrap();
    ws.set_task_contexts(in_notes, BTreeSet::from([office]))
        .unwrap();

    let filter = ViewFilter {
        text: Some("needle".into()),
        text_scope: TextScope::Notes,
        context_none: true,
        ..Default::default()
    };
    assert_eq!(ws.query(&filter, today), vec![no_context]);
    let title = ViewFilter {
        text_scope: TextScope::Title,
        context_none: false,
        ..filter.clone()
    };
    assert_eq!(ws.query(&title, today), vec![in_title]);
    let by_context_name = ViewFilter {
        text_scope: TextScope::Contexts,
        context_none: false,
        ..filter.clone()
    };
    assert_eq!(ws.query(&by_context_name, today), vec![in_title, in_notes]);
    let either = ViewFilter {
        contexts: BTreeSet::from([office]),
        context_mode: ContextFilterMode::Any,
        ..filter.clone()
    };
    assert_eq!(ws.query(&either, today), vec![no_context, in_notes]);
    let both = ViewFilter {
        context_mode: ContextFilterMode::All,
        ..either
    };
    assert!(ws.query(&both, today).is_empty());
}

#[test]
fn saved_view_sorting_keeps_undated_tasks_last() {
    let today = date(2026, 3, 1);
    let mut ws = Workspace::new();
    let zebra = ws.create_task(None, TaskKind::Task, "Zebra").unwrap();
    let apple = ws.create_task(None, TaskKind::Task, "Apple").unwrap();
    let banana = ws.create_task(None, TaskKind::Task, "Banana").unwrap();
    for (id, day) in [(zebra, 3), (apple, 1)] {
        ws.set_dates(
            id,
            TaskDates {
                due: Some(date(2026, 3, day)),
                ..Default::default()
            },
        )
        .unwrap();
    }
    let view = ws
        .create_saved_view(
            "By due date",
            ViewFilter {
                sort_by: ViewSort::DueDate,
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        ws.query_saved_view(view, today).unwrap(),
        vec![apple, zebra, banana]
    );
    let mut caption = ws.views[&view].filter.clone();
    caption.sort_by = ViewSort::Caption;
    ws.update_saved_view(view, "By caption", caption).unwrap();
    assert_eq!(
        ws.query_saved_view(view, today).unwrap(),
        vec![apple, banana, zebra]
    );
}

#[test]
fn missed_reminders_skip_dismissed_completed_deleted_and_future() {
    let now = date(2026, 3, 1).and_hms_opt(12, 0, 0).unwrap();
    let hour = |h: i64| now - Duration::hours(h);
    let mut ws = Workspace::new();
    let mk = |ws: &mut Workspace, n: &str| ws.create_task(None, TaskKind::Task, n).unwrap();
    let old = mk(&mut ws, "old");
    let recent = mk(&mut ws, "recent");
    let future = mk(&mut ws, "future");
    let dismissed = mk(&mut ws, "dismissed");
    let done = mk(&mut ws, "done");
    let trashed = mk(&mut ws, "trashed");
    ws.set_reminder(old, Some(hour(5))).unwrap();
    ws.set_reminder(recent, Some(hour(1))).unwrap();
    ws.set_reminder(future, Some(now + Duration::hours(1)))
        .unwrap();
    for id in [dismissed, done, trashed] {
        ws.set_reminder(id, Some(hour(2))).unwrap();
    }
    ws.dismiss_reminder(dismissed).unwrap();
    ws.set_status(done, TaskStatus::Completed).unwrap();
    ws.trash_task(trashed, date(2026, 3, 1)).unwrap();
    assert_eq!(ws.missed_reminders(now), vec![old, recent]);

    ws.dismiss_reminder(old).unwrap();
    ws.set_reminder(old, Some(hour(3))).unwrap();
    assert_eq!(ws.missed_reminders(now), vec![old, recent], "re-armed");
    ws.set_reminder(old, None).unwrap();
    assert_eq!(ws.missed_reminders(now), vec![recent]);
}

#[test]
fn undo_history_restores_and_redoes_and_clears_redo_on_new_edit() {
    let mut history = UndoHistory::new(2);
    let mut ws = Workspace::new();
    assert!(!history.can_undo());
    assert!(history.undo(ws.clone()).is_none());

    history.record(ws.clone());
    ws.create_task(None, TaskKind::Task, "A").unwrap();
    let restored = history.undo(ws.clone()).unwrap();
    assert!(restored.tasks.is_empty());
    assert!(history.can_redo());
    let redone = history.redo(restored.clone()).unwrap();
    assert_eq!(redone.tasks.len(), 1);

    history.undo(redone).unwrap();
    history.record(restored.clone());
    assert!(!history.can_redo());

    history.record(restored.clone());
    history.record(restored);
    assert_eq!(history.undo.len(), 2, "history is bounded");
}

#[test]
fn sequential_project_exposes_first_unfinished_child() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    workspace
        .set_project_mode(project, ProjectMode::Sequential)
        .unwrap();
    let first = workspace
        .create_task(Some(project), TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(Some(project), TaskKind::Task, "Second")
        .unwrap();
    assert_eq!(workspace.next_actions(date(2026, 1, 1)), vec![first]);
    workspace.set_status(first, TaskStatus::Completed).unwrap();
    assert_eq!(workspace.next_actions(date(2026, 1, 1)), vec![second]);
}

#[test]
fn completion_date_is_explicit_and_cleared_on_reopen() {
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Finish")
        .unwrap();
    workspace
        .set_status_at(id, TaskStatus::Completed, date(2026, 1, 5))
        .unwrap();
    assert_eq!(workspace.tasks[&id].dates.completed, Some(date(2026, 1, 5)));
    workspace.set_status(id, TaskStatus::Active).unwrap();
    assert_eq!(workspace.tasks[&id].dates.completed, None);
}

#[test]
fn future_start_and_dependencies_gate_next_actions() {
    let mut workspace = Workspace::new();
    let first = workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(None, TaskKind::Task, "Second")
        .unwrap();
    workspace.add_dependency(second, first).unwrap();
    assert_eq!(workspace.next_actions(date(2026, 1, 1)), vec![first]);
    workspace.set_status(first, TaskStatus::Completed).unwrap();
    workspace
        .set_dates(
            second,
            TaskDates {
                start: Some(date(2026, 1, 2)),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(workspace.next_actions(date(2026, 1, 1)).is_empty());
    assert_eq!(workspace.next_actions(date(2026, 1, 2)), vec![second]);
}

#[test]
fn dependency_and_hierarchy_cycles_are_rejected() {
    let mut workspace = Workspace::new();
    let a = workspace.create_task(None, TaskKind::Project, "A").unwrap();
    let b = workspace
        .create_task(Some(a), TaskKind::Project, "B")
        .unwrap();
    assert!(matches!(
        workspace.move_task(a, Some(b), 0),
        Err(CoreError::HierarchyCycle)
    ));
    workspace.add_dependency(b, a).unwrap();
    assert!(matches!(
        workspace.add_dependency(a, b),
        Err(CoreError::DependencyCycle)
    ));
}

#[test]
fn moving_and_removing_tasks_preserves_references() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let first = workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let dependent = workspace
        .create_task(None, TaskKind::Task, "Dependent")
        .unwrap();
    workspace.add_dependency(dependent, first).unwrap();
    workspace.move_task(first, Some(project), 0).unwrap();
    assert_eq!(workspace.tasks[&project].children, vec![first]);
    workspace.remove_task(project).unwrap();
    assert!(!workspace.tasks.contains_key(&first));
    assert!(workspace.tasks[&dependent].dependencies.is_empty());
    workspace.validate().unwrap();
}

#[test]
fn moving_within_a_project_changes_action_order() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    workspace
        .set_project_mode(project, ProjectMode::Sequential)
        .unwrap();
    let first = workspace
        .create_task(Some(project), TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(Some(project), TaskKind::Task, "Second")
        .unwrap();
    workspace.move_task(second, Some(project), 0).unwrap();
    assert_eq!(workspace.tasks[&project].children, vec![second, first]);
    assert_eq!(workspace.next_actions(date(2026, 1, 1)), vec![second]);
    workspace.validate().unwrap();
}

#[test]
fn saved_filter_selects_matching_tasks_in_tree_order() {
    let mut workspace = Workspace::new();
    let context = workspace.create_context("Office").unwrap();
    let first = workspace
        .create_task(None, TaskKind::Task, "Call Alex")
        .unwrap();
    let second = workspace
        .create_task(None, TaskKind::Task, "Call Sam")
        .unwrap();
    workspace
        .set_task_contexts(first, BTreeSet::from([context]))
        .unwrap();
    workspace
        .set_task_contexts(second, BTreeSet::from([context]))
        .unwrap();
    workspace
        .set_dates(
            second,
            TaskDates {
                due: Some(date(2026, 2, 1)),
                ..Default::default()
            },
        )
        .unwrap();
    let view = workspace
        .create_saved_view(
            "Calls soon",
            ViewFilter {
                contexts: BTreeSet::from([context]),
                due_to: Some(date(2026, 1, 15)),
                text: Some("call".into()),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        workspace.query_saved_view(view, date(2026, 1, 1)).unwrap(),
        Vec::<TaskId>::new()
    );
    workspace
        .set_dates(
            first,
            TaskDates {
                due: Some(date(2026, 1, 10)),
                ..Default::default()
            },
        )
        .unwrap();
    assert_eq!(
        workspace.query_saved_view(view, date(2026, 1, 1)).unwrap(),
        vec![first]
    );
}

#[test]
fn json_round_trip_and_version_rejection() {
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Remember this")
        .unwrap();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path =
        std::env::temp_dir().join(format!("mlocraft-core-{}-{stamp}.json", std::process::id()));
    workspace.save_json(&path).unwrap();
    let loaded = Workspace::load_json(&path).unwrap();
    assert_eq!(loaded.tasks[&id].title, "Remember this");
    assert_eq!(loaded.roots, workspace.roots);

    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    value["version"] = serde_json::json!(FILE_VERSION + 1);
    fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
    assert!(matches!(
        Workspace::load_json(&path),
        Err(CoreError::UnsupportedVersion)
    ));
    fs::remove_file(&path).unwrap();
}

#[test]
fn load_or_default_does_not_hide_corrupt_existing_file() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "mlocraft-core-bad-{}-{stamp}.json",
        std::process::id()
    ));
    assert!(Workspace::load_or_default(&path).unwrap().tasks.is_empty());
    fs::write(&path, b"not json").unwrap();
    assert!(matches!(
        Workspace::load_or_default(&path),
        Err(CoreError::Json(_))
    ));
    fs::remove_file(&path).unwrap();
}

#[test]
fn backup_recovers_previous_snapshot_after_primary_damage() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "mlocraft-core-recover-{}-{stamp}.json",
        std::process::id()
    ));
    let backup = backup_path(&path);
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Earlier")
        .unwrap();
    workspace.save_json(&path).unwrap();
    workspace.set_title(id, "Current").unwrap();
    workspace.save_json(&path).unwrap();
    assert_eq!(
        Workspace::load_json(&backup).unwrap().tasks[&id].title,
        "Earlier"
    );

    fs::write(&path, b"{ broken json").unwrap();
    let damaged = fs::read(&path).unwrap();
    let (recovered, source) = Workspace::load_json_or_backup(&path).unwrap();
    assert_eq!(source, LoadSource::Backup);
    assert_eq!(recovered.tasks[&id].title, "Earlier");
    assert!(workspace.save_json(&path).is_err());
    assert_eq!(fs::read(&path).unwrap(), damaged);
    assert_eq!(
        Workspace::load_json(&backup).unwrap().tasks[&id].title,
        "Earlier"
    );

    Workspace::restore_from_backup(&path).unwrap();
    assert_eq!(
        Workspace::load_json(&path).unwrap().tasks[&id].title,
        "Earlier"
    );
    fs::remove_file(&path).unwrap();
    fs::remove_file(&backup).unwrap();
}
