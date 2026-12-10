use super::*;

#[test]
fn saved_view_duplicate_and_group_hotkey_ordering() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-view-dup-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());

    // Create initial view
    let view_id = app
        .workspace
        .create_saved_view_full(
            "Work Focus",
            ViewFilter {
                sort_by: ViewSort::DueDate,
                secondary_sort_by: Some(ViewSort::Priority),
                include_closed_contexts: false,
                ..ViewFilter::default()
            },
            Some("Work".into()),
            5,
            Some("Alt+1".into()),
        )
        .unwrap();

    // Load into app
    app.load_saved_draft(view_id);
    assert_eq!(app.saved_name, "Work Focus");
    assert_eq!(app.saved_group_name, "Work");
    assert_eq!(app.saved_order, 5);
    assert_eq!(app.saved_hotkey, "Alt+1");
    assert_eq!(app.saved_sort_by, ViewSort::DueDate);
    assert_eq!(app.saved_secondary_sort_by, Some(ViewSort::Priority));
    assert!(!app.saved_include_closed_contexts);

    // Duplicate view
    app.duplicate_view(view_id);
    let dup_id = match app.view {
        View::Saved(id) => id,
        _ => panic!("Expected View::Saved after duplicate"),
    };
    assert_ne!(dup_id, view_id);
    assert_eq!(app.saved_name, "Work Focus (copy)");
    assert_eq!(app.saved_group_name, "Work");
    assert_eq!(app.saved_order, 6);
    assert!(app.saved_hotkey.is_empty()); // hotkey reset on copy

    // Update dup view fields and save
    app.saved_name = "Work Focus 2".into();
    app.saved_hotkey = "Alt+2".into();
    app.saved_order = 10;
    app.save_view();

    let updated = app.workspace.views.get(&dup_id).unwrap();
    assert_eq!(updated.name, "Work Focus 2");
    assert_eq!(updated.hotkey.as_deref(), Some("Alt+2"));
    assert_eq!(updated.order, 10);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn saved_view_export_import_modal_roundtrip_and_multi_sort() {
    let mut app = DesktopApp::new();
    let today = NaiveDate::from_ymd_opt(2026, 10, 18).unwrap();

    // Create tasks with different due dates and priorities
    let t1 = app
        .workspace
        .create_task(None, TaskKind::Task, "Task 1")
        .unwrap();
    app.workspace
        .set_dates(
            t1,
            TaskDates {
                due: Some(today),
                ..Default::default()
            },
        )
        .unwrap();
    app.workspace.set_scoring(t1, 0, 10, None).unwrap();

    let t2 = app
        .workspace
        .create_task(None, TaskKind::Task, "Task 2")
        .unwrap();
    app.workspace
        .set_dates(
            t2,
            TaskDates {
                due: Some(today),
                ..Default::default()
            },
        )
        .unwrap();
    app.workspace.set_scoring(t2, 0, 90, None).unwrap();

    // Create view with primary sort DueDate and secondary sort Urgency
    let v1 = app
        .workspace
        .create_saved_view_full(
            "Exportable View",
            ViewFilter {
                sort_by: ViewSort::DueDate,
                secondary_sort_by: Some(ViewSort::Urgency),
                ..ViewFilter::default()
            },
            Some("Reports".into()),
            1,
            Some("Alt+5".into()),
        )
        .unwrap();

    // Test export JSON
    let json = app.workspace.export_saved_views_json(Some(&[v1])).unwrap();
    assert!(json.contains("Exportable View"));
    assert!(json.contains("Reports"));

    // Simulate desktop import modal preview & import
    let parsed = Workspace::parse_saved_views_export_json(&json).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].name, "Exportable View");

    let mut app2 = DesktopApp::new();
    let imported = app2.workspace.import_saved_views(parsed).unwrap();
    assert_eq!(imported.len(), 1);
    let imported_view = app2.workspace.views.get(&imported[0]).unwrap();
    assert_eq!(imported_view.name, "Exportable View");
    assert_eq!(imported_view.filter.sort_by, ViewSort::DueDate);
    assert_eq!(
        imported_view.filter.secondary_sort_by,
        Some(ViewSort::Urgency)
    );
    assert_eq!(imported_view.group.as_deref(), Some("Reports"));

    // Test TabFilter secondary_sort_by capture and apply
    app.sidebar_filter_sort_by = "Due Date".into();
    app.sidebar_filter_secondary_sort_by = "Urgency".into();
    let captured = app.capture_tab_filter();
    assert_eq!(captured.sort_by, "Due Date");
    assert_eq!(captured.secondary_sort_by, "Urgency");

    app.sidebar_filter_secondary_sort_by = "(none)".into();
    app.apply_tab_filter(&captured);
    assert_eq!(app.sidebar_filter_secondary_sort_by, "Urgency");
}

#[test]
fn desktop_reporting_modal_and_formats_and_scopes() {
    let mut app = DesktopApp::new();
    let proj = app
        .workspace
        .create_task(None, TaskKind::Project, "Enterprise System")
        .unwrap();
    app.workspace
        .set_notes(proj, "Architectural Blueprint Confidential")
        .unwrap();

    let task1 = app
        .workspace
        .create_task(Some(proj), TaskKind::Task, "Database Schema")
        .unwrap();
    app.workspace
        .set_dates(
            task1,
            TaskDates {
                start: Some(NaiveDate::from_ymd_opt(2026, 10, 1).unwrap()),
                due: Some(NaiveDate::from_ymd_opt(2026, 10, 20).unwrap()),
                completed: None,
                ..Default::default()
            },
        )
        .unwrap();

    // 1. Open report dialog without branch
    app.open_report_dialog(None);
    assert!(app.show_report_modal);
    assert_eq!(app.report_scope_kind, 1); // Current view
    assert!(app.report_title.contains("MLoCraft Report"));
    assert!(!app.report_preview_text.is_empty());

    // 2. Open report dialog for specific branch
    app.open_report_dialog(Some(proj));
    assert!(app.show_report_modal);
    assert_eq!(app.report_scope_kind, 2); // Selected branch
    assert_eq!(app.report_target_branch, Some(proj));
    assert!(app.report_title.contains("Enterprise System"));

    // 3. Test HTML format
    app.report_format = ReportFormat::Html;
    let html = app.build_report_content();
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("@media print"));
    assert!(html.contains("Enterprise System"));
    assert!(html.contains("Database Schema"));
    assert!(html.contains("Architectural Blueprint Confidential"));

    // 4. Test Hide Private
    app.report_hide_private = true;
    let html_no_priv = app.build_report_content();
    assert!(!html_no_priv.contains("Architectural Blueprint Confidential"));
    app.report_hide_private = false;

    // 5. Test Markdown format
    app.report_format = ReportFormat::Markdown;
    let md = app.build_report_content();
    assert!(md.contains("# Branch: Enterprise System"));
    assert!(md.contains("- [ ] [Project] Enterprise System"));
    assert!(md.contains("  - [ ] Database Schema"));
    assert!(md.contains("  > Architectural Blueprint Confidential"));

    // 6. Test Plain Text format
    app.report_format = ReportFormat::Text;
    let txt = app.build_report_content();
    assert!(txt.contains("Branch: Enterprise System"));
    assert!(txt.contains("[ ] [Project] Enterprise System"));
    assert!(txt.contains("[ ] Database Schema"));

    // 7. Test current_view_task_ids
    app.set_view(View::Outline);
    let ids = app.current_view_task_ids();
    assert!(ids.contains(&proj));
}

#[test]
fn desktop_dashboards_navigation_and_kanban_pane_switch() {
    let mut app = DesktopApp::new();
    assert!(!app.workspace.dashboards.is_empty());
    let (first_id, first_dash) = app.workspace.dashboards.iter().next().unwrap();
    let dash_id = *first_id;
    let dash_name = first_dash.name.clone();

    // Switch to dashboard view
    app.set_view(View::Dashboard(dash_id));
    assert_eq!(app.view, View::Dashboard(dash_id));

    // Test active view icon and title
    let (icon, title) = app.active_view_icon_and_title();
    assert_eq!(icon, NavIcon::Dashboard);
    assert_eq!(title, dash_name);

    // Create tasks and test moving across panes
    let t1 = app
        .workspace
        .create_task(None, TaskKind::Task, "Design Mockups")
        .unwrap();

    // Create a custom Kanban dashboard
    let kanban_id = app
        .workspace
        .add_dashboard(
            "My Kanban".to_string(),
            3,
            vec![
                DashboardPane {
                    id: 1,
                    title: "Backlog".to_string(),
                    target: DashboardViewTarget::Inbox,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
                DashboardPane {
                    id: 2,
                    title: "In Progress".to_string(),
                    target: DashboardViewTarget::Actions,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
                DashboardPane {
                    id: 3,
                    title: "Done".to_string(),
                    target: DashboardViewTarget::CompletedRecently,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
            ],
        )
        .unwrap();

    app.set_view(View::Dashboard(kanban_id));
    let kanban = app.workspace.dashboard(kanban_id).unwrap().clone();
    assert_eq!(kanban.panes.len(), 3);

    // Move task to "Done" pane
    let done_pane = &kanban.panes[2];
    let moved = app.workspace.move_task_to_pane(t1, done_pane, None);
    assert!(moved.is_ok());
    let task = app.workspace.tasks.get(&t1).unwrap();
    assert_eq!(task.status, TaskStatus::Completed);
    assert!(task.dates.completed.is_some());

    // Test dashboard duplication and removal
    let dup_id = app.workspace.duplicate_dashboard(kanban_id).unwrap();
    assert_eq!(
        app.workspace.dashboard(dup_id).unwrap().name,
        "Copy of My Kanban"
    );

    assert!(app.workspace.remove_dashboard(dup_id).is_ok());
    assert!(app.workspace.dashboard(dup_id).is_err());
}

#[test]
fn desktop_automations_modal_and_execution_toasts() {
    let mut app = DesktopApp::new();
    assert!(!app.workspace.automations.is_empty());

    // Test adding custom automation rule: When task completed, star it and notify
    let rule_id = app
        .workspace
        .add_automation_rule(
            "Auto Star on Done".to_string(),
            AutomationEvent::TaskCompleted,
            AutomationCondition::default(),
            vec![
                AutomationAction::SetStarred { starred: true },
                AutomationAction::ShowNotification {
                    message: "Great job completing task!".to_string(),
                },
            ],
        )
        .unwrap();

    assert!(app.workspace.automation_rule(rule_id).is_ok());

    // Create a task
    let task_id = app
        .workspace
        .create_task(None, TaskKind::Task, "Finish proposal")
        .unwrap();
    assert!(!app.workspace.tasks.get(&task_id).unwrap().starred);

    // Complete the task through set_completed which invokes complete_task_with_actions and dispatch_executed_actions
    app.set_completed(task_id, true);

    // Verify task was starred by automation action
    let task = app.workspace.tasks.get(&task_id).unwrap();
    assert_eq!(task.status, TaskStatus::Completed);
    assert!(task.starred);

    // Verify toast was added to notification_toasts
    assert!(app
        .notification_toasts
        .iter()
        .any(|(msg, _)| msg.contains("Great job completing task!")));

    // Test manual execution of automation actions
    let actions = vec![
        ExecutedAction {
            rule_id: AutomationRuleId(99),
            rule_name: "Test Rule".to_string(),
            task_id,
            task_title: "Test Task".to_string(),
            action: AutomationAction::ShowNotification {
                message: "Manual toast alert".to_string(),
            },
        },
        ExecutedAction {
            rule_id: AutomationRuleId(100),
            rule_name: "Test Rule 2".to_string(),
            task_id,
            task_title: "Test Task".to_string(),
            action: AutomationAction::ExecuteCommand {
                command: "echo test".to_string(),
            },
        },
    ];
    app.dispatch_executed_actions(&actions);
    assert_eq!(app.notice, Some("⚙ Executed: echo test".to_string()));
    assert!(app
        .notification_toasts
        .iter()
        .any(|(msg, _)| msg == "Manual toast alert"));
}

#[test]
fn desktop_auto_formatting_modal_and_rendering() {
    let mut app = DesktopApp::new();
    let today = Local::now().date_naive();

    // 1. Verify seeded defaults
    assert_eq!(app.workspace.formatting_rules.len(), 4);
    assert!(!app.show_auto_formatting_modal);

    // 2. Open modal state
    app.show_auto_formatting_modal = true;
    assert!(app.show_auto_formatting_modal);

    // 3. Create task and check default styling
    let task_id = app
        .workspace
        .create_task(None, TaskKind::Task, "Important Report")
        .unwrap();

    // Add a custom rule matching "Important"
    let rule_id = app
        .workspace
        .add_formatting_rule(
            "Important Keyword",
            FormattingCondition {
                title_contains: Some("Important".into()),
                ..Default::default()
            },
            TaskTextStyle {
                bold: true,
                italic: true,
                strikethrough: false,
                color_rgb: Some([236, 72, 153]), // Pink
            },
        )
        .unwrap();

    let style = app.workspace.evaluate_task_style(task_id, today);
    assert!(style.bold);
    assert!(style.italic);
    assert_eq!(style.color_rgb, Some([236, 72, 153]));

    // 4. Test reordering rule
    let initial_pos = app
        .workspace
        .formatting_rules
        .iter()
        .position(|r| r.id == rule_id)
        .unwrap();
    app.workspace.move_formatting_rule(rule_id, true).unwrap();
    let new_pos = app
        .workspace
        .formatting_rules
        .iter()
        .position(|r| r.id == rule_id)
        .unwrap();
    assert_eq!(new_pos, initial_pos - 1);

    // 5. Test disabling rule
    let mut rule = app.workspace.formatting_rule(rule_id).unwrap().clone();
    rule.enabled = false;
    app.workspace.update_formatting_rule(rule).unwrap();

    let style_disabled = app.workspace.evaluate_task_style(task_id, today);
    assert!(!style_disabled.italic);

    // 6. Test removing rule
    app.workspace.remove_formatting_rule(rule_id).unwrap();
    assert_eq!(app.workspace.formatting_rules.len(), 4);

    // 7. Test reset to defaults
    app.workspace.formatting_rules.clear();
    assert!(app.workspace.formatting_rules.is_empty());
    app.workspace.seed_default_formatting_rules();
    assert_eq!(app.workspace.formatting_rules.len(), 4);
}

#[test]
fn desktop_multi_selection_and_batch_actions() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-batch-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let today = Local::now().date_naive();

    // 1. Create 4 tasks
    let t1 = app
        .workspace
        .create_task(None, TaskKind::Task, "Task 1")
        .unwrap();
    let t2 = app
        .workspace
        .create_task(None, TaskKind::Task, "Task 2")
        .unwrap();
    let t3 = app
        .workspace
        .create_task(None, TaskKind::Task, "Task 3")
        .unwrap();
    let t4 = app
        .workspace
        .create_task(None, TaskKind::Task, "Task 4")
        .unwrap();

    // Single select
    app.select(t1);
    assert_eq!(app.selected, Some(t1));
    assert_eq!(app.multi_selected.len(), 1);
    assert!(app.multi_selected.contains(&t1));

    // Toggle multi-select
    app.toggle_multi_select(t3);
    assert_eq!(app.multi_selected.len(), 2);
    assert!(app.multi_selected.contains(&t1));
    assert!(app.multi_selected.contains(&t3));

    app.toggle_multi_select(t1);
    assert_eq!(app.multi_selected.len(), 1);
    assert!(app.multi_selected.contains(&t3));
    assert_eq!(app.selected, Some(t3));

    // Range multi-select
    let visible = vec![t1, t2, t3, t4];
    app.select(t1);
    app.range_multi_select(t3, &visible);
    assert_eq!(app.multi_selected.len(), 3);
    assert!(app.multi_selected.contains(&t1));
    assert!(app.multi_selected.contains(&t2));
    assert!(app.multi_selected.contains(&t3));
    assert_eq!(app.selected, Some(t3));

    // Select all visible
    app.select_all_visible(&visible);
    assert_eq!(app.multi_selected.len(), 4);

    // Clear multi selection
    app.clear_multi_selection();
    assert_eq!(app.multi_selected.len(), 1);

    // Batch operations
    let sel = vec![t2, t3, t4];
    app.multi_selected = sel.iter().copied().collect();
    assert_eq!(app.multi_selected.len(), 3);

    // Batch star
    app.workspace.batch_set_starred(&sel, true).unwrap();
    assert!(app.workspace.tasks.get(&t2).unwrap().starred);
    assert!(app.workspace.tasks.get(&t3).unwrap().starred);
    assert!(app.workspace.tasks.get(&t4).unwrap().starred);

    // Batch scoring
    app.batch_importance_draft = 85;
    app.batch_urgency_draft = 90;
    app.batch_effort_draft = 45;
    app.workspace
        .batch_set_scoring(
            &sel,
            Some(app.batch_importance_draft),
            Some(app.batch_urgency_draft),
            Some(Some(app.batch_effort_draft)),
        )
        .unwrap();
    let t2_task = app.workspace.tasks.get(&t2).unwrap();
    assert_eq!(t2_task.importance, 85);
    assert_eq!(t2_task.urgency, 90);
    assert_eq!(t2_task.effort_points, Some(45));

    // Batch due dates & shifts
    app.workspace.batch_set_due_date(&sel, Some(today)).unwrap();
    app.workspace.batch_shift_due_dates(&sel, 3).unwrap();
    assert_eq!(
        app.workspace.tasks.get(&t2).unwrap().dates.due,
        Some(today + ChronoDuration::days(3))
    );

    // Batch move to parent container
    let folder = app
        .workspace
        .create_task(None, TaskKind::Folder, "Target Folder")
        .unwrap();
    app.workspace
        .batch_move_to_parent(&sel, Some(folder))
        .unwrap();
    assert_eq!(app.workspace.tasks.get(&t2).unwrap().parent, Some(folder));
    assert_eq!(app.workspace.tasks.get(&t3).unwrap().parent, Some(folder));
    assert_eq!(app.workspace.tasks.get(&t4).unwrap().parent, Some(folder));

    // Batch trash
    app.workspace.batch_trash(&sel, today).unwrap();
    assert!(app.workspace.tasks.get(&t2).unwrap().deleted_at.is_some());
    assert!(app.workspace.tasks.get(&t3).unwrap().deleted_at.is_some());
    assert!(app.workspace.tasks.get(&t4).unwrap().deleted_at.is_some());
    assert!(app.workspace.tasks.get(&t1).unwrap().deleted_at.is_none());
}
