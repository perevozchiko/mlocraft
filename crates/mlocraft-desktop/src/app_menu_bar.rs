use super::*;

impl DesktopApp {
    pub(super) fn menu_bar(&mut self, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.menu_button("File", |ui| {
                if ui
                    .add(egui::Button::new("New Workspace...").shortcut_text("Cmd/Ctrl+N"))
                    .clicked()
                {
                    self.open_file_modal(FileModalMode::New);
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Open Workspace...").shortcut_text("Cmd/Ctrl+O"))
                    .clicked()
                {
                    self.open_file_modal(FileModalMode::Open);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.save_enabled,
                        egui::Button::new("Save").shortcut_text("Cmd/Ctrl+S"),
                    )
                    .clicked()
                {
                    self.commit_undo_snapshot();
                    self.dirty = true;
                    self.persist(true);
                    self.persist_profile();
                    self.notice = Some(format!("Saved {}.", self.file_path.display()));
                    ui.close();
                }
                if ui.button("Save As...").clicked() {
                    self.open_file_modal(FileModalMode::SaveAs);
                    ui.close();
                }
                ui.separator();
                ui.menu_button("Recent Files", |ui| {
                    let recents = self.recent_files.clone();
                    if recents.is_empty() {
                        ui.weak("No recent files");
                    } else {
                        for path in recents {
                            let is_current = path == self.file_path;
                            let label = path.display().to_string();
                            if ui.selectable_label(is_current, label).clicked() {
                                if !is_current {
                                    self.switch_workspace_file(path);
                                }
                                ui.close();
                            }
                        }
                    }
                });
                ui.separator();
                if ui
                    .add(egui::Button::new("Print / Report...").shortcut_text("Cmd/Ctrl+P"))
                    .clicked()
                {
                    self.open_report_dialog(None);
                    ui.close();
                }
                if ui.button("Print PocketMod...").clicked() {
                    self.report_format = ReportFormat::Html;
                    self.open_report_dialog(None);
                    ui.close();
                }
                if ui.button("Export...").clicked() {
                    self.set_view(View::Export);
                    ui.close();
                }
                if ui.button("Import...").clicked() {
                    self.show_export_import_views_modal = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("Archive...").clicked() {
                    self.open_archive_dialog();
                    ui.close();
                }
                if ui.button("Restore from Archive...").clicked() {
                    self.open_restore_archive_dialog();
                    ui.close();
                }
                if ui.button("Password Protection...").clicked() {
                    self.options_selected_page = OptionsPage::PasswordProtection;
                    self.show_options_modal = true;
                    ui.close();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui
                    .add_enabled(
                        self.save_enabled && self.undo_history.can_undo(),
                        egui::Button::new("Undo").shortcut_text("Cmd/Ctrl+Z"),
                    )
                    .clicked()
                {
                    self.undo();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.save_enabled && self.undo_history.can_redo(),
                        egui::Button::new("Redo").shortcut_text("Cmd/Ctrl+Shift+Z"),
                    )
                    .clicked()
                {
                    self.redo();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Cut").shortcut_text("Cmd/Ctrl+X"),
                    )
                    .clicked()
                {
                    self.cut_selected_task();
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some() || !self.multi_selected.is_empty(),
                        egui::Button::new("Copy").shortcut_text("Cmd/Ctrl+C"),
                    )
                    .clicked()
                {
                    self.copy_selected_task(ui.ctx());
                    ui.close();
                }
                ui.menu_button("Copy As", |ui| {
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Copy as Text..."),
                        )
                        .clicked()
                    {
                        self.copy_selected_as_text(ui.ctx());
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Copy as Local Link"),
                        )
                        .clicked()
                    {
                        self.copy_selected_as_local_link(ui.ctx());
                        ui.close();
                    }
                    if ui
                        .add_enabled(self.selected.is_some(), egui::Button::new("Copy as URL"))
                        .clicked()
                    {
                        self.copy_selected_as_url(ui.ctx());
                        ui.close();
                    }
                });
                if ui
                    .add_enabled(
                        self.task_clipboard.is_some(),
                        egui::Button::new("Paste").shortcut_text("Cmd/Ctrl+V"),
                    )
                    .clicked()
                {
                    self.paste_task(false);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.task_clipboard.is_some(),
                        egui::Button::new("Paste as Subtask").shortcut_text("Cmd/Ctrl+Shift+V"),
                    )
                    .clicked()
                {
                    self.paste_task(true);
                    ui.close();
                }
                if ui.button("Paste Text as Subtasks...").clicked() {
                    self.paste_text_as_subtasks();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Duplicate task").shortcut_text("Cmd/Ctrl+D"),
                    )
                    .clicked()
                {
                    if let Some(id) = self.selected {
                        if let Ok(new_id) = self.workspace.duplicate_task(id) {
                            self.select(new_id);
                            self.mark_dirty();
                        }
                    }
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some() || !self.multi_selected.is_empty(),
                        egui::Button::new("Delete task").shortcut_text("Del"),
                    )
                    .clicked()
                {
                    self.delete_selected_task(today);
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        !self.cached_visible_ids.is_empty(),
                        egui::Button::new("Select All").shortcut_text("Cmd/Ctrl+A"),
                    )
                    .clicked()
                {
                    let vis = self.cached_visible_ids.clone();
                    self.select_all_visible(&vis);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.multi_selected.len() > 1,
                        egui::Button::new("Deselect All").shortcut_text("Esc"),
                    )
                    .clicked()
                {
                    self.clear_multi_selection();
                    ui.close();
                }
                ui.separator();
                if ui
                    .add(egui::Button::new("Search...").shortcut_text("Cmd/Ctrl+F"))
                    .clicked()
                {
                    self.request_search_focus = true;
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Text filter...").shortcut_text("Cmd/Ctrl+L"))
                    .clicked()
                {
                    self.request_quick_filter_focus = true;
                    ui.close();
                }
            });
            ui.menu_button("View", |ui| {
                for (name, view) in [
                    ("All tasks", View::Outline),
                    ("Active Actions", View::Actions),
                    ("Inbox", View::Inbox),
                    ("Starred", View::Starred),
                    ("Projects", View::Projects),
                    ("Goals", View::Goals),
                    ("Review", View::Review),
                    ("Due Next 7 Days", View::DueSoon),
                    ("Completed Recently", View::CompletedRecently),
                    ("Modified Recently", View::ModifiedRecently),
                ] {
                    if ui.selectable_label(self.view == view, name).clicked() {
                        self.set_view(view);
                        ui.close();
                    }
                }
                ui.separator();
                ui.menu_button("Dashboards", |ui| {
                    if ui.button("New Dashboard...").clicked() {
                        self.new_dashboard_name = "New Dashboard".to_owned();
                        self.new_dashboard_columns = 3;
                        self.new_dashboard_preset = "Kanban Board".to_owned();
                        self.show_new_dashboard_modal = true;
                        ui.close();
                    }
                    if ui.button("Manage Dashboards...").clicked() {
                        self.show_manage_dashboards_modal = true;
                        ui.close();
                    }
                    if !self.workspace.dashboards.is_empty() {
                        ui.separator();
                        let d_list: Vec<(DashboardId, String)> = self
                            .workspace
                            .dashboards
                            .iter()
                            .map(|(id, d)| (*id, d.name.clone()))
                            .collect();
                        for (did, name) in d_list {
                            let is_active = self.view == View::Dashboard(did);
                            if ui.selectable_label(is_active, &name).clicked() {
                                self.set_view(View::Dashboard(did));
                                ui.close();
                            }
                        }
                    }
                });
                ui.separator();
                if ui
                    .checkbox(&mut self.show_views_pane, "Task views pane (Alt+F1)")
                    .changed()
                {
                    self.profile_dirty = true;
                }
                if ui
                    .checkbox(&mut self.show_inspector, "Properties pane (Alt+F2)")
                    .changed()
                {
                    self.profile_dirty = true;
                }
                if ui
                    .add(
                        egui::Button::new("Toggle View/Edit Task Properties")
                            .shortcut_text("Alt+Q"),
                    )
                    .clicked()
                {
                    self.show_inspector = true;
                    self.inspector_edit_mode = !self.inspector_edit_mode;
                    self.profile_dirty = true;
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Task Notes").shortcut_text("Alt+1"))
                    .clicked()
                {
                    self.show_inspector = true;
                    self.inspector_edit_mode = true;
                    self.profile_dirty = true;
                    ui.close();
                }
                ui.separator();
                ui.checkbox(&mut self.show_workspace_tabs, "Workspace tabs");
                ui.checkbox(&mut self.show_toolbar, "Toolbar");
                if ui.button("Filter Pane in Sidebar").clicked() {
                    self.show_views_pane = true;
                    self.sidebar_filter_open = !self.sidebar_filter_open;
                    ui.close();
                }
                let mut show_comp = !self.hide_completed;
                if ui
                    .checkbox(&mut show_comp, "Show completed tasks")
                    .changed()
                {
                    self.hide_completed = !show_comp;
                }
                ui.separator();
                ui.menu_button("Collapse/Expand", |ui| {
                    if ui
                        .add(egui::Button::new("Expand All").shortcut_text("F7"))
                        .clicked()
                    {
                        let all_parents: Vec<TaskId> = self
                            .workspace
                            .tasks
                            .values()
                            .filter(|t| !t.children.is_empty() && t.deleted_at.is_none())
                            .map(|t| t.id)
                            .collect();
                        self.expanded.extend(all_parents);
                        self.profile_dirty = true;
                        ui.close();
                    }
                    if ui
                        .add(egui::Button::new("Collapse All").shortcut_text("F6"))
                        .clicked()
                    {
                        self.expanded.clear();
                        self.profile_dirty = true;
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Collapse/Expand Subtasks").shortcut_text("Ctrl+`"),
                        )
                        .clicked()
                    {
                        if let Some(sel) = self.selected {
                            self.toggle_expand_subtasks(sel);
                        }
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Zoom In").shortcut_text("Cmd/Ctrl+R"),
                        )
                        .clicked()
                    {
                        self.focused_root = self.selected;
                        self.profile_dirty = true;
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.focused_root.is_some(),
                            egui::Button::new("Zoom Out").shortcut_text("Cmd/Ctrl+Alt+R"),
                        )
                        .clicked()
                    {
                        self.focused_root = None;
                        self.profile_dirty = true;
                        ui.close();
                    }
                });
                ui.menu_button("Columns", |ui| {
                    let mut changed = false;
                    for (name, mode) in self.columns.entries_mut() {
                        ui.horizontal(|ui| {
                            ui.label(name);
                            for (label, value) in [
                                ("Auto", ColumnMode::Auto),
                                ("Show", ColumnMode::Show),
                                ("Hide", ColumnMode::Hide),
                            ] {
                                if ui.selectable_label(*mode == value, label).clicked() {
                                    *mode = value;
                                    changed = true;
                                }
                            }
                        });
                    }
                    ui.separator();
                    ui.label("Column order (after task):");
                    for (index, column) in self.columns.ordered_columns().iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(column.label());
                            if ui.add_enabled(index > 0, egui::Button::new("Up")).clicked() {
                                self.columns.move_column(*column, -1);
                                changed = true;
                            }
                            if ui
                                .add_enabled(index + 1 < 7, egui::Button::new("Down"))
                                .clicked()
                            {
                                self.columns.move_column(*column, 1);
                                changed = true;
                            }
                        });
                    }
                    if changed {
                        self.profile_dirty = true;
                    }
                });
                ui.separator();
                ui.menu_button("Bookmarks", |ui| {
                    ui.menu_button("Set Bookmark (Ctrl+Shift+0..9)", |ui| {
                        for slot in 0..10 {
                            let label = match self.bookmarks[slot]
                                .and_then(|id| self.workspace.tasks.get(&id))
                            {
                                Some(t) => format!("Bookmark {slot}: {}", t.title),
                                None => format!("Bookmark {slot}: (empty)"),
                            };
                            if ui
                                .add_enabled(self.selected.is_some(), egui::Button::new(label))
                                .clicked()
                            {
                                self.set_bookmark(slot);
                                ui.close();
                            }
                        }
                    });
                    ui.menu_button("Go to Bookmark (Ctrl+0..9)", |ui| {
                        for slot in 0..10 {
                            let label = match self.bookmarks[slot]
                                .and_then(|id| self.workspace.tasks.get(&id))
                            {
                                Some(t) => format!("Bookmark {slot}: {}", t.title),
                                None => format!("Bookmark {slot}: (empty)"),
                            };
                            let is_set = self.bookmarks[slot].is_some();
                            if ui.add_enabled(is_set, egui::Button::new(label)).clicked() {
                                self.jump_to_bookmark(slot);
                                ui.close();
                            }
                        }
                    });
                    ui.separator();
                    if ui.button("Next Bookmark (Ctrl+.)").clicked() {
                        self.jump_next_bookmark();
                        ui.close();
                    }
                    if ui.button("Previous Bookmark (Ctrl+,)").clicked() {
                        self.jump_prev_bookmark();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Bookmarks List... (Ctrl+Alt+.)").clicked() {
                        self.show_bookmarks_window = true;
                        ui.close();
                    }
                });
                ui.separator();
                let missed_count = self
                    .workspace
                    .missed_reminders(Local::now().naive_local())
                    .len();
                let rem_label = if missed_count > 0 {
                    format!("Reminders Window ({missed_count})...")
                } else {
                    "Reminders Window...".to_owned()
                };
                if ui.button(rem_label).clicked() {
                    self.open_reminders_window();
                    ui.close();
                }
                if ui.button("Rapid Task Entry Window...").clicked() {
                    self.show_rapid_task_entry = true;
                    ui.close();
                }
                ui.separator();
                if ui
                    .add(egui::Button::new("Refresh").shortcut_text("F5"))
                    .clicked()
                {
                    self.persist(false);
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Full Screen").shortcut_text("F12"))
                    .clicked()
                {
                    self.is_fullscreen = !self.is_fullscreen;
                    ui.ctx()
                        .send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.is_fullscreen));
                    ui.close();
                }
            });
            ui.menu_button("Task", |ui| {
                let parent = self.default_new_item_parent();
                for (name, kind) in [
                    ("New task", TaskKind::Task),
                    ("New project", TaskKind::Project),
                    ("New folder", TaskKind::Folder),
                ] {
                    if ui.button(name).clicked() {
                        self.create_task(parent, kind, name.to_owned());
                        ui.close();
                    }
                }
                if ui
                    .add_enabled(self.selected.is_some(), egui::Button::new("New subtask"))
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        self.create_task(Some(sel), TaskKind::Task, "New subtask".into());
                    }
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Complete / Uncomplete task"),
                    )
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        let done = self
                            .workspace
                            .tasks
                            .get(&sel)
                            .is_some_and(|t| t.status == TaskStatus::Completed);
                        self.set_completed(sel, !done);
                    }
                    ui.close();
                }
                if ui
                    .add_enabled(self.selected.is_some(), egui::Button::new("Toggle Starred"))
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        let _ = self.workspace.toggle_starred(sel);
                        self.mark_dirty();
                    }
                    ui.close();
                }
                ui.menu_button("Set Flag", |ui| {
                    if ui
                        .add_enabled(self.selected.is_some(), egui::Button::new("Clear Flag"))
                        .clicked()
                    {
                        if let Some(sel) = self.selected {
                            if let Some(task) = self.workspace.tasks.get_mut(&sel) {
                                task.flag = None;
                                self.mark_dirty();
                            }
                        }
                        ui.close();
                    }
                    ui.separator();
                    for color in ["Red", "Blue", "Green", "Yellow", "Orange", "Purple"] {
                        if ui
                            .add_enabled(self.selected.is_some(), egui::Button::new(color))
                            .clicked()
                        {
                            self.set_flag_by_name(color);
                            ui.close();
                        }
                    }
                });
                ui.menu_button("Set Goal", |ui| {
                    for (label, kind) in [
                        ("None", GoalKind::None),
                        ("Week Goal", GoalKind::Week),
                        ("Month Goal", GoalKind::Month),
                        ("Year Goal", GoalKind::Year),
                    ] {
                        if ui
                            .add_enabled(self.selected.is_some(), egui::Button::new(label))
                            .clicked()
                        {
                            if let Some(sel) = self.selected {
                                if let Some(task) = self.workspace.tasks.get_mut(&sel) {
                                    task.goal = kind;
                                    self.mark_dirty();
                                }
                            }
                            ui.close();
                        }
                    }
                });
                if ui
                    .add_enabled(self.selected.is_some(), egui::Button::new("Mark Reviewed"))
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        let _ = self.workspace.mark_reviewed_at(sel, today);
                        self.mark_dirty();
                    }
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Skip Occurrence"),
                    )
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        if self.workspace.skip_occurrence_at(sel, today).is_ok() {
                            self.refresh_due_draft(sel);
                            self.mark_dirty();
                        }
                    }
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Move Up").shortcut_text("Alt+Shift+Up"),
                    )
                    .clicked()
                {
                    self.move_selected_sibling(-1);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Move Down").shortcut_text("Alt+Shift+Down"),
                    )
                    .clicked()
                {
                    self.move_selected_sibling(1);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Promote (Outdent)").shortcut_text("Alt+Shift+Left"),
                    )
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        if self.workspace.promote_task(sel).is_ok() {
                            self.mark_dirty();
                        }
                    }
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Demote (Indent)").shortcut_text("Alt+Shift+Right"),
                    )
                    .clicked()
                {
                    if let Some(sel) = self.selected {
                        if self.workspace.demote_task(sel).is_ok() {
                            self.mark_dirty();
                        }
                    }
                    ui.close();
                }
                ui.separator();
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Select Previous Sibling").shortcut_text("Alt+Up"),
                    )
                    .clicked()
                {
                    self.select_sibling(-1);
                    ui.close();
                }
                if ui
                    .add_enabled(
                        self.selected.is_some(),
                        egui::Button::new("Select Next Sibling").shortcut_text("Alt+Down"),
                    )
                    .clicked()
                {
                    self.select_sibling(1);
                    ui.close();
                }
                if ui
                    .add(
                        egui::Button::new("Select Previous Project")
                            .shortcut_text("Cmd/Ctrl+Alt+Up"),
                    )
                    .clicked()
                {
                    self.select_project(-1);
                    ui.close();
                }
                if ui
                    .add(
                        egui::Button::new("Select Next Project").shortcut_text("Cmd/Ctrl+Alt+Down"),
                    )
                    .clicked()
                {
                    self.select_project(1);
                    ui.close();
                }
                ui.separator();
                ui.menu_button("Advanced", |ui| {
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Complete Task and All Subtasks..."),
                        )
                        .clicked()
                    {
                        if let Some(sel) = self.selected {
                            self.complete_branch_recursive(sel, true, today);
                        }
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Uncomplete Task and All Subtasks..."),
                        )
                        .clicked()
                    {
                        if let Some(sel) = self.selected {
                            self.complete_branch_recursive(sel, false, today);
                        }
                        ui.close();
                    }
                    if ui.button("Sort Subtasks...").clicked() {
                        self.sort_subtasks(self.selected);
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            self.selected.is_some(),
                            egui::Button::new("Clear Contexts for Task and Subtasks..."),
                        )
                        .clicked()
                    {
                        if let Some(sel) = self.selected {
                            self.clear_contexts_branch_recursive(sel);
                        }
                        ui.close();
                    }
                });
                ui.separator();
                let del_label = if self.multi_selected.len() > 1 {
                    format!("Delete {} tasks", self.multi_selected.len())
                } else {
                    "Delete task".to_string()
                };
                if ui
                    .add_enabled(
                        self.selected.is_some() || !self.multi_selected.is_empty(),
                        egui::Button::new(del_label).shortcut_text("Del"),
                    )
                    .clicked()
                {
                    if self.multi_selected.len() > 1 {
                        let sel_ids: Vec<TaskId> = self.multi_selected.iter().copied().collect();
                        let _ = self.workspace.batch_trash(&sel_ids, today);
                        self.selected = None;
                        self.multi_selected.clear();
                        self.mark_dirty();
                    } else if let Some(sel) = self.selected {
                        if self.workspace.trash_task(sel, today).is_ok() {
                            self.selected = None;
                            self.multi_selected.clear();
                            self.mark_dirty();
                        }
                    }
                    ui.close();
                }
            });
            ui.menu_button("Synchronization", |ui| {
                if ui
                    .add(egui::Button::new("Sync Now").shortcut_text("F9"))
                    .clicked()
                {
                    self.persist(false);
                    self.notice = Some("Synchronization completed.".into());
                    ui.close();
                }
                ui.separator();
                if ui.button("Cloud Sync...").clicked() {
                    self.notice = Some(
                        "Cloud synchronization is not configured. Local workspace is active."
                            .into(),
                    );
                    ui.close();
                }
                if ui.button("WiFi Sync (Local Network)...").clicked() {
                    self.options_selected_page = OptionsPage::WifiSync;
                    self.show_options_modal = true;
                    ui.close();
                }
                if ui.button("Sync Log...").clicked() {
                    self.show_sync_log_modal = true;
                    ui.close();
                }
            });
            ui.menu_button("Tools", |ui| {
                if ui
                    .add(egui::Button::new("Manage Contexts...").shortcut_text("F8"))
                    .clicked()
                {
                    self.open_manage_contexts();
                    ui.close();
                }
                if ui.button("Manage Flags...").clicked() {
                    self.open_manage_flags();
                    ui.close();
                }
                ui.separator();
                if ui.button("Manage Views...").clicked() {
                    self.show_manage_views = true;
                    ui.close();
                }
                if ui.button("Triggers & Actions (Automation)...").clicked() {
                    self.show_triggers_modal = true;
                    ui.close();
                }
                if ui.button("Auto-Formatting Rules...").clicked() {
                    self.show_auto_formatting_modal = true;
                    ui.close();
                }
                if ui.button("Set up workspace...").clicked() {
                    self.workspace_tab_title_draft = self.tabs[self.active_tab].title.clone();
                    self.workspace_tab_counter_draft = self.tabs[self.active_tab].show_counter;
                    self.show_setup_workspace = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("Quick Outline...").clicked() {
                    self.set_view(View::QuickOutline);
                    ui.close();
                }
                ui.separator();
                if ui.button("Options...").clicked() {
                    self.show_options_modal = true;
                    ui.close();
                }
            });
            ui.menu_button("Help", |ui| {
                if ui
                    .add(egui::Button::new("Help Topics...").shortcut_text("F1"))
                    .clicked()
                {
                    self.show_help_modal = true;
                    ui.close();
                }
                if ui.button("Keyboard Shortcuts...").clicked() {
                    self.show_shortcuts_modal = true;
                    ui.close();
                }
                ui.separator();
                if ui.button("About MLoCraft...").clicked() {
                    self.show_about_modal = true;
                    ui.close();
                }
            });
        });
        ui.add_space(2.0);
    }
}
