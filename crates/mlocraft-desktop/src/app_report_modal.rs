use super::*;

impl DesktopApp {
    pub(super) fn render_report_modal(&mut self, ctx: &egui::Context) {
        if !self.show_report_modal {
            return;
        }
        let mut open = self.show_report_modal;
        let mut close_modal = false;
        let mut do_print_browser = false;

        egui::Window::new("Print & Report")
            .open(&mut open)
            .resizable(true)
            .default_size([700.0, 560.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Title:");
                    ui.text_edit_singleline(&mut self.report_title);
                });

                ui.horizontal(|ui| {
                    ui.label("Format:");
                    egui::ComboBox::from_id_salt("report_format_combo")
                        .selected_text(match self.report_format {
                            ReportFormat::Html => "HTML (Print / PDF)",
                            ReportFormat::Markdown => "Markdown",
                            ReportFormat::Text => "Plain Text Outline",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.report_format,
                                ReportFormat::Html,
                                "HTML (Print / PDF)",
                            );
                            ui.selectable_value(
                                &mut self.report_format,
                                ReportFormat::Markdown,
                                "Markdown",
                            );
                            ui.selectable_value(
                                &mut self.report_format,
                                ReportFormat::Text,
                                "Plain Text Outline",
                            );
                        });

                    ui.separator();
                    ui.label("Scope:");
                    ui.radio_value(&mut self.report_scope_kind, 1, "Current View");
                    ui.radio_value(&mut self.report_scope_kind, 0, "All Tasks");
                    let has_branch = self.report_target_branch.is_some() || self.selected.is_some();
                    ui.add_enabled_ui(has_branch, |ui| {
                        ui.radio_value(&mut self.report_scope_kind, 2, "Selected Branch");
                    });
                });

                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut self.report_include_notes, "Notes");
                    ui.checkbox(&mut self.report_include_contexts, "Contexts");
                    ui.checkbox(&mut self.report_include_flags, "Flags");
                    ui.checkbox(&mut self.report_include_dates, "Dates");
                    ui.checkbox(&mut self.report_include_status, "Status");
                    ui.checkbox(&mut self.report_include_effort, "Effort");
                    ui.checkbox(&mut self.report_include_priority, "Priority Score");
                    ui.checkbox(&mut self.report_hide_private, "Hide Private");
                    ui.checkbox(&mut self.report_show_hierarchy, "Hierarchy Indent");
                });

                ui.horizontal(|ui| {
                    if ui.button("Generate / Refresh Preview").clicked() {
                        self.report_preview_text = self.build_report_content();
                    }
                    if !self.report_preview_text.is_empty() {
                        if ui.button("Copy to Clipboard").clicked() {
                            ui.ctx().copy_text(self.report_preview_text.clone());
                            self.notice = Some("Report copied to clipboard.".into());
                        }
                        if self.report_format == ReportFormat::Html
                            && ui.button("Open in Browser / Print").clicked()
                        {
                            do_print_browser = true;
                        }
                    }
                    if ui.button("Close").clicked() {
                        close_modal = true;
                    }
                });

                ui.separator();
                ui.label("Preview:");
                ui.add_sized(
                    [ui.available_width(), 320.0],
                    egui::TextEdit::multiline(&mut self.report_preview_text),
                );
            });

        if do_print_browser {
            let tmp = std::env::temp_dir().join("mlocraft_report.html");
            let content = if self.report_preview_text.starts_with("<!DOCTYPE") {
                self.report_preview_text.clone()
            } else {
                self.report_format = ReportFormat::Html;
                self.build_report_content()
            };
            if let Ok(()) = std::fs::write(&tmp, &content) {
                let url = format!("file://{}", tmp.to_string_lossy());
                ctx.open_url(egui::OpenUrl::new_tab(url));
                self.notice = Some(
                    "Opened HTML report in browser. Use Cmd/Ctrl+P to print or save as PDF.".into(),
                );
            }
        }

        if close_modal {
            open = false;
        }
        self.show_report_modal = open;
    }
}
