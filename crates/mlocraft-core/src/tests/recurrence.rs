use super::*;

#[test]
fn context_inclusions_expand_filters_and_prevent_cycles_with_and_or_modes() {
    let mut workspace = Workspace::new();
    let home = workspace.create_context("Home").unwrap();
    let computer = workspace.create_context("Computer").unwrap();
    let work = workspace.create_context("Work").unwrap();

    // Home includes Computer
    workspace.add_context_inclusion(home, computer).unwrap();

    // Prevent self and cycle inclusion
    assert!(matches!(
        workspace.add_context_inclusion(computer, computer),
        Err(CoreError::SelfContextInclusion)
    ));
    assert!(matches!(
        workspace.add_context_inclusion(computer, home),
        Err(CoreError::ContextCycle)
    ));

    let task1 = workspace
        .create_task(None, TaskKind::Task, "Computer chore")
        .unwrap();
    let mut contexts = BTreeSet::new();
    contexts.insert(computer);
    workspace.set_task_contexts(task1, contexts).unwrap();

    let task2 = workspace
        .create_task(None, TaskKind::Task, "Office work")
        .unwrap();
    let mut contexts2 = BTreeSet::new();
    contexts2.insert(work);
    workspace.set_task_contexts(task2, contexts2).unwrap();

    let today = date(2026, 1, 1);

    // Filter by "Home" should match task1 because Home includes Computer (AC-W02)
    let mut home_filter_contexts = BTreeSet::new();
    home_filter_contexts.insert(home);
    let filter_home = ViewFilter {
        contexts: home_filter_contexts,
        ..Default::default()
    };
    let matches = workspace.query(&filter_home, today);
    assert_eq!(matches, vec![task1]);

    // AND mode: Home AND Work -> none match
    let mut both = BTreeSet::new();
    both.insert(home);
    both.insert(work);
    let filter_and = ViewFilter {
        contexts: both.clone(),
        context_mode: ContextFilterMode::All,
        ..Default::default()
    };
    assert!(workspace.query(&filter_and, today).is_empty());

    // OR mode: Home OR Work -> task1 and task2 match
    let filter_or = ViewFilter {
        contexts: both,
        context_mode: ContextFilterMode::Any,
        ..Default::default()
    };
    assert_eq!(workspace.query(&filter_or, today), vec![task1, task2]);
}

#[test]
fn import_outline_builds_hierarchies_and_infers_projects() {
    let mut workspace = Workspace::new();
    let text = "\
Project Alpha
    Task A1
    Task A2
        Task A2.1
Standalone Task
";
    let roots = workspace.import_outline(None, text).unwrap();
    assert_eq!(roots.len(), 2);

    let alpha = roots[0];
    let standalone = roots[1];

    assert_eq!(workspace.tasks[&alpha].kind, TaskKind::Project);
    assert_eq!(workspace.tasks[&standalone].kind, TaskKind::Task);

    assert_eq!(workspace.tasks[&alpha].children.len(), 2);
    let a1 = workspace.tasks[&alpha].children[0];
    let a2 = workspace.tasks[&alpha].children[1];

    assert_eq!(workspace.tasks[&a1].kind, TaskKind::Task);
    assert_eq!(workspace.tasks[&a2].kind, TaskKind::Project);

    assert_eq!(workspace.tasks[&a2].children.len(), 1);
    let a21 = workspace.tasks[&a2].children[0];
    assert_eq!(workspace.tasks[&a21].kind, TaskKind::Task);
    assert_eq!(workspace.tasks[&a21].title, "Task A2.1");

    workspace.validate().unwrap();
}

#[test]
fn export_csv_escapes_and_formats_tree_correctly() {
    let mut workspace = Workspace::new();
    let p = workspace
        .create_task(None, TaskKind::Project, "Project \"Quotes\", and commas")
        .unwrap();
    workspace.set_notes(p, "Multi\nline").unwrap();
    let t = workspace
        .create_task(Some(p), TaskKind::Task, "Subtask")
        .unwrap();

    let csv = workspace.export_csv();
    assert!(csv.starts_with("id,parent_id,kind,status,title,notes,start,due,completed,contexts\n"));
    assert!(csv.contains("\"Project \"\"Quotes\"\", and commas\""));
    assert!(csv.contains("\"Multi\nline\""));
    assert!(csv.contains(&format!("{},{},task,active,Subtask", t.0, p.0)));
}

#[test]
fn goals_can_be_assigned_and_filtered_in_queries() {
    let mut workspace = Workspace::new();
    let t_none = workspace
        .create_task(None, TaskKind::Task, "No goal")
        .unwrap();
    let t_week = workspace
        .create_task(None, TaskKind::Task, "Week goal")
        .unwrap();
    let t_month = workspace
        .create_task(None, TaskKind::Task, "Month goal")
        .unwrap();
    let t_year = workspace
        .create_task(None, TaskKind::Task, "Year goal")
        .unwrap();

    workspace.set_goal(t_week, GoalKind::Week).unwrap();
    workspace.set_goal(t_month, GoalKind::Month).unwrap();
    workspace.set_goal(t_year, GoalKind::Year).unwrap();

    assert_eq!(workspace.tasks[&t_none].goal, GoalKind::None);
    assert_eq!(workspace.tasks[&t_week].goal, GoalKind::Week);
    assert_eq!(workspace.tasks[&t_month].goal, GoalKind::Month);
    assert_eq!(workspace.tasks[&t_year].goal, GoalKind::Year);

    let today = date(2026, 1, 1);
    let filter_all = ViewFilter::default();
    assert_eq!(
        workspace.query(&filter_all, today),
        vec![t_none, t_week, t_month, t_year]
    );

    let filter_week = ViewFilter {
        goal: Some(GoalKind::Week),
        ..Default::default()
    };
    assert_eq!(workspace.query(&filter_week, today), vec![t_week]);

    let filter_month = ViewFilter {
        goal: Some(GoalKind::Month),
        ..Default::default()
    };
    assert_eq!(workspace.query(&filter_month, today), vec![t_month]);

    let filter_none = ViewFilter {
        goal: Some(GoalKind::None),
        ..Default::default()
    };
    assert_eq!(workspace.query(&filter_none, today), vec![t_none]);
}

#[test]
fn periodic_review_tracks_pending_dates_and_advances_by_interval() {
    let mut workspace = Workspace::new();
    let t1 = workspace
        .create_task(None, TaskKind::Task, "Review recurring")
        .unwrap();
    let t2 = workspace
        .create_task(None, TaskKind::Task, "Review once")
        .unwrap();
    let t3 = workspace
        .create_task(None, TaskKind::Task, "Review future")
        .unwrap();
    let t_completed = workspace
        .create_task(None, TaskKind::Task, "Completed with review")
        .unwrap();

    workspace
        .set_review(t1, Some(date(2026, 5, 10)), Some(7))
        .unwrap();
    workspace
        .set_review(t2, Some(date(2026, 5, 12)), None)
        .unwrap();
    workspace
        .set_review(t3, Some(date(2026, 5, 20)), Some(14))
        .unwrap();
    workspace
        .set_review(t_completed, Some(date(2026, 5, 10)), Some(7))
        .unwrap();
    workspace
        .set_status_at(t_completed, TaskStatus::Completed, date(2026, 5, 10))
        .unwrap();

    // On May 10, only t1 is pending (t_completed is excluded, t2 and t3 are in future)
    assert_eq!(workspace.pending_reviews(date(2026, 5, 10)), vec![t1]);

    // On May 15, both t1 and t2 are pending
    assert_eq!(workspace.pending_reviews(date(2026, 5, 15)), vec![t1, t2]);

    // Marking t1 reviewed on May 10 advances by 7 days to May 17
    workspace.mark_reviewed_at(t1, date(2026, 5, 10)).unwrap();
    assert_eq!(workspace.tasks[&t1].review_date, Some(date(2026, 5, 17)));
    assert_eq!(
        workspace.pending_reviews(date(2026, 5, 10)),
        Vec::<TaskId>::new()
    );

    // Marking t2 reviewed on May 15 clears review_date (since interval is None)
    workspace.mark_reviewed_at(t2, date(2026, 5, 15)).unwrap();
    assert_eq!(workspace.tasks[&t2].review_date, None);
    assert_eq!(
        workspace.pending_reviews(date(2026, 5, 15)),
        Vec::<TaskId>::new()
    );

    // On May 20, t1 (due May 17) and t3 (due May 20) are pending
    assert_eq!(workspace.pending_reviews(date(2026, 5, 20)), vec![t1, t3]);
}

#[test]
fn trash_soft_deletes_subtree_blocks_actions_skips_queries_and_restores_or_empties() {
    let mut workspace = Workspace::new();
    let proj = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let sub = workspace
        .create_task(Some(proj), TaskKind::Project, "Subproject")
        .unwrap();
    let task = workspace
        .create_task(Some(sub), TaskKind::Task, "Task")
        .unwrap();
    let other = workspace
        .create_task(None, TaskKind::Task, "Other")
        .unwrap();
    workspace.add_dependency(other, task).unwrap();

    let today = date(2026, 6, 1);
    workspace.trash_task(proj, today).unwrap();

    // Entire subtree is marked deleted
    assert_eq!(workspace.tasks[&proj].deleted_at, Some(today));
    assert_eq!(workspace.tasks[&sub].deleted_at, Some(today));
    assert_eq!(workspace.tasks[&task].deleted_at, Some(today));
    assert_eq!(workspace.tasks[&other].deleted_at, None);

    // Only proj is returned as trashed root
    assert_eq!(workspace.trashed_roots(), vec![proj]);

    // Action blockers reflect deletion
    let blockers = workspace.action_blockers(task, today).unwrap();
    assert!(blockers.contains(&ActionBlocker::Deleted { task: proj }));
    assert!(blockers.contains(&ActionBlocker::Deleted { task }));

    // Other is blocked because its dependency task is in trash
    let other_blockers = workspace.action_blockers(other, today).unwrap();
    assert!(matches!(
        other_blockers.first(),
        Some(ActionBlocker::WaitingForDependencies { .. })
    ));

    // Queries skip trashed items
    assert_eq!(workspace.next_actions(today), Vec::<TaskId>::new());
    assert_eq!(
        workspace.query_actions(ActionQueryMode::All, today),
        vec![other]
    );
    assert_eq!(workspace.query(&ViewFilter::default(), today), vec![other]);
    assert_eq!(workspace.project_progress(proj).unwrap().percentage(), None);
    let csv = workspace.export_csv();
    assert!(!csv.contains("Subproject"));
    assert!(!csv.contains("Task"));
    assert!(csv.contains("Other"));

    // Sequential project test with deleted sibling
    let seq = workspace
        .create_task(None, TaskKind::Project, "Seq")
        .unwrap();
    workspace
        .set_project_mode(seq, ProjectMode::Sequential)
        .unwrap();
    let c1 = workspace
        .create_task(Some(seq), TaskKind::Task, "Child 1")
        .unwrap();
    let c2 = workspace
        .create_task(Some(seq), TaskKind::Task, "Child 2")
        .unwrap();
    workspace.trash_task(c1, today).unwrap();
    assert_eq!(workspace.next_actions(today), vec![c2]);

    // Restoring a subtask whose parent is still deleted re-parents to roots
    workspace.restore_task(sub).unwrap();
    assert_eq!(workspace.tasks[&sub].deleted_at, None);
    assert_eq!(workspace.tasks[&task].deleted_at, None);
    assert_eq!(workspace.tasks[&sub].parent, None);
    assert!(workspace.roots.contains(&sub));
    assert_eq!(workspace.tasks[&task].parent, Some(sub));
    workspace.validate().unwrap();

    // Empty trash permanently removes all soft-deleted items
    let removed_count = workspace.empty_trash();
    assert_eq!(removed_count, 2); // proj and c1
    assert!(!workspace.tasks.contains_key(&proj));
    assert!(!workspace.tasks.contains_key(&c1));
    assert!(workspace.tasks.contains_key(&sub));
    assert!(workspace.tasks.contains_key(&task));
    assert!(workspace.trashed_roots().is_empty());
    workspace.validate().unwrap();
}

#[test]
fn promote_and_demote_alter_hierarchy_with_validations_and_auto_promotions() {
    let mut workspace = Workspace::new();
    let root = workspace
        .create_task(None, TaskKind::Project, "Root")
        .unwrap();
    let t1 = workspace
        .create_task(Some(root), TaskKind::Task, "T1")
        .unwrap();
    let t2 = workspace
        .create_task(Some(root), TaskKind::Task, "T2")
        .unwrap();

    // Cannot promote a root task
    assert!(matches!(
        workspace.promote_task(root),
        Err(CoreError::CannotPromoteRoot)
    ));

    // First sibling cannot be demoted
    assert!(matches!(
        workspace.demote_task(t1),
        Err(CoreError::NoPrecedingSibling)
    ));

    // Demoting t2 indents it under preceding sibling t1, auto-promoting t1 to Project
    workspace.demote_task(t2).unwrap();
    assert_eq!(workspace.tasks[&t1].kind, TaskKind::Project);
    assert_eq!(workspace.tasks[&t1].children, vec![t2]);
    assert_eq!(workspace.tasks[&t2].parent, Some(t1));
    assert_eq!(workspace.tasks[&root].children, vec![t1]);
    workspace.validate().unwrap();

    // Promoting t2 outdents it to grandparent 'root' right after 't1'
    workspace.promote_task(t2).unwrap();
    assert_eq!(workspace.tasks[&t2].parent, Some(root));
    assert_eq!(workspace.tasks[&root].children, vec![t1, t2]);
    assert!(workspace.tasks[&t1].children.is_empty());
    workspace.validate().unwrap();

    // Promoting t2 again outdents it to workspace roots right after 'root'
    workspace.promote_task(t2).unwrap();
    assert_eq!(workspace.tasks[&t2].parent, None);
    assert_eq!(workspace.roots, vec![root, t2]);
    assert_eq!(workspace.tasks[&root].children, vec![t1]);
    workspace.validate().unwrap();
}

#[test]
fn duplicate_task_deep_copies_subtree_and_remaps_internal_dependencies() {
    let mut workspace = Workspace::new();
    let ext = workspace.create_task(None, TaskKind::Task, "Ext").unwrap();
    let proj = workspace
        .create_task(None, TaskKind::Project, "Template")
        .unwrap();
    let t1 = workspace
        .create_task(Some(proj), TaskKind::Task, "Step 1")
        .unwrap();
    let t2 = workspace
        .create_task(Some(proj), TaskKind::Task, "Step 2")
        .unwrap();

    workspace.add_dependency(t2, t1).unwrap();
    workspace.add_dependency(t2, ext).unwrap();

    let clone_id = workspace.duplicate_task(proj).unwrap();
    assert_eq!(workspace.tasks[&clone_id].title, "Template (copy)");
    assert_eq!(workspace.roots, vec![ext, proj, clone_id]);

    let clone_children = &workspace.tasks[&clone_id].children;
    assert_eq!(clone_children.len(), 2);
    let c1 = clone_children[0];
    let c2 = clone_children[1];

    assert_eq!(workspace.tasks[&c1].title, "Step 1");
    assert_eq!(workspace.tasks[&c2].title, "Step 2");
    assert_eq!(workspace.tasks[&c1].parent, Some(clone_id));
    assert_eq!(workspace.tasks[&c2].parent, Some(clone_id));

    // c2 depends on c1 (remapped from t1) and ext (external dependency preserved)
    assert!(workspace.tasks[&c2].dependencies.contains(&c1));
    assert!(!workspace.tasks[&c2].dependencies.contains(&t1));
    assert!(workspace.tasks[&c2].dependencies.contains(&ext));

    workspace.validate().unwrap();
}

#[test]
fn copied_branches_keep_snapshot_order_and_remap_dependencies_on_paste() {
    let mut workspace = Workspace::new();
    let external = workspace
        .create_task(None, TaskKind::Task, "External")
        .unwrap();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let first = workspace
        .create_task(Some(project), TaskKind::Task, "First")
        .unwrap();
    let trashed = workspace
        .create_task(Some(project), TaskKind::Task, "Old")
        .unwrap();
    let second = workspace
        .create_task(None, TaskKind::Task, "Second")
        .unwrap();
    let destination = workspace
        .create_task(None, TaskKind::Task, "Destination")
        .unwrap();
    workspace.add_dependency(first, external).unwrap();
    workspace.add_dependency(second, first).unwrap();
    workspace.set_notes(first, "A note").unwrap();
    workspace.trash_task(trashed, date(2026, 10, 18)).unwrap();

    let copied = workspace
        .copy_task_branches(&[second, first, project])
        .unwrap();
    assert_eq!(copied.root_count(), 2);
    assert_eq!(copied.outline_text(), "Project\n\tFirst\nSecond");
    workspace.set_title(first, "Changed later").unwrap();
    workspace.remove_task(second).unwrap();

    let pasted = workspace
        .paste_task_branches(&copied, Some(destination), 0, true)
        .unwrap();
    assert_eq!(workspace.tasks[&destination].kind, TaskKind::Project);
    assert_eq!(workspace.tasks[&destination].children, pasted);
    let cloned_first = workspace.tasks[&pasted[0]].children[0];
    assert_eq!(workspace.tasks[&cloned_first].title, "First");
    assert_eq!(workspace.tasks[&cloned_first].notes, "A note");
    assert_eq!(workspace.tasks[&pasted[0]].children, vec![cloned_first]);
    assert_eq!(
        workspace.tasks[&cloned_first].dependencies,
        BTreeSet::from([external])
    );
    assert_eq!(
        workspace.tasks[&pasted[1]].dependencies,
        BTreeSet::from([cloned_first])
    );
    workspace.validate().unwrap();
}

#[test]
fn moving_cut_branches_preserves_ids_order_and_is_atomic_on_cycle() {
    let mut workspace = Workspace::new();
    let first = workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let anchor = workspace
        .create_task(None, TaskKind::Task, "Anchor")
        .unwrap();
    let third = workspace
        .create_task(None, TaskKind::Task, "Third")
        .unwrap();
    let fourth = workspace
        .create_task(None, TaskKind::Task, "Fourth")
        .unwrap();

    workspace
        .move_task_branches(&[first, fourth], None, Some(anchor))
        .unwrap();
    assert_eq!(workspace.roots, vec![anchor, first, fourth, third]);
    assert_eq!(workspace.tasks[&first].id, first);
    assert_eq!(workspace.tasks[&fourth].id, fourth);

    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let child = workspace
        .create_task(Some(project), TaskKind::Task, "Child")
        .unwrap();
    let roots_before = workspace.roots.clone();
    assert!(workspace
        .move_task_branches(&[project], Some(child), None)
        .is_err());
    assert_eq!(workspace.roots, roots_before);
    assert_eq!(workspace.tasks[&child].kind, TaskKind::Task);

    workspace
        .move_task_branches(&[first], Some(child), None)
        .unwrap();
    assert_eq!(workspace.tasks[&child].kind, TaskKind::Project);
    assert_eq!(workspace.tasks[&child].children, vec![first]);
    assert_eq!(workspace.tasks[&first].parent, Some(child));
    workspace.validate().unwrap();
}

#[test]
fn task_drag_and_drop_reorder_and_reparent() {
    let mut workspace = Workspace::new();
    let t1 = workspace
        .create_task(None, TaskKind::Task, "Task 1")
        .unwrap();
    let t2 = workspace
        .create_task(None, TaskKind::Task, "Task 2")
        .unwrap();
    let t3 = workspace
        .create_task(None, TaskKind::Task, "Task 3")
        .unwrap();
    let t4 = workspace
        .create_task(None, TaskKind::Task, "Task 4")
        .unwrap();

    assert_eq!(workspace.roots, vec![t1, t2, t3, t4]);

    // 1. Move t4 Before t1 (to root position 0)
    workspace
        .reorder_or_reparent_tasks(&[t4], t1, DropPosition::Before)
        .unwrap();
    assert_eq!(workspace.roots, vec![t4, t1, t2, t3]);

    // 2. Move t4 After t2
    workspace
        .reorder_or_reparent_tasks(&[t4], t2, DropPosition::After)
        .unwrap();
    assert_eq!(workspace.roots, vec![t1, t2, t4, t3]);

    // 3. Move t3 and t4 Before t2
    workspace
        .reorder_or_reparent_tasks(&[t3, t4], t2, DropPosition::Before)
        .unwrap();
    assert_eq!(workspace.roots, vec![t1, t3, t4, t2]);

    // 4. Move t3 Into t1 (t1 promotes from Task to Project, t3 becomes child)
    assert_eq!(workspace.tasks[&t1].kind, TaskKind::Task);
    workspace
        .reorder_or_reparent_tasks(&[t3], t1, DropPosition::Into)
        .unwrap();
    assert_eq!(workspace.tasks[&t1].kind, TaskKind::Project);
    assert_eq!(workspace.tasks[&t1].children, vec![t3]);
    assert_eq!(workspace.tasks[&t3].parent, Some(t1));
    assert_eq!(workspace.roots, vec![t1, t4, t2]);

    // 5. Move t4 and t2 Into t1
    workspace
        .reorder_or_reparent_tasks(&[t4, t2], t1, DropPosition::Into)
        .unwrap();
    assert_eq!(workspace.tasks[&t1].children, vec![t3, t4, t2]);
    assert_eq!(workspace.roots, vec![t1]);

    // 6. Inside t1, reorder t2 Before t4
    workspace
        .reorder_or_reparent_tasks(&[t2], t4, DropPosition::Before)
        .unwrap();
    assert_eq!(workspace.tasks[&t1].children, vec![t3, t2, t4]);

    // 7. Cycle check: moving t1 Into its descendant t4 must fail
    assert!(matches!(
        workspace.reorder_or_reparent_tasks(&[t1], t4, DropPosition::Into),
        Err(CoreError::HierarchyCycle)
    ));
    // Cycle check: moving t1 Before its descendant t4 must fail
    assert!(matches!(
        workspace.reorder_or_reparent_tasks(&[t1], t4, DropPosition::Before),
        Err(CoreError::HierarchyCycle)
    ));

    // 8. Inbox protection: moving inbox Into any task must fail
    let inbox = workspace.ensure_inbox();
    assert!(matches!(
        workspace.reorder_or_reparent_tasks(&[inbox], t1, DropPosition::Into),
        Err(CoreError::InboxProtected)
    ));
    assert!(matches!(
        workspace.reorder_or_reparent_tasks(&[inbox], t4, DropPosition::Before),
        Err(CoreError::InboxProtected)
    ));

    // 9. Dropping task onto itself is a safe no-op for Before/After
    workspace
        .reorder_or_reparent_tasks(&[t2], t2, DropPosition::Before)
        .unwrap();
    assert_eq!(workspace.tasks[&t1].children, vec![t3, t2, t4]);

    workspace.validate().unwrap();
}

#[test]
fn pasting_into_another_workspace_drops_unrelated_references_and_invalid_targets_are_atomic() {
    let mut source = Workspace::new();
    let external = source
        .create_task(None, TaskKind::Task, "External")
        .unwrap();
    let branch = source.create_task(None, TaskKind::Task, "Branch").unwrap();
    let context = source.create_context("Home").unwrap();
    source.add_task_context(branch, context).unwrap();
    source.add_dependency(branch, external).unwrap();
    let copied = source.copy_task_branches(&[branch]).unwrap();

    let mut target = Workspace::new();
    let before = serde_json::to_value(&target).unwrap();
    assert!(target
        .paste_task_branches(&copied, Some(TaskId(999)), 0, false)
        .is_err());
    assert_eq!(serde_json::to_value(&target).unwrap(), before);
    let pasted = target.paste_task_branches(&copied, None, 0, false).unwrap();
    assert!(target.tasks[&pasted[0]].contexts.is_empty());
    assert!(target.tasks[&pasted[0]].dependencies.is_empty());
    target.validate().unwrap();
}

#[test]
fn clone_task_branch_with_anchor_shifts_all_dates_and_resets_occurrences() {
    let mut workspace = Workspace::new();
    let proj = workspace
        .create_task(None, TaskKind::Project, "Sprint")
        .unwrap();
    workspace
        .set_dates(
            proj,
            TaskDates {
                start: Some(date(2026, 3, 1)),
                due: Some(date(2026, 3, 15)),
                completed: None,
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_review(proj, Some(date(2026, 3, 10)), Some(7))
        .unwrap();

    let t1 = workspace
        .create_task(Some(proj), TaskKind::Task, "Weekly Meeting")
        .unwrap();
    workspace
        .set_dates(
            t1,
            TaskDates {
                start: Some(date(2026, 3, 2)),
                due: Some(date(2026, 3, 5)),
                completed: None,
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(
            t1,
            Some(RecurrenceRule::Weekly {
                every: 1,
                days: WeekdaySet::default(),
            }),
        )
        .unwrap();
    workspace.complete_task_at(t1, date(2026, 3, 5)).unwrap();
    assert_eq!(workspace.tasks[&t1].occurrences.len(), 1);

    let t2 = workspace
        .create_task(Some(proj), TaskKind::Task, "Release")
        .unwrap();
    workspace
        .set_dates(
            t2,
            TaskDates {
                due: Some(date(2026, 3, 14)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace.add_dependency(t2, t1).unwrap();

    // Clone with anchor on Due date: 2026-03-15 shifted to 2026-04-15 (+31 days)
    let clone_id = workspace
        .clone_task_branch_with_anchor(proj, AnchorDateType::Due, date(2026, 4, 15))
        .unwrap();

    assert_eq!(workspace.tasks[&clone_id].title, "Sprint");
    assert_eq!(workspace.tasks[&clone_id].status, TaskStatus::Active);
    assert_eq!(
        workspace.tasks[&clone_id].dates.due,
        Some(date(2026, 4, 15))
    );
    assert_eq!(
        workspace.tasks[&clone_id].dates.start,
        Some(date(2026, 4, 1))
    );
    assert_eq!(
        workspace.tasks[&clone_id].review_date,
        Some(date(2026, 4, 10))
    );

    let clone_children = &workspace.tasks[&clone_id].children;
    let c1 = clone_children[0];
    let c2 = clone_children[1];

    // c1 status is reset, occurrences cleared, dates and recurrence anchor shifted
    assert_eq!(workspace.tasks[&c1].status, TaskStatus::Active);
    assert_eq!(workspace.tasks[&c1].dates.completed, None);
    assert!(workspace.tasks[&c1].occurrences.is_empty());
    assert_eq!(workspace.tasks[&c1].dates.start, Some(date(2026, 4, 2)));
    assert_eq!(workspace.tasks[&c1].dates.due, Some(date(2026, 4, 5)));
    let rec = workspace.tasks[&c1].recurrence.unwrap();
    assert_eq!(rec.ordinal, 0);
    assert_eq!(rec.anchor, Some(date(2026, 4, 5)));

    // c2 dates shifted and dependency remapped to c1
    assert_eq!(workspace.tasks[&c2].dates.due, Some(date(2026, 4, 14)));
    assert!(workspace.tasks[&c2].dependencies.contains(&c1));
    assert!(!workspace.tasks[&c2].dependencies.contains(&t1));

    workspace.validate().unwrap();

    // Missing anchor date returns error
    let task_no_start = workspace
        .create_task(None, TaskKind::Task, "No start")
        .unwrap();
    assert!(matches!(
        workspace.clone_task_branch_with_anchor(
            task_no_start,
            AnchorDateType::Start,
            date(2026, 5, 1)
        ),
        Err(CoreError::MissingAnchorDate)
    ));
}
