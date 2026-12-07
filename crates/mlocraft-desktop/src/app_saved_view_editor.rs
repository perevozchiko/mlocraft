use super::*;

impl DesktopApp {
    pub(super) fn saved_view_editor(&mut self, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();
        ui.add_enabled_ui(self.save_enabled, |ui| {
            ui.horizontal(|ui| {
                ui.label("Name");
                ui.text_edit_singleline(&mut self.saved_name);
            });
            ui.horizontal(|ui| {
                ui.label("Category / Group:");
                ui.text_edit_singleline(&mut self.saved_group_name);
                ui.label("Order:");
                ui.add(egui::DragValue::new(&mut self.saved_order));
                ui.label("Hotkey:");
                ui.text_edit_singleline(&mut self.saved_hotkey);
            });
            ui.horizontal(|ui| {
                ui.label("Text in title or notes");
                ui.text_edit_singleline(&mut self.saved_text);
            });
            ui.horizontal(|ui| {
                ui.label("Search in:");
                egui::ComboBox::from_id_salt("saved_text_scope")
                    .selected_text(match self.saved_text_scope {
                        TextScope::TitleAndNotes => "Title, Notes",
                        TextScope::Title => "Title",
                        TextScope::Notes => "Notes",
                        TextScope::Contexts => "Contexts",
                    })
                    .show_ui(ui, |ui| {
                        for (label, scope) in [
                            ("Title, Notes", TextScope::TitleAndNotes),
                            ("Title", TextScope::Title),
                            ("Notes", TextScope::Notes),
                            ("Contexts", TextScope::Contexts),
                        ] {
                            ui.selectable_value(&mut self.saved_text_scope, scope, label);
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Sort by:");
                let label = view_sort_label(self.saved_sort_by);
                egui::ComboBox::from_id_salt("saved_sort_by")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for sort in [
                            ViewSort::Default,
                            ViewSort::DueDate,
                            ViewSort::StartDate,
                            ViewSort::Priority,
                            ViewSort::Importance,
                            ViewSort::Urgency,
                            ViewSort::Caption,
                            ViewSort::Starred,
                            ViewSort::ReviewDate,
                            ViewSort::Created,
                            ViewSort::Modified,
                        ] {
                            ui.selectable_value(
                                &mut self.saved_sort_by,
                                sort,
                                view_sort_label(sort),
                            );
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Secondary sort:");
                let sec_label = match self.saved_secondary_sort_by {
                    Some(s) => view_sort_label(s),
                    None => "(none)",
                };
                egui::ComboBox::from_id_salt("saved_secondary_sort_by")
                    .selected_text(sec_label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.saved_secondary_sort_by, None, "(none)");
                        for sort in [
                            ViewSort::DueDate,
                            ViewSort::StartDate,
                            ViewSort::Priority,
                            ViewSort::Importance,
                            ViewSort::Urgency,
                            ViewSort::Caption,
                            ViewSort::Starred,
                            ViewSort::ReviewDate,
                            ViewSort::Created,
                            ViewSort::Modified,
                        ] {
                            ui.selectable_value(
                                &mut self.saved_secondary_sort_by,
                                Some(sort),
                                view_sort_label(sort),
                            );
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Group by:");
                egui::ComboBox::from_id_salt("saved_group_by")
                    .selected_text(view_group_label(self.saved_group_by))
                    .show_ui(ui, |ui| {
                        for group in [
                            ViewGroup::None,
                            ViewGroup::Context,
                            ViewGroup::Project,
                            ViewGroup::Folder,
                            ViewGroup::Flag,
                            ViewGroup::Goal,
                            ViewGroup::ProjectStatus,
                        ] {
                            ui.selectable_value(
                                &mut self.saved_group_by,
                                group,
                                view_group_label(group),
                            );
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Show hierarchy:");
                let label = match self.saved_hierarchy {
                    ViewHierarchy::Flat => "Flat list (No)",
                    ViewHierarchy::Tree => "Tree (Yes)",
                };
                egui::ComboBox::from_id_salt("saved_hierarchy")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.saved_hierarchy,
                            ViewHierarchy::Tree,
                            "Tree (Yes)",
                        );
                        ui.selectable_value(
                            &mut self.saved_hierarchy,
                            ViewHierarchy::Flat,
                            "Flat list (No)",
                        );
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Due from");
                let cur_from = parse_optional_date(&self.saved_due_from).ok().flatten();
                if let Some(picked) =
                    self.render_date_picker_combo(ui, "saved_due_from_cal", cur_from, today, 120.0)
                {
                    self.saved_due_from = picked.map_or_else(String::new, |d| d.to_string());
                }
                ui.label("to");
                let cur_to = parse_optional_date(&self.saved_due_to).ok().flatten();
                if let Some(picked) =
                    self.render_date_picker_combo(ui, "saved_due_to_cal", cur_to, today, 120.0)
                {
                    self.saved_due_to = picked.map_or_else(String::new, |d| d.to_string());
                }
            });
            ui.horizontal(|ui| {
                ui.label("Start from");
                let current = parse_optional_date(&self.saved_start_from).ok().flatten();
                if let Some(picked) =
                    self.render_date_picker_combo(ui, "saved_start_from_cal", current, today, 120.0)
                {
                    self.saved_start_from =
                        picked.map_or_else(String::new, |date| date.to_string());
                }
                ui.label("to");
                let current = parse_optional_date(&self.saved_start_to).ok().flatten();
                if let Some(picked) =
                    self.render_date_picker_combo(ui, "saved_start_to_cal", current, today, 120.0)
                {
                    self.saved_start_to = picked.map_or_else(String::new, |date| date.to_string());
                }
            });
            ui.checkbox(&mut self.saved_hide_undated, "Hide undated tasks");
            ui.horizontal(|ui| {
                ui.label("Show actions:");
                let label = match self.saved_action_mode {
                    None | Some(ActionQueryMode::All) => "All",
                    Some(ActionQueryMode::Active) => "Active",
                    Some(ActionQueryMode::Available) => "Available",
                    Some(ActionQueryMode::Next) => "Next Actions",
                    Some(ActionQueryMode::Completed) => "Completed",
                };
                egui::ComboBox::from_id_salt("saved_action_mode")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for (name, mode) in [
                            ("All", None),
                            ("Active", Some(ActionQueryMode::Active)),
                            ("Available", Some(ActionQueryMode::Available)),
                            ("Next Actions", Some(ActionQueryMode::Next)),
                            ("Completed", Some(ActionQueryMode::Completed)),
                        ] {
                            ui.selectable_value(&mut self.saved_action_mode, mode, name);
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Status:");
                let label = match self.saved_statuses.as_ref() {
                    None => "All statuses".to_owned(),
                    Some(statuses) if statuses.is_empty() => "No statuses".to_owned(),
                    Some(statuses) if statuses.len() == 1 => match statuses.iter().next() {
                        Some(TaskStatus::Active) => "Active".to_owned(),
                        Some(TaskStatus::Completed) => "Completed".to_owned(),
                        Some(TaskStatus::Canceled) => "Suspended".to_owned(),
                        None => unreachable!(),
                    },
                    Some(statuses) => format!("{} statuses", statuses.len()),
                };
                egui::ComboBox::from_id_salt("saved_statuses")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(self.saved_statuses.is_none(), "All statuses")
                            .clicked()
                        {
                            self.saved_statuses = None;
                        }
                        for (status, name) in [
                            (TaskStatus::Active, "Active"),
                            (TaskStatus::Completed, "Completed"),
                            (TaskStatus::Canceled, "Suspended"),
                        ] {
                            let selected = self
                                .saved_statuses
                                .as_ref()
                                .is_some_and(|statuses| statuses.contains(&status));
                            if ui.selectable_label(selected, name).clicked() {
                                let statuses =
                                    self.saved_statuses.get_or_insert_with(BTreeSet::new);
                                if !statuses.insert(status) {
                                    statuses.remove(&status);
                                }
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Goal:");
                let label = match self.saved_goal {
                    None => "Any",
                    Some(GoalKind::None) => "No goal",
                    Some(GoalKind::Week) => "This week",
                    Some(GoalKind::Month) => "This month",
                    Some(GoalKind::Year) => "This year",
                };
                egui::ComboBox::from_id_salt("saved_goal")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for (label, goal) in [
                            ("Any", None),
                            ("No goal", Some(GoalKind::None)),
                            ("This week", Some(GoalKind::Week)),
                            ("This month", Some(GoalKind::Month)),
                            ("This year", Some(GoalKind::Year)),
                        ] {
                            ui.selectable_value(&mut self.saved_goal, goal, label);
                        }
                    });
                ui.label("Starred:");
                let label = match self.saved_starred {
                    None => "Any",
                    Some(true) => "Yes",
                    Some(false) => "No",
                };
                egui::ComboBox::from_id_salt("saved_starred")
                    .selected_text(label)
                    .show_ui(ui, |ui| {
                        for (label, starred) in
                            [("Any", None), ("Yes", Some(true)), ("No", Some(false))]
                        {
                            ui.selectable_value(&mut self.saved_starred, starred, label);
                        }
                    });
            });
            ui.checkbox(&mut self.saved_include_projects, "Include projects");
            ui.checkbox(&mut self.saved_include_folders, "Include folders");
            ui.horizontal(|ui| {
                ui.label("Context mode:");
                ui.radio_value(
                    &mut self.saved_context_mode,
                    ContextFilterMode::All,
                    "All (AND)",
                );
                ui.radio_value(
                    &mut self.saved_context_mode,
                    ContextFilterMode::Any,
                    "Any (OR)",
                );
            });
            ui.label("Contexts");
            ui.checkbox(&mut self.saved_context_none, "No context");
            ui.checkbox(
                &mut self.saved_include_closed_contexts,
                "Include closed contexts",
            );
            let contexts: Vec<_> = self
                .workspace
                .contexts
                .values()
                .map(|context| (context.id, context.name.clone()))
                .collect();
            if contexts.is_empty() {
                ui.weak("No contexts yet.");
            }
            ui.horizontal_wrapped(|ui| {
                for (id, name) in contexts {
                    let mut included = self.saved_contexts.contains(&id);
                    if ui.checkbox(&mut included, name).changed() {
                        if included {
                            self.saved_contexts.insert(id);
                        } else {
                            self.saved_contexts.remove(&id);
                        }
                    }
                }
            });
            ui.label("Flags");
            if ui.checkbox(&mut self.saved_flag_none, "No flag").changed() && self.saved_flag_none {
                self.saved_flags.clear();
            }
            let flags: Vec<_> = self
                .workspace
                .flags
                .values()
                .map(|flag| (flag.id, flag.name.clone()))
                .collect();
            ui.horizontal_wrapped(|ui| {
                for (id, name) in flags {
                    let mut included = self.saved_flags.contains(&id);
                    if ui.checkbox(&mut included, name).changed() {
                        if included {
                            self.saved_flag_none = false;
                            self.saved_flags.insert(id);
                        } else {
                            self.saved_flags.remove(&id);
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Save view").clicked() {
                    self.save_view();
                }
                if let View::Saved(id) = self.view {
                    if ui.button("Duplicate view").clicked() {
                        self.duplicate_view(id);
                    }
                    if ui.button("Export this view...").clicked() {
                        if let Ok(json) = self.workspace.export_saved_views_json(Some(&[id])) {
                            self.views_json_draft = json;
                            self.views_modal_is_import = false;
                            self.views_modal_error = None;
                            self.show_export_import_views_modal = true;
                        }
                    }
                    if ui.button("Delete view").clicked() {
                        match self.workspace.remove_saved_view(id) {
                            Ok(()) => {
                                self.set_view(View::Outline);
                                self.mark_dirty();
                            }
                            Err(error) => {
                                self.notice = Some(format!("Could not delete view: {error}"))
                            }
                        }
                    }
                }
            });
        });
    }
}
