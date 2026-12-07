use super::*;

impl DesktopApp {
    pub(super) fn render_editor_general(&mut self, ui: &mut egui::Ui, snapshot: &EditorSnapshot) {
        let sunken_bg = snapshot.sunken_bg;
        let border_col = snapshot.border_col;
        let id = snapshot.id;
        let kind = snapshot.kind;
        let hide_in_actions = snapshot.hide_in_actions;
        let do_not_archive = snapshot.do_not_archive;
        let goal = snapshot.goal;
        let selected_contexts = snapshot.selected_contexts.clone();
        let project_mode = snapshot.project_mode;
        // =========================================================================
        // 1. GENERAL SECTION
        // =========================================================================
        if self.render_prop_section_header(ui, "sec_general", "General") {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    if self.appearance.contexts {
                        // Contexts row: `(contexts)` box + `[...]` button
                        let ctx_names: Vec<String> = selected_contexts
                            .iter()
                            .filter_map(|cid| self.workspace.contexts.get(cid))
                            .map(|c| format!("@{}", c.name))
                            .collect();
                        let ctx_display = if ctx_names.is_empty() {
                            "(contexts)".to_owned()
                        } else {
                            ctx_names.join("; ")
                        };

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let box_w = (ui.available_width() - 28.0).max(80.0);
                            let (c_rect, c_resp) = ui
                                .allocate_exact_size(egui::vec2(box_w, 21.0), egui::Sense::click());
                            ui.painter()
                                .rect_filled(c_rect, egui::CornerRadius::ZERO, sunken_bg);
                            ui.painter().rect_stroke(
                                c_rect,
                                egui::CornerRadius::ZERO,
                                egui::Stroke::new(1.0_f32, border_col),
                                egui::StrokeKind::Inside,
                            );
                            let c_fg = if ctx_names.is_empty() {
                                egui::Color32::from_rgb(135, 140, 146)
                            } else {
                                ui.visuals().text_color()
                            };
                            ui.painter().text(
                                egui::pos2(c_rect.left() + 6.0, c_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                &ctx_display,
                                egui::FontId::proportional(12.0),
                                c_fg,
                            );

                            let dots_resp = ui.add_sized([22.0, 21.0], egui::Button::new("..."));
                            let trigger = if c_resp.clicked() {
                                &c_resp
                            } else {
                                &dots_resp
                            };
                            egui::Popup::menu(trigger)
                                .id(ui.make_persistent_id(("ctx_popup", id.0)))
                                .width(205.0)
                                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                                .show(|ui| {
                                    ui.set_width(200.0);
                                    ui.set_max_width(200.0);
                                    ui.label(egui::RichText::new("Assign Contexts").strong());
                                    ui.separator();
                                    let all_contexts: Vec<_> =
                                        self.workspace.contexts.values().cloned().collect();
                                    for context in &all_contexts {
                                        let mut attached = selected_contexts.contains(&context.id);
                                        if ui
                                            .checkbox(&mut attached, format!("@{}", context.name))
                                            .changed()
                                        {
                                            let mut updated = selected_contexts.clone();
                                            if attached {
                                                updated.insert(context.id);
                                            } else {
                                                updated.remove(&context.id);
                                            }
                                            let _ = self.workspace.set_task_contexts(id, updated);
                                            self.mark_dirty();
                                        }
                                    }
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.new_context_name)
                                                .hint_text("+ New context")
                                                .desired_width(120.0),
                                        );
                                        if ui.small_button("Add").clicked()
                                            && !self.new_context_name.trim().is_empty()
                                        {
                                            let name = std::mem::take(&mut self.new_context_name);
                                            if let Ok(cid) = self.workspace.create_context(name) {
                                                let mut updated = selected_contexts.clone();
                                                updated.insert(cid);
                                                let _ =
                                                    self.workspace.set_task_contexts(id, updated);
                                                self.mark_dirty();
                                            }
                                        }
                                    });
                                });
                        });
                    }

                    if self.appearance.importance_urgency {
                        ui.add_space(4.0);
                        // Importance & Urgency sliders
                        ui.label(format!("Importance: {}", self.importance_draft));
                        let imp_slider = egui::Slider::new(&mut self.importance_draft, 0..=100)
                            .show_value(false);
                        if ui.add(imp_slider).changed() {
                            let effort = self.effort_draft.trim().parse::<u32>().ok();
                            if self
                                .workspace
                                .set_scoring(id, self.importance_draft, self.urgency_draft, effort)
                                .is_ok()
                            {
                                self.mark_dirty();
                            }
                        }

                        ui.add_space(2.0);
                        ui.label(format!("Urgency: {}", self.urgency_draft));
                        let urg_slider =
                            egui::Slider::new(&mut self.urgency_draft, 0..=100).show_value(false);
                        if ui.add(urg_slider).changed() {
                            let effort = self.effort_draft.trim().parse::<u32>().ok();
                            if self
                                .workspace
                                .set_scoring(id, self.importance_draft, self.urgency_draft, effort)
                                .is_ok()
                            {
                                self.mark_dirty();
                            }
                        }
                    }

                    ui.add_space(4.0);
                    // Checkboxes: Folder, Hide the branch in To-Do, Complete subtasks in order
                    let mut is_folder = kind == TaskKind::Folder;
                    if ui.checkbox(&mut is_folder, "Folder").changed() {
                        let target_kind = if is_folder {
                            TaskKind::Folder
                        } else {
                            TaskKind::Task
                        };
                        let _ = self.workspace.set_task_kind(id, target_kind);
                        self.mark_dirty();
                    }

                    let mut hide = hide_in_actions;
                    if ui.checkbox(&mut hide, "Hide the branch in To-Do").changed() {
                        let _ = self.workspace.set_hide_in_actions(id, hide);
                        self.mark_dirty();
                    }

                    let mut seq_order = project_mode == ProjectMode::Sequential;
                    if ui
                        .checkbox(&mut seq_order, "Complete subtasks in order")
                        .changed()
                    {
                        let mode = if seq_order {
                            ProjectMode::Sequential
                        } else {
                            ProjectMode::Parallel
                        };
                        let _ = self.workspace.set_project_mode(id, mode);
                        self.mark_dirty();
                    }

                    let mut dna = do_not_archive;
                    if ui
                        .checkbox(&mut dna, "Do not archive tasks in this branch")
                        .changed()
                    {
                        let _ = self.workspace.set_do_not_archive(id, dna);
                        self.mark_dirty();
                    }

                    if self.appearance.goals {
                        ui.add_space(4.0);
                        // Group box: `This task is a goal for`
                        egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0_f32, border_col))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.label("This task is a goal for");
                                let mut g = goal;
                                egui::Grid::new(("goal_grid", id.0))
                                    .num_columns(2)
                                    .spacing([32.0, 4.0])
                                    .show(ui, |ui| {
                                        if ui.radio_value(&mut g, GoalKind::None, "None").clicked()
                                        {
                                            let _ = self.workspace.set_goal(id, GoalKind::None);
                                            self.mark_dirty();
                                        }
                                        if ui
                                            .radio_value(&mut g, GoalKind::Month, "Month")
                                            .clicked()
                                        {
                                            let _ = self.workspace.set_goal(id, GoalKind::Month);
                                            self.mark_dirty();
                                        }
                                        ui.end_row();
                                        if ui.radio_value(&mut g, GoalKind::Week, "Week").clicked()
                                        {
                                            let _ = self.workspace.set_goal(id, GoalKind::Week);
                                            self.mark_dirty();
                                        }
                                        if ui.radio_value(&mut g, GoalKind::Year, "Year").clicked()
                                        {
                                            let _ = self.workspace.set_goal(id, GoalKind::Year);
                                            self.mark_dirty();
                                        }
                                        ui.end_row();
                                    });
                            });
                    }

                    ui.add_space(4.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.text_tag_draft)
                            .hint_text("(text tag)")
                            .desired_width(ui.available_width()),
                    );
                });
        }
    }
}
