use super::*;

#[test]
fn old_json_without_new_fields_remains_readable() {
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Old task without new fields")
        .unwrap();
    let mut value = serde_json::to_value(WorkspaceFile {
        format: FILE_FORMAT.into(),
        version: FILE_VERSION,
        workspace,
    })
    .unwrap();
    let task = value["workspace"]["tasks"][id.0.to_string()]
        .as_object_mut()
        .unwrap();
    task.remove("goal");
    task.remove("review_date");
    task.remove("review_interval_days");
    task.remove("deleted_at");
    task.remove("starred");

    let decoded = Workspace::decode_json(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(decoded.tasks[&id].goal, GoalKind::None);
    assert_eq!(decoded.tasks[&id].review_date, None);
    assert_eq!(decoded.tasks[&id].review_interval_days, None);
    assert_eq!(decoded.tasks[&id].deleted_at, None);
    assert!(!decoded.tasks[&id].starred);
    decoded.validate().unwrap();
}

#[test]
fn starred_tasks_can_be_queried_and_toggled() {
    let mut workspace = Workspace::new();
    let t1 = workspace
        .create_task(None, TaskKind::Task, "Important Starred")
        .unwrap();
    let t2 = workspace
        .create_task(None, TaskKind::Task, "Normal")
        .unwrap();
    assert!(!workspace.tasks[&t1].starred);
    assert_eq!(workspace.starred_tasks().len(), 0);

    workspace.set_starred(t1, true).unwrap();
    assert!(workspace.tasks[&t1].starred);
    assert_eq!(workspace.starred_tasks(), vec![t1]);

    let state = workspace.toggle_starred(t1).unwrap();
    assert!(!state);
    assert!(!workspace.tasks[&t1].starred);
    assert_eq!(workspace.starred_tasks().len(), 0);

    workspace.toggle_starred(t2).unwrap();
    assert_eq!(workspace.starred_tasks(), vec![t2]);
}

#[test]
fn folder_cannot_be_completed_and_switching_to_folder_clears_completion() {
    let mut workspace = Workspace::new();
    let folder = workspace
        .create_task(None, TaskKind::Folder, "Life Goals")
        .unwrap();

    let today = date(2026, 10, 15);
    assert!(matches!(
        workspace.set_status_at(folder, TaskStatus::Completed, today),
        Err(CoreError::CannotCompleteFolder)
    ));
    assert!(matches!(
        workspace.set_status(folder, TaskStatus::Completed),
        Err(CoreError::CannotCompleteFolder)
    ));
    assert!(matches!(
        workspace.complete_task_at(folder, today),
        Err(CoreError::CannotCompleteFolder)
    ));

    let task = workspace
        .create_task(None, TaskKind::Task, "Finish report")
        .unwrap();
    workspace.complete_task_at(task, today).unwrap();
    assert_eq!(workspace.tasks[&task].status, TaskStatus::Completed);
    assert_eq!(workspace.tasks[&task].dates.completed, Some(today));

    workspace.set_task_kind(task, TaskKind::Folder).unwrap();
    assert_eq!(workspace.tasks[&task].kind, TaskKind::Folder);
    assert_eq!(workspace.tasks[&task].status, TaskStatus::Active);
    assert_eq!(workspace.tasks[&task].dates.completed, None);
    workspace.validate().unwrap();
}

#[test]
fn import_outline_with_options_parses_inline_tokens_and_promotes_task_parent() {
    let mut workspace = Workspace::new();
    let leaf = workspace
        .create_task(None, TaskKind::Task, "Existing Leaf")
        .unwrap();
    let text = "\
Q4 Folder -f
    Buy groceries @Errands @Home due:2026-11-05 start:2026-11-01 !star imp:85 urg:70
    Empty Project -p
";
    let roots = workspace
        .import_outline_with_options(Some(leaf), text, true)
        .unwrap();
    assert_eq!(workspace.tasks[&leaf].kind, TaskKind::Project);
    assert_eq!(roots.len(), 1);
    let folder_id = roots[0];
    assert_eq!(workspace.tasks[&folder_id].kind, TaskKind::Folder);
    assert_eq!(workspace.tasks[&folder_id].title, "Q4 Folder");
    assert_eq!(workspace.tasks[&folder_id].children.len(), 2);

    let groceries = workspace.tasks[&folder_id].children[0];
    let g_task = &workspace.tasks[&groceries];
    assert_eq!(g_task.title, "Buy groceries");
    assert_eq!(g_task.kind, TaskKind::Task);
    assert!(g_task.starred);
    assert_eq!(g_task.importance, 85);
    assert_eq!(g_task.urgency, 70);
    assert_eq!(g_task.dates.start, Some(date(2026, 11, 1)));
    assert_eq!(g_task.dates.due, Some(date(2026, 11, 5)));
    assert_eq!(g_task.contexts.len(), 2);

    let empty_proj = workspace.tasks[&folder_id].children[1];
    assert_eq!(workspace.tasks[&empty_proj].kind, TaskKind::Project);
    assert_eq!(workspace.tasks[&empty_proj].title, "Empty Project");
    workspace.validate().unwrap();
}

#[test]
fn saved_view_tree_hierarchy_includes_ancestors_and_excludes_unmatched_siblings_and_children() {
    let today = date(2026, 10, 17);
    let mut ws = Workspace::new();
    let work = ws.create_context("Work").unwrap();
    let home = ws.create_context("Home").unwrap();

    let root_folder = ws
        .create_task(None, TaskKind::Folder, "Root Folder")
        .unwrap();
    let project_a = ws
        .create_task(Some(root_folder), TaskKind::Project, "Project A")
        .unwrap();
    let task_1 = ws
        .create_task(Some(project_a), TaskKind::Task, "Task 1 (work)")
        .unwrap();
    let task_2 = ws
        .create_task(Some(project_a), TaskKind::Task, "Task 2 (home)")
        .unwrap();
    let task_3 = ws
        .create_task(Some(root_folder), TaskKind::Task, "Task 3 (home)")
        .unwrap();
    let root_task_4 = ws
        .create_task(None, TaskKind::Task, "Root Task 4 (work)")
        .unwrap();

    ws.set_task_contexts(task_1, BTreeSet::from([work]))
        .unwrap();
    ws.set_task_contexts(task_2, BTreeSet::from([home]))
        .unwrap();
    ws.set_task_contexts(task_3, BTreeSet::from([home]))
        .unwrap();
    ws.set_task_contexts(root_task_4, BTreeSet::from([work]))
        .unwrap();

    let flat_filter = ViewFilter {
        contexts: BTreeSet::from([work]),
        hierarchy: ViewHierarchy::Flat,
        ..Default::default()
    };
    assert_eq!(ws.query(&flat_filter, today), vec![task_1, root_task_4]);

    let tree_filter = ViewFilter {
        contexts: BTreeSet::from([work]),
        hierarchy: ViewHierarchy::Tree,
        ..Default::default()
    };
    assert_eq!(
        ws.query(&tree_filter, today),
        vec![root_folder, project_a, task_1, root_task_4]
    );

    let filtered_tree = ws.filtered_tree(&tree_filter, today);
    assert_eq!(filtered_tree.roots, vec![root_folder, root_task_4]);
    assert_eq!(
        filtered_tree.visible_children(&ws, root_folder),
        vec![project_a]
    );
    assert_eq!(filtered_tree.visible_children(&ws, project_a), vec![task_1]);
    assert!(filtered_tree.visible_children(&ws, task_1).is_empty());
    assert!(filtered_tree.visible_children(&ws, root_task_4).is_empty());

    assert!(filtered_tree.direct_matches.contains(&task_1));
    assert!(filtered_tree.direct_matches.contains(&root_task_4));
    assert!(!filtered_tree.direct_matches.contains(&root_folder));
    assert!(!filtered_tree.direct_matches.contains(&project_a));
    assert!(!filtered_tree.visible_nodes.contains(&task_2));
    assert!(!filtered_tree.visible_nodes.contains(&task_3));
}

#[test]
fn saved_view_tree_hierarchy_does_not_leak_unmatched_children_of_matched_parent() {
    let today = date(2026, 10, 17);
    let mut ws = Workspace::new();
    let work = ws.create_context("Work").unwrap();
    let home = ws.create_context("Home").unwrap();

    let parent_proj = ws
        .create_task(None, TaskKind::Project, "Work Project")
        .unwrap();
    let child_home = ws
        .create_task(Some(parent_proj), TaskKind::Task, "Home Subtask")
        .unwrap();

    ws.set_task_contexts(parent_proj, BTreeSet::from([work]))
        .unwrap();
    ws.set_task_contexts(child_home, BTreeSet::from([home]))
        .unwrap();

    let filter = ViewFilter {
        contexts: BTreeSet::from([work]),
        include_projects: true,
        hierarchy: ViewHierarchy::Tree,
        ..Default::default()
    };
    assert_eq!(ws.query(&filter, today), vec![parent_proj]);
    let tree = ws.filtered_tree(&filter, today);
    assert_eq!(tree.roots, vec![parent_proj]);
    assert!(tree.visible_children(&ws, parent_proj).is_empty());
    assert!(!tree.visible_nodes.contains(&child_home));
}

#[test]
fn saved_view_tree_mode_with_sorting_or_grouping_flattens_to_direct_matches() {
    let today = date(2026, 10, 17);
    let mut ws = Workspace::new();
    let root = ws.create_task(None, TaskKind::Folder, "Root").unwrap();
    let beta = ws.create_task(Some(root), TaskKind::Task, "Beta").unwrap();
    let alpha = ws.create_task(Some(root), TaskKind::Task, "Alpha").unwrap();

    let sorted_tree = ViewFilter {
        hierarchy: ViewHierarchy::Tree,
        sort_by: ViewSort::Caption,
        ..Default::default()
    };
    assert_eq!(ws.query(&sorted_tree, today), vec![alpha, beta]);

    let grouped_tree = ViewFilter {
        hierarchy: ViewHierarchy::Tree,
        group_by: ViewGroup::Folder,
        ..Default::default()
    };
    assert_eq!(ws.query(&grouped_tree, today), vec![beta, alpha]);
}

#[test]
fn old_json_without_hierarchy_field_defaults_to_flat() {
    let mut ws = Workspace::new();
    let view_id = ws
        .create_saved_view("Test View", ViewFilter::default())
        .unwrap();
    let mut value = serde_json::to_value(WorkspaceFile {
        format: FILE_FORMAT.into(),
        version: FILE_VERSION,
        workspace: ws,
    })
    .unwrap();

    let filter_obj = value["workspace"]["views"][view_id.0.to_string()]["filter"]
        .as_object_mut()
        .unwrap();
    filter_obj.remove("hierarchy");

    let decoded = Workspace::decode_json(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(
        decoded.views[&view_id].filter.hierarchy,
        ViewHierarchy::Flat
    );
    decoded.validate().unwrap();
}

#[test]
fn advanced_recurrence_subtasks_reset_triggers_completed_copy_and_limit_ac_w03() {
    let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).unwrap();

    // 1. Reset mode: None
    // Parent has two subtasks. When parent recurs with ResetMode::None, completed subtasks remain completed.
    let mut ws = Workspace::new();
    let p1 = ws.create_task(None, TaskKind::Project, "Meeting").unwrap();
    let c1_1 = ws
        .create_task(Some(p1), TaskKind::Task, "Discuss budget")
        .unwrap();
    let c1_2 = ws
        .create_task(Some(p1), TaskKind::Task, "Assign roles")
        .unwrap();
    ws.set_dates(
        p1,
        TaskDates {
            due: Some(d(2026, 5, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p1,
        Some(RecurrenceRule::Daily { every: 1 }),
        RecurrenceEnd::None,
        SubtaskResetMode::None,
        RecurrenceTrigger::OnParentCompletion,
        false,
    )
    .unwrap();
    ws.complete_task_at(c1_1, d(2026, 5, 1)).unwrap();
    ws.complete_task_at(c1_2, d(2026, 5, 1)).unwrap();
    ws.complete_task_at(p1, d(2026, 5, 1)).unwrap();
    assert_eq!(ws.tasks[&p1].dates.due, Some(d(2026, 5, 2)));
    assert_eq!(ws.tasks[&c1_1].status, TaskStatus::Completed);
    assert_eq!(ws.tasks[&c1_2].status, TaskStatus::Completed);

    // 2. Reset mode: ResetAll
    // When parent recurs with ResetMode::ResetAll, all subtasks become Active and dates shift.
    let mut ws = Workspace::new();
    let p2 = ws.create_task(None, TaskKind::Project, "Bills").unwrap();
    let c2_1 = ws.create_task(Some(p2), TaskKind::Task, "Gas").unwrap();
    let c2_2 = ws
        .create_task(Some(p2), TaskKind::Task, "Electricity")
        .unwrap();
    ws.set_dates(
        p2,
        TaskDates {
            due: Some(d(2026, 5, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_dates(
        c2_1,
        TaskDates {
            due: Some(d(2026, 4, 30)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_dates(
        c2_2,
        TaskDates {
            due: Some(d(2026, 5, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p2,
        Some(RecurrenceRule::Daily { every: 2 }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetAll,
        RecurrenceTrigger::OnParentCompletion,
        false,
    )
    .unwrap();
    ws.complete_task_at(c2_1, d(2026, 5, 1)).unwrap();
    ws.complete_task_at(p2, d(2026, 5, 1)).unwrap();
    assert_eq!(ws.tasks[&p2].dates.due, Some(d(2026, 5, 3)));
    assert_eq!(ws.tasks[&c2_1].status, TaskStatus::Active);
    assert_eq!(ws.tasks[&c2_1].dates.completed, None);
    assert_eq!(ws.tasks[&c2_1].dates.due, Some(d(2026, 5, 2))); // shifted by +2 days
    assert_eq!(ws.tasks[&c2_2].dates.due, Some(d(2026, 5, 3))); // shifted by +2 days

    // 3. Reset mode: ResetIfAllCompleted
    // Subtasks are only reset if all are completed.
    let mut ws = Workspace::new();
    let p3 = ws.create_task(None, TaskKind::Project, "Workout").unwrap();
    let c3_1 = ws.create_task(Some(p3), TaskKind::Task, "Chest").unwrap();
    let c3_2 = ws.create_task(Some(p3), TaskKind::Task, "Back").unwrap();
    ws.set_dates(
        p3,
        TaskDates {
            due: Some(d(2026, 5, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p3,
        Some(RecurrenceRule::Daily { every: 1 }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetIfAllCompleted,
        RecurrenceTrigger::OnParentCompletion,
        false,
    )
    .unwrap();
    // Complete only c3_1, then complete parent:
    ws.complete_task_at(c3_1, d(2026, 5, 1)).unwrap();
    ws.complete_task_at(p3, d(2026, 5, 1)).unwrap();
    assert_eq!(ws.tasks[&p3].dates.due, Some(d(2026, 5, 2)));
    assert_eq!(ws.tasks[&c3_1].status, TaskStatus::Completed); // not all were done, so stays completed
    assert_eq!(ws.tasks[&c3_2].status, TaskStatus::Active);
    // Next occurrence: now complete c3_2, then complete parent:
    ws.complete_task_at(c3_2, d(2026, 5, 2)).unwrap();
    ws.complete_task_at(p3, d(2026, 5, 2)).unwrap();
    assert_eq!(ws.tasks[&p3].dates.due, Some(d(2026, 5, 3)));
    assert_eq!(ws.tasks[&c3_1].status, TaskStatus::Active); // now all were done, so both reset!
    assert_eq!(ws.tasks[&c3_2].status, TaskStatus::Active);

    // 4. Trigger mode: OnAnySubtaskCompleted
    // Completing any subtask automatically advances the parent recurrence.
    let mut ws = Workspace::new();
    let p4 = ws.create_task(None, TaskKind::Project, "Training").unwrap();
    let c4_1 = ws.create_task(Some(p4), TaskKind::Task, "Topic A").unwrap();
    let c4_2 = ws.create_task(Some(p4), TaskKind::Task, "Topic B").unwrap();
    ws.set_dates(
        p4,
        TaskDates {
            due: Some(d(2026, 5, 10)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p4,
        Some(RecurrenceRule::Daily { every: 1 }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetIfAllCompleted,
        RecurrenceTrigger::OnAnySubtaskCompleted,
        false,
    )
    .unwrap();
    // Complete Topic A:
    ws.complete_task_at(c4_1, d(2026, 5, 10)).unwrap();
    // Parent p4 automatically recurs!
    assert_eq!(ws.tasks[&p4].dates.due, Some(d(2026, 5, 11)));
    assert_eq!(ws.tasks[&p4].occurrences.len(), 1);
    assert_eq!(ws.tasks[&c4_1].status, TaskStatus::Completed);
    assert_eq!(ws.tasks[&c4_2].status, TaskStatus::Active);
    // Next occurrence: complete Topic B:
    ws.complete_task_at(c4_2, d(2026, 5, 11)).unwrap();
    assert_eq!(ws.tasks[&p4].dates.due, Some(d(2026, 5, 12)));
    assert_eq!(ws.tasks[&p4].occurrences.len(), 2);
    // Since both were completed, all subtasks reset to Active!
    assert_eq!(ws.tasks[&c4_1].status, TaskStatus::Active);
    assert_eq!(ws.tasks[&c4_2].status, TaskStatus::Active);

    // 5. Trigger mode: OnAllSubtasksCompleted
    // Parent recurs only once all subtasks are finished.
    let mut ws = Workspace::new();
    let p5 = ws
        .create_task(None, TaskKind::Project, "All taxes")
        .unwrap();
    let c5_1 = ws.create_task(Some(p5), TaskKind::Task, "Tax 1").unwrap();
    let c5_2 = ws.create_task(Some(p5), TaskKind::Task, "Tax 2").unwrap();
    ws.set_dates(
        p5,
        TaskDates {
            due: Some(d(2026, 6, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p5,
        Some(RecurrenceRule::Monthly {
            every: 1,
            policy: InvalidDatePolicy::ClampToLastDay,
        }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetAll,
        RecurrenceTrigger::OnAllSubtasksCompleted,
        false,
    )
    .unwrap();
    // Complete Tax 1:
    ws.complete_task_at(c5_1, d(2026, 6, 1)).unwrap();
    assert_eq!(ws.tasks[&p5].occurrences.len(), 0); // did not recur yet
    assert_eq!(ws.tasks[&p5].dates.due, Some(d(2026, 6, 1)));
    // Complete Tax 2:
    ws.complete_task_at(c5_2, d(2026, 6, 1)).unwrap();
    assert_eq!(ws.tasks[&p5].occurrences.len(), 1); // now all done, parent recurred!
    assert_eq!(ws.tasks[&p5].dates.due, Some(d(2026, 7, 1)));
    assert_eq!(ws.tasks[&c5_1].status, TaskStatus::Active);
    assert_eq!(ws.tasks[&c5_2].status, TaskStatus::Active);

    // 6. Option: create_completed_copy (false vs true)
    let mut ws = Workspace::new();
    let p6 = ws.create_task(None, TaskKind::Project, "Routine").unwrap();
    let _c6_1 = ws.create_task(Some(p6), TaskKind::Task, "Step 1").unwrap();
    let _c6_2 = ws.create_task(Some(p6), TaskKind::Task, "Step 2").unwrap();
    ws.set_dates(
        p6,
        TaskDates {
            due: Some(d(2026, 7, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    // false:
    ws.set_recurrence_options(
        p6,
        Some(RecurrenceRule::Daily { every: 1 }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetAll,
        RecurrenceTrigger::OnParentCompletion,
        false,
    )
    .unwrap();
    ws.complete_task_at(p6, d(2026, 7, 1)).unwrap();
    assert_eq!(ws.tasks.len(), 3); // no extra completed copies created in outline
    assert_eq!(ws.tasks[&p6].occurrences.len(), 1); // internal occurrence record exists
                                                    // true:
    ws.set_recurrence_options(
        p6,
        Some(RecurrenceRule::Daily { every: 1 }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetAll,
        RecurrenceTrigger::OnParentCompletion,
        true,
    )
    .unwrap();
    ws.complete_task_at(p6, d(2026, 7, 2)).unwrap();
    // A completed copy branch was created: 3 original + 3 copy = 6 tasks total
    assert_eq!(ws.tasks.len(), 6);
    assert_eq!(ws.tasks[&p6].occurrences.len(), 2);
    // Find the completed copy:
    let completed_copies: Vec<_> = ws
        .tasks
        .values()
        .filter(|t| t.status == TaskStatus::Completed && t.parent.is_none())
        .collect();
    assert_eq!(completed_copies.len(), 1);
    let copy = completed_copies[0];
    assert_eq!(copy.title, "Routine");
    assert_eq!(copy.recurrence, None);
    assert_eq!(copy.dates.completed, Some(d(2026, 7, 2)));
    assert_eq!(copy.children.len(), 2);

    // 7. Interval after actual completion (AfterCompletionDays)
    let mut ws = Workspace::new();
    let p7 = ws
        .create_task(None, TaskKind::Project, "Car maintenance")
        .unwrap();
    let c7 = ws
        .create_task(Some(p7), TaskKind::Task, "Check oil")
        .unwrap();
    ws.set_dates(
        p7,
        TaskDates {
            due: Some(d(2026, 8, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_dates(
        c7,
        TaskDates {
            due: Some(d(2026, 8, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p7,
        Some(RecurrenceRule::AfterCompletionDays { days: 4 }),
        RecurrenceEnd::None,
        SubtaskResetMode::ResetAll,
        RecurrenceTrigger::OnParentCompletion,
        false,
    )
    .unwrap();
    // Completed late on 2026-08-10:
    ws.complete_task_at(p7, d(2026, 8, 10)).unwrap();
    // Next due is counted from actual completion (2026-08-10 + 4 days = 2026-08-14):
    assert_eq!(ws.tasks[&p7].dates.due, Some(d(2026, 8, 14)));
    assert_eq!(ws.tasks[&c7].dates.due, Some(d(2026, 8, 14)));

    // 8. Remaining occurrences count & skip behavior
    let mut ws = Workspace::new();
    let p8 = ws
        .create_task(None, TaskKind::Task, "Take vitamins")
        .unwrap();
    ws.set_dates(
        p8,
        TaskDates {
            due: Some(d(2026, 9, 1)),
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_recurrence_options(
        p8,
        Some(RecurrenceRule::Daily { every: 1 }),
        RecurrenceEnd::Occurrences(3),
        SubtaskResetMode::None,
        RecurrenceTrigger::OnParentCompletion,
        false,
    )
    .unwrap();
    assert_eq!(
        ws.tasks[&p8].recurrence.unwrap().remaining_occurrences(),
        Some(3)
    );
    // Complete 1:
    ws.complete_task_at(p8, d(2026, 9, 1)).unwrap();
    assert_eq!(
        ws.tasks[&p8].recurrence.unwrap().remaining_occurrences(),
        Some(2)
    );
    assert_eq!(ws.tasks[&p8].status, TaskStatus::Active);
    // Skip 1:
    ws.skip_occurrence_at(p8, d(2026, 9, 2)).unwrap();
    // Skipping does NOT decrement remaining count, does not create completion:
    assert_eq!(
        ws.tasks[&p8].recurrence.unwrap().remaining_occurrences(),
        Some(2)
    );
    assert_eq!(ws.tasks[&p8].status, TaskStatus::Active);
    assert_eq!(ws.tasks[&p8].dates.due, Some(d(2026, 9, 3)));
    assert_eq!(
        ws.tasks[&p8].occurrences.last().unwrap().resolution,
        OccurrenceResolution::Skipped
    );
    // Complete 2:
    ws.complete_task_at(p8, d(2026, 9, 3)).unwrap();
    assert_eq!(
        ws.tasks[&p8].recurrence.unwrap().remaining_occurrences(),
        Some(1)
    );
    assert_eq!(ws.tasks[&p8].status, TaskStatus::Active);
    // Complete 3 (final):
    ws.complete_task_at(p8, d(2026, 9, 4)).unwrap();
    // Recurrence exhausted; task is marked Completed!
    assert_eq!(ws.tasks[&p8].recurrence, None);
    assert_eq!(ws.tasks[&p8].status, TaskStatus::Completed);
    assert_eq!(ws.tasks[&p8].dates.completed, Some(d(2026, 9, 4)));

    ws.validate().unwrap();
}

#[test]
fn old_json_without_advanced_recurrence_fields_round_trip() {
    let json_old = r#"{
            "format": "mlocraft-workspace",
            "version": 1,
            "workspace": {
                "roots": [1],
                "next_task_id": 2,
                "next_context_id": 1,
                "next_view_id": 1,
                "next_flag_id": 1,
                "tasks": {
                    "1": {
                        "id": 1,
                        "title": "Legacy recurring task",
                        "notes": "",
                        "parent": null,
                        "children": [],
                        "kind": "task",
                        "status": "active",
                        "dates": {
                            "start": null,
                            "due": "2026-01-01",
                            "completed": null
                        },
                        "contexts": [],
                        "dependencies": [],
                        "dependency_rule": { "mode": "all", "delay_days": 0 },
                        "project_mode": "parallel",
                        "importance": 0,
                        "urgency": 0,
                        "effort_points": null,
                        "recurrence": {
                            "rule": { "daily": { "every": 1 } },
                            "anchor": "2026-01-01",
                            "ordinal": 0
                        },
                        "occurrences": [],
                        "hide_in_actions": false,
                        "goal": "none",
                        "review_date": null,
                        "review_interval_days": null,
                        "deleted_at": null,
                        "starred": false
                    }
                },
                "contexts": {},
                "flags": {},
                "views": {},
                "inbox": null
            }
        }"#;

    let decoded = Workspace::decode_json(json_old.as_bytes()).unwrap();
    let rec = decoded.tasks[&TaskId(1)]
        .recurrence
        .expect("recurrence present");
    assert_eq!(rec.end, RecurrenceEnd::None);
    assert_eq!(rec.subtask_reset_mode, SubtaskResetMode::None);
    assert_eq!(rec.trigger, RecurrenceTrigger::OnParentCompletion);
    assert!(!rec.create_completed_copy);
    decoded.validate().unwrap();
}

#[test]
fn inherited_dates_follow_the_nearest_dated_ancestors() {
    let mut ws = Workspace::new();
    let day = |day| NaiveDate::from_ymd_opt(2026, 5, day).unwrap();
    let project = ws.create_task(None, TaskKind::Project, "Project").unwrap();
    let stage = ws
        .create_task(Some(project), TaskKind::Project, "Stage")
        .unwrap();
    let task = ws.create_task(Some(stage), TaskKind::Task, "Task").unwrap();
    let dated = |start, due| TaskDates {
        start: Some(day(start)),
        due: Some(day(due)),
        ..Default::default()
    };
    let dates = |ws: &Workspace, id: TaskId| (ws.tasks[&id].dates.start, ws.tasks[&id].dates.due);
    let inherit = TaskDates {
        inherit: true,
        ..Default::default()
    };
    ws.set_dates(project, dated(1, 10)).unwrap();
    ws.set_dates(task, inherit).unwrap();
    assert_eq!(dates(&ws, task), (Some(day(1)), Some(day(10))));
    assert_eq!(dates(&ws, stage), (None, None), "only the task inherits");

    // A nearer ancestor with a due date of its own wins; the start still comes from above.
    let due_time = chrono::NaiveTime::from_hms_opt(18, 0, 0);
    ws.set_dates(
        stage,
        TaskDates {
            due: Some(day(8)),
            due_time,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(dates(&ws, task), (Some(day(1)), Some(day(8))));
    assert_eq!(ws.tasks[&task].dates.due_time, due_time);
    // Ancestors that contradict each other do not make invalid dates.
    ws.set_dates(project, dated(9, 10)).unwrap();
    assert_eq!(dates(&ws, task), (Some(day(8)), Some(day(8))));
    ws.validate().unwrap();

    // Moving the branch, also out of the project, follows the new place.
    ws.set_dates(stage, Default::default()).unwrap();
    let other = ws.create_task(None, TaskKind::Project, "Other").unwrap();
    ws.set_dates(other, dated(20, 25)).unwrap();
    ws.move_task(stage, Some(other), 0).unwrap();
    assert_eq!(dates(&ws, task), (Some(day(20)), Some(day(25))));

    // A completed task keeps its dates until it is reopened.
    ws.complete_task_at(task, day(21)).unwrap();
    ws.set_dates(other, dated(22, 27)).unwrap();
    assert_eq!(dates(&ws, task), (Some(day(20)), Some(day(25))));
    ws.set_status_at(task, TaskStatus::Active, day(22)).unwrap();
    assert_eq!(dates(&ws, task), (Some(day(22)), Some(day(27))));

    // Own dates and a recurrence end the inheritance.
    ws.batch_set_due_date(&[task], Some(day(26))).unwrap();
    assert!(!ws.tasks[&task].dates.inherit);
    ws.set_dates(task, inherit).unwrap();
    ws.set_recurrence(task, Some(RecurrenceRule::Daily { every: 1 }))
        .unwrap();
    assert!(!ws.tasks[&task].dates.inherit);
    ws.set_dates(other, dated(1, 2)).unwrap();
    assert_eq!(dates(&ws, task), (Some(day(22)), Some(day(27))));
    ws.validate().unwrap();
}

#[test]
fn inherited_dates_follow_a_recurring_parent_and_reach_other_devices() {
    let initial = Workspace::new();
    let mut source = initial.clone();
    let day = |day| NaiveDate::from_ymd_opt(2026, 5, day).unwrap();
    // The child has the lower ID, so its dates are synced before its parent's.
    let child = source.create_task(None, TaskKind::Task, "Child").unwrap();
    let parent = source
        .create_task(None, TaskKind::Project, "Parent")
        .unwrap();
    source.move_task(child, Some(parent), 0).unwrap();
    source
        .set_dates(
            parent,
            TaskDates {
                due: Some(day(1)),
                ..Default::default()
            },
        )
        .unwrap();
    source
        .set_dates(
            child,
            TaskDates {
                inherit: true,
                ..Default::default()
            },
        )
        .unwrap();
    source
        .set_recurrence(parent, Some(RecurrenceRule::Daily { every: 7 }))
        .unwrap();
    let mut replica = initial.clone();
    for operation in source.record_diff_operations(&initial) {
        replica.apply_remote_operation(&operation).unwrap();
    }
    let before = source.clone();
    source.complete_task_at(parent, day(1)).unwrap();
    assert_eq!(source.tasks[&child].dates.due, Some(day(8)));
    for operation in source.record_diff_operations(&before) {
        replica.apply_remote_operation(&operation).unwrap();
    }
    let copy = replica.task_by_uuid(source.tasks[&child].uuid).unwrap();
    assert_eq!(copy.dates, source.tasks[&child].dates);
    assert!(copy.dates.inherit);
}

#[test]
fn batch_date_edits_keep_the_workspace_valid() {
    let mut ws = Workspace::new();
    let day = |day| NaiveDate::from_ymd_opt(2026, 5, day).unwrap();
    let plain = ws.create_task(None, TaskKind::Task, "Plain").unwrap();
    let weekly = ws.create_task(None, TaskKind::Task, "Weekly").unwrap();
    for id in [plain, weekly] {
        ws.set_dates(
            id,
            TaskDates {
                start: Some(day(9)),
                due: Some(day(10)),
                ..Default::default()
            },
        )
        .unwrap();
    }
    ws.set_recurrence(weekly, Some(RecurrenceRule::Daily { every: 7 }))
        .unwrap();
    ws.batch_shift_due_dates(&[plain, weekly], -5).unwrap();
    ws.validate().unwrap();
    assert_eq!(ws.tasks[&plain].dates.start, Some(day(5)));
    ws.batch_set_start_date(&[plain, weekly], Some(day(12)))
        .unwrap();
    ws.validate().unwrap();
    assert_eq!(ws.tasks[&weekly].dates.due, Some(day(12)));
    // A calendar recurrence needs its due date, so nothing changes.
    assert!(ws.batch_set_due_date(&[plain, weekly], None).is_err());
    assert_eq!(ws.tasks[&plain].dates.due, Some(day(12)));
}
