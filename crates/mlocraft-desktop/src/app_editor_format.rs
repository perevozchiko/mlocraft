use super::*;

impl DesktopApp {
    pub(super) fn render_editor_format(&mut self, ui: &mut egui::Ui, snapshot: &EditorSnapshot) {
        let id = snapshot.id;
        let current_flag = snapshot.current_flag;
        // =========================================================================
        // 7. FORMAT SECTION
        // =========================================================================
        if self.appearance.task_format
            && self.render_prop_section_header(ui, "sec_format", "Format")
        {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.checkbox(&mut self.custom_formatting, "Use custom formatting");
                    ui.add_enabled_ui(self.custom_formatting, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let _ = ui.small_button(egui::RichText::new("B").strong());
                            let _ = ui.small_button(egui::RichText::new("I").italics());
                            let _ = ui.small_button(egui::RichText::new("U").underline());
                            let _ = ui.small_button(egui::RichText::new("S").strikethrough());
                            let _ = ui.small_button(
                                egui::RichText::new("ab")
                                    .background_color(egui::Color32::from_rgb(234, 179, 8))
                                    .color(egui::Color32::BLACK),
                            );
                            let _ = ui.small_button(
                                egui::RichText::new("A")
                                    .color(egui::Color32::from_rgb(82, 162, 242)),
                            );
                        });
                    });

                    // Flag selector
                    ui.horizontal(|ui| {
                        ui.label("Flag:");
                        let current_flag_label = current_flag
                            .and_then(|fid| self.workspace.flags.get(&fid))
                            .map_or_else(|| "None".to_owned(), |f| f.name.clone());
                        egui::ComboBox::from_id_salt(("task_flag_select", id.0))
                            .selected_text(current_flag_label)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(current_flag.is_none(), "None")
                                    .clicked()
                                {
                                    let _ = self.workspace.set_task_flag(id, None);
                                    self.mark_dirty();
                                }
                                let flags: Vec<_> = self
                                    .workspace
                                    .flags
                                    .values()
                                    .filter(|f| !f.hide_in_selector || Some(f.id) == current_flag)
                                    .cloned()
                                    .collect();
                                for flag in flags {
                                    if ui
                                        .selectable_label(Some(flag.id) == current_flag, &flag.name)
                                        .clicked()
                                    {
                                        let _ = self.workspace.set_task_flag(id, Some(flag.id));
                                        self.mark_dirty();
                                    }
                                }
                            });
                    });

                    ui.checkbox(
                        &mut self.inherit_custom_formatting,
                        "Subtasks inherit custom formatting",
                    );
                });
        }
    }
}
