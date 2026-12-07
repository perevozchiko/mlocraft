use super::*;

impl DesktopApp {
    pub(super) fn render_file_modal(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.file_modal_mode else {
            return;
        };
        let (title, action_label) = match mode {
            FileModalMode::New => ("New Workspace", "Create"),
            FileModalMode::Open => ("Open Workspace", "Open"),
            FileModalMode::SaveAs => ("Save Workspace As", "Save"),
        };
        let mut open = true;
        let mut close_clicked = false;
        let mut confirm_path = None;

        egui::Window::new(title)
            .open(&mut open)
            .resizable(true)
            .default_size([600.0, 400.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Folder:");
                    ui.monospace(self.file_modal_dir.display().to_string());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(default_parent) = data_file_path().parent() {
                            if ui.small_button("App Data").clicked() {
                                self.file_modal_dir = default_parent.to_path_buf();
                            }
                        }
                        if let Some(home) = std::env::var_os("HOME") {
                            if ui.small_button("Home").clicked() {
                                self.file_modal_dir = PathBuf::from(home);
                            }
                        }
                        if let Some(parent) = self.file_modal_dir.parent().map(PathBuf::from) {
                            if ui.small_button("Up (..)").clicked() {
                                self.file_modal_dir = parent;
                            }
                        }
                    });
                });
                ui.separator();

                let mut dirs = Vec::new();
                let mut files = Vec::new();
                if let Ok(entries) = std::fs::read_dir(&self.file_modal_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned())
                        else {
                            continue;
                        };
                        if name.starts_with('.') {
                            continue;
                        }
                        if path.is_dir() {
                            dirs.push((name, path));
                        } else if name.ends_with(".json") && !name.ends_with(".profile.json") {
                            files.push(name);
                        }
                    }
                }
                dirs.sort_by(|a, b| a.0.cmp(&b.0));
                files.sort();

                egui::ScrollArea::vertical()
                    .id_salt("file_modal_browser")
                    .max_height(210.0)
                    .show(ui, |ui| {
                        let mut next_dir = None;
                        for (name, path) in &dirs {
                            if ui
                                .selectable_label(false, format!("[Dir] {name}/"))
                                .clicked()
                            {
                                next_dir = Some(path.clone());
                            }
                        }
                        if let Some(d) = next_dir {
                            self.file_modal_dir = d;
                        }
                        for name in &files {
                            let is_sel = self.file_modal_name == *name;
                            let resp = ui.selectable_label(is_sel, format!("[File] {name}"));
                            if resp.clicked() {
                                self.file_modal_name = name.clone();
                            }
                            if resp.double_clicked() && mode == FileModalMode::Open {
                                confirm_path = Some(self.file_modal_dir.join(name));
                            }
                        }
                        if dirs.is_empty() && files.is_empty() {
                            ui.weak("No .json workspace files in this folder.");
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    ui.label("File name:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.file_modal_name)
                            .desired_width(f32::INFINITY),
                    );
                });

                let normalized_name = {
                    let trimmed = self.file_modal_name.trim();
                    if trimmed.is_empty() {
                        String::new()
                    } else if trimmed.ends_with(".json") {
                        trimmed.to_owned()
                    } else {
                        format!("{trimmed}.json")
                    }
                };
                let target_path = if normalized_name.is_empty() {
                    None
                } else {
                    Some(self.file_modal_dir.join(&normalized_name))
                };

                if mode != FileModalMode::Open {
                    if let Some(ref p) = target_path {
                        if p.exists() && *p != self.file_path {
                            ui.checkbox(
                                &mut self.file_modal_overwrite,
                                "Overwrite existing workspace file",
                            );
                        }
                    }
                }

                ui.separator();
                ui.horizontal(|ui| {
                    let can_confirm = target_path.as_ref().is_some_and(|p| match mode {
                        FileModalMode::Open => p.exists(),
                        FileModalMode::New => !p.exists() || self.file_modal_overwrite,
                        FileModalMode::SaveAs => {
                            *p == self.file_path || !p.exists() || self.file_modal_overwrite
                        }
                    });
                    if ui
                        .add_enabled(can_confirm, egui::Button::new(action_label))
                        .clicked()
                    {
                        confirm_path = target_path;
                    }
                    if ui.button("Cancel").clicked() {
                        close_clicked = true;
                    }
                });
            });

        if let Some(path) = confirm_path {
            let overwrite = self.file_modal_overwrite;
            self.file_modal_mode = None;
            match mode {
                FileModalMode::New => self.create_new_workspace_file(path, overwrite),
                FileModalMode::Open => self.switch_workspace_file(path),
                FileModalMode::SaveAs => self.save_workspace_as_file(path, overwrite),
            }
        } else if !open || close_clicked {
            self.file_modal_mode = None;
        }
    }
}
