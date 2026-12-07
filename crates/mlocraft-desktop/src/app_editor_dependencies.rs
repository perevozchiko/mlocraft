use super::*;

impl DesktopApp {
    pub(super) fn render_editor_dependencies(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &EditorSnapshot,
    ) {
        let is_dark = snapshot.is_dark;
        let sunken_bg = snapshot.sunken_bg;
        let border_col = snapshot.border_col;
        let id = snapshot.id;
        let dependencies = snapshot.dependencies.clone();
        // =========================================================================
        // 6. DEPENDENCIES SECTION
        // =========================================================================
        if self.appearance.dependency
            && self.render_prop_section_header(ui, "sec_deps", "Dependencies")
        {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    let mut add_btn_resp = None;
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.weak("Help");
                        ui.weak("|");
                        let mode_lbl = match self.dependency_mode {
                            DependencyMode::All => "ALL",
                            DependencyMode::Any => "ANY",
                        };
                        if ui
                            .add(egui::Button::new(mode_lbl).frame(false))
                            .on_hover_text("Click to toggle ALL (AND) / ANY (OR)")
                            .clicked()
                        {
                            self.dependency_mode = match self.dependency_mode {
                                DependencyMode::All => DependencyMode::Any,
                                DependencyMode::Any => DependencyMode::All,
                            };
                            let _ = self.workspace.set_dependency_rule(
                                id,
                                DependencyRule {
                                    mode: self.dependency_mode,
                                    delay_days: self.dependency_delay_days,
                                },
                            );
                            self.mark_dirty();
                        }
                        ui.weak("|");
                        add_btn_resp = Some(ui.add(egui::Button::new("Add...").frame(false)));
                    });

                    // Table header + dark dependencies list box
                    egui::Frame::new()
                        .fill(sunken_bg)
                        .stroke(egui::Stroke::new(1.0_f32, border_col))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            let hdr_bg = if is_dark {
                                egui::Color32::from_rgb(52, 55, 58)
                            } else {
                                egui::Color32::from_rgb(225, 230, 236)
                            };
                            let (h_rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 19.0),
                                egui::Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(h_rect, egui::CornerRadius::ZERO, hdr_bg);
                            ui.painter().text(
                                egui::pos2(h_rect.left() + 6.0, h_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                "Task",
                                egui::FontId::proportional(11.5),
                                ui.visuals().text_color(),
                            );

                            egui::Frame::new()
                                .inner_margin(egui::Margin::same(6))
                                .show(ui, |ui| {
                                    ui.set_min_height(38.0);
                                    if dependencies.is_empty() {
                                        ui.weak("click to add dependencies...");
                                    } else {
                                        for dep in &dependencies {
                                            ui.horizontal(|ui| {
                                                ui.label(self.task_label(*dep));
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        if ui.small_button("×").clicked() {
                                                            let _ = self
                                                                .workspace
                                                                .remove_dependency(id, *dep);
                                                            self.mark_dirty();
                                                        }
                                                    },
                                                );
                                            });
                                        }
                                    }
                                });
                        });

                    if let Some(ref add_resp) = add_btn_resp {
                        egui::Popup::menu(add_resp)
                            .id(ui.make_persistent_id(("dep_add_popup", id.0)))
                            .width(225.0)
                            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                            .show(|ui| {
                                ui.set_width(220.0);
                                ui.set_max_width(220.0);
                                ui.label(egui::RichText::new("Add Prerequisite Task").strong());
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.dependency_search)
                                        .hint_text("Search task..."),
                                );
                                ui.separator();
                                let query = self.dependency_search.trim().to_lowercase();
                                let candidates: Vec<_> = self
                                    .workspace
                                    .tasks
                                    .values()
                                    .filter(|cand| {
                                        cand.id != id
                                            && cand.deleted_at.is_none()
                                            && !dependencies.contains(&cand.id)
                                            && (query.is_empty()
                                                || cand.title.to_lowercase().contains(&query)
                                                || cand.id.0.to_string().contains(&query))
                                    })
                                    .take(10)
                                    .map(|c| (c.id, c.title.clone()))
                                    .collect();
                                for (cid, ctitle) in candidates {
                                    if ui
                                        .selectable_label(false, format!("#{}: {ctitle}", cid.0))
                                        .clicked()
                                        && self.workspace.add_dependency(id, cid).is_ok()
                                    {
                                        self.mark_dirty();
                                        ui.close();
                                    }
                                }
                            });
                    }

                    ui.add_space(4.0);
                    let delay_presets = [
                        ("(none)", 0_u32),
                        ("30 min", 0),
                        ("1 hour", 0),
                        ("2 hours", 0),
                        ("4 hours", 0),
                        ("8 hours", 0),
                        ("12 hours", 0),
                        ("1 day", 1),
                        ("2 days", 2),
                        ("4 days", 4),
                        ("1 week", 7),
                        ("2 weeks", 14),
                        ("1 month", 30),
                        ("1 year", 365),
                    ];
                    let current_delay_lbl = match self.dependency_delay_days {
                        0 => "(none)".to_owned(),
                        1 => "1 day".to_owned(),
                        2 => "2 days".to_owned(),
                        4 => "4 days".to_owned(),
                        7 => "1 week".to_owned(),
                        14 => "2 weeks".to_owned(),
                        30 => "1 month".to_owned(),
                        365 => "1 year".to_owned(),
                        d => format!("{d} days"),
                    };
                    ui.horizontal(|ui| {
                        ui.add_sized([48.0, 20.0], egui::Label::new("Delay"));
                        egui::ComboBox::from_id_salt(("dep_delay_combo", id.0))
                            .width((ui.available_width() - 4.0).max(100.0))
                            .selected_text(current_delay_lbl)
                            .show_ui(ui, |ui| {
                                for (lbl, d_days) in delay_presets {
                                    if ui
                                        .selectable_label(
                                            self.dependency_delay_days == d_days
                                                && (d_days > 0 || lbl == "(none)"),
                                            lbl,
                                        )
                                        .clicked()
                                    {
                                        self.dependency_delay_days = d_days;
                                        let _ = self.workspace.set_dependency_rule(
                                            id,
                                            DependencyRule {
                                                mode: self.dependency_mode,
                                                delay_days: d_days,
                                            },
                                        );
                                        self.mark_dirty();
                                    }
                                }
                            });
                    });
                });
        }
    }
}
