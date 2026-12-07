use super::*;

impl DesktopApp {
    pub(super) fn open_manage_contexts(&mut self) {
        self.show_manage_contexts = true;
        if self
            .selected_modal_context
            .is_none_or(|id| !self.workspace.contexts.contains_key(&id))
        {
            self.selected_modal_context = self.workspace.contexts.keys().next().copied();
        }
        if let Some(id) = self.selected_modal_context {
            self.load_modal_context_drafts(id);
        }
    }

    pub(super) fn load_modal_context_drafts(&mut self, id: ContextId) {
        self.selected_modal_context = Some(id);
        if let Some(ctx) = self.workspace.contexts.get(&id) {
            self.modal_context_name_draft = ctx.name.clone();
            self.modal_context_notes_draft = ctx.notes.clone();
            self.modal_context_hours_draft = ctx.schedule_hours.clone();
        }
    }

    pub(super) fn open_manage_flags(&mut self) {
        self.show_manage_flags = true;
        if self
            .selected_modal_flag
            .is_none_or(|id| !self.workspace.flags.contains_key(&id))
        {
            self.selected_modal_flag = self.workspace.flags.keys().next().copied();
        }
        if let Some(id) = self.selected_modal_flag {
            self.load_modal_flag_drafts(id);
        }
    }

    pub(super) fn load_modal_flag_drafts(&mut self, id: FlagId) {
        self.selected_modal_flag = Some(id);
        if let Some(flag) = self.workspace.flags.get(&id) {
            self.modal_flag_name_draft = flag.name.clone();
        }
    }

    pub(super) fn render_modals(&mut self, ctx: &egui::Context) {
        self.render_manage_contexts_modal(ctx);
        self.render_manage_flags_modal(ctx);
        self.render_manage_views_modal(ctx);
        self.render_export_import_views_modal(ctx);
        self.render_setup_workspace_modal(ctx);
        self.render_options_modal(ctx);
        self.render_file_modal(ctx);
        self.render_archive_window(ctx);
        self.render_restore_archive_window(ctx);
        self.render_bookmarks_window(ctx);
        self.render_insert_task_link_window(ctx);
        self.render_reminders_window(ctx);
        self.render_reminder_alerts(ctx);
        self.render_report_modal(ctx);
        self.render_manage_dashboards_modal(ctx);
        self.render_new_dashboard_modal(ctx);
        self.render_triggers_modal(ctx);
        self.render_automation_toasts(ctx);
        self.render_auto_formatting_modal(ctx);
        self.render_rapid_task_entry_window(ctx);
        self.render_keyboard_shortcuts_window(ctx);
        self.render_sync_log_window(ctx);
        self.render_help_topics_window(ctx);
        self.render_about_modal(ctx);
    }

    pub(super) fn render_manage_contexts_modal(&mut self, ctx: &egui::Context) {
        if !self.show_manage_contexts {
            return;
        }
        let mut open = self.show_manage_contexts;
        let mut close_clicked = false;
        egui::Window::new("Manage Contexts")
            .open(&mut open)
            .resizable(true)
            .default_size([720.0, 460.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("New...").clicked() {
                        let base = "NewContext";
                        let mut name = base.to_owned();
                        let mut n = 1;
                        while self.workspace.contexts.values().any(|c| c.name == name) {
                            n += 1;
                            name = format!("{base}{n}");
                        }
                        if let Ok(cid) = self.workspace.create_context(name) {
                            self.load_modal_context_drafts(cid);
                            self.mark_dirty();
                        }
                    }
                    let has_sel = self
                        .selected_modal_context
                        .is_some_and(|id| self.workspace.contexts.contains_key(&id));
                    if ui
                        .add_enabled(
                            has_sel && !self.modal_context_name_draft.trim().is_empty(),
                            egui::Button::new("Rename"),
                        )
                        .clicked()
                    {
                        if let Some(cid) = self.selected_modal_context {
                            if self
                                .workspace
                                .rename_context(cid, self.modal_context_name_draft.trim())
                                .is_ok()
                            {
                                self.mark_dirty();
                            }
                        }
                    }
                    if ui
                        .add_enabled(has_sel, egui::Button::new("Delete"))
                        .clicked()
                    {
                        if let Some(cid) = self.selected_modal_context {
                            if self.workspace.remove_context(cid).is_ok() {
                                self.selected_modal_context =
                                    self.workspace.contexts.keys().next().copied();
                                if let Some(next_id) = self.selected_modal_context {
                                    self.load_modal_context_drafts(next_id);
                                }
                                self.mark_dirty();
                            }
                        }
                    }
                });
                ui.separator();

                ui.columns(2, |columns| {
                    columns[0].horizontal(|ui| {
                        ui.label(egui::RichText::new("Context").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("Tasks Assigned").strong());
                            ui.add_space(12.0);
                            ui.label(egui::RichText::new("Included by").strong());
                        });
                    });
                    columns[0].separator();
                    let contexts: Vec<_> = self.workspace.contexts.values().cloned().collect();
                    let mut select_cid = None;
                    egui::ScrollArea::vertical()
                        .id_salt("manage_contexts_list")
                        .max_height(330.0)
                        .show(&mut columns[0], |ui| {
                            if contexts.is_empty() {
                                ui.weak("No contexts yet. Click New... to create one.");
                            }
                            for c in &contexts {
                                let is_sel = self.selected_modal_context == Some(c.id);
                                let count = self.workspace.context_task_count(c.id);
                                let inc_by: Vec<_> = self
                                    .workspace
                                    .context_included_by(c.id)
                                    .into_iter()
                                    .filter_map(|id| self.workspace.contexts.get(&id))
                                    .map(|p| format!("@{}", p.name))
                                    .collect();
                                ui.horizontal(|ui| {
                                    if ui
                                        .selectable_label(is_sel, format!("@{}", c.name))
                                        .clicked()
                                    {
                                        select_cid = Some(c.id);
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(count.to_string());
                                            if !inc_by.is_empty() {
                                                ui.add_space(16.0);
                                                ui.weak(inc_by.join(", "));
                                            }
                                        },
                                    );
                                });
                            }
                        });
                    if let Some(cid) = select_cid {
                        self.load_modal_context_drafts(cid);
                    }

                    if let Some(cid) = self.selected_modal_context {
                        if let Some(current_ctx) = self.workspace.contexts.get(&cid).cloned() {
                            columns[1].horizontal(|ui| {
                                ui.label("Context:");
                                ui.label(
                                    egui::RichText::new(format!("@{}", current_ctx.name))
                                        .strong()
                                        .size(15.0),
                                );
                            });
                            columns[1].horizontal(|ui| {
                                ui.label("Name:");
                                if ui
                                    .text_edit_singleline(&mut self.modal_context_name_draft)
                                    .changed()
                                    && !self.modal_context_name_draft.trim().is_empty()
                                    && self
                                        .workspace
                                        .rename_context(cid, self.modal_context_name_draft.trim())
                                        .is_ok()
                                {
                                    self.mark_dirty();
                                }
                            });
                            columns[1].add_space(4.0);
                            columns[1].horizontal(|ui| {
                                ui.selectable_value(
                                    &mut self.context_modal_tab,
                                    ContextModalTab::Included,
                                    "Included Contexts",
                                );
                                ui.selectable_value(
                                    &mut self.context_modal_tab,
                                    ContextModalTab::Notes,
                                    "Notes",
                                );
                                ui.selectable_value(
                                    &mut self.context_modal_tab,
                                    ContextModalTab::Hours,
                                    "Hours",
                                );
                            });
                            columns[1].separator();

                            match self.context_modal_tab {
                                ContextModalTab::Included => {
                                    columns[1].label("Included contexts:");
                                    egui::ScrollArea::vertical()
                                        .id_salt("context_included_scroll")
                                        .max_height(240.0)
                                        .show(&mut columns[1], |ui| {
                                            for other in &contexts {
                                                if other.id == cid {
                                                    continue;
                                                }
                                                let mut included =
                                                    current_ctx.includes.contains(&other.id);
                                                if ui
                                                    .checkbox(
                                                        &mut included,
                                                        format!("@{}", other.name),
                                                    )
                                                    .changed()
                                                {
                                                    let res = if included {
                                                        self.workspace
                                                            .add_context_inclusion(cid, other.id)
                                                    } else {
                                                        self.workspace
                                                            .remove_context_inclusion(cid, other.id)
                                                    };
                                                    match res {
                                                        Ok(()) => self.mark_dirty(),
                                                        Err(err) => {
                                                            self.notice = Some(err.to_string())
                                                        }
                                                    }
                                                }
                                            }
                                        });
                                }
                                ContextModalTab::Notes => {
                                    if columns[1]
                                        .add(
                                            egui::TextEdit::multiline(
                                                &mut self.modal_context_notes_draft,
                                            )
                                            .desired_rows(8)
                                            .desired_width(f32::INFINITY)
                                            .hint_text("Context description or notes..."),
                                        )
                                        .changed()
                                        && self
                                            .workspace
                                            .set_context_notes(
                                                cid,
                                                self.modal_context_notes_draft.clone(),
                                            )
                                            .is_ok()
                                    {
                                        self.mark_dirty();
                                    }
                                }
                                ContextModalTab::Hours => {
                                    let mut closed = current_ctx.always_closed;
                                    if columns[1]
                                        .checkbox(
                                            &mut closed,
                                            "Context is currently closed (hide from Active Actions)",
                                        )
                                        .changed()
                                        && self
                                            .workspace
                                            .set_context_hours(
                                                cid,
                                                closed,
                                                self.modal_context_hours_draft.clone(),
                                            )
                                            .is_ok()
                                    {
                                        self.mark_dirty();
                                    }
                                    columns[1].add_space(6.0);
                                    columns[1].label("Open hours schedule (e.g. Mon-Fri 09:00-18:00):");
                                    if columns[1]
                                        .text_edit_singleline(&mut self.modal_context_hours_draft)
                                        .changed()
                                        && self
                                            .workspace
                                            .set_context_hours(
                                                cid,
                                                closed,
                                                self.modal_context_hours_draft.clone(),
                                            )
                                            .is_ok()
                                    {
                                        self.mark_dirty();
                                    }
                                }
                            }
                        }
                    } else {
                        columns[1].weak("Select a context on the left.");
                    }
                });

                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
            });
        if close_clicked {
            open = false;
        }
        self.show_manage_contexts = open;
    }

    pub(super) fn render_manage_flags_modal(&mut self, ctx: &egui::Context) {
        if !self.show_manage_flags {
            return;
        }
        let mut open = self.show_manage_flags;
        let mut close_clicked = false;
        egui::Window::new("Manage Flags")
            .open(&mut open)
            .resizable(true)
            .default_size([640.0, 420.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("New...").clicked() {
                        let base = "New Flag";
                        let mut name = base.to_owned();
                        let mut n = 1;
                        while self.workspace.flags.values().any(|f| f.name == name) {
                            n += 1;
                            name = format!("{base} {n}");
                        }
                        if let Ok(fid) = self.workspace.create_flag(name, FlagColor::Red) {
                            self.load_modal_flag_drafts(fid);
                            self.mark_dirty();
                        }
                    }
                    let has_sel = self
                        .selected_modal_flag
                        .is_some_and(|id| self.workspace.flags.contains_key(&id));
                    if ui
                        .add_enabled(
                            has_sel && !self.modal_flag_name_draft.trim().is_empty(),
                            egui::Button::new("Rename"),
                        )
                        .clicked()
                    {
                        if let Some(fid) = self.selected_modal_flag {
                            if self
                                .workspace
                                .rename_flag(fid, self.modal_flag_name_draft.trim())
                                .is_ok()
                            {
                                self.mark_dirty();
                            }
                        }
                    }
                    if ui
                        .add_enabled(has_sel, egui::Button::new("Delete"))
                        .clicked()
                    {
                        if let Some(fid) = self.selected_modal_flag {
                            if self.workspace.remove_flag(fid).is_ok() {
                                self.selected_modal_flag =
                                    self.workspace.flags.keys().next().copied();
                                if let Some(next_id) = self.selected_modal_flag {
                                    self.load_modal_flag_drafts(next_id);
                                }
                                self.mark_dirty();
                            }
                        }
                    }
                });
                ui.separator();

                ui.columns(2, |columns| {
                    columns[0].horizontal(|ui| {
                        ui.label(egui::RichText::new("Flag Name").strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new("Tasks Assigned").strong());
                        });
                    });
                    columns[0].separator();
                    let flags: Vec<_> = self.workspace.flags.values().cloned().collect();
                    let mut select_fid = None;
                    egui::ScrollArea::vertical()
                        .id_salt("manage_flags_list")
                        .max_height(280.0)
                        .show(&mut columns[0], |ui| {
                            for f in &flags {
                                let is_sel = self.selected_modal_flag == Some(f.id);
                                let count = self.workspace.flag_task_count(f.id);
                                ui.horizontal(|ui| {
                                    let (flag_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(14.0, 14.0),
                                        egui::Sense::hover(),
                                    );
                                    paint_flag_icon(
                                        ui.painter(),
                                        flag_rect,
                                        flag_color_rgb(f.color),
                                    );
                                    if ui.selectable_label(is_sel, &f.name).clicked() {
                                        select_fid = Some(f.id);
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(count.to_string());
                                        },
                                    );
                                });
                            }
                        });
                    if let Some(fid) = select_fid {
                        self.load_modal_flag_drafts(fid);
                    }

                    if let Some(fid) = self.selected_modal_flag {
                        if let Some(current_flag) = self.workspace.flags.get(&fid).cloned() {
                            columns[1].horizontal(|ui| {
                                ui.label("Flag:");
                                ui.label(
                                    egui::RichText::new(&current_flag.name).strong().size(15.0),
                                );
                            });
                            columns[1].separator();
                            columns[1].label(egui::RichText::new("Properties").strong());
                            columns[1].horizontal(|ui| {
                                ui.label("Name:");
                                if ui
                                    .text_edit_singleline(&mut self.modal_flag_name_draft)
                                    .changed()
                                    && !self.modal_flag_name_draft.trim().is_empty()
                                    && self
                                        .workspace
                                        .rename_flag(fid, self.modal_flag_name_draft.trim())
                                        .is_ok()
                                {
                                    self.mark_dirty();
                                }
                            });
                            columns[1].horizontal(|ui| {
                                ui.label("Color:");
                                for (color, label) in [
                                    (FlagColor::Red, "Red"),
                                    (FlagColor::Green, "Green"),
                                    (FlagColor::Blue, "Blue"),
                                    (FlagColor::Yellow, "Yellow"),
                                    (FlagColor::Orange, "Orange"),
                                    (FlagColor::Pink, "Pink"),
                                    (FlagColor::Purple, "Purple"),
                                ] {
                                    if ui
                                        .selectable_label(current_flag.color == color, label)
                                        .clicked()
                                        && current_flag.color != color
                                        && self
                                            .workspace
                                            .set_flag_properties(
                                                fid,
                                                color,
                                                current_flag.hide_in_selector,
                                            )
                                            .is_ok()
                                    {
                                        self.mark_dirty();
                                    }
                                }
                            });
                            let mut hide = current_flag.hide_in_selector;
                            if columns[1]
                                .checkbox(&mut hide, "Hide in flag selector")
                                .changed()
                                && self
                                    .workspace
                                    .set_flag_properties(fid, current_flag.color, hide)
                                    .is_ok()
                            {
                                self.mark_dirty();
                            }
                        }
                    }
                });

                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
            });
        if close_clicked {
            open = false;
        }
        self.show_manage_flags = open;
    }

    pub(super) fn render_manage_views_modal(&mut self, ctx: &egui::Context) {
        if !self.show_manage_views {
            return;
        }
        let mut open = self.show_manage_views;
        let mut close_clicked = false;
        egui::Window::new("Manage Views")
            .open(&mut open)
            .resizable(true)
            .default_size([580.0, 400.0])
            .show(ctx, |ui| {
                ui.columns(2, |columns| {
                    columns[0].label(egui::RichText::new("Views").strong());
                    columns[0].separator();
                    for (key, label) in [
                        ("inbox", "Inbox"),
                        ("starred", "Starred"),
                        ("outline", "All tasks"),
                        ("projects", "Projects"),
                        ("goals", "Goals"),
                        ("review", "Review"),
                        ("actions", "Active Actions"),
                        ("actions_by_context", "Active by Context"),
                        ("actions_by_project", "Active by Project"),
                        ("due_soon", "Due Next 7 days"),
                        ("missed_reminders", "Missed Reminders"),
                        ("completed_recently", "Completed Recently"),
                        ("modified_recently", "Modified Recently"),
                    ] {
                        let mut visible = !self.views_prefs.hidden_views.contains(key);
                        columns[0].horizontal(|ui| {
                            if ui
                                .selectable_label(self.selected_modal_view_key == key, label)
                                .clicked()
                            {
                                self.selected_modal_view_key = key.to_owned();
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .checkbox(&mut visible, "")
                                        .on_hover_text("Show/hide view in sidebar")
                                        .changed()
                                    {
                                        if visible {
                                            self.views_prefs.hidden_views.remove(key);
                                        } else {
                                            self.views_prefs.hidden_views.insert(key.to_owned());
                                        }
                                        self.profile_dirty = true;
                                    }
                                },
                            );
                        });
                    }

                    columns[1].label(egui::RichText::new("General").strong());
                    columns[1].separator();
                    if columns[1]
                        .checkbox(&mut self.views_prefs.show_counters, "Show Counters")
                        .changed()
                    {
                        self.profile_dirty = true;
                    }
                    columns[1].add_enabled_ui(self.views_prefs.show_counters, |ui| {
                        if ui
                            .checkbox(&mut self.views_prefs.hide_if_zero, "Hide if zero")
                            .changed()
                        {
                            self.profile_dirty = true;
                        }
                        if ui
                            .checkbox(&mut self.views_prefs.ignore_folders, "Ignore folders")
                            .changed()
                        {
                            self.profile_dirty = true;
                        }
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .button("Export Views...")
                        .on_hover_text("Export all saved views to portable JSON")
                        .clicked()
                    {
                        self.views_json_draft = self
                            .workspace
                            .export_saved_views_json(None)
                            .unwrap_or_default();
                        self.views_modal_is_import = false;
                        self.views_modal_error = None;
                        self.show_export_import_views_modal = true;
                    }
                    if ui
                        .button("Import Views...")
                        .on_hover_text("Import saved views from JSON")
                        .clicked()
                    {
                        self.views_json_draft.clear();
                        self.views_import_preview.clear();
                        self.views_modal_is_import = true;
                        self.views_modal_error = None;
                        self.show_export_import_views_modal = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Close").clicked() {
                            close_clicked = true;
                        }
                    });
                });
            });
        if close_clicked {
            open = false;
        }
        self.show_manage_views = open;
    }

    pub(super) fn render_export_import_views_modal(&mut self, ctx: &egui::Context) {
        if !self.show_export_import_views_modal {
            return;
        }
        let mut open = self.show_export_import_views_modal;
        let mut close_clicked = false;
        let title = if self.views_modal_is_import {
            "Import Saved Views"
        } else {
            "Export Saved Views"
        };
        egui::Window::new(title)
            .open(&mut open)
            .resizable(true)
            .default_size([560.0, 440.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(!self.views_modal_is_import, "Export Views")
                        .clicked()
                    {
                        self.views_modal_is_import = false;
                        self.views_json_draft = self
                            .workspace
                            .export_saved_views_json(None)
                            .unwrap_or_default();
                        self.views_modal_error = None;
                    }
                    if ui
                        .selectable_label(self.views_modal_is_import, "Import Views")
                        .clicked()
                    {
                        self.views_modal_is_import = true;
                        self.views_modal_error = None;
                    }
                });
                ui.separator();

                if !self.views_modal_is_import {
                    ui.label("Saved view definitions in portable JSON format:");
                    ui.horizontal(|ui| {
                        if ui.button("Copy to Clipboard").clicked() {
                            ui.ctx().copy_text(self.views_json_draft.clone());
                            self.notice = Some("Views JSON copied to clipboard.".into());
                        }
                    });
                    ui.add_sized(
                        [ui.available_width(), 300.0],
                        egui::TextEdit::multiline(&mut self.views_json_draft)
                            .font(egui::TextStyle::Monospace),
                    );
                } else {
                    ui.label("Paste saved views export JSON below:");
                    ui.add_sized(
                        [ui.available_width(), 160.0],
                        egui::TextEdit::multiline(&mut self.views_json_draft)
                            .font(egui::TextStyle::Monospace),
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Preview JSON").clicked() {
                            match Workspace::parse_saved_views_export_json(&self.views_json_draft) {
                                Ok(views) => {
                                    self.views_import_preview = views;
                                    self.views_modal_error = None;
                                }
                                Err(err) => {
                                    self.views_modal_error =
                                        Some(format!("Invalid export JSON: {err}"));
                                    self.views_import_preview.clear();
                                }
                            }
                        }
                        if !self.views_import_preview.is_empty() {
                            let count = self.views_import_preview.len();
                            if ui.button(format!("Import {count} View(s)")).clicked() {
                                match self
                                    .workspace
                                    .import_saved_views(self.views_import_preview.clone())
                                {
                                    Ok(imported) => {
                                        let num = imported.len();
                                        self.mark_dirty();
                                        self.notice = Some(format!("Imported {num} view(s)."));
                                        close_clicked = true;
                                    }
                                    Err(err) => {
                                        self.views_modal_error =
                                            Some(format!("Failed to import: {err}"));
                                    }
                                }
                            }
                        }
                    });
                    if let Some(ref err) = self.views_modal_error {
                        ui.colored_label(egui::Color32::from_rgb(220, 50, 50), err);
                    }
                    if !self.views_import_preview.is_empty() {
                        ui.separator();
                        ui.label(egui::RichText::new("Views to import:").strong());
                        egui::ScrollArea::vertical()
                            .max_height(120.0)
                            .show(ui, |ui| {
                                for v in &self.views_import_preview {
                                    let group_str = v.group.as_deref().unwrap_or("(none)");
                                    ui.label(format!(
                                        "• {} [Group: {}, Order: {}]",
                                        v.name, group_str, v.order
                                    ));
                                }
                            });
                    }
                }

                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
            });
        if close_clicked {
            open = false;
        }
        self.show_export_import_views_modal = open;
    }

    pub(super) fn render_setup_workspace_modal(&mut self, ctx: &egui::Context) {
        if !self.show_setup_workspace {
            return;
        }
        let mut open = self.show_setup_workspace;
        let mut close_clicked = false;
        egui::Window::new("Set up workspace")
            .open(&mut open)
            .resizable(false)
            .default_size([340.0, 140.0])
            .show(ctx, |ui| {
                ui.label("Tab name:");
                if ui
                    .text_edit_singleline(&mut self.workspace_tab_title_draft)
                    .changed()
                    && !self.workspace_tab_title_draft.trim().is_empty()
                {
                    self.tabs[self.active_tab].title =
                        self.workspace_tab_title_draft.trim().to_owned();
                    self.profile_dirty = true;
                }
                ui.add_space(4.0);
                if ui
                    .checkbox(
                        &mut self.workspace_tab_counter_draft,
                        "Show view counter on tab",
                    )
                    .changed()
                {
                    self.tabs[self.active_tab].show_counter = self.workspace_tab_counter_draft;
                    self.profile_dirty = true;
                }
                let mut pinned = self.tabs[self.active_tab].pinned;
                if ui.checkbox(&mut pinned, "Pin this tab").changed() {
                    self.set_tab_pinned(self.active_tab, pinned);
                }
                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
            });
        if close_clicked {
            open = false;
        }
        self.show_setup_workspace = open;
    }
}
