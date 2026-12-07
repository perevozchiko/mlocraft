use super::*;

impl DesktopApp {
    pub(super) fn render_auto_formatting_modal(&mut self, ctx: &egui::Context) {
        if !self.show_auto_formatting_modal {
            return;
        }
        let mut open = self.show_auto_formatting_modal;
        let mut to_delete = None;
        let mut move_up_id = None;
        let mut move_down_id = None;
        let mut reset_defaults = false;
        let mut close_clicked = false;

        egui::Window::new("Auto-Formatting Rules")
            .open(&mut open)
            .resizable(true)
            .default_size([760.0, 560.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Conditional Formatting Rules");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ Add Rule...").clicked() {
                            let new_id = FormattingRuleId(
                                self.workspace
                                    .formatting_rules
                                    .iter()
                                    .map(|r| r.id.0)
                                    .max()
                                    .unwrap_or(0)
                                    + 1,
                            );
                            self.editing_formatting_rule = Some(FormattingRule {
                                id: new_id,
                                uuid: Uuid::new_v4(),
                                name: format!(
                                    "New Rule {}",
                                    self.workspace.formatting_rules.len() + 1
                                ),
                                enabled: true,
                                condition: FormattingCondition::default(),
                                style: TaskTextStyle {
                                    bold: false,
                                    italic: false,
                                    strikethrough: false,
                                    color_rgb: Some([59, 130, 246]),
                                },
                            });
                        }
                    });
                });
                ui.label("Format tasks conditionally based on due dates, status, flags, contexts, importance, or keywords. Rules are applied in top-to-bottom priority.");
                ui.separator();

                // If editing a rule
                if let Some(mut rule) = self.editing_formatting_rule.take() {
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
                            ui.separator();
                            ui.label(egui::RichText::new("1. Conditions (all specified criteria must match)").strong());

                            ui.horizontal(|ui| {
                                ui.label("Due Date:");
                                let cur_due_text = match rule.condition.due {
                                    None => "Any / Not Checked".to_string(),
                                    Some(d) => d.to_string(),
                                };
                                egui::ComboBox::from_id_salt("fmt_due_combo")
                                    .selected_text(cur_due_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut rule.condition.due, None, "Any / Not Checked");
                                        ui.selectable_value(
                                            &mut rule.condition.due,
                                            Some(FormattingDueCondition::Overdue),
                                            "Overdue",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.due,
                                            Some(FormattingDueCondition::DueToday),
                                            "Due Today",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.due,
                                            Some(FormattingDueCondition::DueTomorrow),
                                            "Due Tomorrow",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.due,
                                            Some(FormattingDueCondition::DueNext7Days),
                                            "Due Next 7 Days",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.due,
                                            Some(FormattingDueCondition::NoDueDate),
                                            "No Due Date",
                                        );
                                    });
                            });

                            ui.horizontal(|ui| {
                                ui.label("Status:");
                                let cur_status_text = match rule.condition.status {
                                    None => "Any".to_string(),
                                    Some(TaskStatus::Active) => "Active".to_string(),
                                    Some(TaskStatus::Completed) => "Completed".to_string(),
                                    Some(TaskStatus::Canceled) => "Canceled".to_string(),
                                };
                                egui::ComboBox::from_id_salt("fmt_status_combo")
                                    .selected_text(cur_status_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut rule.condition.status, None, "Any");
                                        ui.selectable_value(
                                            &mut rule.condition.status,
                                            Some(TaskStatus::Active),
                                            "Active",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.status,
                                            Some(TaskStatus::Completed),
                                            "Completed",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.status,
                                            Some(TaskStatus::Canceled),
                                            "Canceled",
                                        );
                                    });

                                ui.label("Kind:");
                                let cur_kind_text = match rule.condition.kind {
                                    None => "Any".to_string(),
                                    Some(TaskKind::Task) => "Task".to_string(),
                                    Some(TaskKind::Project) => "Project".to_string(),
                                    Some(TaskKind::Folder) => "Folder".to_string(),
                                };
                                egui::ComboBox::from_id_salt("fmt_kind_combo")
                                    .selected_text(cur_kind_text)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut rule.condition.kind, None, "Any");
                                        ui.selectable_value(&mut rule.condition.kind, Some(TaskKind::Task), "Task");
                                        ui.selectable_value(
                                            &mut rule.condition.kind,
                                            Some(TaskKind::Project),
                                            "Project",
                                        );
                                        ui.selectable_value(&mut rule.condition.kind, Some(TaskKind::Folder), "Folder");
                                    });
                            });

                            ui.horizontal(|ui| {
                                ui.label("Flag:");
                                let cur_flag_name = rule
                                    .condition
                                    .flag
                                    .and_then(|fid| self.workspace.flags.get(&fid))
                                    .map_or("Any", |f| f.name.as_str());
                                egui::ComboBox::from_id_salt("fmt_flag_combo")
                                    .selected_text(cur_flag_name)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut rule.condition.flag, None, "Any");
                                        for f in self.workspace.flags.values() {
                                            ui.selectable_value(
                                                &mut rule.condition.flag,
                                                Some(f.id),
                                                &f.name,
                                            );
                                        }
                                    });

                                ui.label("Context:");
                                let cur_ctx_name = rule
                                    .condition
                                    .context
                                    .and_then(|cid| self.workspace.contexts.get(&cid))
                                    .map_or("Any", |c| c.name.as_str());
                                egui::ComboBox::from_id_salt("fmt_ctx_combo")
                                    .selected_text(cur_ctx_name)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut rule.condition.context, None, "Any");
                                        for c in self.workspace.contexts.values() {
                                            ui.selectable_value(
                                                &mut rule.condition.context,
                                                Some(c.id),
                                                &c.name,
                                            );
                                        }
                                    });
                            });

                            ui.horizontal(|ui| {
                                ui.label("Starred:");
                                let cur_star_lbl = match rule.condition.starred {
                                    None => "Any",
                                    Some(true) => "Yes (Starred)",
                                    Some(false) => "No (Unstarred)",
                                };
                                egui::ComboBox::from_id_salt("fmt_star_combo")
                                    .selected_text(cur_star_lbl)
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut rule.condition.starred, None, "Any");
                                        ui.selectable_value(
                                            &mut rule.condition.starred,
                                            Some(true),
                                            "Yes (Starred)",
                                        );
                                        ui.selectable_value(
                                            &mut rule.condition.starred,
                                            Some(false),
                                            "No (Unstarred)",
                                        );
                                    });

                                ui.label("Min Importance:");
                                let mut min_imp = rule.condition.min_importance.unwrap_or(0);
                                if ui.add(egui::Slider::new(&mut min_imp, 0..=100)).changed() {
                                    rule.condition.min_importance = if min_imp > 0 { Some(min_imp) } else { None };
                                }
                            });

                            ui.horizontal(|ui| {
                                ui.label("Title contains:");
                                let mut title_text = rule.condition.title_contains.clone().unwrap_or_default();
                                if ui.text_edit_singleline(&mut title_text).changed() {
                                    rule.condition.title_contains = if title_text.trim().is_empty() {
                                        None
                                    } else {
                                        Some(title_text)
                                    };
                                }
                            });

                            ui.add_space(4.0);
                            ui.separator();
                            ui.label(egui::RichText::new("2. Visual Style").strong());

                            ui.horizontal(|ui| {
                                ui.checkbox(&mut rule.style.bold, "Bold");
                                ui.checkbox(&mut rule.style.italic, "Italic");
                                ui.checkbox(&mut rule.style.strikethrough, "Strikethrough");
                            });

                            ui.horizontal(|ui| {
                                ui.label("Text Color:");
                                let mut has_color = rule.style.color_rgb.is_some();
                                if ui.checkbox(&mut has_color, "Enable Custom Color").changed() {
                                    if has_color {
                                        rule.style.color_rgb = Some([239, 68, 68]);
                                    } else {
                                        rule.style.color_rgb = None;
                                    }
                                }

                                if let Some(rgb) = rule.style.color_rgb.as_mut() {
                                    let mut srgb = [rgb[0], rgb[1], rgb[2]];
                                    if ui.color_edit_button_srgb(&mut srgb).changed() {
                                        *rgb = srgb;
                                    }

                                    let presets: [(&str, [u8; 3]); 6] = [
                                        ("Red", [239, 68, 68]),
                                        ("Orange", [249, 115, 22]),
                                        ("Amber", [234, 179, 8]),
                                        ("Green", [34, 197, 94]),
                                        ("Blue", [59, 130, 246]),
                                        ("Purple", [168, 85, 247]),
                                    ];
                                    for (name, col) in presets {
                                        if ui.small_button(name).clicked() {
                                            *rgb = col;
                                        }
                                    }
                                }
                            });

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label("Preview: ");
                                let mut preview = egui::RichText::new("The quick brown fox jumps over the lazy dog");
                                if rule.style.bold {
                                    preview = preview.strong();
                                }
                                if rule.style.italic {
                                    preview = preview.italics();
                                }
                                if rule.style.strikethrough {
                                    preview = preview.strikethrough();
                                }
                                if let Some([r, g, b]) = rule.style.color_rgb {
                                    preview = preview.color(egui::Color32::from_rgb(r, g, b));
                                }
                                ui.label(preview);
                            });

                            ui.add_space(8.0);
                            let mut save_clicked = false;
                            let mut cancel_clicked = false;
                            ui.horizontal(|ui| {
                                if ui.button("Save Rule").clicked() {
                                    save_clicked = true;
                                }
                                if ui.button("Cancel").clicked() {
                                    cancel_clicked = true;
                                }
                            });
                            if save_clicked {
                                let exists = self
                                    .workspace
                                    .formatting_rules
                                    .iter()
                                    .any(|r| r.id == rule.id);
                                if exists {
                                    let _ = self.workspace.update_formatting_rule(rule);
                                } else {
                                    self.workspace.formatting_rules.push(rule);
                                }
                                self.mark_dirty();
                            } else if !cancel_clicked {
                                self.editing_formatting_rule = Some(rule);
                            }
                        });
                    ui.separator();
                }

                // List of rules
                egui::ScrollArea::vertical()
                    .max_height(350.0)
                    .show(ui, |ui| {
                        let rules = self.workspace.formatting_rules.clone();
                        let total = rules.len();
                        for (idx, mut rule) in rules.into_iter().enumerate() {
                            egui::Frame::group(ui.style())
                                .inner_margin(6.0)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut rule.enabled, "").changed() {
                                            let _ = self.workspace.update_formatting_rule(rule.clone());
                                            self.mark_dirty();
                                        }

                                        let mut title_rich = egui::RichText::new(&rule.name).strong().size(14.0);
                                        if let Some([r, g, b]) = rule.style.color_rgb {
                                            title_rich = title_rich.color(egui::Color32::from_rgb(r, g, b));
                                        }
                                        if rule.style.bold {
                                            title_rich = title_rich.strong();
                                        }
                                        if rule.style.italic {
                                            title_rich = title_rich.italics();
                                        }
                                        if rule.style.strikethrough {
                                            title_rich = title_rich.strikethrough();
                                        }
                                        ui.label(title_rich);

                                        // Condition summary tag
                                        let mut cond_desc = Vec::new();
                                        if let Some(due) = rule.condition.due {
                                            cond_desc.push(format!("Due: {due}"));
                                        }
                                        if let Some(status) = rule.condition.status {
                                            let s_str = match status {
                                                TaskStatus::Active => "Active",
                                                TaskStatus::Completed => "Completed",
                                                TaskStatus::Canceled => "Canceled",
                                            };
                                            cond_desc.push(format!("Status: {s_str}"));
                                        }
                                        if let Some(kind) = rule.condition.kind {
                                            let k_str = match kind {
                                                TaskKind::Task => "Task",
                                                TaskKind::Project => "Project",
                                                TaskKind::Folder => "Folder",
                                            };
                                            cond_desc.push(format!("Kind: {k_str}"));
                                        }
                                        if let Some(fid) = rule.condition.flag {
                                            if let Some(f) = self.workspace.flags.get(&fid) {
                                                cond_desc.push(format!("Flag: {}", f.name));
                                            }
                                        }
                                        if let Some(cid) = rule.condition.context {
                                            if let Some(c) = self.workspace.contexts.get(&cid) {
                                                cond_desc.push(format!("Context: @{}", c.name));
                                            }
                                        }
                                        if let Some(st) = rule.condition.starred {
                                            cond_desc.push(if st { "Starred".into() } else { "Unstarred".into() });
                                        }
                                        if let Some(imp) = rule.condition.min_importance {
                                            cond_desc.push(format!("Imp >= {imp}"));
                                        }
                                        if let Some(ref kw) = rule.condition.title_contains {
                                            cond_desc.push(format!("Title: \"{kw}\""));
                                        }

                                        let summary_text = if cond_desc.is_empty() {
                                            "(Matches all tasks)".to_string()
                                        } else {
                                            format!("({})", cond_desc.join(", "))
                                        };
                                        ui.colored_label(
                                            egui::Color32::from_rgb(148, 163, 184),
                                            summary_text,
                                        );

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui.button("Delete").clicked() {
                                                    to_delete = Some(rule.id);
                                                }
                                                if ui.button("Edit").clicked() {
                                                    self.editing_formatting_rule = Some(rule.clone());
                                                }
                                                if idx + 1 < total && ui.button("↓").clicked() {
                                                    move_down_id = Some(rule.id);
                                                }
                                                if idx > 0 && ui.button("↑").clicked() {
                                                    move_up_id = Some(rule.id);
                                                }
                                            },
                                        );
                                    });
                                });
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Reset to Defaults").clicked() {
                        reset_defaults = true;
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

        if let Some(del_id) = to_delete {
            let _ = self.workspace.remove_formatting_rule(del_id);
            self.mark_dirty();
        }
        if let Some(up_id) = move_up_id {
            let _ = self.workspace.move_formatting_rule(up_id, true);
            self.mark_dirty();
        }
        if let Some(down_id) = move_down_id {
            let _ = self.workspace.move_formatting_rule(down_id, false);
            self.mark_dirty();
        }
        if reset_defaults {
            self.workspace.formatting_rules.clear();
            self.workspace.seed_default_formatting_rules();
            self.mark_dirty();
        }

        self.show_auto_formatting_modal = open;
    }
}
