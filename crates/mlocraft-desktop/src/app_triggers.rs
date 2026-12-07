use super::*;

impl DesktopApp {
    pub(super) fn render_triggers_modal(&mut self, ctx: &egui::Context) {
        if !self.show_triggers_modal {
            return;
        }
        let mut open = self.show_triggers_modal;
        let mut to_delete = None;

        egui::Window::new("Triggers & Actions (Automation)")
            .open(&mut open)
            .resizable(true)
            .default_size([720.0, 520.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Automation Rules");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ Add Rule...").clicked() {
                            let new_id = AutomationRuleId(
                                self.workspace
                                    .automations
                                    .keys()
                                    .map(|k| k.0)
                                    .max()
                                    .unwrap_or(0)
                                    + 1,
                            );
                            self.editing_automation_rule = Some(AutomationRule {
                                id: new_id,
                                uuid: Uuid::new_v4(),
                                name: format!(
                                    "New Rule {}",
                                    self.workspace.automations.len() + 1
                                ),
                                enabled: true,
                                event: AutomationEvent::TaskCompleted,
                                condition: AutomationCondition::default(),
                                actions: vec![AutomationAction::ShowNotification {
                                    message: "Task completed: '{title}'".to_string(),
                                }],
                            });
                        }
                    });
                });
                ui.label("Automatically react to task events (completion, review, creation) with actions like notifications, sounds, flags, contexts, or commands.");
                ui.separator();

                if let Some(ref feedback) = self.test_automation_feedback {
                    ui.colored_label(egui::Color32::from_rgb(59, 130, 246), feedback);
                    ui.separator();
                }

                // If editing a rule
                if let Some(mut rule) = self.editing_automation_rule.take() {
                    egui::Frame::group(ui.style())
                        .inner_margin(8.0)
                        .show(ui, |ui| {
                            ui.heading("Rule Editor");
                            ui.horizontal(|ui| {
                                ui.label("Rule Name:");
                                ui.text_edit_singleline(&mut rule.name);
                                ui.checkbox(&mut rule.enabled, "Enabled");
                            });

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("When Triggered:");
                                egui::ComboBox::from_id_salt("rule_event_combo")
                                    .selected_text(rule.event.to_string())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut rule.event,
                                            AutomationEvent::TaskCompleted,
                                            "Task Completed",
                                        );
                                        ui.selectable_value(
                                            &mut rule.event,
                                            AutomationEvent::ProjectCompleted,
                                            "Project Completed",
                                        );
                                        ui.selectable_value(
                                            &mut rule.event,
                                            AutomationEvent::TaskCreated,
                                            "Task Created",
                                        );
                                        ui.selectable_value(
                                            &mut rule.event,
                                            AutomationEvent::TaskReviewed,
                                            "Task Reviewed",
                                        );
                                    });
                            });

                            ui.separator();
                            ui.label(egui::RichText::new("Conditions (Optional):").strong());
                            ui.horizontal_wrapped(|ui| {
                                let mut is_proj_bool = rule.condition.is_project.unwrap_or(false);
                                let mut filter_proj = rule.condition.is_project.is_some();
                                if ui.checkbox(&mut filter_proj, "Project filter").changed() {
                                    rule.condition.is_project =
                                        if filter_proj { Some(false) } else { None };
                                }
                                if filter_proj {
                                    ui.checkbox(&mut is_proj_bool, "Must be a Project");
                                    rule.condition.is_project = Some(is_proj_bool);
                                }

                                ui.separator();
                                ui.label("Context:");
                                let mut cur_ctx = rule.condition.has_context;
                                egui::ComboBox::from_id_salt("rule_cond_ctx")
                                    .selected_text(
                                        cur_ctx
                                            .and_then(|cid| self.workspace.contexts.get(&cid))
                                            .map_or("(Any)", |c| &c.name),
                                    )
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut cur_ctx, None, "(Any)");
                                        for (cid, c) in &self.workspace.contexts {
                                            ui.selectable_value(
                                                &mut cur_ctx,
                                                Some(*cid),
                                                format!("@{}", c.name),
                                            );
                                        }
                                    });
                                rule.condition.has_context = cur_ctx;

                                ui.separator();
                                ui.label("Flag:");
                                let mut cur_flg = rule.condition.has_flag;
                                egui::ComboBox::from_id_salt("rule_cond_flg")
                                    .selected_text(
                                        cur_flg
                                            .and_then(|fid| self.workspace.flags.get(&fid))
                                            .map_or("(Any)", |f| &f.name),
                                    )
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut cur_flg, None, "(Any)");
                                        for (fid, f) in &self.workspace.flags {
                                            ui.selectable_value(
                                                &mut cur_flg,
                                                Some(*fid),
                                                &f.name,
                                            );
                                        }
                                    });
                                rule.condition.has_flag = cur_flg;
                            });

                            ui.horizontal(|ui| {
                                ui.label("Title contains:");
                                let mut text =
                                    rule.condition.title_contains.clone().unwrap_or_default();
                                if ui.text_edit_singleline(&mut text).changed() {
                                    rule.condition.title_contains =
                                        if text.trim().is_empty() { None } else { Some(text) };
                                }
                            });

                            ui.separator();
                            ui.label(egui::RichText::new("Actions:").strong());

                            let mut remove_action_idx = None;
                            for (idx, action) in rule.actions.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    match action {
                                        AutomationAction::ShowNotification { message } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(59, 130, 246),
                                                "💬 Notification:",
                                            );
                                            ui.text_edit_singleline(message);
                                        }
                                        AutomationAction::PlaySound { sound_name } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(234, 179, 8),
                                                "🔔 Sound:",
                                            );
                                            egui::ComboBox::from_id_salt(format!(
                                                "sound_combo_{idx}"
                                            ))
                                            .selected_text(sound_name.as_str())
                                            .show_ui(ui, |ui| {
                                                for s in ["Fanfare", "Chime", "Bell", "Alert"] {
                                                    ui.selectable_value(
                                                        sound_name,
                                                        s.to_string(),
                                                        s,
                                                    );
                                                }
                                            });
                                        }
                                        AutomationAction::OpenUrl { url } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(16, 185, 129),
                                                "🌐 URL:",
                                            );
                                            ui.text_edit_singleline(url);
                                        }
                                        AutomationAction::ExecuteCommand { command } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(168, 85, 247),
                                                "⚙ Command:",
                                            );
                                            ui.text_edit_singleline(command);
                                        }
                                        AutomationAction::SetFlag { flag } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(239, 68, 68),
                                                "🚩 Set Flag:",
                                            );
                                            let mut cur = *flag;
                                            egui::ComboBox::from_id_salt(format!(
                                                "action_flag_{idx}"
                                            ))
                                            .selected_text(
                                                cur.and_then(|fid| {
                                                    self.workspace.flags.get(&fid)
                                                })
                                                .map_or("(Clear Flag)", |f| &f.name),
                                            )
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(&mut cur, None, "(Clear Flag)");
                                                for (fid, f) in &self.workspace.flags {
                                                    ui.selectable_value(
                                                        &mut cur,
                                                        Some(*fid),
                                                        &f.name,
                                                    );
                                                }
                                            });
                                            *flag = cur;
                                        }
                                        AutomationAction::AddContext { context } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(59, 130, 246),
                                                "@+ Add Context:",
                                            );
                                            let mut cur = *context;
                                            egui::ComboBox::from_id_salt(format!(
                                                "action_ctx_{idx}"
                                            ))
                                            .selected_text(
                                                self.workspace
                                                    .contexts
                                                    .get(&cur)
                                                    .map_or("", |c| &c.name),
                                            )
                                            .show_ui(ui, |ui| {
                                                for (cid, c) in &self.workspace.contexts {
                                                    ui.selectable_value(
                                                        &mut cur,
                                                        *cid,
                                                        format!("@{}", c.name),
                                                    );
                                                }
                                            });
                                            *context = cur;
                                        }
                                        AutomationAction::RemoveContext { context } => {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(239, 68, 68),
                                                "@- Remove Context:",
                                            );
                                            let mut cur = *context;
                                            egui::ComboBox::from_id_salt(format!(
                                                "action_rmctx_{idx}"
                                            ))
                                            .selected_text(
                                                self.workspace
                                                    .contexts
                                                    .get(&cur)
                                                    .map_or("", |c| &c.name),
                                            )
                                            .show_ui(ui, |ui| {
                                                for (cid, c) in &self.workspace.contexts {
                                                    ui.selectable_value(
                                                        &mut cur,
                                                        *cid,
                                                        format!("@{}", c.name),
                                                    );
                                                }
                                            });
                                            *context = cur;
                                        }
                                        AutomationAction::SetStarred { starred } => {
                                            ui.checkbox(starred, "Star task");
                                        }
                                    }

                                    if ui.button("❌").clicked() {
                                        remove_action_idx = Some(idx);
                                    }
                                });
                            }

                            if let Some(idx) = remove_action_idx {
                                rule.actions.remove(idx);
                            }

                            ui.horizontal(|ui| {
                                if ui.button("+ Add Notification").clicked() {
                                    rule.actions.push(AutomationAction::ShowNotification {
                                        message: "Target reached: '{title}'".to_string(),
                                    });
                                }
                                if ui.button("+ Add Sound").clicked() {
                                    rule.actions.push(AutomationAction::PlaySound {
                                        sound_name: "Chime".to_string(),
                                    });
                                }
                                if ui.button("+ Add Set Flag").clicked() {
                                    rule.actions.push(AutomationAction::SetFlag { flag: None });
                                }
                            });

                            ui.separator();
                            ui.horizontal(|ui| {
                                if ui.button("💾 Save Rule").clicked() {
                                    let _ = self.workspace.update_automation_rule(rule.clone());
                                    if !self.workspace.automations.contains_key(&rule.id) {
                                        let _ = self.workspace.add_automation_rule(
                                            &rule.name,
                                            rule.event,
                                            rule.condition.clone(),
                                            rule.actions.clone(),
                                        );
                                    }
                                    self.mark_dirty();
                                } else {
                                    self.editing_automation_rule = Some(rule);
                                }
                                if ui.button("Cancel").clicked() {
                                    self.editing_automation_rule = None;
                                }
                            });
                        });
                    ui.separator();
                }

                // Table of rules
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let rules: Vec<AutomationRule> =
                        self.workspace.automations.values().cloned().collect();
                    for mut rule in rules {
                        egui::Frame::group(ui.style())
                            .inner_margin(6.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if ui.checkbox(&mut rule.enabled, "").changed() {
                                        let _ = self.workspace.update_automation_rule(rule.clone());
                                        self.mark_dirty();
                                    }
                                    ui.label(egui::RichText::new(&rule.name).strong().size(14.0));
                                    ui.colored_label(
                                        egui::Color32::from_rgb(148, 163, 184),
                                        format!("(On {})", rule.event),
                                    );

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui.button("Delete").clicked() {
                                                to_delete = Some(rule.id);
                                            }
                                            if ui.button("Edit").clicked() {
                                                self.editing_automation_rule = Some(rule.clone());
                                            }
                                            if let Some(sel_id) = self.selected {
                                                if ui.button("Test Rule").clicked() {
                                                    let actions = self
                                                        .workspace
                                                        .trigger_automation(rule.event, sel_id);
                                                    self.dispatch_executed_actions(&actions);
                                                    self.test_automation_feedback = Some(format!(
                                                        "Tested rule '{}' on selected task: {} actions executed.",
                                                        rule.name,
                                                        actions.len()
                                                    ));
                                                }
                                            }
                                        },
                                    );
                                });

                                ui.horizontal(|ui| {
                                    ui.label("Actions:");
                                    for a in &rule.actions {
                                        match a {
                                            AutomationAction::ShowNotification { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(59, 130, 246),
                                                    "[Notification]",
                                                );
                                            }
                                            AutomationAction::PlaySound { sound_name } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(234, 179, 8),
                                                    format!("[Sound: {sound_name}]"),
                                                );
                                            }
                                            AutomationAction::OpenUrl { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(16, 185, 129),
                                                    "[Open URL]",
                                                );
                                            }
                                            AutomationAction::ExecuteCommand { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(168, 85, 247),
                                                    "[Command]",
                                                );
                                            }
                                            AutomationAction::SetFlag { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(239, 68, 68),
                                                    "[Set Flag]",
                                                );
                                            }
                                            AutomationAction::AddContext { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(59, 130, 246),
                                                    "[Add Context]",
                                                );
                                            }
                                            AutomationAction::RemoveContext { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(239, 68, 68),
                                                    "[Remove Context]",
                                                );
                                            }
                                            AutomationAction::SetStarred { .. } => {
                                                ui.colored_label(
                                                    egui::Color32::from_rgb(234, 179, 8),
                                                    "[Star]",
                                                );
                                            }
                                        }
                                    }
                                });
                            });
                        ui.add_space(4.0);
                    }
                });
            });

        if let Some(id) = to_delete {
            let _ = self.workspace.remove_automation_rule(id);
            self.mark_dirty();
        }

        self.show_triggers_modal = open;
    }

    pub(super) fn render_automation_toasts(&mut self, ctx: &egui::Context) {
        if self.notification_toasts.is_empty() {
            return;
        }
        let now = Instant::now();
        self.notification_toasts
            .retain(|(_, created_at)| now.duration_since(*created_at).as_secs() < 5);

        egui::Area::new(egui::Id::new("automation_toasts_area"))
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-20.0, 50.0))
            .show(ctx, |ui| {
                for (msg, _) in &self.notification_toasts {
                    egui::Frame::window(ui.style())
                        .fill(egui::Color32::from_rgb(15, 23, 42))
                        .stroke(egui::Stroke::new(
                            1.5_f32,
                            egui::Color32::from_rgb(59, 130, 246),
                        ))
                        .corner_radius(6.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(
                                    egui::Color32::from_rgb(96, 165, 250),
                                    "🤖 Automation:",
                                );
                                ui.label(
                                    egui::RichText::new(msg)
                                        .color(egui::Color32::WHITE)
                                        .strong(),
                                );
                            });
                        });
                    ui.add_space(4.0);
                }
            });
    }
}
