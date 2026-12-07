use super::*;

#[test]
fn datetime_field_accepts_empty_and_rejects_garbage() {
    assert_eq!(parse_optional_datetime("  "), Ok(None));
    let parsed = parse_optional_datetime("2026-02-03 09:05")
        .unwrap()
        .unwrap();
    assert_eq!(parsed.to_string(), "2026-02-03 09:05:00");
    assert!(parse_optional_datetime("2026-02-03").is_err());
    assert!(parse_optional_datetime("2026-02-03 25:00").is_err());
}

#[test]
fn column_modes_override_width_and_old_profiles_default_to_auto() {
    let narrow = TableLayout::new(500.0, &ColumnPrefs::default());
    assert!(narrow.icons && !narrow.goal && !narrow.importance);
    let prefs = ColumnPrefs {
        icons: ColumnMode::Hide,
        goal: ColumnMode::Show,
        ..ColumnPrefs::default()
    };
    let custom = TableLayout::new(500.0, &prefs);
    assert!(!custom.icons && custom.goal);
    let wide = TableLayout::new(1500.0, &ColumnPrefs::default());
    assert!(wide.context && wide.progress && wide.importance);

    let profile: DesktopProfile =
        serde_json::from_value(serde_json::json!({ "theme": "dark" })).unwrap();
    assert_eq!(profile.columns, ColumnPrefs::default());
    let partial: ColumnPrefs =
        serde_json::from_value(serde_json::json!({ "goal": "show" })).unwrap();
    assert_eq!(partial.goal, ColumnMode::Show);
    assert_eq!(partial.icons, ColumnMode::Auto);
    assert_eq!(partial.ordered_columns(), default_column_order());

    let mut reordered = partial;
    reordered.move_column(TableColumn::DueDate, -1);
    reordered.move_column(TableColumn::DueDate, -1);
    assert_eq!(reordered.ordered_columns()[2], TableColumn::DueDate);
    assert_eq!(reordered.ordered_columns()[4], TableColumn::Progress);
    let restored: ColumnPrefs =
        serde_json::from_slice(&serde_json::to_vec(&reordered).unwrap()).unwrap();
    assert_eq!(restored.ordered_columns(), reordered.ordered_columns());
    let duplicate: ColumnPrefs = serde_json::from_value(serde_json::json!({
        "order": ["star", "star", "star", "star", "star", "star", "star"]
    }))
    .unwrap();
    assert_eq!(duplicate.ordered_columns()[0], TableColumn::Star);
    assert_eq!(duplicate.ordered_columns().len(), 7);
}

#[test]
fn table_columns_keep_required_cells_and_minimum_tree_width() {
    let narrow = TableLayout::new(200.0, &ColumnPrefs::default());
    assert_eq!(narrow.tree_width, 120.0);
    assert!(narrow.visible(TableColumn::DueDate));
    assert!(narrow.visible(TableColumn::Star));
    assert!(!narrow.visible(TableColumn::Context));
    assert!(!narrow.visible(TableColumn::Icons));

    let wide = TableLayout::new(1500.0, &ColumnPrefs::default());
    for column in default_column_order() {
        assert!(wide.visible(column));
    }
    assert_eq!(TableColumn::DueDate.width(), 95.0);
    assert_eq!(TableColumn::Star.width(), 24.0);
}

#[test]
fn relative_age_uses_largest_whole_unit() {
    let base = NaiveDate::from_ymd_opt(2026, 1, 10)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    let ago = |m: i64| relative_age(base, base - ChronoDuration::minutes(m));
    assert_eq!(ago(0), "just now");
    assert_eq!(ago(1), "1 minute ago");
    assert_eq!(ago(59), "59 minutes ago");
    assert_eq!(ago(60), "1 hour ago");
    assert_eq!(ago(1440), "1 day ago");
    assert_eq!(ago(3000), "2 days ago");
}

#[test]
fn due_and_recent_views_include_seven_day_boundaries() {
    let today = NaiveDate::from_ymd_opt(2026, 10, 17).unwrap();
    let mut workspace = Workspace::new();
    let due_today = workspace
        .create_task(None, TaskKind::Task, "Today")
        .unwrap();
    let due_in_seven = workspace
        .create_task(None, TaskKind::Task, "Seven days")
        .unwrap();
    let due_in_eight = workspace
        .create_task(None, TaskKind::Task, "Eight days")
        .unwrap();
    let completed_seven = workspace
        .create_task(None, TaskKind::Task, "Completed seven days ago")
        .unwrap();
    let completed_eight = workspace
        .create_task(None, TaskKind::Task, "Completed eight days ago")
        .unwrap();
    for (id, offset) in [(due_today, 0), (due_in_seven, 7), (due_in_eight, 8)] {
        workspace
            .set_dates(
                id,
                TaskDates {
                    due: Some(today + ChronoDuration::days(offset)),
                    ..Default::default()
                },
            )
            .unwrap();
    }
    workspace
        .set_status_at(
            completed_seven,
            TaskStatus::Completed,
            today - ChronoDuration::days(7),
        )
        .unwrap();
    workspace
        .set_status_at(
            completed_eight,
            TaskStatus::Completed,
            today - ChronoDuration::days(8),
        )
        .unwrap();

    assert_eq!(
        due_soon_ids(&workspace, today),
        vec![due_today, due_in_seven]
    );
    assert_eq!(
        completed_recently_ids(&workspace, today),
        vec![completed_seven]
    );
}

#[test]
fn active_actions_group_by_context_and_nearest_project() {
    let today = NaiveDate::from_ymd_opt(2026, 10, 17).unwrap();
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Launch")
        .unwrap();
    let task = workspace
        .create_task(Some(project), TaskKind::Task, "Prepare")
        .unwrap();
    let unfiled = workspace.create_task(None, TaskKind::Task, "Call").unwrap();
    let context = workspace.create_context("Office").unwrap();
    workspace
        .set_task_contexts(task, BTreeSet::from([context]))
        .unwrap();

    let by_context = grouped_action_ids(&workspace, today, true);
    assert_eq!(by_context["Office"], vec![task]);
    assert_eq!(by_context["(No Context)"], vec![unfiled]);
    let by_project = grouped_action_ids(&workspace, today, false);
    assert_eq!(by_project["Launch"], vec![task]);
    assert_eq!(by_project["(No Project)"], vec![unfiled]);
}

#[test]
fn filtered_outline_stays_within_selected_branch_and_keeps_tree_order() {
    let today = NaiveDate::from_ymd_opt(2026, 10, 17).unwrap();
    let mut workspace = Workspace::new();
    let left = workspace
        .create_task(None, TaskKind::Project, "Left")
        .unwrap();
    let first = workspace
        .create_task(Some(left), TaskKind::Task, "Match first")
        .unwrap();
    let second = workspace
        .create_task(Some(left), TaskKind::Task, "Match second")
        .unwrap();
    let right = workspace
        .create_task(None, TaskKind::Project, "Right")
        .unwrap();
    let elsewhere = workspace
        .create_task(Some(right), TaskKind::Task, "Match elsewhere")
        .unwrap();
    workspace.trash_task(second, today).unwrap();

    let ids = filtered_tree_ids(&workspace, &[left], |id| {
        workspace.tasks[&id].title.contains("Match")
    });
    assert_eq!(ids, vec![first]);
    assert!(!ids.contains(&elsewhere));
    assert_eq!(
        filtered_tree_ids(&workspace, &[left], |_| true),
        vec![left, first]
    );
}

#[test]
fn action_filter_distinguishes_active_next_and_completed() {
    let today = NaiveDate::from_ymd_opt(2026, 10, 17).unwrap();
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let first = workspace
        .create_task(Some(project), TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(Some(project), TaskKind::Task, "Second")
        .unwrap();
    let done = workspace
        .create_task(Some(project), TaskKind::Task, "Done")
        .unwrap();
    workspace
        .set_status_at(done, TaskStatus::Completed, today)
        .unwrap();

    let active = action_filter_ids(&workspace, "Active", false, today, true).unwrap();
    let next = action_filter_ids(&workspace, "Next Actions", false, today, true).unwrap();
    let completed = action_filter_ids(&workspace, "Completed", false, today, true).unwrap();
    assert!(active.contains(&second));
    assert!(!next.contains(&second));
    assert!(next.contains(&first));
    assert!(completed.contains(&done));
    assert!(!completed.contains(&project));
    assert_eq!(nearest_project_name(&workspace, second), "Project");
}

#[test]
fn outline_hides_trashed_children_and_expands_visible_roots() {
    let today = NaiveDate::from_ymd_opt(2026, 10, 17).unwrap();
    let mut workspace = Workspace::new();
    let folder = workspace
        .create_task(None, TaskKind::Folder, "Home")
        .unwrap();
    let visible = workspace
        .create_task(Some(folder), TaskKind::Task, "Call")
        .unwrap();
    let trashed = workspace
        .create_task(Some(folder), TaskKind::Task, "Old")
        .unwrap();
    workspace.trash_task(trashed, today).unwrap();

    assert_eq!(
        visible_children(&workspace, &workspace.tasks[&folder].children, false),
        vec![visible]
    );
    assert_eq!(
        visible_children(&workspace, &workspace.tasks[&folder].children, true),
        vec![visible, trashed]
    );
    let mut tab = TabState::new(View::Outline);
    expand_root_branches(&mut tab, &workspace);
    assert!(tab.expanded.contains(&folder));
}

#[test]
fn old_profile_opens_saved_view_in_first_tab() {
    let mut workspace = Workspace::new();
    let saved = workspace
        .create_saved_view("Work", ViewFilter::default())
        .unwrap();
    let profile: DesktopProfile = serde_json::from_value(serde_json::json!({
        "selected_saved_view": saved.0,
        "theme": "dark",
        "show_inspector": false
    }))
    .unwrap();

    let (tabs, active) = profile_tabs(&profile, &workspace);
    assert_eq!(active, 0);
    assert_eq!(tabs.len(), 2);
    assert_eq!(tabs[0].view, View::Saved(saved));
    assert_eq!(tabs[0].title, "Outline (planning)");
    assert_eq!(tabs[1].view, View::Actions);
    assert_eq!(tabs[1].title, "To-Do (doing)");
    assert_eq!(profile.theme, AppTheme::Dark);
    assert!(!profile.show_inspector);
    let old_tab: TabState = serde_json::from_value(serde_json::json!({
        "view": "outline",
        "title": "Old tab"
    }))
    .unwrap();
    assert_eq!(old_tab.filter, TabFilter::default());
    assert!(!old_tab.pinned);
}

#[test]
fn pinned_tabs_move_first_resist_close_and_restore_from_profile() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-pinned-tabs-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());
    app.quick_filter_text = "planning".into();
    app.set_tab_pinned(1, true);
    assert_eq!(app.tabs[0].title, "To-Do (doing)");
    assert!(app.tabs[0].pinned);
    assert_eq!(app.active_tab, 1);
    assert_eq!(app.quick_filter_text, "planning");

    app.close_tab(0);
    assert_eq!(app.tabs.len(), 2);
    app.switch_tab(0);
    app.quick_filter_text = "doing".into();
    app.set_tab_pinned(1, true);
    app.set_tab_pinned(0, false);
    assert_eq!(app.tabs[1].title, "To-Do (doing)");
    assert!(!app.tabs[1].pinned);
    assert_eq!(app.active_tab, 1);
    assert_eq!(app.quick_filter_text, "doing");

    app.persist_profile();
    let reopened = DesktopApp::from_file_path(path, Vec::new());
    assert!(reopened.tabs[0].pinned);
    assert!(!reopened.tabs[1].pinned);
    assert_eq!(reopened.active_tab, 1);
    assert_eq!(reopened.quick_filter_text, "doing");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn saved_view_editor_preserves_start_dates_and_flags() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-saved-view-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let flag = *app.workspace.flags.keys().next().unwrap();
    app.saved_text = "report".into();
    app.saved_text_scope = TextScope::Notes;
    app.saved_sort_by = ViewSort::DueDate;
    app.saved_group_by = ViewGroup::Flag;
    app.saved_context_none = true;
    app.saved_start_from = "2026-10-17".into();
    app.saved_start_to = "2026-10-24".into();
    app.saved_hide_undated = true;
    app.saved_flags.insert(flag);
    app.saved_action_mode = Some(ActionQueryMode::Active);
    app.saved_statuses = Some(BTreeSet::from([TaskStatus::Active, TaskStatus::Completed]));
    app.saved_goal = Some(GoalKind::Week);
    app.saved_starred = Some(false);
    let filter = app.draft_filter().unwrap();
    let view = app
        .workspace
        .create_saved_view("This week", filter)
        .unwrap();
    app.new_saved_draft();
    app.load_saved_draft(view);
    assert_eq!(app.saved_start_from, "2026-10-17");
    assert_eq!(app.saved_start_to, "2026-10-24");
    assert!(app.saved_hide_undated);
    assert_eq!(app.saved_flags, BTreeSet::from([flag]));
    assert_eq!(app.saved_action_mode, Some(ActionQueryMode::Active));
    assert_eq!(
        app.saved_statuses,
        Some(BTreeSet::from([TaskStatus::Active, TaskStatus::Completed]))
    );
    assert_eq!(app.saved_goal, Some(GoalKind::Week));
    assert_eq!(app.saved_starred, Some(false));
    assert_eq!(app.saved_text_scope, TextScope::Notes);
    assert_eq!(app.saved_sort_by, ViewSort::DueDate);
    assert_eq!(app.saved_group_by, ViewGroup::Flag);
    assert!(app.saved_context_none);
    assert_eq!(
        app.draft_filter().unwrap(),
        app.workspace.views[&view].filter
    );
}

#[test]
fn saved_view_group_can_be_overridden_per_tab_and_reset() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-view-group-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let view = app
        .workspace
        .create_saved_view(
            "By context",
            ViewFilter {
                group_by: ViewGroup::Context,
                ..ViewFilter::default()
            },
        )
        .unwrap();
    app.set_view(View::Saved(view));
    assert_eq!(app.effective_group_by(), "Context");

    app.sidebar_filter_group_by = "(none)".into();
    app.sidebar_filter_group_override = true;
    assert_eq!(app.effective_group_by(), "(none)");
    app.switch_tab(1);
    assert_eq!(app.effective_group_by(), "(none)");
    app.switch_tab(0);
    assert_eq!(app.effective_group_by(), "(none)");
    app.reset_sidebar_filter();
    assert_eq!(app.effective_group_by(), "Context");
}

#[test]
fn saved_view_editor_preserves_hierarchy_mode() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-saved-view-hierarchy-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    app.saved_name = "Tree Projects".into();
    app.saved_hierarchy = ViewHierarchy::Tree;
    assert_eq!(app.draft_filter().unwrap().hierarchy, ViewHierarchy::Tree);

    app.view = View::NewSaved;
    app.save_view();
    let view_id = match app.view {
        View::Saved(id) => id,
        _ => panic!("Expected View::Saved"),
    };
    assert_eq!(
        app.workspace.views[&view_id].filter.hierarchy,
        ViewHierarchy::Tree
    );

    app.new_saved_draft();
    assert_eq!(app.saved_hierarchy, ViewHierarchy::Flat);
    app.load_saved_draft(view_id);
    assert_eq!(app.saved_hierarchy, ViewHierarchy::Tree);

    app.saved_hierarchy = ViewHierarchy::Flat;
    app.view = View::Saved(view_id);
    app.save_view();
    assert_eq!(
        app.workspace.views[&view_id].filter.hierarchy,
        ViewHierarchy::Flat
    );
}

#[test]
fn saved_view_tree_mode_can_be_overridden_per_tab_and_reset() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-view-hierarchy-override-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let view = app
        .workspace
        .create_saved_view(
            "Tree view",
            ViewFilter {
                hierarchy: ViewHierarchy::Tree,
                ..ViewFilter::default()
            },
        )
        .unwrap();
    app.set_view(View::Saved(view));
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());

    app.sidebar_filter_show_hierarchy = false;
    app.sidebar_filter_hierarchy_override = true;
    assert!(!app.effective_show_hierarchy());
    assert!(app.should_flatten_tree());

    app.switch_tab(1);
    app.set_view(View::Saved(view));
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());

    app.switch_tab(0);
    assert!(!app.effective_show_hierarchy());
    assert!(app.should_flatten_tree());

    app.reset_sidebar_filter();
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());
}

#[test]
fn two_tabs_sharing_saved_view_isolation_and_definition_update_survives_restart_ac_w05() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-ac-w05-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");

    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());
    let root = app
        .workspace
        .create_task(None, TaskKind::Project, "Core Project")
        .unwrap();
    let _child1 = app
        .workspace
        .create_task(Some(root), TaskKind::Task, "Design subsystem")
        .unwrap();
    let _child2 = app
        .workspace
        .create_task(Some(root), TaskKind::Task, "Implement features")
        .unwrap();
    let view_id = app
        .workspace
        .create_saved_view(
            "Work Items",
            ViewFilter {
                hierarchy: ViewHierarchy::Tree,
                text: Some("subsystem".into()),
                ..ViewFilter::default()
            },
        )
        .unwrap();

    // Tab 0 uses the saved view in Tree mode
    app.set_view(View::Saved(view_id));
    assert_eq!(app.view, View::Saved(view_id));
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());

    // Switch to Tab 1 and set it to the same saved view
    app.switch_tab(1);
    app.set_view(View::Saved(view_id));
    assert_eq!(app.view, View::Saved(view_id));
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());
    assert_eq!(app.quick_filter_text, "");

    // Switch back to Tab 0 and edit Tab 0's filter:
    // Temporary filter edit in Tab 0: quick filter and Show Hierarchy override to Flat
    app.switch_tab(0);
    app.quick_filter_text = "Design".into();
    app.sidebar_filter_show_hierarchy = false;
    app.sidebar_filter_hierarchy_override = true;
    assert_eq!(app.quick_filter_text, "Design");
    assert!(!app.effective_show_hierarchy());
    assert!(app.should_flatten_tree());

    // Verify Tab 1 is unaffected by Tab 0's temporary filter edit
    app.switch_tab(1);
    assert_eq!(app.quick_filter_text, "");
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());

    // Now in Tab 0, edit and save the view definition itself (updating Work Items to match "features")
    app.switch_tab(0);
    app.saved_name = "Work Items Renamed".into();
    app.saved_text = "features".into();
    app.saved_hierarchy = ViewHierarchy::Tree;
    app.save_view();
    assert_eq!(app.workspace.views[&view_id].name, "Work Items Renamed");
    assert_eq!(
        app.workspace.views[&view_id].filter.text,
        Some("features".into())
    );

    // When switching to Tab 1, it automatically sees the updated view definition
    app.switch_tab(1);
    assert_eq!(app.saved_name, "Work Items Renamed");
    assert_eq!(app.saved_text, "features");
    assert_eq!(app.saved_hierarchy, ViewHierarchy::Tree);
    // And Tab 1 retains its own clean filter state (unaffected by Tab 0's earlier quick_filter)
    assert_eq!(app.quick_filter_text, "");
    assert!(app.effective_show_hierarchy());
    assert!(!app.should_flatten_tree());

    // Save workspace and persist profile across restart
    app.persist(true);
    app.profile_dirty = true;
    app.persist_profile();

    // Reload app from disk
    let mut reopened = DesktopApp::from_file_path(path, Vec::new());
    assert_eq!(
        reopened.workspace.views[&view_id].name,
        "Work Items Renamed"
    );
    assert_eq!(
        reopened.workspace.views[&view_id].filter.text,
        Some("features".into())
    );
    assert_eq!(reopened.tabs.len(), 2);

    // Tab 1 (active when saved)
    assert_eq!(reopened.active_tab, 1);
    assert_eq!(reopened.view, View::Saved(view_id));
    assert_eq!(reopened.quick_filter_text, "");
    assert!(reopened.effective_show_hierarchy());
    assert!(!reopened.should_flatten_tree());

    // Tab 0 (restores its independent state)
    reopened.switch_tab(0);
    assert_eq!(reopened.view, View::Saved(view_id));
    assert_eq!(reopened.saved_name, "Work Items Renamed");
    assert_eq!(reopened.saved_text, "features");
    assert_eq!(reopened.quick_filter_text, "Design");

    std::fs::remove_dir_all(dir).unwrap();
}
