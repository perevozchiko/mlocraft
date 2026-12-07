use super::*;

impl DesktopApp {
    pub(super) fn render_prop_section_header(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        title: &str,
    ) -> bool {
        let is_collapsed = self.collapsed_prop_sections.contains(key);
        let row_h = 21.0;
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), row_h),
            egui::Sense::click(),
        );
        let bg = match self.theme {
            AppTheme::Dark => {
                if resp.hovered() {
                    egui::Color32::from_rgb(68, 71, 76)
                } else {
                    egui::Color32::from_rgb(59, 62, 66)
                }
            }
            AppTheme::Light => {
                if resp.hovered() {
                    egui::Color32::from_rgb(214, 220, 228)
                } else {
                    egui::Color32::from_rgb(224, 228, 234)
                }
            }
        };
        ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, bg);

        let icon_col = match self.theme {
            AppTheme::Dark => egui::Color32::from_rgb(165, 170, 176),
            AppTheme::Light => egui::Color32::from_rgb(95, 102, 112),
        };
        // 3 horizontal grip lines `≡` on the left
        let gx = rect.left() + 6.0;
        let gy = rect.center().y;
        for dy in [-3.0_f32, 0.0, 3.0] {
            ui.painter().line_segment(
                [egui::pos2(gx, gy + dy), egui::pos2(gx + 5.0, gy + dy)],
                egui::Stroke::new(1.2_f32, icon_col),
            );
        }

        // Small lower-right triangle `◢` when expanded, or right triangle `▸` when collapsed
        let tx = rect.left() + 18.0;
        let ty = rect.center().y;
        if is_collapsed {
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(tx - 2.0, ty - 3.5),
                    egui::pos2(tx + 2.5, ty),
                    egui::pos2(tx - 2.0, ty + 3.5),
                ],
                icon_col,
                egui::Stroke::NONE,
            ));
        } else {
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    egui::pos2(tx + 2.5, ty - 2.5),
                    egui::pos2(tx + 2.5, ty + 3.0),
                    egui::pos2(tx - 3.0, ty + 3.0),
                ],
                icon_col,
                egui::Stroke::NONE,
            ));
        }

        let text_col = match self.theme {
            AppTheme::Dark => egui::Color32::from_rgb(212, 215, 220),
            AppTheme::Light => egui::Color32::from_rgb(40, 44, 52),
        };
        ui.painter().text(
            egui::pos2(rect.left() + 26.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title,
            egui::FontId::proportional(12.0),
            text_col,
        );

        if resp.clicked() {
            if is_collapsed {
                self.collapsed_prop_sections.remove(key);
            } else {
                self.collapsed_prop_sections.insert(key.to_owned());
            }
        }
        !is_collapsed
    }

    pub(super) fn render_batch_inspector(&mut self, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();
        let sel_count = self.multi_selected.len();
        let sel_ids: Vec<TaskId> = self.multi_selected.iter().copied().collect();

        // Top bar
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(format!("Batch Edit ({sel_count} tasks)"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(
                            ui,
                            true,
                            NavIcon::PaneToggleDown,
                            "Hide Properties pane (Alt+F2)",
                        ) {
                            self.show_inspector = false;
                            self.profile_dirty = true;
                        }
                        if ui.small_button("Clear Selection").clicked() {
                            self.clear_multi_selection();
                        }
                    });
                });
            });

        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt("batch_inspector_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Section 1: Quick Actions
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Quick Actions").strong());
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("✓ Complete All").clicked() {
                            let _ = self.workspace.batch_complete(&sel_ids, today);
                            self.mark_dirty();
                        }
                        if ui.button("↺ Reopen All").clicked() {
                            let _ = self.workspace.batch_reopen(&sel_ids);
                            self.mark_dirty();
                        }
                        if ui.button("★ Star All").clicked() {
                            let _ = self.workspace.batch_set_starred(&sel_ids, true);
                            self.mark_dirty();
                        }
                        if ui.button("☆ Unstar All").clicked() {
                            let _ = self.workspace.batch_set_starred(&sel_ids, false);
                            self.mark_dirty();
                        }
                        if ui.button("📋 Duplicate All").clicked() {
                            if let Ok(new_ids) = self.workspace.batch_duplicate(&sel_ids) {
                                self.multi_selected = new_ids.into_iter().collect();
                                self.selected = self.multi_selected.iter().next().copied();
                                self.mark_dirty();
                            }
                        }
                        if ui
                            .button(
                                egui::RichText::new("🗑 Trash All")
                                    .color(egui::Color32::from_rgb(239, 68, 68)),
                            )
                            .clicked()
                        {
                            let _ = self.workspace.batch_trash(&sel_ids, today);
                            self.selected = None;
                            self.multi_selected.clear();
                            self.mark_dirty();
                        }
                    });
                });

                ui.add_space(4.0);

                // Section 2: Flags & Contexts
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Flags & Contexts").strong());

                    // Flag selector
                    ui.horizontal(|ui| {
                        ui.label("Flag:");
                        let flag_label = self
                            .batch_selected_flag
                            .and_then(|fid| self.workspace.flags.get(&fid))
                            .map_or_else(|| "(none)".to_owned(), |f| f.name.clone());
                        let all_flags: Vec<(FlagId, String)> = self
                            .workspace
                            .flags
                            .values()
                            .map(|f| (f.id, f.name.clone()))
                            .collect();
                        egui::ComboBox::from_id_salt("batch_flag_combo")
                            .selected_text(flag_label)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.batch_selected_flag, None, "(none)");
                                for (fid, fname) in all_flags {
                                    ui.selectable_value(
                                        &mut self.batch_selected_flag,
                                        Some(fid),
                                        fname,
                                    );
                                }
                            });
                        if ui.button("Apply Flag").clicked() {
                            let _ = self
                                .workspace
                                .batch_set_flag(&sel_ids, self.batch_selected_flag);
                            self.mark_dirty();
                        }
                        if ui.button("Clear Flag").clicked() {
                            self.batch_selected_flag = None;
                            let _ = self.workspace.batch_set_flag(&sel_ids, None);
                            self.mark_dirty();
                        }
                    });

                    ui.add_space(2.0);

                    // Contexts
                    ui.horizontal(|ui| {
                        ui.label("Context:");
                        let ctx_label = self
                            .batch_selected_context
                            .and_then(|cid| self.workspace.contexts.get(&cid))
                            .map_or_else(
                                || "(choose context)".to_owned(),
                                |c| format!("@{}", c.name),
                            );
                        let all_contexts: Vec<(ContextId, String)> = self
                            .workspace
                            .contexts
                            .values()
                            .map(|c| (c.id, c.name.clone()))
                            .collect();
                        egui::ComboBox::from_id_salt("batch_context_combo")
                            .selected_text(ctx_label)
                            .show_ui(ui, |ui| {
                                for (cid, cname) in all_contexts {
                                    ui.selectable_value(
                                        &mut self.batch_selected_context,
                                        Some(cid),
                                        format!("@{cname}"),
                                    );
                                }
                            });
                        if let Some(cid) = self.batch_selected_context {
                            if ui
                                .button("+ Add")
                                .on_hover_text("Add context to all selected tasks")
                                .clicked()
                            {
                                let _ = self.workspace.batch_add_context(&sel_ids, cid);
                                self.mark_dirty();
                            }
                            if ui
                                .button("- Remove")
                                .on_hover_text("Remove context from all selected tasks")
                                .clicked()
                            {
                                let _ = self.workspace.batch_remove_context(&sel_ids, cid);
                                self.mark_dirty();
                            }
                        }
                    });
                });

                ui.add_space(4.0);

                // Section 3: Dates & Scheduling
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Dates & Scheduling").strong());

                    // Due date
                    ui.horizontal(|ui| {
                        ui.label("Due Date:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.batch_due_date_draft)
                                .hint_text("YYYY-MM-DD")
                                .desired_width(100.0),
                        );
                        if ui.small_button("Today").clicked() {
                            self.batch_due_date_draft = today.to_string();
                        }
                        if ui.small_button("Tomorrow").clicked() {
                            self.batch_due_date_draft =
                                (today + ChronoDuration::days(1)).to_string();
                        }
                        if ui.small_button("+1 Wk").clicked() {
                            self.batch_due_date_draft =
                                (today + ChronoDuration::days(7)).to_string();
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Apply Due Date").clicked() {
                            if let Ok(d) = NaiveDate::parse_from_str(
                                self.batch_due_date_draft.trim(),
                                "%Y-%m-%d",
                            ) {
                                let _ = self.workspace.batch_set_due_date(&sel_ids, Some(d));
                                self.mark_dirty();
                            }
                        }
                        if ui.button("Clear Due Date").clicked() {
                            let _ = self.workspace.batch_set_due_date(&sel_ids, None);
                            self.batch_due_date_draft.clear();
                            self.mark_dirty();
                        }
                    });

                    ui.separator();

                    // Start date
                    ui.horizontal(|ui| {
                        ui.label("Start Date:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.batch_start_date_draft)
                                .hint_text("YYYY-MM-DD")
                                .desired_width(100.0),
                        );
                        if ui.small_button("Today").clicked() {
                            self.batch_start_date_draft = today.to_string();
                        }
                        if ui.small_button("Tomorrow").clicked() {
                            self.batch_start_date_draft =
                                (today + ChronoDuration::days(1)).to_string();
                        }
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Apply Start Date").clicked() {
                            if let Ok(d) = NaiveDate::parse_from_str(
                                self.batch_start_date_draft.trim(),
                                "%Y-%m-%d",
                            ) {
                                let _ = self.workspace.batch_set_start_date(&sel_ids, Some(d));
                                self.mark_dirty();
                            }
                        }
                        if ui.button("Clear Start Date").clicked() {
                            let _ = self.workspace.batch_set_start_date(&sel_ids, None);
                            self.batch_start_date_draft.clear();
                            self.mark_dirty();
                        }
                    });

                    ui.separator();

                    // Relative date shifts
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Shift Due Dates:");
                        if ui.button("+1 Day").clicked() {
                            let _ = self.workspace.batch_shift_due_dates(&sel_ids, 1);
                            self.mark_dirty();
                        }
                        if ui.button("-1 Day").clicked() {
                            let _ = self.workspace.batch_shift_due_dates(&sel_ids, -1);
                            self.mark_dirty();
                        }
                        if ui.button("+1 Week").clicked() {
                            let _ = self.workspace.batch_shift_due_dates(&sel_ids, 7);
                            self.mark_dirty();
                        }
                        if ui.button("-1 Week").clicked() {
                            let _ = self.workspace.batch_shift_due_dates(&sel_ids, -7);
                            self.mark_dirty();
                        }
                        if ui.button("+1 Month").clicked() {
                            let _ = self.workspace.batch_shift_due_dates(&sel_ids, 30);
                            self.mark_dirty();
                        }
                    });
                });

                ui.add_space(4.0);

                // Section 4: Effort & Priority / Scoring
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Effort, Importance & Urgency").strong());
                    ui.horizontal(|ui| {
                        ui.label(format!("Importance: {:>3}", self.batch_importance_draft));
                        ui.add(
                            egui::Slider::new(&mut self.batch_importance_draft, 0..=100)
                                .show_value(false),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(format!("Urgency:    {:>3}", self.batch_urgency_draft));
                        ui.add(
                            egui::Slider::new(&mut self.batch_urgency_draft, 0..=100)
                                .show_value(false),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(format!("Effort (min): {:>3}", self.batch_effort_draft));
                        ui.add(
                            egui::Slider::new(&mut self.batch_effort_draft, 0..=240)
                                .show_value(false),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button("Apply Scoring to All").clicked() {
                            let effort = if self.batch_effort_draft > 0 {
                                Some(self.batch_effort_draft)
                            } else {
                                None
                            };
                            let _ = self.workspace.batch_set_scoring(
                                &sel_ids,
                                Some(self.batch_importance_draft),
                                Some(self.batch_urgency_draft),
                                Some(effort),
                            );
                            self.mark_dirty();
                        }
                    });
                });

                ui.add_space(4.0);

                // Section 5: Hierarchy & Parent Move
                ui.group(|ui| {
                    ui.label(egui::RichText::new("Move to Container").strong());
                    let parent_label = match self.batch_selected_parent {
                        None => "(Top-level / Root)".to_owned(),
                        Some(pid) => self
                            .workspace
                            .tasks
                            .get(&pid)
                            .map_or_else(|| "(Root)".to_owned(), |t| t.title.clone()),
                    };
                    let all_containers: Vec<(TaskId, String)> = self
                        .workspace
                        .tasks
                        .values()
                        .filter(|t| {
                            !sel_ids.contains(&t.id)
                                && (t.kind == TaskKind::Project || t.kind == TaskKind::Folder)
                        })
                        .map(|t| (t.id, t.title.clone()))
                        .collect();
                    ui.horizontal(|ui| {
                        ui.label("Destination:");
                        egui::ComboBox::from_id_salt("batch_parent_combo")
                            .selected_text(parent_label)
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut self.batch_selected_parent,
                                    None,
                                    "(Top-level / Root)",
                                );
                                for (cid, ctitle) in all_containers {
                                    ui.selectable_value(
                                        &mut self.batch_selected_parent,
                                        Some(cid),
                                        ctitle,
                                    );
                                }
                            });
                        if ui.button("Move All").clicked() {
                            let _ = self
                                .workspace
                                .batch_move_to_parent(&sel_ids, self.batch_selected_parent);
                            self.mark_dirty();
                        }
                    });
                });

                ui.add_space(4.0);

                // Section 6: Selected Tasks List
                ui.group(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Selected Tasks ({})", sel_ids.len())).strong(),
                    );
                    let mut remove_from_sel = None;
                    for &id in &sel_ids {
                        if let Some(t) = self.workspace.tasks.get(&id) {
                            ui.horizontal(|ui| {
                                let status_icon = if t.status == TaskStatus::Completed {
                                    "✓"
                                } else if t.starred {
                                    "★"
                                } else {
                                    "•"
                                };
                                ui.label(status_icon);
                                let mut title = egui::RichText::new(&t.title);
                                if t.status == TaskStatus::Completed {
                                    title = title.strikethrough();
                                }
                                ui.label(title);
                                if let Some(d) = t.dates.due {
                                    ui.weak(format!("(Due {})", d.format("%b %d")));
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("✕")
                                            .on_hover_text("Deselect this task")
                                            .clicked()
                                        {
                                            remove_from_sel = Some(id);
                                        }
                                    },
                                );
                            });
                        }
                    }
                    if let Some(id_to_remove) = remove_from_sel {
                        self.multi_selected.remove(&id_to_remove);
                        if self.selected == Some(id_to_remove) {
                            self.selected = self.multi_selected.iter().next().copied();
                        }
                        self.profile_dirty = true;
                    }
                });
            });
    }
}
