use super::*;

impl DesktopApp {
    pub(super) fn render_editor_review(&mut self, ui: &mut egui::Ui, snapshot: &EditorSnapshot) {
        let sunken_bg = snapshot.sunken_bg;
        let id = snapshot.id;
        let today = snapshot.today;
        let review_date = snapshot.review_date;
        // =========================================================================
        // 4. REVIEW SECTION
        // =========================================================================
        if self.appearance.review && self.render_prop_section_header(ui, "sec_review", "Review") {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.add_sized([72.0, 20.0], egui::Label::new("Next Review"));
                        let mut has_rev = review_date.is_some();
                        if ui.checkbox(&mut has_rev, "").changed() {
                            let next_r = if has_rev { Some(today) } else { None };
                            let days = match self.review_every_unit.as_str() {
                                "years" => self.review_every_count * 365,
                                "months" => self.review_every_count * 30,
                                "weeks" => self.review_every_count * 7,
                                _ => self.review_every_count.max(1),
                            };
                            let _ =
                                self.workspace
                                    .set_review(id, next_r, next_r.map(|_| days.max(1)));
                            self.review_date_draft =
                                next_r.map_or_else(String::new, |d| d.to_string());
                            self.mark_dirty();
                        }
                        let rw = (ui.available_width() - 2.0).max(90.0);
                        if let Some(picked_rev) = self.render_date_picker_combo(
                            ui,
                            ("review_cal", id.0),
                            review_date,
                            today,
                            rw,
                        ) {
                            let days = match self.review_every_unit.as_str() {
                                "years" => self.review_every_count * 365,
                                "months" => self.review_every_count * 30,
                                "weeks" => self.review_every_count * 7,
                                _ => self.review_every_count.max(1),
                            };
                            let _ = self.workspace.set_review(
                                id,
                                picked_rev,
                                picked_rev.map(|_| days.max(1)),
                            );
                            self.review_date_draft =
                                picked_rev.map_or_else(String::new, |d| d.to_string());
                            self.mark_dirty();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.add_sized([78.0, 20.0], egui::Label::new("Review Every"));
                        let mut changed_rev = ui
                            .add_sized(
                                [36.0, 20.0],
                                egui::DragValue::new(&mut self.review_every_count).range(1..=365),
                            )
                            .changed();
                        egui::ComboBox::from_id_salt(("review_unit_combo", id.0))
                            .width((ui.available_width() - 4.0).max(80.0))
                            .selected_text(&self.review_every_unit)
                            .show_ui(ui, |ui| {
                                for unit in ["days", "weeks", "months", "years"] {
                                    if ui
                                        .selectable_label(self.review_every_unit == unit, unit)
                                        .clicked()
                                    {
                                        self.review_every_unit = unit.to_owned();
                                        changed_rev = true;
                                    }
                                }
                            });
                        if changed_rev {
                            let days = match self.review_every_unit.as_str() {
                                "years" => self.review_every_count * 365,
                                "months" => self.review_every_count * 30,
                                "weeks" => self.review_every_count * 7,
                                _ => self.review_every_count.max(1),
                            };
                            let r_date = review_date.or(Some(today));
                            let _ = self.workspace.set_review(id, r_date, Some(days.max(1)));
                            self.mark_dirty();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.add_sized([78.0, 20.0], egui::Label::new("Last Reviewed"));
                        let (lr_rect, _) = ui.allocate_exact_size(
                            egui::vec2((ui.available_width() - 2.0).max(80.0), 20.0),
                            egui::Sense::hover(),
                        );
                        ui.painter()
                            .rect_filled(lr_rect, egui::CornerRadius::ZERO, sunken_bg);
                    });

                    ui.horizontal(|ui| {
                        ui.add_space(82.0);
                        if ui
                            .add_sized(
                                [(ui.available_width() - 2.0).max(80.0), 22.0],
                                egui::Button::new("Mark Reviewed"),
                            )
                            .clicked()
                        {
                            if review_date.is_none() {
                                let days = match self.review_every_unit.as_str() {
                                    "years" => self.review_every_count * 365,
                                    "months" => self.review_every_count * 30,
                                    "weeks" => self.review_every_count * 7,
                                    _ => self.review_every_count.max(1),
                                };
                                let _ =
                                    self.workspace
                                        .set_review(id, Some(today), Some(days.max(1)));
                            }
                            let _ = self.workspace.mark_reviewed_at(id, today);
                            self.review_date_draft = self
                                .workspace
                                .tasks
                                .get(&id)
                                .and_then(|t| t.review_date)
                                .map_or_else(String::new, |d| d.to_string());
                            self.mark_dirty();
                        }
                    });
                });
        }
    }
}
