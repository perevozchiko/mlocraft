use super::*;

impl DesktopApp {
    pub(super) fn open_archive_dialog(&mut self) {
        self.show_archive_window = true;
        self.archive_error = None;
        self.archive_scope_branch = self.selected.is_some();
        if self.archive_completed_before_draft.is_empty() {
            self.archive_completed_before_draft = Local::now().date_naive().to_string();
        }
        if self.archive_file_path_draft.is_empty() {
            let parent = self.file_path.parent().unwrap_or(Path::new("."));
            let stem = self
                .file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("workspace");
            self.archive_file_path_draft = parent
                .join(format!("{stem}_archive.json"))
                .to_string_lossy()
                .to_string();
        }
    }

    pub(super) fn open_restore_archive_dialog(&mut self) {
        self.show_restore_archive_window = true;
        self.restore_error = None;
        self.restore_selected_root = None;
        if self.restore_archive_path_draft.is_empty() {
            let parent = self.file_path.parent().unwrap_or(Path::new("."));
            let stem = self
                .file_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("workspace");
            self.restore_archive_path_draft = parent
                .join(format!("{stem}_archive.json"))
                .to_string_lossy()
                .to_string();
        }
    }

    pub(super) fn render_archive_window(&mut self, ctx: &egui::Context) {
        if !self.show_archive_window {
            return;
        }
        let mut open = self.show_archive_window;
        let mut run_archive = false;
        egui::Window::new("Archive Completed Tasks")
            .open(&mut open)
            .resizable(true)
            .default_size([500.0, 380.0])
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Scope").strong());
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.archive_scope_branch, false, "Entire outline");
                    let sel_label = if let Some(sel) = self.selected {
                        let title = self
                            .workspace
                            .tasks
                            .get(&sel)
                            .map(|t| t.title.as_str())
                            .unwrap_or("task");
                        format!("Selected branch only (\"{title}\")")
                    } else {
                        "Selected branch only (no task selected)".into()
                    };
                    ui.add_enabled(
                        self.selected.is_some(),
                        egui::RadioButton::new(self.archive_scope_branch, sel_label),
                    );
                });

                ui.add_space(8.0);
                ui.label(egui::RichText::new("Filter").strong());
                ui.horizontal(|ui| {
                    ui.label("Clean out tasks completed on or before:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.archive_completed_before_draft)
                            .hint_text("YYYY-MM-DD")
                            .desired_width(100.0),
                    );
                    if ui.small_button("Today").clicked() {
                        self.archive_completed_before_draft = Local::now().date_naive().to_string();
                    }
                    if ui.small_button("Clear").clicked() {
                        self.archive_completed_before_draft.clear();
                    }
                });
                ui.checkbox(
                    &mut self.archive_require_all_subtasks,
                    "Clean out completed tasks only with all subtasks completed",
                );
                ui.checkbox(
                    &mut self.archive_include_do_not_archive,
                    "Include tasks with \"Do not archive branch\" checked",
                );

                ui.add_space(8.0);
                ui.label(egui::RichText::new("Action").strong());
                ui.radio_value(
                    &mut self.archive_action_mode,
                    ArchiveActionMode::MoveToArchive,
                    "Move to archive file (remove from workspace)",
                );
                ui.radio_value(
                    &mut self.archive_action_mode,
                    ArchiveActionMode::CopyToArchive,
                    "Copy to archive file (keep in workspace)",
                );
                ui.radio_value(
                    &mut self.archive_action_mode,
                    ArchiveActionMode::PurgePermanently,
                    "Permanently delete old tasks without archiving",
                );

                if self.archive_action_mode != ArchiveActionMode::PurgePermanently {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label("Archive file:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.archive_file_path_draft)
                                .desired_width(320.0),
                        );
                    });
                }

                if let Some(ref err) = self.archive_error {
                    ui.add_space(4.0);
                    ui.colored_label(egui::Color32::RED, err);
                }

                ui.add_space(12.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Archive Now").clicked() {
                        run_archive = true;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_archive_window = false;
                    }
                });
            });

        if run_archive {
            let cutoff = parse_optional_date(&self.archive_completed_before_draft);
            let cutoff_date = match cutoff {
                Ok(d) => d,
                Err(()) => {
                    self.archive_error =
                        Some("Invalid completed before date format (expected YYYY-MM-DD)".into());
                    return;
                }
            };
            let scope = match (self.archive_scope_branch, self.selected) {
                (true, Some(sel)) => ArchiveScope::Branch(sel),
                _ => ArchiveScope::EntireOutline,
            };
            let purge = self.archive_action_mode == ArchiveActionMode::PurgePermanently;
            let remove = self.archive_action_mode == ArchiveActionMode::MoveToArchive;

            let options = ArchiveOptions {
                scope,
                completed_before: cutoff_date,
                require_all_subtasks_completed: self.archive_require_all_subtasks,
                include_do_not_archive: self.archive_include_do_not_archive,
                remove_from_workspace: remove,
                purge_permanently: purge,
            };

            let archive_path = if purge {
                None
            } else {
                Some(PathBuf::from(self.archive_file_path_draft.trim()))
            };

            self.commit_undo_snapshot();
            match self.workspace.archive(archive_path.as_deref(), &options) {
                Ok(report) => {
                    if report.archived_task_count == 0 {
                        self.notice = Some("No tasks matched the archive criteria.".into());
                    } else {
                        if remove {
                            self.mark_dirty();
                            self.persist(true);
                            self.selected = None;
                        }
                        self.notice = Some(format!(
                            "Successfully archived {} task(s).",
                            report.archived_task_count
                        ));
                        open = false;
                    }
                    self.archive_error = None;
                }
                Err(err) => {
                    self.archive_error = Some(format!("Archiving failed: {err}"));
                }
            }
        }

        self.show_archive_window = open;
    }

    pub(super) fn render_restore_archive_window(&mut self, ctx: &egui::Context) {
        if !self.show_restore_archive_window {
            return;
        }
        let mut open = self.show_restore_archive_window;
        let mut do_restore = false;
        egui::Window::new("Restore from Archive")
            .open(&mut open)
            .resizable(true)
            .default_size([550.0, 420.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Archive file:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.restore_archive_path_draft)
                            .desired_width(340.0),
                    );
                });

                let path = PathBuf::from(self.restore_archive_path_draft.trim());
                let loaded = if path.exists() {
                    Workspace::load_json_or_backup(&path).ok().map(|(ws, _)| ws)
                } else {
                    None
                };

                ui.add_space(8.0);
                if let Some(archive_ws) = loaded {
                    ui.label(egui::RichText::new("Archived Branches:").strong());
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            for &root_id in &archive_ws.roots {
                                if let Some(task) = archive_ws.tasks.get(&root_id) {
                                    let is_selected = self.restore_selected_root == Some(root_id);
                                    let children_count = task.children.len();
                                    let label = format!(
                                        "{} ({} subtask{})",
                                        task.title,
                                        children_count,
                                        if children_count == 1 { "" } else { "s" }
                                    );
                                    if ui.selectable_label(is_selected, label).clicked() {
                                        self.restore_selected_root = Some(root_id);
                                    }
                                }
                            }
                        });

                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Destination").strong());
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.restore_into_selected, false, "As top-level item");
                        let sel_avail = self.selected.is_some();
                        let sel_title = if let Some(sel) = self.selected {
                            self.workspace
                                .tasks
                                .get(&sel)
                                .map(|t| t.title.as_str())
                                .unwrap_or("selected")
                        } else {
                            "none"
                        };
                        ui.add_enabled(
                            sel_avail,
                            egui::RadioButton::new(
                                self.restore_into_selected,
                                format!("Under selected item (\"{sel_title}\")"),
                            ),
                        );
                    });
                } else {
                    ui.weak("Specify an existing archive JSON file above to view its contents.");
                }

                if let Some(ref err) = self.restore_error {
                    ui.add_space(4.0);
                    ui.colored_label(egui::Color32::RED, err);
                }

                ui.add_space(12.0);
                ui.separator();
                ui.horizontal(|ui| {
                    let can_restore = self.restore_selected_root.is_some() && path.exists();
                    if ui
                        .add_enabled(can_restore, egui::Button::new("Restore Selected"))
                        .clicked()
                    {
                        do_restore = true;
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_restore_archive_window = false;
                    }
                });
            });

        if do_restore {
            if let Some(root_id) = self.restore_selected_root {
                let path = PathBuf::from(self.restore_archive_path_draft.trim());
                let target_parent = if self.restore_into_selected {
                    self.selected
                } else {
                    None
                };
                self.commit_undo_snapshot();
                match self
                    .workspace
                    .restore_from_archive(&path, &[root_id], target_parent)
                {
                    Ok(restored) => {
                        self.mark_dirty();
                        self.persist(true);
                        if let Some(&first) = restored.first() {
                            self.select(first);
                        }
                        self.notice = Some("Successfully restored branch from archive.".into());
                        open = false;
                        self.restore_error = None;
                    }
                    Err(err) => {
                        self.restore_error = Some(format!("Restore failed: {err}"));
                    }
                }
            }
        }

        self.show_restore_archive_window = open;
    }
}
