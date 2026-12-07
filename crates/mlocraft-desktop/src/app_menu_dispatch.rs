use super::*;

impl DesktopApp {
    pub(super) fn handle_menu_string_id(&mut self, id: &str, ctx: &egui::Context) {
        let today = Local::now().date_naive();
        match id {
            "file_new" => self.open_file_modal(FileModalMode::New),
            "file_open" => self.open_file_modal(FileModalMode::Open),
            "file_save" => {
                if self.save_enabled {
                    self.commit_undo_snapshot();
                    self.dirty = true;
                    self.persist(true);
                    self.persist_profile();
                    self.notice = Some(format!("Saved {}.", self.file_path.display()));
                }
            }
            "file_save_as" => self.open_file_modal(FileModalMode::SaveAs),
            "file_print_report" => self.open_report_dialog(None),
            "file_print_pocketmod" => {
                self.report_format = ReportFormat::Html;
                self.open_report_dialog(None);
            }
            "file_export" => self.set_view(View::Export),
            "file_import" => self.show_export_import_views_modal = true,
            "file_archive" => self.open_archive_dialog(),
            "file_restore_archive" => self.open_restore_archive_dialog(),
            "file_password_protection" => {
                self.options_selected_page = OptionsPage::PasswordProtection;
                self.show_options_modal = true;
            }

            "edit_undo" => {
                if self.save_enabled && self.undo_history.can_undo() {
                    self.undo();
                }
            }
            "edit_redo" => {
                if self.save_enabled && self.undo_history.can_redo() {
                    self.redo();
                }
            }
            "edit_cut" => self.cut_selected_task(),
            "edit_copy" => self.copy_selected_task(ctx),
            "edit_copy_text" => self.copy_selected_as_text(ctx),
            "edit_copy_local_link" => self.copy_selected_as_local_link(ctx),
            "edit_copy_url" => self.copy_selected_as_url(ctx),
            "edit_paste" => self.paste_task(false),
            "edit_paste_as_subtask" => self.paste_task(true),
            "edit_paste_text_subtasks" => self.paste_text_as_subtasks(),
            "edit_duplicate" => {
                if let Some(id) = self.selected {
                    if let Ok(new_id) = self.workspace.duplicate_task(id) {
                        self.select(new_id);
                        self.mark_dirty();
                    }
                }
            }
            "edit_delete" => self.delete_selected_task(today),
            "edit_select_all" => {
                let vis = self.cached_visible_ids.clone();
                self.select_all_visible(&vis);
            }
            "edit_deselect_all" => self.clear_multi_selection(),
            "edit_search" => self.request_search_focus = true,
            "edit_text_filter" => self.request_quick_filter_focus = true,

            "view_outline" => self.set_view(View::Outline),
            "view_actions" => self.set_view(View::Actions),
            "view_inbox" => self.set_view(View::Inbox),
            "view_starred" => self.set_view(View::Starred),
            "view_projects" => self.set_view(View::Projects),
            "view_goals" => self.set_view(View::Goals),
            "view_review" => self.set_view(View::Review),
            "view_due_next_7_days" => self.set_view(View::DueSoon),
            "view_completed_recently" => self.set_view(View::CompletedRecently),
            "view_modified_recently" => self.set_view(View::ModifiedRecently),
            "view_toggle_views_pane" => self.show_views_pane = !self.show_views_pane,
            "view_toggle_properties_pane" => self.show_inspector = !self.show_inspector,
            "view_toggle_view_edit_mode" => self.inspector_edit_mode = !self.inspector_edit_mode,
            "view_toggle_task_notes" => {
                self.inspector_edit_mode = true;
                self.show_inspector = true;
            }
            "view_expand_all" => {
                let all_parents: Vec<TaskId> = self
                    .workspace
                    .tasks
                    .values()
                    .filter(|t| !t.children.is_empty() && t.deleted_at.is_none())
                    .map(|t| t.id)
                    .collect();
                self.expanded.extend(all_parents);
                self.profile_dirty = true;
            }
            "view_collapse_all" => {
                self.expanded.clear();
                self.profile_dirty = true;
            }
            "view_expand_subtasks" => {
                if let Some(sel) = self.selected {
                    self.toggle_expand_subtasks(sel);
                }
            }
            "view_zoom_in" => {
                if self.selected.is_some() {
                    self.focused_root = self.selected;
                    self.profile_dirty = true;
                }
            }
            "view_zoom_out" => {
                self.focused_root = None;
                self.profile_dirty = true;
            }
            "view_toggle_filter_pane" => {
                self.show_views_pane = true;
                self.sidebar_filter_open = !self.sidebar_filter_open;
            }
            "view_toggle_show_completed" => {
                self.hide_completed = !self.hide_completed;
            }
            "view_jump_next_bm" => self.jump_next_bookmark(),
            "view_jump_prev_bm" => self.jump_prev_bookmark(),
            "view_bookmarks_list" => self.show_bookmarks_window = true,
            "view_reminders_window" => self.open_reminders_window(),
            "view_rapid_task_entry" => self.show_rapid_task_entry = true,
            "view_refresh" => self.persist(false),
            "view_fullscreen" => {
                self.is_fullscreen = !self.is_fullscreen;
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.is_fullscreen));
            }

            "task_new" => {
                let parent = self.default_new_item_parent();
                self.create_task(parent, TaskKind::Task, "New task".into());
            }
            "task_new_subtask" => {
                if let Some(sel) = self.selected {
                    self.create_task(Some(sel), TaskKind::Task, "New subtask".into());
                }
            }
            "task_new_folder" => {
                let parent = self.default_new_item_parent();
                self.create_task(parent, TaskKind::Folder, "New folder".into());
            }
            "task_new_project" => {
                let parent = self.default_new_item_parent();
                self.create_task(parent, TaskKind::Project, "New project".into());
            }
            "task_complete_toggle" => {
                if let Some(sel) = self.selected {
                    let done = self
                        .workspace
                        .tasks
                        .get(&sel)
                        .is_some_and(|t| t.status == TaskStatus::Completed);
                    self.set_completed(sel, !done);
                }
            }
            "task_starred_toggle" => {
                if let Some(sel) = self.selected {
                    let _ = self.workspace.toggle_starred(sel);
                    self.mark_dirty();
                }
            }
            "task_mark_reviewed" => {
                if let Some(sel) = self.selected {
                    let _ = self.workspace.mark_reviewed_at(sel, today);
                    self.mark_dirty();
                }
            }
            "task_skip_occurrence" => {
                if let Some(sel) = self.selected {
                    if self.workspace.skip_occurrence_at(sel, today).is_ok() {
                        self.refresh_due_draft(sel);
                        self.mark_dirty();
                    }
                }
            }
            "task_move_up" => self.move_selected_sibling(-1),
            "task_move_down" => self.move_selected_sibling(1),
            "task_promote" => {
                if let Some(sel) = self.selected {
                    if self.workspace.promote_task(sel).is_ok() {
                        self.mark_dirty();
                    }
                }
            }
            "task_demote" => {
                if let Some(sel) = self.selected {
                    if self.workspace.demote_task(sel).is_ok() {
                        self.mark_dirty();
                    }
                }
            }
            "task_prev_sibling" => self.select_sibling(-1),
            "task_next_sibling" => self.select_sibling(1),
            "task_prev_project" => self.select_project(-1),
            "task_next_project" => self.select_project(1),

            "task_adv_complete_branch" => {
                if let Some(sel) = self.selected {
                    self.complete_branch_recursive(sel, true, today);
                }
            }
            "task_adv_uncomplete_branch" => {
                if let Some(sel) = self.selected {
                    self.complete_branch_recursive(sel, false, today);
                }
            }
            "task_adv_sort_subtasks" => {
                self.sort_subtasks(self.selected);
            }
            "task_adv_clear_contexts" => {
                if let Some(sel) = self.selected {
                    self.clear_contexts_branch_recursive(sel);
                }
            }

            "sync_now" => {
                self.start_sync(ctx);
            }
            "sync_cloud" => {
                self.options_selected_page = OptionsPage::WifiSync;
                self.show_options_modal = true;
            }
            "sync_wifi" => {
                self.options_selected_page = OptionsPage::WifiSync;
                self.show_options_modal = true;
            }
            "sync_log" => {
                self.show_sync_log_modal = true;
            }

            "tools_manage_contexts" => self.open_manage_contexts(),
            "tools_manage_flags" => self.open_manage_flags(),
            "tools_manage_views" => self.show_manage_views = true,
            "tools_triggers_actions" => self.show_triggers_modal = true,
            "tools_auto_formatting" => self.show_auto_formatting_modal = true,
            "tools_setup_workspace" => {
                self.workspace_tab_title_draft = self.tabs[self.active_tab].title.clone();
                self.workspace_tab_counter_draft = self.tabs[self.active_tab].show_counter;
                self.show_setup_workspace = true;
            }
            "tools_quick_outline" => self.set_view(View::QuickOutline),
            "tools_options" => self.show_options_modal = true,

            "help_topics" => self.show_help_modal = true,
            "help_shortcuts" => self.show_shortcuts_modal = true,
            "help_about" => {
                self.show_about_modal = true;
            }

            s if s.starts_with("recent:") => {
                if let Ok(idx) = s["recent:".len()..].parse::<usize>() {
                    if let Some(path) = self.recent_files.get(idx).cloned() {
                        self.switch_workspace_file(path);
                    }
                }
            }
            s if s.starts_with("bm_set:") => {
                if let Ok(slot) = s["bm_set:".len()..].parse::<usize>() {
                    self.set_bookmark(slot);
                }
            }
            s if s.starts_with("bm_goto:") => {
                if let Ok(slot) = s["bm_goto:".len()..].parse::<usize>() {
                    self.jump_to_bookmark(slot);
                }
            }
            s if s.starts_with("flag:") => {
                let flag_str = &s["flag:".len()..];
                if flag_str == "clear" {
                    if let Some(sel) = self.selected {
                        if let Some(task) = self.workspace.tasks.get_mut(&sel) {
                            task.flag = None;
                            self.mark_dirty();
                        }
                    }
                } else {
                    self.set_flag_by_name(flag_str);
                }
            }
            s if s.starts_with("goal:") => {
                let goal_str = &s["goal:".len()..];
                let g = match goal_str {
                    "week" => GoalKind::Week,
                    "month" => GoalKind::Month,
                    "year" => GoalKind::Year,
                    _ => GoalKind::None,
                };
                if let Some(sel) = self.selected {
                    if let Some(task) = self.workspace.tasks.get_mut(&sel) {
                        task.goal = g;
                        self.mark_dirty();
                    }
                }
            }
            _ => {}
        }
    }
}
