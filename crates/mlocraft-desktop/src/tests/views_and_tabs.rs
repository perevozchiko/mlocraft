use super::*;

#[test]
fn tab_validation_drops_stale_navigation_but_allows_trash_selection() {
    let mut app = DesktopApp::new();
    let task = app
        .workspace
        .create_task(None, TaskKind::Task, "Archived")
        .unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 10, 22).unwrap();
    app.workspace.trash_task(task, today).unwrap();

    let mut outline = TabState::new(View::Outline);
    outline.selected = Some(task);
    outline.focused_root = Some(task);
    outline.expanded.insert(task);
    outline.nav_history.push(task);
    outline.nav_history_idx = 4;
    outline.validate(&app.workspace);
    assert_eq!(outline.selected, None);
    assert_eq!(outline.focused_root, None);
    assert!(outline.expanded.is_empty());
    assert!(outline.nav_history.is_empty());
    assert_eq!(outline.nav_history_idx, 0);

    let mut trash = TabState::new(View::Trash);
    trash.selected = Some(task);
    trash.validate(&app.workspace);
    assert_eq!(trash.selected, Some(task));
}

#[test]
fn sidebar_text_can_search_context_names() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-context-search-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let context = app.workspace.create_context("Quiet Office").unwrap();
    let task = app
        .workspace
        .create_task(None, TaskKind::Task, "Write report")
        .unwrap();
    app.workspace
        .set_task_contexts(task, BTreeSet::from([context]))
        .unwrap();
    app.quick_filter_text = "office".into();
    app.sidebar_filter_text_scope = "Contexts".into();
    assert!(app.passes_sidebar_filter(task, None));
    app.sidebar_filter_text_scope = "Title".into();
    assert!(!app.passes_sidebar_filter(task, None));
}

#[test]
fn tab_views_and_selection_survive_profile_round_trip_independently() {
    let mut workspace = Workspace::new();
    let first = workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(None, TaskKind::Task, "Second")
        .unwrap();
    let mut first_tab = TabState::new(View::Outline);
    first_tab.selected = Some(first);
    first_tab.focused_root = Some(first);
    first_tab.expanded.insert(first);
    first_tab.title = "Planning".into();
    first_tab.view = View::Projects;
    first_tab.filter.text = "planning".into();
    first_tab.filter.show_hierarchy = false;
    first_tab.filter.start_from = NaiveDate::from_ymd_opt(2026, 10, 17);
    let mut second_tab = TabState::new(View::Actions);
    second_tab.selected = Some(second);
    second_tab.action_mode = ActionQueryMode::Next;
    second_tab.filter.show_actions = "Next Actions".into();
    second_tab.filter.group_by = "Project".into();
    let profile = DesktopProfile {
        selected_saved_view: None,
        theme: AppTheme::Light,
        show_inspector: true,
        show_views_pane: true,
        tabs: vec![first_tab, second_tab],
        active_tab: 1,
        columns: ColumnPrefs::default(),
        appearance: AppearancePrefs::default(),
        views_prefs: ViewsPrefs::default(),
        recent_files: Vec::new(),
        bookmarks: [None; 10],
        show_reminder_alerts: true,
        auto_open_reminders: false,
        sync_server_url: String::new(),
        sync_username: String::new(),
    };

    let bytes = serde_json::to_vec(&profile).unwrap();
    let restored: DesktopProfile = serde_json::from_slice(&bytes).unwrap();
    let (tabs, active) = profile_tabs(&restored, &workspace);
    assert_eq!(active, 1);
    assert_eq!(tabs[0].view, View::Projects);
    assert_eq!(tabs[0].title, "Planning");
    assert_eq!(tabs[0].selected, Some(first));
    assert_eq!(tabs[0].focused_root, Some(first));
    assert!(tabs[0].expanded.contains(&first));
    assert_eq!(tabs[0].filter.text, "planning");
    assert!(!tabs[0].filter.show_hierarchy);
    assert_eq!(
        tabs[0].filter.start_from,
        NaiveDate::from_ymd_opt(2026, 10, 17)
    );
    assert_eq!(tabs[1].view, View::Actions);
    assert_eq!(tabs[1].selected, Some(second));
    assert_eq!(tabs[1].action_mode, ActionQueryMode::Next);
    assert_eq!(tabs[1].filter.show_actions, "Next Actions");
    assert_eq!(tabs[1].filter.group_by, "Project");
}

#[test]
fn switching_tabs_restores_independent_sidebar_filters() {
    let path = std::env::temp_dir().join(format!(
        "mlocraft-filter-test-{}-{}.json",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let context = app.workspace.create_context("Office").unwrap();
    let flag = *app.workspace.flags.keys().next().unwrap();
    app.sidebar_filter_open = true;
    app.quick_filter_text = "first tab".into();
    app.sidebar_filter_contexts.insert(context);
    app.sidebar_filter_flags.insert(flag);
    app.sidebar_filter_sort_by = "Caption (A-Z)".into();
    assert!(app.should_flatten_tree());

    app.switch_tab(1);
    assert_eq!(app.capture_tab_filter(), TabFilter::default());
    assert!(!app.should_flatten_tree());
    app.quick_filter_text = "second tab".into();
    app.sidebar_filter_show_actions = "Completed".into();
    app.hide_completed = true;

    app.switch_tab(0);
    assert_eq!(app.quick_filter_text, "first tab");
    assert!(app.sidebar_filter_contexts.contains(&context));
    assert!(app.sidebar_filter_flags.contains(&flag));
    assert_eq!(app.sidebar_filter_sort_by, "Caption (A-Z)");
    assert!(app.sidebar_filter_open);
    assert!(!app.hide_completed);
    app.switch_tab(1);
    assert_eq!(app.quick_filter_text, "second tab");
    assert_eq!(app.sidebar_filter_show_actions, "Completed");
    assert!(app.hide_completed);
    app.reset_sidebar_filter();
    app.sidebar_filter_show_hierarchy = false;
    assert!(app.should_flatten_tree());
    app.reset_sidebar_filter();
    app.sidebar_filter_group_by = "Project".into();
    assert!(app.should_flatten_tree());
}

#[test]
fn tab_filters_survive_profile_save_and_reload() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-profile-filter-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());
    app.quick_filter_text = "planning".into();
    app.sidebar_filter_group_by = "Goal".into();
    app.switch_tab(1);
    app.quick_filter_text = "doing".into();
    app.sidebar_filter_show_actions = "Active".into();
    app.sidebar_filter_start_to = NaiveDate::from_ymd_opt(2026, 10, 24);
    app.profile_dirty = true;
    app.persist_profile();
    assert!(!app.profile_dirty);

    let mut reopened = DesktopApp::from_file_path(path, Vec::new());
    assert_eq!(reopened.active_tab, 1);
    assert_eq!(reopened.quick_filter_text, "doing");
    assert_eq!(reopened.sidebar_filter_show_actions, "Active");
    assert_eq!(
        reopened.sidebar_filter_start_to,
        NaiveDate::from_ymd_opt(2026, 10, 24)
    );
    reopened.switch_tab(0);
    assert_eq!(reopened.quick_filter_text, "planning");
    assert_eq!(reopened.sidebar_filter_group_by, "Goal");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stale_tab_references_are_removed_when_profile_is_loaded() {
    let workspace = Workspace::new();
    let mut tab = TabState::new(View::Saved(ViewId(42)));
    tab.selected = Some(TaskId(13));
    tab.focused_root = Some(TaskId(13));
    tab.expanded.insert(TaskId(13));
    tab.filter.contexts.insert(ContextId(77));
    tab.filter.flags.insert(FlagId(88));
    let profile = DesktopProfile {
        selected_saved_view: None,
        theme: AppTheme::Light,
        show_inspector: true,
        show_views_pane: true,
        tabs: vec![tab],
        active_tab: 99,
        columns: ColumnPrefs::default(),
        appearance: AppearancePrefs::default(),
        views_prefs: ViewsPrefs::default(),
        recent_files: Vec::new(),
        bookmarks: [None; 10],
        show_reminder_alerts: true,
        auto_open_reminders: false,
        sync_server_url: String::new(),
        sync_username: String::new(),
    };

    let (tabs, active) = profile_tabs(&profile, &workspace);
    assert_eq!(active, 0);
    assert_eq!(tabs[0].view, View::Outline);
    assert_eq!(tabs[0].selected, None);
    assert_eq!(tabs[0].focused_root, None);
    assert!(tabs[0].expanded.is_empty());
    assert!(tabs[0].filter.contexts.is_empty());
    assert!(tabs[0].filter.flags.is_empty());
}

#[test]
fn appearance_views_and_tab_counter_prefs_round_trip_and_default() {
    let legacy: DesktopProfile =
        serde_json::from_value(serde_json::json!({ "theme": "dark" })).unwrap();
    assert!(legacy.appearance.importance_urgency);
    assert!(legacy.appearance.markdown_notes);
    assert!(legacy.views_prefs.show_counters);
    assert!(legacy.views_prefs.hide_if_zero);
    assert!(legacy.views_prefs.collapsed_groups.contains("recent"));
    assert!(!legacy.views_prefs.ignore_folders);
    assert!(legacy.views_prefs.hidden_views.is_empty());
    assert!(legacy.recent_files.is_empty());

    let mut recent_files = Vec::new();
    push_unique_recent(&mut recent_files, PathBuf::from("a.json"));
    push_unique_recent(&mut recent_files, PathBuf::from("b.json"));
    push_unique_recent(&mut recent_files, PathBuf::from("a.json"));
    assert_eq!(
        recent_files,
        vec![PathBuf::from("a.json"), PathBuf::from("b.json")]
    );

    let mut tab = TabState::new(View::Actions);
    tab.show_counter = true;
    let mut views_prefs = ViewsPrefs {
        hide_if_zero: true,
        ..Default::default()
    };
    views_prefs.hidden_views.insert("goals".into());
    let appearance = AppearancePrefs {
        effort: false,
        ..Default::default()
    };
    let profile = DesktopProfile {
        selected_saved_view: None,
        theme: AppTheme::Dark,
        show_inspector: true,
        show_views_pane: true,
        tabs: vec![tab],
        active_tab: 0,
        columns: ColumnPrefs::default(),
        appearance,
        views_prefs,
        recent_files,
        bookmarks: [None; 10],
        show_reminder_alerts: true,
        auto_open_reminders: false,
        sync_server_url: String::new(),
        sync_username: String::new(),
    };
    let bytes = serde_json::to_vec(&profile).unwrap();
    let restored: DesktopProfile = serde_json::from_slice(&bytes).unwrap();
    assert!(restored.tabs[0].show_counter);
    assert!(!restored.appearance.effort);
    assert!(restored.views_prefs.hide_if_zero);
    assert!(restored.views_prefs.hidden_views.contains("goals"));
    assert_eq!(restored.recent_files.len(), 2);
}

#[test]
fn recurrence_editor_syncs_with_task_options() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-recurrence-sync-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let task_id = app
        .workspace
        .create_task(None, TaskKind::Task, "Recurring report")
        .unwrap();
    app.workspace
        .set_dates(
            task_id,
            TaskDates {
                due: Some(NaiveDate::from_ymd_opt(2026, 10, 17).unwrap()),
                ..Default::default()
            },
        )
        .unwrap();

    // Select the task - initially no recurrence
    app.select(task_id);
    assert_eq!(app.recurrence_kind, RecurrenceKind::None);
    assert_eq!(app.recurrence_end_mode, RecurrenceEndMode::Infinite);
    assert_eq!(app.recurrence_subtask_reset, SubtaskResetMode::None);
    assert_eq!(
        app.recurrence_trigger,
        RecurrenceTrigger::OnParentCompletion
    );
    assert!(!app.recurrence_create_completed_copy);

    // Configure advanced recurrence options in workspace
    app.workspace
        .set_recurrence_options(
            task_id,
            Some(RecurrenceRule::Daily { every: 2 }),
            RecurrenceEnd::Occurrences(5),
            SubtaskResetMode::ResetAll,
            RecurrenceTrigger::OnAllSubtasksCompleted,
            true,
        )
        .unwrap();

    // Re-select task and verify all fields sync correctly
    app.select(task_id);
    assert_eq!(app.recurrence_kind, RecurrenceKind::Daily);
    assert_eq!(app.recurrence_every, 2);
    assert_eq!(app.recurrence_end_mode, RecurrenceEndMode::Occurrences);
    assert_eq!(app.recurrence_end_count, 5);
    assert_eq!(app.recurrence_subtask_reset, SubtaskResetMode::ResetAll);
    assert_eq!(
        app.recurrence_trigger,
        RecurrenceTrigger::OnAllSubtasksCompleted
    );
    assert!(app.recurrence_create_completed_copy);

    // Also test UntilDate
    let until = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
    app.workspace
        .set_recurrence_options(
            task_id,
            Some(RecurrenceRule::Weekly {
                every: 1,
                days: WeekdaySet::default(),
            }),
            RecurrenceEnd::UntilDate(until),
            SubtaskResetMode::ResetIfAllCompleted,
            RecurrenceTrigger::OnAnySubtaskCompleted,
            false,
        )
        .unwrap();

    app.select(task_id);
    assert_eq!(app.recurrence_kind, RecurrenceKind::Weekly);
    assert_eq!(app.recurrence_every, 1);
    assert_eq!(app.recurrence_end_mode, RecurrenceEndMode::UntilDate);
    assert_eq!(app.recurrence_end_date_draft, "2026-12-31");
    assert_eq!(
        app.recurrence_subtask_reset,
        SubtaskResetMode::ResetIfAllCompleted
    );
    assert_eq!(
        app.recurrence_trigger,
        RecurrenceTrigger::OnAnySubtaskCompleted
    );
    assert!(!app.recurrence_create_completed_copy);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn desktop_archive_and_restore_dialog_lifecycle() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-desktop-archive-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");
    let archive_path = dir.join("custom_archive.json");

    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());
    let task_id = app
        .workspace
        .create_task(None, TaskKind::Task, "Shipped feature")
        .unwrap();
    app.workspace
        .complete_task_at(task_id, NaiveDate::from_ymd_opt(2026, 5, 1).unwrap())
        .unwrap();
    app.persist(true);

    // Open archive dialog without selection: defaults to entire outline
    app.open_archive_dialog();
    assert!(app.show_archive_window);
    assert!(!app.archive_scope_branch);
    assert!(app
        .archive_file_path_draft
        .ends_with("workspace_archive.json"));

    // Select task and re-open: sets archive_scope_branch = true
    app.select(task_id);
    app.open_archive_dialog();
    assert!(app.archive_scope_branch);

    // Configure custom archive path and archive
    app.archive_file_path_draft = archive_path.to_string_lossy().to_string();
    let options = ArchiveOptions {
        scope: ArchiveScope::Branch(task_id),
        completed_before: None,
        require_all_subtasks_completed: true,
        include_do_not_archive: false,
        remove_from_workspace: true,
        purge_permanently: false,
    };

    let report = app
        .workspace
        .archive(Some(&archive_path), &options)
        .unwrap();
    assert_eq!(report.archived_task_count, 1);
    app.persist(true);

    // Task removed from workspace
    assert!(!app.workspace.tasks.contains_key(&task_id));

    // Restore from archive using desktop restore method
    app.open_restore_archive_dialog();
    assert!(app.show_restore_archive_window);
    app.restore_archive_path_draft = archive_path.to_string_lossy().to_string();

    let restored = app
        .workspace
        .restore_from_archive(&archive_path, &report.archived_roots, None)
        .unwrap();
    assert_eq!(restored.len(), 1);
    let restored_id = restored[0];
    assert_eq!(app.workspace.tasks[&restored_id].title, "Shipped feature");
    assert_eq!(
        app.workspace.tasks[&restored_id].status,
        TaskStatus::Completed
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn bookmarks_lifecycle_and_profile_persistence() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-bookmarks-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());
    let parent = app
        .workspace
        .create_task(None, TaskKind::Task, "Parent Task")
        .unwrap();
    let child = app
        .workspace
        .create_task(Some(parent), TaskKind::Task, "Child Task")
        .unwrap();

    // Select and set bookmarks
    app.select(parent);
    app.set_bookmark(1);
    assert_eq!(app.bookmarks[1], Some(parent));

    app.select(child);
    app.set_bookmark(5);
    assert_eq!(app.bookmarks[5], Some(child));

    // Jump to bookmark 1
    app.jump_to_bookmark(1);
    assert_eq!(app.selected, Some(parent));

    // Jump to bookmark 5 (should expand parent and select child)
    app.expanded.clear();
    app.jump_to_bookmark(5);
    assert_eq!(app.selected, Some(child));
    assert!(app.expanded.contains(&parent));

    // Jump next and prev
    app.jump_next_bookmark();
    assert_eq!(app.selected, Some(parent)); // wraps 5 -> 1
    app.jump_prev_bookmark();
    assert_eq!(app.selected, Some(child)); // wraps 1 -> 5

    // Clear bookmark 1
    app.clear_bookmark(1);
    assert_eq!(app.bookmarks[1], None);

    // Persist workspace and profile, then reload
    app.workspace.save_json(&path).unwrap();
    app.persist_profile();
    let reopened = DesktopApp::from_file_path(path, Vec::new());
    assert_eq!(reopened.bookmarks[5], Some(child));
    assert_eq!(reopened.bookmarks[1], None);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn task_links_navigation_and_backlinks() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-tasklinks-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path, Vec::new());
    let parent = app
        .workspace
        .create_task(None, TaskKind::Task, "Parent Project")
        .unwrap();
    let child = app
        .workspace
        .create_task(Some(parent), TaskKind::Task, "Feature Task")
        .unwrap();

    // Note on parent links to child
    app.workspace.tasks.get_mut(&parent).unwrap().notes =
        format!("See details at [Feature Task](task:{})", child.0);

    // Verify backlinks query
    let backlinks = app.workspace.find_task_referencing_tasks(child);
    assert_eq!(backlinks, vec![parent]);

    // Navigate to child task
    app.expanded.clear();
    app.navigate_to_task(child);
    assert_eq!(app.selected, Some(child));
    assert!(app.expanded.contains(&parent));

    // Link formatting helpers
    assert_eq!(
        format_task_link(&app.workspace.tasks[&child]),
        format!("[Feature Task](task:{})", child.0)
    );
    assert_eq!(
        format_task_url(child),
        format!("mlocraft://task/{}", child.0)
    );

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn reminders_window_snooze_dismiss_and_profile_persistence() {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-reminders-test-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("workspace.json");
    let mut app = DesktopApp::from_file_path(path.clone(), Vec::new());
    let task_1 = app
        .workspace
        .create_task(None, TaskKind::Task, "First Task")
        .unwrap();
    let task_2 = app
        .workspace
        .create_task(None, TaskKind::Task, "Second Task")
        .unwrap();

    let now = NaiveDate::from_ymd_opt(2026, 10, 17)
        .unwrap()
        .and_hms_opt(11, 0, 0)
        .unwrap();
    let past = now - ChronoDuration::minutes(30);

    // Arm reminders in the past
    app.workspace.set_reminder(task_1, Some(past)).unwrap();
    app.workspace.set_reminder(task_2, Some(past)).unwrap();

    // Verify missed reminders
    assert_eq!(app.workspace.missed_reminders(now), vec![task_1, task_2]);

    // Open reminders window
    assert!(!app.show_reminders_window);
    app.open_reminders_window();
    assert!(app.show_reminders_window);

    // Snooze task 1 by 15 min
    let until = app
        .workspace
        .snooze_reminder_by(task_1, now, ChronoDuration::minutes(15))
        .unwrap();
    assert_eq!(until, now + ChronoDuration::minutes(15));
    assert_eq!(app.workspace.missed_reminders(now), vec![task_2]);

    // Snooze task 2 until tomorrow morning (09:00 AM)
    let tmrw_morning = app
        .workspace
        .snooze_reminder_tomorrow_morning(task_2, now)
        .unwrap();
    assert_eq!(
        tmrw_morning,
        NaiveDate::from_ymd_opt(2026, 10, 18)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap()
    );
    assert!(app.workspace.missed_reminders(now).is_empty());

    // Bulk snooze
    app.workspace.set_reminder(task_1, Some(past)).unwrap();
    app.workspace.set_reminder(task_2, Some(past)).unwrap();
    let snoozed = app
        .workspace
        .snooze_all_reminders_by(now, ChronoDuration::hours(2))
        .unwrap();
    assert_eq!(snoozed, 2);
    assert!(app.workspace.missed_reminders(now).is_empty());

    // Bulk dismiss
    app.workspace.set_reminder(task_1, Some(past)).unwrap();
    app.workspace.set_reminder(task_2, Some(past)).unwrap();
    let dismissed = app.workspace.dismiss_all_reminders(now).unwrap();
    assert_eq!(dismissed, 2);
    assert!(app.workspace.missed_reminders(now).is_empty());

    // Configure reminder alert preferences and persist
    app.show_reminder_alerts = false;
    app.auto_open_reminders = true;
    app.profile_dirty = true;
    app.workspace.save_json(&path).unwrap();
    app.persist_profile();

    // Reopen app from disk and verify preferences survive round-trip
    let reopened = DesktopApp::from_file_path(path, Vec::new());
    assert!(!reopened.show_reminder_alerts);
    assert!(reopened.auto_open_reminders);

    let _ = std::fs::remove_dir_all(dir);
}
