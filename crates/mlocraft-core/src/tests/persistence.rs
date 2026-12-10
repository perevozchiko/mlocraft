use super::*;

#[test]
fn archive_branch_with_stage_interruption_recovery_and_restoration_ac_w06() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-archive-ac-w06-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    fs::create_dir_all(&dir).unwrap();
    let ws_path = dir.join("workspace.json");
    let archive_path = dir.join("archive.json");

    let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).unwrap();

    let mut ws = Workspace::new();
    let ctx = ws.create_context("Home").unwrap();
    let flg = ws.create_flag("Urgent", FlagColor::Red).unwrap();

    // 1. Completed project P1 with completed children C1 and C2
    let p1 = ws
        .create_task(None, TaskKind::Project, "Completed Project 1")
        .unwrap();
    let c1 = ws
        .create_task(Some(p1), TaskKind::Task, "Subtask 1")
        .unwrap();
    let c2 = ws
        .create_task(Some(p1), TaskKind::Task, "Subtask 2")
        .unwrap();
    ws.set_task_contexts(c1, BTreeSet::from([ctx])).unwrap();
    ws.set_task_flag(c2, Some(flg)).unwrap();
    ws.complete_task_at(c1, d(2026, 5, 10)).unwrap();
    ws.complete_task_at(c2, d(2026, 5, 12)).unwrap();
    ws.complete_task_at(p1, d(2026, 5, 12)).unwrap();

    // 2. Open project P2 with completed child C3 and active child C4
    let p2 = ws
        .create_task(None, TaskKind::Project, "Open Project 2")
        .unwrap();
    let c3 = ws
        .create_task(Some(p2), TaskKind::Task, "Completed Child")
        .unwrap();
    let _c4 = ws
        .create_task(Some(p2), TaskKind::Task, "Active Child")
        .unwrap();
    ws.complete_task_at(c3, d(2026, 5, 5)).unwrap();

    // 3. Completed project P3 marked with do_not_archive = true
    let p3 = ws
        .create_task(None, TaskKind::Project, "Protected Project 3")
        .unwrap();
    let c5 = ws
        .create_task(Some(p3), TaskKind::Task, "Protected Child")
        .unwrap();
    ws.set_do_not_archive(p3, true).unwrap();
    ws.complete_task_at(c5, d(2026, 5, 1)).unwrap();
    ws.complete_task_at(p3, d(2026, 5, 1)).unwrap();

    // 4. Completed task T1 with active dependent A1
    let t1 = ws
        .create_task(None, TaskKind::Task, "Dependency Prereq")
        .unwrap();
    ws.complete_task_at(t1, d(2026, 5, 1)).unwrap();
    let a1 = ws
        .create_task(None, TaskKind::Task, "Active Dependent")
        .unwrap();
    ws.add_dependency(a1, t1).unwrap();

    // 5. Old completed task T2 vs Recent completed task T3
    let t2 = ws
        .create_task(None, TaskKind::Task, "Old Completed Task")
        .unwrap();
    ws.complete_task_at(t2, d(2026, 5, 1)).unwrap();
    let t3 = ws
        .create_task(None, TaskKind::Task, "Recent Completed Task")
        .unwrap();
    ws.complete_task_at(t3, d(2026, 9, 1)).unwrap();

    // Save original workspace to disk
    ws.save_json(&ws_path).unwrap();

    // Test filtering behavior:
    // Option with completed_before = 2026-06-01:
    let options = ArchiveOptions {
        scope: ArchiveScope::EntireOutline,
        completed_before: Some(d(2026, 6, 1)),
        require_all_subtasks_completed: true,
        include_do_not_archive: false,
        remove_from_workspace: true,
        purge_permanently: false,
    };

    let (candidates, top_roots) = ws.find_archivable_tasks(&options).unwrap();
    // Eligible: P1 (and c1, c2) and T2
    // Excluded:
    // - P2 and C3 (open project's subtask cannot be archived)
    // - P3 and C5 (do_not_archive is true)
    // - T1 (A1 depends on it)
    // - T3 (completed 2026-09-01, after cutoff 2026-06-01)
    assert!(top_roots.contains(&p1));
    assert!(top_roots.contains(&t2));
    assert!(!top_roots.contains(&p2));
    assert!(!top_roots.contains(&c3));
    assert!(!top_roots.contains(&p3));
    assert!(!top_roots.contains(&t1));
    assert!(!top_roots.contains(&t3));
    assert_eq!(candidates.len(), 4); // p1, c1, c2, t2

    // Override do_not_archive:
    let override_options = ArchiveOptions {
        include_do_not_archive: true,
        ..options.clone()
    };
    let (cand_override, top_override) = ws.find_archivable_tasks(&override_options).unwrap();
    assert!(top_override.contains(&p3));
    assert!(cand_override.contains(&c5));

    // STAGE A INTERRUPTION: Archive write fails before commit
    let invalid_archive_path = dir.join("non_existent_subdir/bad/archive.json");
    let err = ws.archive(Some(&invalid_archive_path), &options);
    assert!(err.is_err(), "archive must fail on invalid path");
    // Workspace in memory and on disk is completely unchanged
    assert!(ws.tasks.contains_key(&p1));
    assert!(ws.tasks.contains_key(&t2));
    let on_disk_ws = Workspace::load_json(&ws_path).unwrap();
    assert!(on_disk_ws.tasks.contains_key(&p1));
    assert!(on_disk_ws.tasks.contains_key(&t2));

    // CORRUPTED ARCHIVE FILE SAFETY:
    // If an existing archive file is damaged, archive must reject it and NOT overwrite
    fs::write(&archive_path, b"NOT_VALID_JSON_CORRUPT").unwrap();
    let err = ws.archive(Some(&archive_path), &options);
    assert!(err.is_err(), "archive must reject damaged archive file");
    // Verify damaged file was not overwritten:
    assert_eq!(fs::read(&archive_path).unwrap(), b"NOT_VALID_JSON_CORRUPT");
    // Workspace still has all tasks:
    assert!(ws.tasks.contains_key(&p1));
    fs::remove_file(&archive_path).unwrap();

    // STAGE B INTERRUPTION: Archive succeeds, but simulated crash occurs before workspace save
    let branch_options = ArchiveOptions {
        scope: ArchiveScope::Branch(p1),
        completed_before: None,
        require_all_subtasks_completed: true,
        include_do_not_archive: false,
        remove_from_workspace: true,
        purge_permanently: false,
    };
    let report = ws.archive(Some(&archive_path), &branch_options).unwrap();
    assert_eq!(report.archived_task_count, 3); // p1, c1, c2
    assert_eq!(report.archived_roots, vec![p1]);

    // Simulated crash before `ws.save_json(&ws_path)`:
    // On disk: workspace file still has P1, C1, C2!
    let ws_on_disk = Workspace::load_json(&ws_path).unwrap();
    assert!(ws_on_disk.tasks.contains_key(&p1));
    assert!(ws_on_disk.tasks.contains_key(&c1));
    assert!(ws_on_disk.tasks.contains_key(&c2));
    // And archive file on disk also has the verified archived branch!
    let archive_on_disk = Workspace::load_json(&archive_path).unwrap();
    assert_eq!(archive_on_disk.tasks.len(), 3);
    assert_eq!(archive_on_disk.roots.len(), 1);
    let archived_root_id = archive_on_disk.roots[0];
    assert_eq!(
        archive_on_disk.tasks[&archived_root_id].title,
        "Completed Project 1"
    );

    // Now save workspace to disk (completing the full archive workflow)
    ws.save_json(&ws_path).unwrap();
    let final_ws = Workspace::load_json(&ws_path).unwrap();
    assert!(!final_ws.tasks.contains_key(&p1));
    assert!(!final_ws.tasks.contains_key(&c1));
    assert!(!final_ws.tasks.contains_key(&c2));

    // RESTORATION FROM ARCHIVE:
    // Restore the archived branch P1 back into ws
    let restored_roots = ws
        .restore_from_archive(&archive_path, &[archived_root_id], None)
        .unwrap();
    assert_eq!(restored_roots.len(), 1);
    let restored_p1 = restored_roots[0];
    assert_eq!(ws.tasks[&restored_p1].title, "Completed Project 1");
    assert_eq!(ws.tasks[&restored_p1].kind, TaskKind::Project);
    assert_eq!(ws.tasks[&restored_p1].status, TaskStatus::Completed);
    assert_eq!(ws.tasks[&restored_p1].children.len(), 2);
    let child1 = ws.tasks[&restored_p1].children[0];
    let child2 = ws.tasks[&restored_p1].children[1];
    assert_eq!(ws.tasks[&child1].title, "Subtask 1");
    assert_eq!(ws.tasks[&child1].contexts, BTreeSet::from([ctx]));
    assert_eq!(ws.tasks[&child2].title, "Subtask 2");
    assert_eq!(ws.tasks[&child2].flag, Some(flg));

    // Also test restoring under a target parent (e.g. into P2)
    let restored_under_p2 = ws
        .restore_from_archive(&archive_path, &[archived_root_id], Some(p2))
        .unwrap();
    assert_eq!(restored_under_p2.len(), 1);
    assert_eq!(ws.tasks[&p2].children.last(), Some(&restored_under_p2[0]));

    ws.validate().unwrap();
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn task_links_extraction_formats_and_referencing_backlinks() {
    // Test parsing of various task link formats
    let sample = "Check out task:10 and task://20 also mlocraft://task/30 plus mlocraft:task:40 and [Spec](task:50) or <mlocraft://task/60>. Duplicate task:10 should be deduplicated. Invalid task:abc or task: should be ignored.";
    let extracted = extract_task_links(sample);
    assert_eq!(
        extracted,
        vec![
            TaskId(10),
            TaskId(20),
            TaskId(30),
            TaskId(40),
            TaskId(50),
            TaskId(60)
        ]
    );

    // Test helpers format_task_link and format_task_url
    let mut ws = Workspace::new();
    let task_a = ws
        .create_task(None, TaskKind::Task, "Design Architecture")
        .unwrap();
    let task_b = ws
        .create_task(None, TaskKind::Task, "Implement Parser")
        .unwrap();
    let task_c = ws
        .create_task(None, TaskKind::Task, "Write Documentation")
        .unwrap();
    let prj = ws
        .create_task(None, TaskKind::Project, "Backend Project")
        .unwrap();

    assert_eq!(
        format_task_link(&ws.tasks[&task_a]),
        format!("[Design Architecture](task:{})", task_a.0)
    );
    assert_eq!(
        format_task_url(task_a),
        format!("mlocraft://task/{}", task_a.0)
    );

    // Initially no tasks reference task_a
    assert!(ws.find_task_referencing_tasks(task_a).is_empty());

    // Set notes in task_b and task_c referencing task_a
    let note_b = format!(
        "Depends on {} and also relates to task:999.",
        format_task_link(&ws.tasks[&task_a])
    );
    ws.set_notes(task_b, note_b).unwrap();
    let note_c = format!(
        "See documentation in {} for overview.",
        format_task_url(task_a)
    );
    ws.set_notes(task_c, note_c).unwrap();

    let mut refs = ws.find_task_referencing_tasks(task_a);
    refs.sort();
    let mut expected = vec![task_b, task_c];
    expected.sort();
    assert_eq!(refs, expected);

    let today = NaiveDate::from_ymd_opt(2026, 10, 17).unwrap();

    // Trashing task_c excludes it from referencing tasks
    ws.trash_task(task_c, today).unwrap();
    assert_eq!(ws.find_task_referencing_tasks(task_a), vec![task_b]);

    // Moving task_b under a project preserves task IDs and references remain stable
    ws.move_task(task_b, Some(prj), 0).unwrap();
    assert_eq!(ws.find_task_referencing_tasks(task_a), vec![task_b]);
    assert_eq!(
        extract_task_links(&ws.tasks[&task_b].notes),
        vec![task_a, TaskId(999)]
    );
}

#[test]
fn reminders_snooze_lifecycle_and_bulk_actions() {
    let mut ws = Workspace::new();
    let task_1 = ws.create_task(None, TaskKind::Task, "Task 1").unwrap();
    let task_2 = ws.create_task(None, TaskKind::Task, "Task 2").unwrap();

    let now = NaiveDate::from_ymd_opt(2026, 10, 17)
        .unwrap()
        .and_hms_opt(10, 0, 0)
        .unwrap();

    // Armed reminders in the past
    let past = now - Duration::minutes(30);
    ws.set_reminder(task_1, Some(past)).unwrap();
    ws.set_reminder(task_2, Some(past)).unwrap();

    assert_eq!(ws.missed_reminders(now), vec![task_1, task_2]);

    // Snooze task_1 by 15 minutes
    let until = ws
        .snooze_reminder_by(task_1, now, Duration::minutes(15))
        .unwrap();
    assert_eq!(until, now + Duration::minutes(15));
    assert_eq!(ws.tasks[&task_1].reminder_at, Some(until));
    assert!(!ws.tasks[&task_1].reminder_dismissed);

    // Now only task_2 is missed
    assert_eq!(ws.missed_reminders(now), vec![task_2]);

    // When time advances past 15 min, task_1 is missed again
    let later = now + Duration::minutes(20);
    assert_eq!(ws.missed_reminders(later), vec![task_2, task_1]);

    // Snooze task_1 until tomorrow morning (09:00 AM)
    let tmrw_morning = ws.snooze_reminder_tomorrow_morning(task_1, later).unwrap();
    assert_eq!(
        tmrw_morning,
        NaiveDate::from_ymd_opt(2026, 10, 18)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    );
    assert_eq!(ws.missed_reminders(later), vec![task_2]);

    // Bulk snooze remaining reminders by 1 hour
    let count = ws
        .snooze_all_reminders_by(later, Duration::hours(1))
        .unwrap();
    assert_eq!(count, 1);
    assert!(ws.missed_reminders(later).is_empty());

    // Advance 2 hours: task_2 fires again
    let much_later = later + Duration::hours(2);
    assert_eq!(ws.missed_reminders(much_later), vec![task_2]);

    // Bulk dismiss
    let dismissed = ws.dismiss_all_reminders(much_later).unwrap();
    assert_eq!(dismissed, 1);
    assert!(ws.missed_reminders(much_later).is_empty());
}

#[test]
fn view_export_import_round_trip_and_sanitization() {
    let mut ws = Workspace::new();
    let ctx = ws.create_context("Home").unwrap();
    let flag = ws.create_flag("Urgent", FlagColor::Red).unwrap();

    let v1 = ws
        .create_saved_view_full(
            "Home Actions",
            ViewFilter {
                contexts: BTreeSet::from([ctx]),
                flags: BTreeSet::from([flag]),
                include_closed_contexts: true,
                secondary_sort_by: Some(ViewSort::Caption),
                ..ViewFilter::default()
            },
            Some("Personal".into()),
            1,
            Some("Alt+1".into()),
        )
        .unwrap();

    // Duplicate view
    let v2 = ws.duplicate_saved_view(v1).unwrap();
    assert_eq!(ws.views[&v2].name, "Home Actions (copy)");
    assert_eq!(ws.views[&v2].group, Some("Personal".into()));
    assert_eq!(ws.views[&v2].order, 2);
    assert_eq!(ws.views[&v2].hotkey, None);
    assert!(ws.views[&v2].filter.include_closed_contexts);

    // Export views to JSON
    let json = ws.export_saved_views_json(None).unwrap();
    let parsed = Workspace::parse_saved_views_export_json(&json).unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[0].name, "Home Actions");
    assert_eq!(parsed[0].group, Some("Personal".into()));
    assert_eq!(parsed[0].hotkey, Some("Alt+1".into()));

    // Import into a new workspace without the context or flag
    let mut new_ws = Workspace::new();
    let imported_ids = new_ws.import_saved_views(parsed).unwrap();
    assert_eq!(imported_ids.len(), 2);
    let imported = &new_ws.views[&imported_ids[0]];
    assert_eq!(imported.name, "Home Actions");
    assert_eq!(imported.group, Some("Personal".into()));
    assert_eq!(imported.hotkey, Some("Alt+1".into()));
    // Missing context and flag should be sanitized gracefully
    assert!(imported.filter.contexts.is_empty());
    assert!(imported.filter.flags.is_empty());
    assert!(imported.filter.include_closed_contexts);
    assert_eq!(imported.filter.secondary_sort_by, Some(ViewSort::Caption));
}

#[test]
fn view_closed_contexts_inclusion() {
    let today = date(2026, 10, 18);
    let mut ws = Workspace::new();
    let office = ws.create_context("Office").unwrap();
    ws.set_context_hours(office, true, "09:00-17:00").unwrap();

    let t1 = ws.create_task(None, TaskKind::Task, "Draft email").unwrap();
    ws.set_task_contexts(t1, BTreeSet::from([office])).unwrap();

    // Normally, t1 is blocked by ClosedContexts
    let blockers = ws.action_blockers(t1, today).unwrap();
    assert!(blockers
        .iter()
        .any(|b| matches!(b, ActionBlocker::ClosedContexts { .. })));
    assert!(!ws.next_actions(today).contains(&t1));

    // When include_closed_contexts is false, view excludes t1
    let filter_normal = ViewFilter {
        action_mode: Some(ActionQueryMode::Active),
        include_closed_contexts: false,
        ..ViewFilter::default()
    };
    assert!(!ws.query(&filter_normal, today).contains(&t1));

    // When include_closed_contexts is true, view includes t1!
    let filter_with_closed = ViewFilter {
        action_mode: Some(ActionQueryMode::Active),
        include_closed_contexts: true,
        ..ViewFilter::default()
    };
    assert!(ws.query(&filter_with_closed, today).contains(&t1));
    assert!(ws.direct_matches(&filter_with_closed, today).contains(&t1));
}

#[test]
fn view_multi_sort_primary_and_secondary() {
    let today = date(2026, 10, 18);
    let mut ws = Workspace::new();
    let task_c = ws.create_task(None, TaskKind::Task, "Charlie").unwrap();
    let task_a = ws.create_task(None, TaskKind::Task, "Alpha").unwrap();
    let task_b = ws.create_task(None, TaskKind::Task, "Bravo").unwrap();

    // All 3 have the same due date
    for id in [task_c, task_a, task_b] {
        ws.set_dates(
            id,
            TaskDates {
                due: Some(date(2026, 10, 25)),
                ..TaskDates::default()
            },
        )
        .unwrap();
    }

    // Secondary sort by Caption ascending
    let filter = ViewFilter {
        sort_by: ViewSort::DueDate,
        secondary_sort_by: Some(ViewSort::Caption),
        ..ViewFilter::default()
    };
    let res = ws.query(&filter, today);
    assert_eq!(res, vec![task_a, task_b, task_c]);

    // Secondary sort by Importance (give task_b highest importance)
    ws.set_scoring(task_b, 50, 0, None).unwrap();
    ws.set_scoring(task_c, 30, 0, None).unwrap();
    ws.set_scoring(task_a, 10, 0, None).unwrap();

    let filter_imp = ViewFilter {
        sort_by: ViewSort::DueDate,
        secondary_sort_by: Some(ViewSort::Importance),
        ..ViewFilter::default()
    };
    let res_imp = ws.query(&filter_imp, today);
    assert_eq!(res_imp, vec![task_b, task_c, task_a]);

    // New sorts: Priority, ReviewDate
    ws.set_review(task_a, Some(date(2026, 11, 1)), None)
        .unwrap();
    ws.set_review(task_c, Some(date(2026, 10, 20)), None)
        .unwrap();

    let filter_review = ViewFilter {
        sort_by: ViewSort::ReviewDate,
        ..ViewFilter::default()
    };
    let res_rev = ws.query(&filter_review, today);
    assert_eq!(res_rev, vec![task_c, task_a, task_b]);
}

#[test]
fn saved_view_group_and_hotkey_persistence() {
    let mut ws = Workspace::new();
    let view = ws
        .create_saved_view_full(
            "Work View",
            ViewFilter::default(),
            Some("Work".into()),
            3,
            Some("Alt+2".into()),
        )
        .unwrap();

    let dir = std::env::temp_dir().join(format!(
        "mlocraft-core-view-group-{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");
    ws.save_json(&path).unwrap();

    let loaded = Workspace::load_json(&path).unwrap();
    let loaded_view = &loaded.views[&view];
    assert_eq!(loaded_view.name, "Work View");
    assert_eq!(loaded_view.group, Some("Work".into()));
    assert_eq!(loaded_view.order, 3);
    assert_eq!(loaded_view.hotkey, Some("Alt+2".into()));

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn test_reports_html_markdown_text_generation_and_scopes() {
    let mut ws = Workspace::new();
    let ctx_office = ws.create_context("Office").unwrap();
    let flag_high = ws.create_flag("Urgent", FlagColor::Red).unwrap();

    let proj = ws
        .create_task(
            None,
            TaskKind::Project,
            "Q4 Deliverables <Special> & 'More'",
        )
        .unwrap();
    ws.set_notes(proj, "Confidential Project Strategy Details")
        .unwrap();

    let sub1 = ws
        .create_task(Some(proj), TaskKind::Task, "Build Web Service")
        .unwrap();
    ws.set_task_contexts(sub1, [ctx_office].into()).unwrap();
    ws.set_task_flag(sub1, Some(flag_high)).unwrap();
    // Keep the due date in the future so the report does not mark it OVERDUE.
    let sub1_due = chrono::Local::now().date_naive() + chrono::Duration::days(30);
    ws.set_dates(
        sub1,
        TaskDates {
            start: Some(NaiveDate::from_ymd_opt(2026, 10, 1).unwrap()),
            due: Some(sub1_due),
            completed: None,
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_scoring(sub1, 80, 70, Some(45)).unwrap();
    ws.set_notes(sub1, "API spec: v1/tasks\nMust support OAuth2")
        .unwrap();

    let sub2 = ws
        .create_task(Some(proj), TaskKind::Task, "Completed Documentation")
        .unwrap();
    ws.set_status_at(
        sub2,
        TaskStatus::Completed,
        NaiveDate::from_ymd_opt(2026, 10, 15).unwrap(),
    )
    .unwrap();

    let standalone = ws
        .create_task(None, TaskKind::Task, "Standalone Errands")
        .unwrap();
    ws.set_notes(standalone, "Private Personal Notes").unwrap();

    // 1. HTML Report Full Workspace
    let html_opts = ReportOptions {
        title: "Executive Task Summary".into(),
        scope: ReportScope::FullWorkspace,
        format: ReportFormat::Html,
        include_notes: true,
        include_contexts: true,
        include_flags: true,
        include_dates: true,
        include_status: true,
        include_effort: true,
        include_priority: true,
        hide_private: false,
        show_hierarchy: true,
    };
    let html = ws.generate_report(&html_opts);
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("<title>Executive Task Summary</title>"));
    assert!(html.contains("@media print"));
    assert!(html.contains("window.print()"));
    // HTML escaping
    assert!(html.contains("Q4 Deliverables &lt;Special&gt; &amp; &#39;More&#39;"));
    assert!(html.contains("@Office"));
    assert!(html.contains("⚑ Urgent"));
    assert!(html.contains("style=\"background-color: #ef4444;\""));
    assert!(html.contains("Confidential Project Strategy Details"));
    assert!(html.contains("API spec: v1/tasks"));
    assert!(html.contains("Total: 4")); // proj, sub1, sub2, standalone
    assert!(html.contains("Completed: 1"));

    // 2. Hide Private fields option
    let mut priv_opts = html_opts.clone();
    priv_opts.hide_private = true;
    let priv_html = ws.generate_report(&priv_opts);
    assert!(!priv_html.contains("Confidential Project Strategy Details"));
    assert!(!priv_html.contains("Private Personal Notes"));

    // 3. Markdown Report
    let mut md_opts = html_opts.clone();
    md_opts.format = ReportFormat::Markdown;
    let md = ws.generate_report(&md_opts);
    assert!(md.starts_with("# Executive Task Summary\n"));
    assert!(md.contains("- [ ] [Project] Q4 Deliverables <Special> & 'More'"));
    assert!(md.contains(&format!(
        "  - [ ] Build Web Service ⚑ Urgent @Office (Due: {sub1_due}) (Start: 2026-10-01) [Effort: 45]"
    )));
    assert!(md.contains("  - [x] Completed Documentation (Done: 2026-10-15)"));
    assert!(md.contains("  > Confidential Project Strategy Details"));
    assert!(md.contains("    > API spec: v1/tasks"));

    // 4. Plain Text Report
    let mut txt_opts = html_opts.clone();
    txt_opts.format = ReportFormat::Text;
    let txt = ws.generate_report(&txt_opts);
    assert!(txt.contains("Executive Task Summary"));
    assert!(txt.contains("[ ] [Project] Q4 Deliverables <Special> & 'More'"));
    assert!(txt.contains("[X] Completed Documentation"));

    // 5. Branch Scope
    let branch_opts = ReportOptions {
        scope: ReportScope::Branch(proj),
        format: ReportFormat::Markdown,
        ..ReportOptions::default()
    };
    let branch_md = ws.generate_report(&branch_opts);
    assert!(branch_md.contains("Q4 Deliverables"));
    assert!(branch_md.contains("Build Web Service"));
    assert!(!branch_md.contains("Standalone Errands"));

    // 6. Explicit Tasks Scope
    let explicit_opts = ReportOptions {
        scope: ReportScope::ExplicitTasks(vec![sub1, standalone]),
        format: ReportFormat::Markdown,
        ..ReportOptions::default()
    };
    let explicit_md = ws.generate_report(&explicit_opts);
    assert!(explicit_md.contains("Build Web Service"));
    assert!(explicit_md.contains("Standalone Errands"));
    assert!(!explicit_md.contains("Completed Documentation"));
}

#[test]
fn test_dashboards_crud_duplicate_queries_and_kanban_pane_moving() {
    let mut ws = Workspace::new();
    let today = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();

    let flag_red = ws.create_flag("To Do Flag", FlagColor::Red).unwrap();
    let flag_blue = ws.create_flag("Doing Flag", FlagColor::Blue).unwrap();
    let flag_green = ws.create_flag("Done Flag", FlagColor::Green).unwrap();
    let ctx_office = ws.create_context("Office").unwrap();

    let inbox_id = ws.ensure_inbox();
    let task1 = ws
        .create_task(
            Some(inbox_id),
            TaskKind::Task,
            "Research Workspace Dashboards",
        )
        .unwrap();
    let task2 = ws
        .create_task(None, TaskKind::Task, "Active Project Task")
        .unwrap();
    let _ = ws.set_task_flag(task2, Some(flag_blue));
    let task3 = ws
        .create_task(None, TaskKind::Task, "Finished Goal Task")
        .unwrap();
    let _ = ws.complete_task_at(task3, today);

    // 1. Seed defaults
    assert!(!ws.dashboards.is_empty());
    let initial_count = ws.dashboards.len();

    // 2. Add custom Kanban dashboard
    let kanban_panes = vec![
        DashboardPane {
            id: 10,
            title: "Backlog".to_string(),
            target: DashboardViewTarget::Inbox,
            assign_flag_on_drop: Some(flag_red),
            assign_context_on_drop: None,
        },
        DashboardPane {
            id: 20,
            title: "In Progress".to_string(),
            target: DashboardViewTarget::Actions,
            assign_flag_on_drop: Some(flag_blue),
            assign_context_on_drop: Some(ctx_office),
        },
        DashboardPane {
            id: 30,
            title: "Completed".to_string(),
            target: DashboardViewTarget::CompletedRecently,
            assign_flag_on_drop: Some(flag_green),
            assign_context_on_drop: None,
        },
    ];

    let d_id = ws
        .add_dashboard("Dev Sprint Kanban", 3, kanban_panes.clone())
        .unwrap();
    assert_eq!(ws.dashboards.len(), initial_count + 1);

    let d = ws.dashboard(d_id).unwrap();
    assert_eq!(d.name, "Dev Sprint Kanban");
    assert_eq!(d.columns, 3);
    assert_eq!(d.panes.len(), 3);

    // 3. Query targets
    let backlog_tasks = ws.query_dashboard_target(&kanban_panes[0].target, today);
    assert!(backlog_tasks.contains(&task1));

    let done_tasks = ws.query_dashboard_target(&kanban_panes[2].target, today);
    assert!(done_tasks.contains(&task3));

    // 4. Move task to pane: moving task1 into "In Progress" pane
    // This should assign flag_blue and ctx_office!
    assert_eq!(ws.tasks.get(&task1).unwrap().flag, None);
    assert!(!ws.tasks.get(&task1).unwrap().contexts.contains(&ctx_office));

    ws.move_task_to_pane(task1, &kanban_panes[1], None).unwrap();
    let updated_task1 = ws.tasks.get(&task1).unwrap();
    assert_eq!(updated_task1.flag, Some(flag_blue));
    assert!(updated_task1.contexts.contains(&ctx_office));

    // 5. Duplicate dashboard
    let dup_id = ws.duplicate_dashboard(d_id).unwrap();
    assert_ne!(dup_id, d_id);
    let dup = ws.dashboard(dup_id).unwrap();
    assert_eq!(dup.name, "Copy of Dev Sprint Kanban");
    assert_eq!(dup.columns, 3);
    assert_eq!(dup.panes.len(), 3);

    // 6. Remove dashboard
    ws.remove_dashboard(dup_id).unwrap();
    assert!(ws.dashboard(dup_id).is_err());
}
