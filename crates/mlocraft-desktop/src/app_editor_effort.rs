use super::*;

impl DesktopApp {
    pub(super) fn render_editor_effort(&mut self, ui: &mut egui::Ui, snapshot: &EditorSnapshot) {
        let id = snapshot.id;
        // =========================================================================
        // 5. EFFORT SECTION
        // =========================================================================
        if self.appearance.effort && self.render_prop_section_header(ui, "sec_effort", "Effort") {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.label(format!("Effort: {}", self.effort_slider_val));
                    let eff_slider =
                        egui::Slider::new(&mut self.effort_slider_val, 0..=100).show_value(false);
                    if ui.add(eff_slider).changed() {
                        self.effort_draft = self.effort_slider_val.to_string();
                        if self
                            .workspace
                            .set_scoring(
                                id,
                                self.importance_draft,
                                self.urgency_draft,
                                Some(self.effort_slider_val),
                            )
                            .is_ok()
                        {
                            self.mark_dirty();
                        }
                    }

                    ui.horizontal(|ui| {
                        ui.add_sized([58.0, 20.0], egui::Label::new("Min time:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.effort_min_time)
                                .desired_width(90.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized([58.0, 20.0], egui::Label::new("Max time:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.effort_max_time)
                                .desired_width(90.0),
                        );
                    });
                });
        }
    }
}
