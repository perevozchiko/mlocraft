#[cfg(target_os = "macos")]
use muda::{accelerator::Accelerator, Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use std::path::PathBuf;

#[cfg(target_os = "macos")]
pub struct NativeMenuBar {
    #[allow(dead_code)]
    pub menu: Option<Menu>,
}

#[cfg(target_os = "macos")]
impl NativeMenuBar {
    pub fn init(recent_files: &[PathBuf]) -> Self {
        extern "C" {
            fn pthread_main_np() -> std::ffi::c_int;
        }

        let is_main_thread = unsafe { pthread_main_np() != 0 };
        if !is_main_thread || cfg!(test) {
            return Self { menu: None };
        }

        let menu = Menu::new();

        // 1. Application Menu (MLoCraft)
        let app_menu = Submenu::new("MLoCraft", true);
        let _ = app_menu.append(&PredefinedMenuItem::about(Some("About MLoCraft"), None));
        let _ = app_menu.append(&PredefinedMenuItem::separator());
        let _ = app_menu.append(&MenuItem::with_id(
            MenuId::new("tools_options"),
            "Preferences...",
            true,
            "Cmd+,".parse::<Accelerator>().ok(),
        ));
        let _ = app_menu.append(&PredefinedMenuItem::separator());
        let _ = app_menu.append(&PredefinedMenuItem::services(None));
        let _ = app_menu.append(&PredefinedMenuItem::separator());
        let _ = app_menu.append(&PredefinedMenuItem::hide(None));
        let _ = app_menu.append(&PredefinedMenuItem::hide_others(None));
        let _ = app_menu.append(&PredefinedMenuItem::show_all(None));
        let _ = app_menu.append(&PredefinedMenuItem::separator());
        let _ = app_menu.append(&PredefinedMenuItem::quit(None));
        let _ = menu.append(&app_menu);

        // 2. File Menu
        let file_menu = Submenu::new("File", true);
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_new"),
            "New Workspace...",
            true,
            "Cmd+N".parse::<Accelerator>().ok(),
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_open"),
            "Open Workspace...",
            true,
            "Cmd+O".parse::<Accelerator>().ok(),
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_save"),
            "Save",
            true,
            "Cmd+S".parse::<Accelerator>().ok(),
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_save_as"),
            "Save As...",
            true,
            "Cmd+Shift+S".parse::<Accelerator>().ok(),
        ));
        let _ = file_menu.append(&PredefinedMenuItem::separator());

        // Recent Files submenu
        let recent_menu = Submenu::new("Recent Files", true);
        if recent_files.is_empty() {
            let _ = recent_menu.append(&MenuItem::new("No Recent Files", false, None));
        } else {
            for (idx, path) in recent_files.iter().enumerate() {
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |s| s.to_string_lossy().to_string(),
                );
                let _ = recent_menu.append(&MenuItem::with_id(
                    MenuId::new(format!("recent:{idx}")),
                    name,
                    true,
                    None,
                ));
            }
        }
        let _ = file_menu.append(&recent_menu);
        let _ = file_menu.append(&PredefinedMenuItem::separator());

        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_print_report"),
            "Print / Report...",
            true,
            "Cmd+P".parse::<Accelerator>().ok(),
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_print_pocketmod"),
            "Print PocketMod...",
            true,
            None,
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_export"),
            "Export...",
            true,
            None,
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_import"),
            "Import...",
            true,
            None,
        ));
        let _ = file_menu.append(&PredefinedMenuItem::separator());

        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_archive"),
            "Archive...",
            true,
            None,
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_restore_archive"),
            "Restore from Archive...",
            true,
            None,
        ));
        let _ = file_menu.append(&MenuItem::with_id(
            MenuId::new("file_password_protection"),
            "Password Protection...",
            true,
            None,
        ));
        let _ = menu.append(&file_menu);

        // 3. Edit Menu
        let edit_menu = Submenu::new("Edit", true);
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_undo"),
            "Undo",
            true,
            "Cmd+Z".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_redo"),
            "Redo",
            true,
            "Cmd+Shift+Z".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&PredefinedMenuItem::separator());

        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_cut"),
            "Cut",
            true,
            "Cmd+X".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_copy"),
            "Copy",
            true,
            "Cmd+C".parse::<Accelerator>().ok(),
        ));

        // Copy As submenu
        let copy_as_menu = Submenu::new("Copy As", true);
        let _ = copy_as_menu.append(&MenuItem::with_id(
            MenuId::new("edit_copy_text"),
            "Copy as Text...",
            true,
            None,
        ));
        let _ = copy_as_menu.append(&MenuItem::with_id(
            MenuId::new("edit_copy_local_link"),
            "Copy as Local Link",
            true,
            None,
        ));
        let _ = copy_as_menu.append(&MenuItem::with_id(
            MenuId::new("edit_copy_url"),
            "Copy as URL",
            true,
            None,
        ));
        let _ = edit_menu.append(&copy_as_menu);

        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_paste"),
            "Paste",
            true,
            "Cmd+V".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_paste_as_subtask"),
            "Paste as Subtask",
            true,
            "Cmd+Shift+V".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_paste_text_subtasks"),
            "Paste Text as Subtasks...",
            true,
            None,
        ));
        let _ = edit_menu.append(&PredefinedMenuItem::separator());

        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_duplicate"),
            "Duplicate Task",
            true,
            "Cmd+D".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_delete"),
            "Delete Task",
            true,
            "Backspace".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&PredefinedMenuItem::separator());

        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_select_all"),
            "Select All",
            true,
            "Cmd+A".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_deselect_all"),
            "Deselect All",
            true,
            "Escape".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&PredefinedMenuItem::separator());

        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_search"),
            "Search...",
            true,
            "Cmd+F".parse::<Accelerator>().ok(),
        ));
        let _ = edit_menu.append(&MenuItem::with_id(
            MenuId::new("edit_text_filter"),
            "Text Filter...",
            true,
            "Cmd+L".parse::<Accelerator>().ok(),
        ));
        let _ = menu.append(&edit_menu);

        // 4. View Menu
        let view_menu = Submenu::new("View", true);
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_outline"),
            "All Tasks (Outline)",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_actions"),
            "Active Actions (To-Do)",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_inbox"),
            "Inbox",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_starred"),
            "Starred",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_projects"),
            "Projects",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_goals"),
            "Goals",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_review"),
            "Review",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_due_next_7_days"),
            "Due Next 7 Days",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_completed_recently"),
            "Completed Recently",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_modified_recently"),
            "Modified Recently",
            true,
            None,
        ));
        let _ = view_menu.append(&PredefinedMenuItem::separator());

        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_toggle_views_pane"),
            "Task Views Pane",
            true,
            "Alt+F1".parse::<Accelerator>().ok(),
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_toggle_properties_pane"),
            "Properties Pane",
            true,
            "Alt+F2".parse::<Accelerator>().ok(),
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_toggle_view_edit_mode"),
            "Toggle View / Edit Mode",
            true,
            "Alt+Q".parse::<Accelerator>().ok(),
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_toggle_task_notes"),
            "Toggle Task Notes",
            true,
            "Alt+1".parse::<Accelerator>().ok(),
        ));
        let _ = view_menu.append(&PredefinedMenuItem::separator());

        // Collapse / Expand
        let ce_menu = Submenu::new("Collapse / Expand", true);
        let _ = ce_menu.append(&MenuItem::with_id(
            MenuId::new("view_expand_all"),
            "Expand All",
            true,
            "F7".parse::<Accelerator>().ok(),
        ));
        let _ = ce_menu.append(&MenuItem::with_id(
            MenuId::new("view_collapse_all"),
            "Collapse All",
            true,
            "F6".parse::<Accelerator>().ok(),
        ));
        let _ = ce_menu.append(&MenuItem::with_id(
            MenuId::new("view_expand_subtasks"),
            "Collapse/Expand Subtasks",
            true,
            None,
        ));
        let _ = ce_menu.append(&PredefinedMenuItem::separator());
        let _ = ce_menu.append(&MenuItem::with_id(
            MenuId::new("view_zoom_in"),
            "Zoom In",
            true,
            "Cmd+R".parse::<Accelerator>().ok(),
        ));
        let _ = ce_menu.append(&MenuItem::with_id(
            MenuId::new("view_zoom_out"),
            "Zoom Out",
            true,
            "Cmd+Alt+R".parse::<Accelerator>().ok(),
        ));
        let _ = view_menu.append(&ce_menu);

        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_toggle_filter_pane"),
            "Filter Pane",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_toggle_show_completed"),
            "Show Completed Tasks",
            true,
            None,
        ));
        let _ = view_menu.append(&PredefinedMenuItem::separator());

        // Bookmarks
        let bm_menu = Submenu::new("Bookmarks", true);
        for slot in 0..10 {
            let _ = bm_menu.append(&MenuItem::with_id(
                MenuId::new(format!("bm_set:{slot}")),
                format!("Set Bookmark #{slot}"),
                true,
                None,
            ));
        }
        let _ = bm_menu.append(&PredefinedMenuItem::separator());
        for slot in 0..10 {
            let _ = bm_menu.append(&MenuItem::with_id(
                MenuId::new(format!("bm_goto:{slot}")),
                format!("Go to Bookmark #{slot}"),
                true,
                None,
            ));
        }
        let _ = bm_menu.append(&PredefinedMenuItem::separator());
        let _ = bm_menu.append(&MenuItem::with_id(
            MenuId::new("view_jump_next_bm"),
            "Next Bookmark",
            true,
            "Cmd+.".parse::<Accelerator>().ok(),
        ));
        let _ = bm_menu.append(&MenuItem::with_id(
            MenuId::new("view_jump_prev_bm"),
            "Previous Bookmark",
            true,
            "Cmd+,".parse::<Accelerator>().ok(),
        ));
        let _ = bm_menu.append(&MenuItem::with_id(
            MenuId::new("view_bookmarks_list"),
            "Bookmarks List...",
            true,
            None,
        ));
        let _ = view_menu.append(&bm_menu);
        let _ = view_menu.append(&PredefinedMenuItem::separator());

        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_reminders_window"),
            "Reminders Window...",
            true,
            None,
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_rapid_task_entry"),
            "Rapid Task Entry Window...",
            true,
            None,
        ));
        let _ = view_menu.append(&PredefinedMenuItem::separator());

        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_refresh"),
            "Refresh",
            true,
            "F5".parse::<Accelerator>().ok(),
        ));
        let _ = view_menu.append(&MenuItem::with_id(
            MenuId::new("view_fullscreen"),
            "Full Screen",
            true,
            "F12".parse::<Accelerator>().ok(),
        ));
        let _ = menu.append(&view_menu);

        // 5. Task Menu
        let task_menu = Submenu::new("Task", true);
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_new"),
            "New Task",
            true,
            None,
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_new_subtask"),
            "New Subtask",
            true,
            None,
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_new_folder"),
            "New Folder",
            true,
            None,
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_new_project"),
            "New Project",
            true,
            None,
        ));
        let _ = task_menu.append(&PredefinedMenuItem::separator());

        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_complete_toggle"),
            "Complete / Uncomplete Task",
            true,
            "Space".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_starred_toggle"),
            "Toggle Starred",
            true,
            None,
        ));

        // Flags submenu
        let flag_menu = Submenu::new("Set Flag", true);
        let _ = flag_menu.append(&MenuItem::with_id(
            MenuId::new("flag:clear"),
            "Clear Flag",
            true,
            None,
        ));
        let _ = flag_menu.append(&PredefinedMenuItem::separator());
        for color in ["Red", "Blue", "Green", "Yellow", "Orange", "Purple"] {
            let _ = flag_menu.append(&MenuItem::with_id(
                MenuId::new(format!("flag:{color}")),
                color,
                true,
                None,
            ));
        }
        let _ = task_menu.append(&flag_menu);

        // Goals submenu
        let goal_menu = Submenu::new("Set Goal", true);
        let _ = goal_menu.append(&MenuItem::with_id(
            MenuId::new("goal:none"),
            "None",
            true,
            None,
        ));
        let _ = goal_menu.append(&MenuItem::with_id(
            MenuId::new("goal:week"),
            "Week Goal",
            true,
            None,
        ));
        let _ = goal_menu.append(&MenuItem::with_id(
            MenuId::new("goal:month"),
            "Month Goal",
            true,
            None,
        ));
        let _ = goal_menu.append(&MenuItem::with_id(
            MenuId::new("goal:year"),
            "Year Goal",
            true,
            None,
        ));
        let _ = task_menu.append(&goal_menu);

        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_mark_reviewed"),
            "Mark Reviewed",
            true,
            None,
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_skip_occurrence"),
            "Skip Occurrence",
            true,
            None,
        ));
        let _ = task_menu.append(&PredefinedMenuItem::separator());

        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_move_up"),
            "Move Up",
            true,
            "Alt+Shift+Up".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_move_down"),
            "Move Down",
            true,
            "Alt+Shift+Down".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_promote"),
            "Promote (Outdent)",
            true,
            "Alt+Shift+Left".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_demote"),
            "Demote (Indent)",
            true,
            "Alt+Shift+Right".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&PredefinedMenuItem::separator());

        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_prev_sibling"),
            "Select Previous Sibling",
            true,
            "Alt+Up".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_next_sibling"),
            "Select Next Sibling",
            true,
            "Alt+Down".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_prev_project"),
            "Select Previous Project",
            true,
            "Cmd+Alt+Up".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&MenuItem::with_id(
            MenuId::new("task_next_project"),
            "Select Next Project",
            true,
            "Cmd+Alt+Down".parse::<Accelerator>().ok(),
        ));
        let _ = task_menu.append(&PredefinedMenuItem::separator());

        // Advanced submenu
        let adv_menu = Submenu::new("Advanced", true);
        let _ = adv_menu.append(&MenuItem::with_id(
            MenuId::new("task_adv_complete_branch"),
            "Complete Task and All Subtasks...",
            true,
            None,
        ));
        let _ = adv_menu.append(&MenuItem::with_id(
            MenuId::new("task_adv_uncomplete_branch"),
            "Uncomplete Task and All Subtasks...",
            true,
            None,
        ));
        let _ = adv_menu.append(&MenuItem::with_id(
            MenuId::new("task_adv_sort_subtasks"),
            "Sort Subtasks...",
            true,
            None,
        ));
        let _ = adv_menu.append(&MenuItem::with_id(
            MenuId::new("task_adv_clear_contexts"),
            "Clear Contexts for Task and Subtasks...",
            true,
            None,
        ));
        let _ = task_menu.append(&adv_menu);
        let _ = menu.append(&task_menu);

        // 6. Synchronization Menu
        let sync_menu = Submenu::new("Synchronization", true);
        let _ = sync_menu.append(&MenuItem::with_id(
            MenuId::new("sync_now"),
            "Sync Now",
            true,
            "F9".parse::<Accelerator>().ok(),
        ));
        let _ = sync_menu.append(&PredefinedMenuItem::separator());
        let _ = sync_menu.append(&MenuItem::with_id(
            MenuId::new("sync_cloud"),
            "Cloud Sync...",
            true,
            None,
        ));
        let _ = sync_menu.append(&MenuItem::with_id(
            MenuId::new("sync_wifi"),
            "WiFi Sync (Local Network)...",
            true,
            None,
        ));
        let _ = sync_menu.append(&MenuItem::with_id(
            MenuId::new("sync_log"),
            "Sync Log...",
            true,
            None,
        ));
        let _ = menu.append(&sync_menu);

        // 7. Tools Menu
        let tools_menu = Submenu::new("Tools", true);
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_manage_contexts"),
            "Manage Contexts...",
            true,
            "F8".parse::<Accelerator>().ok(),
        ));
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_manage_flags"),
            "Manage Flags...",
            true,
            None,
        ));
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_manage_views"),
            "Manage Views...",
            true,
            None,
        ));
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_triggers_actions"),
            "Triggers & Actions (Automation)...",
            true,
            None,
        ));
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_auto_formatting"),
            "Auto-Formatting Rules...",
            true,
            None,
        ));
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_setup_workspace"),
            "Set up Workspace...",
            true,
            None,
        ));
        let _ = tools_menu.append(&PredefinedMenuItem::separator());
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_quick_outline"),
            "Quick Outline...",
            true,
            None,
        ));
        let _ = tools_menu.append(&PredefinedMenuItem::separator());
        let _ = tools_menu.append(&MenuItem::with_id(
            MenuId::new("tools_options"),
            "Options...",
            true,
            None,
        ));
        let _ = menu.append(&tools_menu);

        // 8. Help Menu
        let help_menu = Submenu::new("Help", true);
        let _ = help_menu.append(&MenuItem::with_id(
            MenuId::new("help_topics"),
            "Help Topics...",
            true,
            "F1".parse::<Accelerator>().ok(),
        ));
        let _ = help_menu.append(&MenuItem::with_id(
            MenuId::new("help_shortcuts"),
            "Keyboard Shortcuts...",
            true,
            None,
        ));
        let _ = help_menu.append(&PredefinedMenuItem::separator());
        let _ = help_menu.append(&MenuItem::with_id(
            MenuId::new("help_about"),
            "About MLoCraft",
            true,
            None,
        ));
        let _ = menu.append(&help_menu);

        menu.init_for_nsapp();
        Self { menu: Some(menu) }
    }
}

#[cfg(not(target_os = "macos"))]
pub struct NativeMenuBar;

#[cfg(not(target_os = "macos"))]
impl NativeMenuBar {
    pub fn init(_recent_files: &[PathBuf]) -> Self {
        Self
    }
}
