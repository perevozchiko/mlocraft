use super::*;

impl DesktopApp {
    pub(super) fn render_bookmarks_window(&mut self, ctx: &egui::Context) {
        if !self.show_bookmarks_window {
            return;
        }
        let mut open = self.show_bookmarks_window;
        let mut close_requested = false;
        let mut jump_slot = None;
        let mut clear_slot = None;
        let mut set_current_slot = None;

        let has_sel = self.selected.is_some();
        let slot_titles: Vec<(usize, Option<String>)> = (0..10)
            .map(|slot| {
                let title = self.bookmarks[slot]
                    .and_then(|id| self.workspace.tasks.get(&id))
                    .map(|t| t.title.clone());
                (slot, title)
            })
            .collect();

        egui::Window::new("Bookmarks (0..9)")
            .open(&mut open)
            .resizable(false)
            .default_size([520.0, 400.0])
            .show(ctx, |ui| {
                ui.label("Quick bookmarks let you jump to any task with Ctrl+0..9 / Cmd+0..9.");
                ui.add_space(6.0);
                egui::Grid::new("bookmarks_grid")
                    .striped(true)
                    .min_col_width(60.0)
                    .show(ui, |ui| {
                        ui.strong("Slot");
                        ui.strong("Task");
                        ui.strong("Shortcut");
                        ui.strong("Actions");
                        ui.end_row();

                        for (slot, opt_title) in slot_titles {
                            ui.label(format!("Slot {slot}"));
                            let is_set = opt_title.is_some();
                            if let Some(title) = &opt_title {
                                ui.label(title);
                            } else {
                                ui.weak("(empty)");
                            }
                            ui.small(format!("Ctrl+{slot}"));
                            ui.horizontal(|ui| {
                                if ui.add_enabled(is_set, egui::Button::new("Jump")).clicked() {
                                    jump_slot = Some(slot);
                                }
                                if ui.add_enabled(is_set, egui::Button::new("Clear")).clicked() {
                                    clear_slot = Some(slot);
                                }
                                if ui
                                    .add_enabled(has_sel, egui::Button::new("Set Current"))
                                    .clicked()
                                {
                                    set_current_slot = Some(slot);
                                }
                            });
                            ui.end_row();
                        }
                    });

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Close").clicked() {
                        close_requested = true;
                    }
                });
            });

        if close_requested {
            open = false;
        }
        self.show_bookmarks_window = open;
        if let Some(slot) = set_current_slot {
            self.set_bookmark(slot);
        }
        if let Some(slot) = jump_slot {
            self.jump_to_bookmark(slot);
        }
        if let Some(slot) = clear_slot {
            self.clear_bookmark(slot);
        }
    }

    pub(super) fn render_insert_task_link_window(&mut self, ctx: &egui::Context) {
        if !self.show_insert_task_link_modal {
            return;
        }
        let mut open = self.show_insert_task_link_modal;
        let mut close_requested = false;
        let mut insert_text = None;

        egui::Window::new("Insert Link into Notes")
            .open(&mut open)
            .resizable(true)
            .default_size([480.0, 400.0])
            .show(ctx, |ui| {
                ui.label(
                    "Select a task to insert as a markdown link into task notes, or insert a web URL:",
                );
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label("Search task:");
                    ui.text_edit_singleline(&mut self.insert_link_search);
                    if ui.button("Clear").clicked() {
                        self.insert_link_search.clear();
                    }
                });

                ui.add_space(4.0);
                let query = self.insert_link_search.trim().to_lowercase();
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .show(ui, |ui| {
                        let mut matches_count = 0;
                        for task in self.workspace.tasks.values() {
                            if task.deleted_at.is_some() {
                                continue;
                            }
                            if !query.is_empty() && !task.title.to_lowercase().contains(&query) {
                                continue;
                            }
                            matches_count += 1;
                            let prefix = match task.kind {
                                TaskKind::Project => "[Project] ",
                                TaskKind::Folder => "[Folder] ",
                                TaskKind::Task => "",
                            };
                            let label = format!("{}#{} {}", prefix, task.id.0, task.title);
                            if ui.selectable_label(false, label).clicked() {
                                insert_text = Some(format_task_link(task));
                                close_requested = true;
                            }
                        }
                        if matches_count == 0 {
                            ui.weak("No matching tasks found.");
                        }
                    });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Insert Web Link (https://)").clicked() {
                        insert_text = Some("https://".to_owned());
                        close_requested = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close_requested = true;
                    }
                });
            });

        if close_requested {
            open = false;
        }
        self.show_insert_task_link_modal = open;
        if let Some(text) = insert_text {
            if let Some(sel_id) = self.selected {
                let chars: Vec<char> = self.notes_draft.chars().collect();
                let sel = self.notes_selection.unwrap_or([chars.len(), chars.len()]);
                let s = sel[0].min(chars.len());
                let e = sel[1].min(chars.len());
                let before: String = chars[..s].iter().collect();
                let after: String = chars[e..].iter().collect();
                self.notes_draft = format!("{before}{text}{after}");
                let new_pos = s + text.chars().count();
                self.notes_selection = Some([new_pos, new_pos]);
                let edit_id = egui::Id::new(("task_notes_edit", sel_id.0));
                let mut state =
                    egui::text_edit::TextEditState::load(ctx, edit_id).unwrap_or_default();
                state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::one(
                        egui::text::CCursor::new(new_pos),
                    )));
                state.store(ctx, edit_id);
                let _ = self.workspace.set_notes(sel_id, self.notes_draft.clone());
                self.mark_dirty();
            }
        }
    }

    pub fn open_reminders_window(&mut self) {
        self.show_reminders_window = true;
    }

    pub(super) fn render_reminders_window(&mut self, ctx: &egui::Context) {
        if !self.show_reminders_window {
            return;
        }
        let now = Local::now().naive_local();
        let missed_ids = self.workspace.missed_reminders(now);
        let items: Vec<(TaskId, String, Option<NaiveDateTime>, Option<NaiveDate>)> = missed_ids
            .iter()
            .filter_map(|&id| {
                self.workspace
                    .tasks
                    .get(&id)
                    .map(|t| (id, t.title.clone(), t.reminder_at, t.dates.due))
            })
            .collect();

        let mut open = self.show_reminders_window;
        let mut close_requested = false;
        let mut jump_id = None;
        let mut dismiss_id = None;
        let mut snooze_req: Option<(TaskId, ChronoDuration)> = None;
        let mut snooze_tomorrow_id = None;
        let mut dismiss_all_requested = false;
        let mut snooze_all_duration: Option<ChronoDuration> = None;
        let mut snooze_all_tomorrow = false;

        egui::Window::new("🔔 Reminders")
            .open(&mut open)
            .resizable(true)
            .default_size([580.0, 360.0])
            .show(ctx, |ui| {
                ui.heading(format!("Active Reminders ({})", items.len()));
                ui.separator();

                if items.is_empty() {
                    ui.label("No active or missed reminders.");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(240.0)
                        .show(ui, |ui| {
                            egui::Grid::new("reminders_table_grid")
                                .striped(true)
                                .spacing([12.0, 6.0])
                                .min_col_width(60.0)
                                .show(ui, |ui| {
                                    ui.strong("Task");
                                    ui.strong("Reminder Time");
                                    ui.strong("Due Date");
                                    ui.strong("Actions");
                                    ui.end_row();

                                    for (id, title, reminder_at, due_date) in &items {
                                        if ui.link(title).clicked() {
                                            jump_id = Some(*id);
                                        }
                                        let time_str = reminder_at.map_or_else(
                                            || "-".to_owned(),
                                            |at| at.format("%Y-%m-%d %H:%M").to_string(),
                                        );
                                        ui.colored_label(
                                            egui::Color32::from_rgb(220, 38, 38),
                                            time_str,
                                        );
                                        let due_str = due_date.map_or_else(
                                            || "-".to_owned(),
                                            |d| d.format("%Y-%m-%d").to_string(),
                                        );
                                        ui.label(due_str);

                                        ui.horizontal(|ui| {
                                            if ui.small_button("Open").clicked() {
                                                jump_id = Some(*id);
                                            }
                                            if ui.small_button("Dismiss").clicked() {
                                                dismiss_id = Some(*id);
                                            }
                                            ui.menu_button("Snooze", |ui| {
                                                if ui.button("5 min").clicked() {
                                                    snooze_req =
                                                        Some((*id, ChronoDuration::minutes(5)));
                                                    ui.close();
                                                }
                                                if ui.button("15 min").clicked() {
                                                    snooze_req =
                                                        Some((*id, ChronoDuration::minutes(15)));
                                                    ui.close();
                                                }
                                                if ui.button("30 min").clicked() {
                                                    snooze_req =
                                                        Some((*id, ChronoDuration::minutes(30)));
                                                    ui.close();
                                                }
                                                if ui.button("1 hour").clicked() {
                                                    snooze_req =
                                                        Some((*id, ChronoDuration::hours(1)));
                                                    ui.close();
                                                }
                                                if ui.button("Tomorrow 9:00 AM").clicked() {
                                                    snooze_tomorrow_id = Some(*id);
                                                    ui.close();
                                                }
                                                if ui.button("1 day").clicked() {
                                                    snooze_req =
                                                        Some((*id, ChronoDuration::days(1)));
                                                    ui.close();
                                                }
                                            });
                                        });
                                        ui.end_row();
                                    }
                                });
                        });
                }

                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    let has_items = !items.is_empty();
                    if ui
                        .add_enabled(has_items, egui::Button::new("Dismiss All"))
                        .clicked()
                    {
                        dismiss_all_requested = true;
                    }
                    ui.menu_button("Snooze All", |ui| {
                        if ui
                            .add_enabled(has_items, egui::Button::new("15 min"))
                            .clicked()
                        {
                            snooze_all_duration = Some(ChronoDuration::minutes(15));
                            ui.close();
                        }
                        if ui
                            .add_enabled(has_items, egui::Button::new("1 hour"))
                            .clicked()
                        {
                            snooze_all_duration = Some(ChronoDuration::hours(1));
                            ui.close();
                        }
                        if ui
                            .add_enabled(has_items, egui::Button::new("Tomorrow 9:00 AM"))
                            .clicked()
                        {
                            snooze_all_tomorrow = true;
                            ui.close();
                        }
                        if ui
                            .add_enabled(has_items, egui::Button::new("1 day"))
                            .clicked()
                        {
                            snooze_all_duration = Some(ChronoDuration::days(1));
                            ui.close();
                        }
                    });
                    if ui.button("Close").clicked() {
                        close_requested = true;
                    }
                });
            });

        if close_requested {
            open = false;
        }
        self.show_reminders_window = open;

        if let Some(id) = jump_id {
            self.navigate_to_task(id);
        }
        if let Some(id) = dismiss_id {
            let _ = self.workspace.dismiss_reminder(id);
            self.mark_dirty();
        }
        if let Some((id, dur)) = snooze_req {
            let _ = self.workspace.snooze_reminder_by(id, now, dur);
            self.mark_dirty();
        }
        if let Some(id) = snooze_tomorrow_id {
            let _ = self.workspace.snooze_reminder_tomorrow_morning(id, now);
            self.mark_dirty();
        }
        if dismiss_all_requested {
            let _ = self.workspace.dismiss_all_reminders(now);
            self.mark_dirty();
        }
        if let Some(dur) = snooze_all_duration {
            let _ = self.workspace.snooze_all_reminders_by(now, dur);
            self.mark_dirty();
        }
        if snooze_all_tomorrow {
            let _ = self.workspace.snooze_all_reminders_tomorrow_morning(now);
            self.mark_dirty();
        }
    }

    pub(super) fn render_reminder_alerts(&mut self, ctx: &egui::Context) {
        if !self.show_reminder_alerts {
            return;
        }
        let now = Local::now().naive_local();
        let missed_ids = self.workspace.missed_reminders(now);
        if missed_ids.is_empty() {
            return;
        }

        // Auto-open reminders window if newly triggered and option is enabled
        if self.auto_open_reminders {
            let has_new = missed_ids
                .iter()
                .any(|id| !self.last_notified_reminders.contains(id));
            if has_new {
                self.show_reminders_window = true;
            }
        }
        for id in &missed_ids {
            self.last_notified_reminders.insert(*id);
        }

        let mut jump_id = None;
        let mut dismiss_id = None;
        let mut snooze_id = None;
        let mut open_window = false;
        let mut dismiss_all = false;

        let total_missed = missed_ids.len();
        let top_ids: Vec<TaskId> = missed_ids.iter().take(2).copied().collect();
        let top_items: Vec<(TaskId, String)> = top_ids
            .iter()
            .filter_map(|&id| self.workspace.tasks.get(&id).map(|t| (id, t.title.clone())))
            .collect();

        egui::Area::new(egui::Id::new("reminder_alert_toast"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-16.0, -16.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(ui.visuals().window_fill)
                    .stroke(egui::Stroke::new(
                        1.5_f32,
                        egui::Color32::from_rgb(220, 38, 38),
                    ))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_max_width(320.0);
                        ui.horizontal(|ui| {
                            ui.strong(format!("🔔 Reminder Alert ({total_missed})"));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("✕").clicked() {
                                        dismiss_all = true;
                                    }
                                },
                            );
                        });
                        ui.separator();

                        for (id, title) in &top_items {
                            ui.label(egui::RichText::new(title).strong());
                            ui.horizontal(|ui| {
                                if ui.small_button("Open").clicked() {
                                    jump_id = Some(*id);
                                }
                                if ui.small_button("Dismiss").clicked() {
                                    dismiss_id = Some(*id);
                                }
                                if ui.small_button("15m").clicked() {
                                    snooze_id = Some((*id, ChronoDuration::minutes(15)));
                                }
                                if ui.small_button("1h").clicked() {
                                    snooze_id = Some((*id, ChronoDuration::hours(1)));
                                }
                            });
                            ui.add_space(4.0);
                        }

                        if total_missed > top_items.len() {
                            let rem = total_missed - top_items.len();
                            ui.weak(format!("...and {rem} more"));
                        }

                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("View All...").clicked() {
                                open_window = true;
                            }
                            if ui.button("Dismiss All").clicked() {
                                dismiss_all = true;
                            }
                        });
                    });
            });

        if let Some(id) = jump_id {
            self.navigate_to_task(id);
        }
        if let Some(id) = dismiss_id {
            let _ = self.workspace.dismiss_reminder(id);
            self.mark_dirty();
        }
        if let Some((id, dur)) = snooze_id {
            let _ = self.workspace.snooze_reminder_by(id, now, dur);
            self.mark_dirty();
        }
        if open_window {
            self.show_reminders_window = true;
        }
        if dismiss_all {
            let _ = self.workspace.dismiss_all_reminders(now);
            self.mark_dirty();
        }
    }
}
