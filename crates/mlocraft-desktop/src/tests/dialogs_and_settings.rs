use super::*;

#[test]
fn options_modal_drafts_and_lifecycle() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-options-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());

    // Default state
    assert_eq!(app.options_selected_page, OptionsPage::Appearance);
    assert!(app.options_data_file_expanded);
    assert!(app.options_general_expanded);
    assert!(!app.show_options_modal);
    assert!(!app.options_draft_initialized);

    // Open options
    app.show_options_modal = true;
    app.init_options_drafts();
    assert!(app.options_draft_initialized);
    assert_eq!(app.options_draft_appearance, app.appearance);
    assert_eq!(app.options_draft_theme, app.theme);
    assert_eq!(
        app.options_draft_show_reminder_alerts,
        app.show_reminder_alerts
    );

    // Modify draft appearance
    app.options_draft_appearance.importance_urgency = false;
    app.options_draft_appearance.markdown_notes = false;
    app.options_draft_theme = AppTheme::Light;
    assert!(app.has_pending_options_changes());
    // Original app state is untouched
    assert!(app.appearance.importance_urgency);
    assert!(app.appearance.markdown_notes);
    assert_eq!(app.theme, AppTheme::Dark);

    // Apply changes
    app.apply_options_drafts();
    assert!(!app.has_pending_options_changes());
    assert!(!app.appearance.importance_urgency);
    assert!(!app.appearance.markdown_notes);
    assert_eq!(app.theme, AppTheme::Light);
    // Profile was persisted cleanly to disk
    assert!(!app.profile_dirty);

    // Switch pages
    app.options_selected_page = OptionsPage::ThemesAndFormatting;
    assert_eq!(app.options_selected_page, OptionsPage::ThemesAndFormatting);
    app.options_selected_page = OptionsPage::Behaviour;
    assert_eq!(app.options_selected_page, OptionsPage::Behaviour);
    app.options_selected_page = OptionsPage::TodoOrdering;
    assert_eq!(app.options_selected_page, OptionsPage::TodoOrdering);

    // Test collapse/expand
    app.options_data_file_expanded = false;
    assert!(!app.options_data_file_expanded);
    app.options_data_file_expanded = true;
    assert!(app.options_data_file_expanded);
}

#[test]
fn notes_toolbar_and_formatting_actions() {
    // 1. Bold wrap and unwrap
    let (t1, sel1) = apply_notes_format("Hello world", Some([6, 11]), NotesFormatAction::Bold);
    assert_eq!(t1, "Hello **world**");
    assert_eq!(sel1, [6, 15]);

    let (t2, sel2) = apply_notes_format(&t1, Some(sel1), NotesFormatAction::Bold);
    assert_eq!(t2, "Hello world");
    assert_eq!(sel2, [6, 11]);

    // 2. Bold with empty selection inserts placeholder
    let (t3, sel3) = apply_notes_format("", None, NotesFormatAction::Bold);
    assert_eq!(t3, "**bold**");
    assert_eq!(sel3, [2, 6]);

    // 3. Italic wrap and unwrap
    let (t4, sel4) = apply_notes_format("My task item", Some([3, 7]), NotesFormatAction::Italic);
    assert_eq!(t4, "My *task* item");
    assert_eq!(sel4, [3, 9]);

    let (t5, sel5) = apply_notes_format(&t4, Some(sel4), NotesFormatAction::Italic);
    assert_eq!(t5, "My task item");
    assert_eq!(sel5, [3, 7]);

    // 4. Highlight / Underline
    let (t6, sel6) =
        apply_notes_format("Important note", Some([0, 9]), NotesFormatAction::Highlight);
    assert_eq!(t6, "<u>Important</u> note");
    assert_eq!(sel6, [0, 16]);

    let (t7, sel7) = apply_notes_format(&t6, Some(sel6), NotesFormatAction::Highlight);
    assert_eq!(t7, "Important note");
    assert_eq!(sel7, [0, 9]);

    // 5. Headings 1 through 6
    let (h1, _) = apply_notes_format("Section Title", Some([3, 3]), NotesFormatAction::Heading(1));
    assert_eq!(h1, "# Section Title");

    let (h2, _) = apply_notes_format(&h1, Some([4, 4]), NotesFormatAction::Heading(2));
    assert_eq!(h2, "## Section Title");

    let (h3, _) = apply_notes_format(&h2, Some([5, 5]), NotesFormatAction::Heading(3));
    assert_eq!(h3, "### Section Title");

    let (h4, _) = apply_notes_format(&h3, Some([5, 5]), NotesFormatAction::Heading(4));
    assert_eq!(h4, "#### Section Title");

    let (h5, _) = apply_notes_format(&h4, Some([5, 5]), NotesFormatAction::Heading(5));
    assert_eq!(h5, "##### Section Title");

    let (h6, _) = apply_notes_format(&h5, Some([5, 5]), NotesFormatAction::Heading(6));
    assert_eq!(h6, "###### Section Title");

    // 6. Normal strips headings, lists, quotes
    let (n1, _) = apply_notes_format(&h6, Some([5, 5]), NotesFormatAction::Normal);
    assert_eq!(n1, "Section Title");

    // 7. Bullet list toggle
    let (bl1, _) = apply_notes_format(
        "First item\nSecond item",
        Some([0, 10]),
        NotesFormatAction::BulletList,
    );
    assert_eq!(bl1, "- First item\nSecond item");

    let (bl2, _) = apply_notes_format(&bl1, Some([0, 10]), NotesFormatAction::BulletList);
    assert_eq!(bl2, "First item\nSecond item");

    // 8. Quote toggle
    let (q1, _) = apply_notes_format("A wise quote", Some([2, 5]), NotesFormatAction::Quote);
    assert_eq!(q1, "> A wise quote");

    let (q2, _) = apply_notes_format(&q1, Some([4, 6]), NotesFormatAction::Quote);
    assert_eq!(q2, "A wise quote");

    // 9. Code block
    let (cb1, _) = apply_notes_format("let x = 42;", Some([0, 11]), NotesFormatAction::CodeBlock);
    assert_eq!(cb1, "```\nlet x = 42;\n```");
}

#[test]
fn inspector_tabs_view_and_edit_modes() {
    let mut app = DesktopApp::new();
    // Default starts in Tab 2: Edit Task Properties (inspector_edit_mode = true)
    assert!(app.inspector_edit_mode);

    // Switching to View Task Properties (Tab 1 or Alt+Q)
    app.inspector_edit_mode = false;
    assert!(!app.inspector_edit_mode);

    // Toggling back to Edit Task Properties (Tab 2 or Alt+Q)
    app.inspector_edit_mode = !app.inspector_edit_mode;
    assert!(app.inspector_edit_mode);

    // Verify UI rendering in View Task Properties mode does not panic
    let ctx = egui::Context::default();
    let task_id = app
        .workspace
        .create_task(None, TaskKind::Task, "Test Task")
        .unwrap();
    app.workspace
        .set_notes(task_id, "Some **bold** and *italic* notes".to_string())
        .unwrap();
    let _ = app.workspace.set_dates(
        task_id,
        TaskDates {
            start: Some(Local::now().date_naive()),
            due: Some(Local::now().date_naive()),
            completed: None,
            ..Default::default()
        },
    );
    app.selected = Some(task_id);

    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            app.inspector(ui);
        });
    });

    // Switch to edit mode and render without panic
    app.inspector_edit_mode = true;
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            app.inspector(ui);
        });
    });

    // Test all extra properties in View Task Properties mode
    let ctx_id = app.workspace.create_context("Home").unwrap();
    if let Some(t) = app.workspace.tasks.get_mut(&task_id) {
        t.contexts.insert(ctx_id);
        t.effort_points = Some(5);
    }
    let flag_id = app
        .workspace
        .flags
        .keys()
        .next()
        .copied()
        .unwrap_or(FlagId(1));
    let _ = app.workspace.set_task_flag(task_id, Some(flag_id));
    let _ = app.workspace.set_goal(task_id, GoalKind::Week);
    let _ = app.workspace.set_starred(task_id, true);

    app.inspector_edit_mode = false;
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            app.inspector(ui);
        });
    });
}

#[test]
fn interactive_date_selection_and_popup_parity() {
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();
    let today = Local::now().date_naive();

    // 1. Create task with start and due date
    let t1 = app
        .workspace
        .create_task(None, TaskKind::Task, "Deliver package")
        .unwrap();
    let due_date = today + ChronoDuration::days(3);
    app.update_dates(t1, Some(today), Some(due_date));
    assert_eq!(app.workspace.tasks[&t1].dates.start, Some(today));
    assert_eq!(app.workspace.tasks[&t1].dates.due, Some(due_date));

    // 2. Lock period moves start date along when due date shifts
    app.lock_period = true;
    let new_due = today + ChronoDuration::days(5);
    let delta = new_due - due_date;
    let expected_start = today + delta;
    app.update_dates(t1, Some(expected_start), Some(new_due));
    assert_eq!(app.workspace.tasks[&t1].dates.start, Some(expected_start));
    assert_eq!(app.workspace.tasks[&t1].dates.due, Some(new_due));

    // 3. Render task row with interactive date cell in egui
    app.select(t1);
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            app.render_task_row(ui, t1, 0, false, today, None);
        });
    });

    // 4. Test render_interactive_due_cell with and without date
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let _ = app.render_interactive_due_cell(ui, "test_due_cell", Some(today), today);
            let _ = app.render_interactive_due_cell(ui, "test_empty_due", None, today);
        });
    });

    // 5. Test batch date setting and clamping
    let t2 = app
        .workspace
        .create_task(None, TaskKind::Task, "Second task")
        .unwrap();
    let batch_due = today + ChronoDuration::days(7);
    let _ = app.workspace.batch_set_due_date(&[t1, t2], Some(batch_due));
    assert_eq!(app.workspace.tasks[&t1].dates.due, Some(batch_due));
    assert_eq!(app.workspace.tasks[&t2].dates.due, Some(batch_due));

    // 6. Test start date clamping when due is moved before start (e.g. setting due date to Tomorrow)
    let tomorrow = today + ChronoDuration::days(1);
    let next_week = today + ChronoDuration::days(7);
    app.update_dates(t1, Some(next_week), Some(next_week));
    assert_eq!(app.workspace.tasks[&t1].dates.start, Some(next_week));
    // Now set due to tomorrow while start was next week: start must be clamped to tomorrow
    app.update_dates(t1, Some(next_week), Some(tomorrow));
    assert_eq!(app.workspace.tasks[&t1].dates.start, Some(tomorrow));
    assert_eq!(app.workspace.tasks[&t1].dates.due, Some(tomorrow));
    assert!(app.notice.is_none());

    // Clear batch due dates
    let _ = app.workspace.batch_set_due_date(&[t1, t2], None);
    assert_eq!(app.workspace.tasks[&t1].dates.due, None);
    assert_eq!(app.workspace.tasks[&t2].dates.due, None);
}

#[test]
fn menu_bar_and_native_menu_actions_parity() {
    let mut app = DesktopApp::new();
    let ctx = egui::Context::default();

    // 1. View switching actions
    app.handle_menu_string_id("view_actions", &ctx);
    assert_eq!(app.view, View::Actions);
    app.handle_menu_string_id("view_inbox", &ctx);
    assert_eq!(app.view, View::Inbox);
    app.handle_menu_string_id("view_starred", &ctx);
    assert_eq!(app.view, View::Starred);
    app.handle_menu_string_id("view_projects", &ctx);
    assert_eq!(app.view, View::Projects);
    app.handle_menu_string_id("view_goals", &ctx);
    assert_eq!(app.view, View::Goals);
    app.handle_menu_string_id("view_review", &ctx);
    assert_eq!(app.view, View::Review);
    app.handle_menu_string_id("view_due_next_7_days", &ctx);
    assert_eq!(app.view, View::DueSoon);
    app.handle_menu_string_id("view_outline", &ctx);
    assert_eq!(app.view, View::Outline);

    // 2. Task creation and manipulation
    app.handle_menu_string_id("task_new", &ctx);
    let task_id = app.selected.expect("new task selected");
    assert_eq!(app.workspace.tasks[&task_id].title, "New task");

    // Starred toggle
    app.handle_menu_string_id("task_starred_toggle", &ctx);
    assert!(app.workspace.tasks[&task_id].starred);

    // Goal setting
    app.handle_menu_string_id("goal:week", &ctx);
    assert_eq!(app.workspace.tasks[&task_id].goal, GoalKind::Week);

    // Completion toggle
    app.handle_menu_string_id("task_complete_toggle", &ctx);
    assert_eq!(app.workspace.tasks[&task_id].status, TaskStatus::Completed);
    app.handle_menu_string_id("task_complete_toggle", &ctx);
    assert_eq!(app.workspace.tasks[&task_id].status, TaskStatus::Active);

    // Subtask creation
    app.handle_menu_string_id("task_new_subtask", &ctx);
    let subtask_id = app.selected.expect("new subtask selected");
    assert_eq!(app.workspace.tasks[&subtask_id].parent, Some(task_id));

    // Advanced recursive branch completion
    app.select(task_id);
    app.handle_menu_string_id("task_adv_complete_branch", &ctx);
    assert_eq!(app.workspace.tasks[&task_id].status, TaskStatus::Completed);
    assert_eq!(
        app.workspace.tasks[&subtask_id].status,
        TaskStatus::Completed
    );

    app.handle_menu_string_id("task_adv_uncomplete_branch", &ctx);
    assert_eq!(app.workspace.tasks[&task_id].status, TaskStatus::Active);
    assert_eq!(app.workspace.tasks[&subtask_id].status, TaskStatus::Active);

    // 3. Modals and helpers
    app.handle_menu_string_id("sync_now", &ctx);
    assert!(app.sync_status.contains("Connect a device"));
    app.handle_menu_string_id("sync_log", &ctx);
    assert!(app.show_sync_log_modal);

    app.handle_menu_string_id("help_topics", &ctx);
    assert!(app.show_help_modal);

    app.handle_menu_string_id("help_shortcuts", &ctx);
    assert!(app.show_shortcuts_modal);

    app.handle_menu_string_id("help_about", &ctx);
    assert!(app.show_about_modal);

    app.handle_menu_string_id("sync_cloud", &ctx);
    assert!(app.show_options_modal);
    assert_eq!(app.options_selected_page, OptionsPage::WifiSync);

    app.handle_menu_string_id("view_rapid_task_entry", &ctx);
    assert!(app.show_rapid_task_entry);

    // 4. Render all modals via egui to ensure layout without panic
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        app.render_modals(ctx);
    });

    // 5. Test Rapid Task Entry creation logic
    let created = app
        .workspace
        .import_outline_with_options(None, "Buy milk @Errands", true)
        .expect("rapid import outline");
    assert_eq!(created.len(), 1);
    assert!(app
        .workspace
        .tasks
        .values()
        .any(|t| t.title.contains("Buy milk")));
}

#[test]
fn desktop_drag_and_drop_lifecycle_and_reordering() {
    let file_path = std::env::temp_dir().join(format!(
        "mlocraft-dragdrop-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
    ));
    let mut app = DesktopApp::from_file_path(file_path, Vec::new());
    let t1 = app
        .workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let t2 = app
        .workspace
        .create_task(None, TaskKind::Task, "Second")
        .unwrap();
    let t3 = app
        .workspace
        .create_task(None, TaskKind::Task, "Third")
        .unwrap();

    let inbox = app.workspace.inbox_id().unwrap();
    assert_eq!(app.workspace.roots, vec![inbox, t1, t2, t3]);

    // 1. Reorder t3 Before t1 via drag-and-drop
    app.dragging_task = Some(t3);
    app.drop_target = Some(DropTarget {
        target_id: t1,
        position: DropPosition::Before,
        rect: egui::Rect::ZERO,
        depth: 0,
    });
    app.apply_drag_and_drop();
    assert_eq!(app.workspace.roots, vec![inbox, t3, t1, t2]);
    assert!(app.dragging_task.is_none());
    assert!(app.drop_target.is_none());

    // 2. Reorder t3 After t2 via drag-and-drop
    app.dragging_task = Some(t3);
    app.drop_target = Some(DropTarget {
        target_id: t2,
        position: DropPosition::After,
        rect: egui::Rect::ZERO,
        depth: 0,
    });
    app.apply_drag_and_drop();
    assert_eq!(app.workspace.roots, vec![inbox, t1, t2, t3]);

    // 3. Multi-selection drag: select t2 and t3, drop Into t1
    app.multi_selected.insert(t2);
    app.multi_selected.insert(t3);
    app.cached_visible_ids = vec![t1, t2, t3];
    app.dragging_task = Some(t2);
    app.drop_target = Some(DropTarget {
        target_id: t1,
        position: DropPosition::Into,
        rect: egui::Rect::ZERO,
        depth: 0,
    });
    app.apply_drag_and_drop();
    assert_eq!(app.workspace.tasks[&t1].kind, TaskKind::Project);
    assert_eq!(app.workspace.tasks[&t1].children, vec![t2, t3]);
    assert_eq!(app.workspace.roots, vec![inbox, t1]);
    assert!(app.expanded.contains(&t1));

    // 4. Test drag preview rendering does not panic
    let ctx = egui::Context::default();
    app.dragging_task = Some(t1);
    app.drop_target = Some(DropTarget {
        target_id: t2,
        position: DropPosition::After,
        rect: egui::Rect::ZERO,
        depth: 1,
    });
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        app.render_drag_preview(ctx, egui::pos2(150.0, 200.0));
    });

    // 5. Test Escape key cancellation in handle_drag_drop_lifecycle
    let mut raw_input = egui::RawInput::default();
    raw_input.events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::default(),
    });
    let _ = ctx.run(raw_input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            app.handle_drag_drop_lifecycle(ui);
        });
    });
    assert!(app.dragging_task.is_none());
    assert!(app.drop_target.is_none());
}
