use super::*;

impl DesktopApp {
    pub(super) fn render_export_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("Export & Reports");
        ui.label("Export workspace tasks or formatted reports in open formats (HTML Print/PDF, Markdown, Plain Text, CSV, JSON):");
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            ui.label("Report Title:");
            ui.text_edit_singleline(&mut self.report_title);
        });

        ui.horizontal(|ui| {
            ui.label("Scope:");
            ui.radio_value(&mut self.report_scope_kind, 0, "All Tasks (Outline)");
            ui.radio_value(&mut self.report_scope_kind, 1, "Current View Tasks");
            let branch_enabled = self.selected.is_some() || self.report_target_branch.is_some();
            ui.add_enabled_ui(branch_enabled, |ui| {
                let label = if let Some(bid) = self.report_target_branch.or(self.selected) {
                    if let Some(t) = self.workspace.tasks.get(&bid) {
                        format!("Selected Branch ({})", t.title)
                    } else {
                        "Selected Branch".into()
                    }
                } else {
                    "Selected Branch (None selected)".into()
                };
                ui.radio_value(&mut self.report_scope_kind, 2, label);
            });
        });

        ui.horizontal_wrapped(|ui| {
            ui.label("Include Fields:");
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

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Generate HTML Report").clicked() {
                self.report_format = ReportFormat::Html;
                self.export_text = self.build_report_content();
            }
            if ui.button("Generate Markdown Report").clicked() {
                self.report_format = ReportFormat::Markdown;
                self.export_text = self.build_report_content();
            }
            if ui.button("Generate Plain Text Report").clicked() {
                self.report_format = ReportFormat::Text;
                self.export_text = self.build_report_content();
            }
            if ui.button("Generate CSV").clicked() {
                self.export_text = self.workspace.export_csv();
            }
            if ui.button("Generate JSON").clicked() {
                self.export_text =
                    serde_json::to_string_pretty(&self.workspace).unwrap_or_default();
            }
        });

        ui.add_space(6.0);
        let mut do_browser_open = false;
        ui.horizontal(|ui| {
            if !self.export_text.is_empty() {
                if ui.button("Copy to Clipboard").clicked() {
                    ui.ctx().copy_text(self.export_text.clone());
                    self.notice = Some("Export text copied to clipboard.".into());
                }
                if self.report_format == ReportFormat::Html
                    && self.export_text.starts_with("<!DOCTYPE")
                    && ui.button("Open in Browser / Print (Cmd/Ctrl+P)").clicked()
                {
                    do_browser_open = true;
                }
            }
        });

        if do_browser_open {
            let tmp = std::env::temp_dir().join("mlocraft_report.html");
            if let Ok(()) = std::fs::write(&tmp, &self.export_text) {
                let url = format!("file://{}", tmp.to_string_lossy());
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                self.notice = Some(
                    "Opened HTML report in browser. Use Cmd/Ctrl+P to print or save as PDF.".into(),
                );
            }
        }

        ui.horizontal(|ui| {
            ui.label("Save to file:");
            ui.text_edit_singleline(&mut self.report_save_path);
            if !self.export_text.is_empty()
                && !self.report_save_path.trim().is_empty()
                && ui.button("Save").clicked()
            {
                let path = PathBuf::from(self.report_save_path.trim());
                match std::fs::write(&path, &self.export_text) {
                    Ok(()) => {
                        self.notice = Some(format!("Saved report to {}", path.display()));
                    }
                    Err(e) => {
                        self.notice = Some(format!("Failed to save report: {e}"));
                    }
                }
            }
        });

        if !self.export_text.is_empty() {
            ui.add_space(6.0);
            ui.add_sized(
                [ui.available_width(), 400.0],
                egui::TextEdit::multiline(&mut self.export_text),
            );
        }
    }
}
