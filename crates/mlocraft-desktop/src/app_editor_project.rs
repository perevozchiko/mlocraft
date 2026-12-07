use super::*;

impl DesktopApp {
    pub(super) fn render_editor_project(&mut self, ui: &mut egui::Ui, snapshot: &EditorSnapshot) {
        let id = snapshot.id;
        let kind = snapshot.kind;
        let today = snapshot.today;
        // =========================================================================
        // 3. PROJECT SECTION
        // =========================================================================
        if self.appearance.project && self.render_prop_section_header(ui, "sec_project", "Project")
        {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    let mut is_proj = kind == TaskKind::Project;
                    if ui.checkbox(&mut is_proj, "This is a project").changed() {
                        let next_k = if is_proj {
                            TaskKind::Project
                        } else {
                            TaskKind::Task
                        };
                        let _ = self.workspace.set_task_kind(id, next_k);
                        self.mark_dirty();
                    }

                    ui.add_enabled_ui(is_proj, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_sized([58.0, 20.0], egui::Label::new("Status"));
                            egui::ComboBox::from_id_salt(("proj_status_combo", id.0))
                                .width(130.0)
                                .selected_text(&self.project_status_label)
                                .show_ui(ui, |ui| {
                                    for st in
                                        ["Not Started", "In Progress", "Suspended", "Completed"]
                                    {
                                        if ui
                                            .selectable_label(self.project_status_label == st, st)
                                            .clicked()
                                        {
                                            self.project_status_label = st.to_owned();
                                            match st {
                                                "Completed" => self.set_completed(id, true),
                                                "Suspended" => {
                                                    let _ = self.workspace.set_status_at(
                                                        id,
                                                        TaskStatus::Canceled,
                                                        today,
                                                    );
                                                    self.mark_dirty();
                                                }
                                                _ => {
                                                    let _ = self.workspace.set_status_at(
                                                        id,
                                                        TaskStatus::Active,
                                                        today,
                                                    );
                                                    self.mark_dirty();
                                                }
                                            }
                                        }
                                    }
                                });
                        });

                        let pct = self
                            .workspace
                            .project_progress(id)
                            .ok()
                            .and_then(|p| p.percentage())
                            .unwrap_or(0.0)
                            .round() as u32;
                        ui.horizontal(|ui| {
                            ui.add_sized([110.0, 18.0], egui::Label::new("Complete"));
                            ui.label(format!("{pct}%"));
                        });

                        ui.label("Project Time Required:");
                        ui.horizontal(|ui| {
                            ui.add_sized([34.0, 20.0], egui::Label::new("Min"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.project_min_time)
                                    .desired_width(90.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([34.0, 20.0], egui::Label::new("Max"));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.project_max_time)
                                    .desired_width(90.0),
                            );
                        });
                    });
                });
        }
    }
}
