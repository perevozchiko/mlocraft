use super::*;

impl DesktopApp {
    pub(super) fn new() -> Self {
        Self::from_file_path(data_file_path(), Vec::new())
    }

    pub(super) fn from_file_path(file_path: PathBuf, carry_recent: Vec<PathBuf>) -> Self {
        let (workspace, save_enabled, backup_available, notice) = match Workspace::load_or_default(
            &file_path,
        ) {
            Ok(workspace) if !file_path.exists() => {
                let backup = backup_file_path(&file_path);
                match Workspace::load_json(&backup) {
                    Ok(backup_workspace) => (
                        backup_workspace,
                        false,
                        true,
                        Some(format!(
                            "The primary file {} is missing. A verified backup {} is shown in preview. Restore the primary file explicitly to continue.",
                            file_path.display(),
                            backup.display()
                        )),
                    ),
                    Err(_) => (workspace, true, false, None),
                }
            }
            Ok(workspace) => (workspace, true, false, None),
            Err(error) => {
                let backup = backup_file_path(&file_path);
                let (workspace, backup_available, backup_status) =
                    match Workspace::load_json(&backup) {
                        Ok(workspace) => (
                            workspace,
                            true,
                            format!("Previewing a verified backup: {}.", backup.display()),
                        ),
                        Err(backup_error) => (
                            Workspace::new(),
                            false,
                            format!(
                                "Backup {} is missing or damaged: {backup_error}.",
                                backup.display()
                            ),
                        ),
                    };
                (
                    workspace,
                    false,
                    backup_available,
                    Some(format!(
                        "Could not open {}: {error}. Saving is disabled to protect the primary file. {backup_status}",
                        file_path.display()
                    )),
                )
            }
        };

        let mut workspace = workspace;
        let persisted_baseline = workspace.clone();
        let inbox_created =
            save_enabled && (workspace.inbox_id().is_none() || workspace.flags.is_empty());
        if save_enabled {
            workspace.ensure_inbox();
            workspace.ensure_default_flags();
        }
        let file_path_for_columns = file_path.clone();
        let modal_dir = file_path
            .parent()
            .map_or_else(|| PathBuf::from("."), PathBuf::from);
        let modal_name = file_path.file_name().map_or_else(
            || "workspace.json".to_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        let mut recent_files = load_recent_files(&file_path);
        for item in carry_recent.into_iter().rev() {
            push_unique_recent(&mut recent_files, item);
        }
        push_unique_recent(&mut recent_files, file_path.clone());
        let (tabs, active_tab, theme, show_inspector) = load_profile(&file_path, &workspace);
        let show_views_pane = load_views_pane_pref(&file_path);
        let bookmarks = load_bookmarks(&file_path, &workspace);
        let (show_reminder_alerts, auto_open_reminders) = load_reminder_prefs(&file_path);
        let sync_profile: DesktopProfile = std::fs::read(profile_file_path(&file_path))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let sync_token = if sync_profile.sync_server_url.is_empty() {
            None
        } else {
            sync::token_for(
                &sync_profile.sync_server_url,
                &sync_profile.sync_username,
                workspace.workspace_id(),
            )
        };
        let active_state = tabs[active_tab].clone();
        let workspace_snapshot = workspace.clone();
        let today = Local::now().date_naive();
        let mut app = Self {
            workspace,
            persisted_baseline,
            sync_server_url: sync_profile.sync_server_url,
            sync_username: sync_profile.sync_username,
            sync_password_draft: String::new(),
            sync_register: false,
            sync_status: if sync_token.is_some() {
                "Connected".into()
            } else {
                "Not connected".into()
            },
            sync_token,
            sync_receiver: None,
            sync_last_attempt: None,
            sync_started_clock: None,
            file_path,
            save_enabled,
            backup_available,
            notice,
            view: active_state.view,
            tabs,
            active_tab,
            theme,
            show_inspector,
            show_views_pane,
            show_workspace_tabs: true,
            show_toolbar: true,
            quick_filter_text: String::new(),
            request_quick_filter_focus: false,
            request_search_focus: false,
            columns: load_column_prefs(&file_path_for_columns),
            appearance: load_appearance_prefs(&file_path_for_columns),
            views_prefs: load_views_prefs(&file_path_for_columns),
            show_manage_contexts: false,
            selected_modal_context: None,
            context_modal_tab: ContextModalTab::Included,
            modal_context_name_draft: String::new(),
            modal_context_notes_draft: String::new(),
            modal_context_hours_draft: String::new(),
            show_manage_flags: false,
            selected_modal_flag: None,
            modal_flag_name_draft: String::new(),
            show_manage_views: false,
            selected_modal_view_key: "outline".to_owned(),
            show_export_import_views_modal: false,
            views_modal_is_import: false,
            views_json_draft: String::new(),
            views_import_preview: Vec::new(),
            views_modal_error: None,
            show_setup_workspace: false,
            workspace_tab_title_draft: String::new(),
            workspace_tab_counter_draft: false,
            show_options_modal: false,
            options_selected_page: OptionsPage::Appearance,
            options_data_file_expanded: true,
            options_general_expanded: true,
            options_draft_appearance: AppearancePrefs::default(),
            options_draft_theme: AppTheme::default(),
            options_draft_show_reminder_alerts: true,
            options_draft_auto_open_reminders: false,
            options_draft_initialized: false,
            show_archive_window: false,
            archive_scope_branch: false,
            archive_completed_before_draft: Local::now().date_naive().to_string(),
            archive_require_all_subtasks: true,
            archive_include_do_not_archive: false,
            archive_action_mode: ArchiveActionMode::MoveToArchive,
            archive_file_path_draft: String::new(),
            archive_error: None,
            show_restore_archive_window: false,
            restore_archive_path_draft: String::new(),
            restore_selected_root: None,
            restore_into_selected: false,
            restore_error: None,
            file_modal_mode: None,
            file_modal_dir: modal_dir,
            file_modal_name: modal_name,
            file_modal_overwrite: false,
            recent_files: recent_files.clone(),
            quick_outline_target: QuickOutlineTarget::Inbox,
            quick_outline_parse_inline: true,
            inspector_edit_mode: true,
            selected_view_group: None,
            editing_task: None,
            inline_title_draft: String::new(),
            request_inline_focus: false,
            sidebar_filter_open: false,
            sidebar_filter_contexts: BTreeSet::new(),
            sidebar_filter_only_next: false,
            sidebar_filter_show_actions: "All".to_owned(),
            sidebar_filter_show_hierarchy: true,
            sidebar_filter_hierarchy_override: false,
            sidebar_filter_text_scope: "Title, Notes".to_owned(),
            sidebar_filter_context_op_and: false,
            sidebar_filter_context_none: false,
            sidebar_filter_include_closed_contexts: true,
            sidebar_filter_flags: BTreeSet::new(),
            sidebar_filter_flag_none: false,
            sidebar_filter_start_from: None,
            sidebar_filter_start_to: None,
            sidebar_filter_hide_undated: false,
            sidebar_filter_group_by: "(none)".to_owned(),
            sidebar_filter_group_override: false,
            sidebar_filter_sort_by: "Computed-Score".to_owned(),
            sidebar_filter_secondary_sort_by: "(none)".to_owned(),
            collapsed_table_groups: BTreeSet::new(),
            collapsed_prop_sections: BTreeSet::new(),
            hide_completed: false,
            focused_root: active_state.focused_root,
            nav_history: active_state.nav_history,
            nav_history_idx: active_state.nav_history_idx,
            action_mode: active_state.action_mode,
            profile_dirty: false,
            search_text: active_state.search_text,
            quick_outline_text: String::new(),
            export_text: String::new(),
            show_report_modal: false,
            report_title: "MLoCraft Tasks Report".into(),
            report_scope_kind: 1,
            report_target_branch: None,
            report_format: ReportFormat::Html,
            report_include_notes: true,
            report_include_contexts: true,
            report_include_flags: true,
            report_include_dates: true,
            report_include_status: true,
            report_include_effort: true,
            report_include_priority: false,
            report_hide_private: false,
            report_show_hierarchy: true,
            report_preview_text: String::new(),
            report_save_path: String::new(),
            saved_name: String::new(),
            saved_text: String::new(),
            saved_text_scope: TextScope::TitleAndNotes,
            saved_sort_by: ViewSort::Default,
            saved_secondary_sort_by: None,
            saved_group_by: ViewGroup::None,
            saved_group_name: String::new(),
            saved_order: 0,
            saved_hotkey: String::new(),
            saved_due_from: String::new(),
            saved_due_to: String::new(),
            saved_start_from: String::new(),
            saved_start_to: String::new(),
            saved_hide_undated: false,
            saved_contexts: BTreeSet::new(),
            saved_context_mode: ContextFilterMode::All,
            saved_context_none: false,
            saved_include_closed_contexts: true,
            saved_flags: BTreeSet::new(),
            saved_flag_none: false,
            saved_action_mode: None,
            saved_statuses: None,
            saved_goal: None,
            saved_starred: None,
            saved_include_projects: false,
            saved_include_folders: false,
            saved_hierarchy: ViewHierarchy::Flat,
            selected: None,
            expanded: active_state.expanded,
            title_draft: String::new(),
            notes_draft: String::new(),
            notes_selection: None,
            start_draft: String::new(),
            due_draft: String::new(),
            reminder_draft: String::new(),
            new_task_title: String::new(),
            new_context_name: String::new(),
            dependency_search: String::new(),
            dependency_mode: DependencyMode::All,
            dependency_delay_days: 0,
            move_parent: None,
            recurrence_kind: RecurrenceKind::None,
            recurrence_every: 1,
            recurrence_days: WeekdaySet::default(),
            recurrence_policy: InvalidDatePolicy::ClampToLastDay,
            recurrence_end_mode: RecurrenceEndMode::Infinite,
            recurrence_end_count: 10,
            recurrence_end_date_draft: String::new(),
            recurrence_subtask_reset: SubtaskResetMode::None,
            recurrence_trigger: RecurrenceTrigger::OnParentCompletion,
            recurrence_create_completed_copy: false,
            importance_draft: 0,
            urgency_draft: 0,
            effort_draft: String::new(),
            review_date_draft: String::new(),
            review_interval_draft: String::new(),
            template_anchor_type: AnchorDateType::Due,
            template_new_date_draft: String::new(),
            calendar_year: today.year(),
            calendar_month: today.month(),
            inherit_parent_dates: false,
            lead_time_preset: "0".to_owned(),
            use_time: false,
            lock_period: false,
            start_time_hour: 9,
            start_time_min: 0,
            due_time_hour: 18,
            due_time_min: 0,
            reminder_time_hour: 9,
            reminder_time_min: 0,
            show_recurrence_editor: false,
            review_every_count: 1,
            review_every_unit: "weeks".to_owned(),
            effort_slider_val: 50,
            project_status_label: "Not Started".to_owned(),
            project_min_time: String::new(),
            project_max_time: String::new(),
            effort_min_time: String::new(),
            effort_max_time: String::new(),
            custom_formatting: false,
            inherit_custom_formatting: false,
            text_tag_draft: String::new(),
            show_outline_ops: false,
            dirty: inbox_created,
            last_change: Instant::now(),
            undo_baseline: workspace_snapshot,
            undo_history: UndoHistory::default(),
            undo_changed: false,
            undo_last_record: None,
            bookmarks,
            show_bookmarks_window: false,
            show_insert_task_link_modal: false,
            insert_link_search: String::new(),
            show_reminders_window: false,
            show_reminder_alerts,
            auto_open_reminders,
            last_notified_reminders: BTreeSet::new(),
            show_new_dashboard_modal: false,
            new_dashboard_name: "My Dashboard".into(),
            new_dashboard_columns: 2,
            new_dashboard_preset: "Daily Overview".into(),
            show_manage_dashboards_modal: false,
            show_triggers_modal: false,
            editing_automation_rule: None,
            notification_toasts: Vec::new(),
            test_automation_feedback: None,
            show_auto_formatting_modal: false,
            editing_formatting_rule: None,
            multi_selected: active_state.multi_selected.clone(),
            cached_visible_ids: Vec::new(),
            dragging_task: None,
            drop_target: None,
            batch_due_date_draft: String::new(),
            batch_start_date_draft: String::new(),
            batch_importance_draft: 50,
            batch_urgency_draft: 50,
            batch_effort_draft: 30,
            batch_selected_flag: None,
            batch_selected_context: None,
            batch_selected_parent: None,
            native_menu: native_menu::NativeMenuBar::init(&recent_files),
            #[cfg(target_os = "macos")]
            show_in_window_menu: false,
            #[cfg(not(target_os = "macos"))]
            show_in_window_menu: true,
            task_clipboard: None,
            show_rapid_task_entry: false,
            rapid_task_title: String::new(),
            rapid_task_parent: None,
            is_fullscreen: false,
            show_help_modal: false,
            show_shortcuts_modal: false,
            show_sync_log_modal: false,
            show_about_modal: false,
            sync_logs: vec![format!(
                "Initialized session at {}",
                Local::now().format("%Y-%m-%d %H:%M:%S")
            )],
        };
        app.apply_tab_filter(&active_state.filter);
        if let Some(id) = active_state.selected {
            app.select_internal(id);
        }
        if let View::Saved(id) = app.view {
            app.load_saved_draft(id);
        }
        app.profile_dirty = false;
        app
    }
}
