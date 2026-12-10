use super::*;
use chrono::Weekday;

const WEEKDAYS: [Weekday; 7] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
    Weekday::Sun,
];

impl DesktopApp {
    pub(super) fn render_editor_timing(&mut self, ui: &mut egui::Ui, snapshot: &EditorSnapshot) {
        let border_col = snapshot.border_col;
        let id = snapshot.id;
        let recurrence = snapshot.recurrence;
        let occurrences = snapshot.occurrences.clone();
        let today = snapshot.today;
        let now = snapshot.now;
        let start_date = snapshot.start_date;
        let due_date = snapshot.due_date;
        let reminder_at = snapshot.reminder_at;
        // =========================================================================
        // 2. TIMING & REMINDER SECTION
        // =========================================================================
        if self.appearance.timing_reminder
            && self.render_prop_section_header(ui, "sec_timing", "Timing & Reminder")
        {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    let can_inherit = snapshot.current_parent.is_some() && recurrence.is_none();
                    let inherit = ui.add_enabled(
                        can_inherit,
                        egui::Checkbox::new(&mut self.inherit_parent_dates, "Inherit parent dates"),
                    );
                    if inherit.changed() {
                        self.update_date_inheritance(id);
                    }

                    // Quick links row: `today   next day   next week`
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        if ui
                            .add(egui::Button::new("today").frame(false))
                            .on_hover_text("Set Start and Due to Today")
                            .clicked()
                        {
                            self.update_dates(id, Some(today), Some(today));
                        }
                        if ui
                            .add(egui::Button::new("next day").frame(false))
                            .on_hover_text("Set Start and Due to Tomorrow")
                            .clicked()
                        {
                            let tmr = today + ChronoDuration::days(1);
                            self.update_dates(id, Some(tmr), Some(tmr));
                        }
                        if ui
                            .add(egui::Button::new("next week").frame(false))
                            .on_hover_text("Set Due to Next Week (+7 days)")
                            .clicked()
                        {
                            let nw = today + ChronoDuration::days(7);
                            self.update_dates(id, start_date.or(Some(today)), Some(nw));
                        }
                    });

                    ui.add_space(2.0);
                    // Start row: Label + Checkbox + Calendar Date/Time Picker
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized(
                                [38.0, 20.0],
                                egui::Button::new(egui::RichText::new("Start").underline())
                                    .frame(false),
                            )
                            .on_hover_text("Toggle Start date")
                            .clicked()
                        {
                            let next_start = if start_date.is_some() {
                                None
                            } else {
                                Some(due_date.unwrap_or(today))
                            };
                            self.update_dates(id, next_start, due_date);
                        }
                        let mut has_start = start_date.is_some();
                        if ui.checkbox(&mut has_start, "").changed() {
                            let next_start = if has_start {
                                Some(due_date.unwrap_or(today))
                            } else {
                                None
                            };
                            self.update_dates(id, next_start, due_date);
                        }
                        let picker_w = (ui.available_width() - 2.0).max(100.0);
                        let mut sh = self.start_time_hour;
                        let mut sm = self.start_time_min;
                        if let Some((picked_start, nh, nm)) = self.render_datetime_picker_combo(
                            ui,
                            ("start_cal", id.0),
                            start_date,
                            &mut sh,
                            &mut sm,
                            self.use_time,
                            today,
                            picker_w,
                        ) {
                            self.start_time_hour = nh;
                            self.start_time_min = nm;
                            let mut next_due = due_date;
                            if self.lock_period {
                                if let (Some(old_s), Some(new_s), Some(old_d)) =
                                    (start_date, picked_start, due_date)
                                {
                                    let delta = new_s - old_s;
                                    next_due = Some(old_d + delta);
                                }
                            } else if let (Some(ns), Some(nd)) = (picked_start, next_due) {
                                if ns > nd {
                                    next_due = Some(ns);
                                }
                            }
                            self.update_dates(id, picked_start, next_due);
                            self.update_times(id);
                        }
                    });

                    // Due row: Label + Checkbox + Calendar Date/Time Picker
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if ui
                            .add_sized(
                                [38.0, 20.0],
                                egui::Button::new(egui::RichText::new("Due").underline())
                                    .frame(false),
                            )
                            .on_hover_text("Toggle Due date")
                            .clicked()
                        {
                            let next_due = if due_date.is_some() {
                                None
                            } else {
                                Some(start_date.unwrap_or(today))
                            };
                            self.update_dates(id, start_date, next_due);
                        }
                        let mut has_due_cb = due_date.is_some();
                        if ui.checkbox(&mut has_due_cb, "").changed() {
                            let next_due = if has_due_cb {
                                Some(start_date.unwrap_or(today))
                            } else {
                                None
                            };
                            self.update_dates(id, start_date, next_due);
                        }
                        let picker_w = (ui.available_width() - 2.0).max(100.0);
                        let mut dh = self.due_time_hour;
                        let mut dm = self.due_time_min;
                        if let Some((picked_due, nh, nm)) = self.render_datetime_picker_combo(
                            ui,
                            ("due_cal", id.0),
                            due_date,
                            &mut dh,
                            &mut dm,
                            self.use_time,
                            today,
                            picker_w,
                        ) {
                            self.due_time_hour = nh;
                            self.due_time_min = nm;
                            let mut next_start = start_date;
                            if self.lock_period {
                                if let (Some(old_d), Some(new_d), Some(old_s)) =
                                    (due_date, picked_due, start_date)
                                {
                                    let delta = new_d - old_d;
                                    next_start = Some(old_s + delta);
                                }
                            } else if let (Some(ns), Some(nd)) = (next_start, picked_due) {
                                if ns > nd {
                                    next_start = Some(nd);
                                }
                            }
                            self.update_dates(id, next_start, picked_due);
                            self.update_times(id);
                        }
                    });

                    // Lead Time row
                    let lead_presets = [
                        ("0", 0_i64),
                        ("30 min", 0),
                        ("1 hour", 0),
                        ("2 hours", 0),
                        ("4 hours", 0),
                        ("8 hours", 0),
                        ("12 hours", 0),
                        ("1 day", 1),
                        ("2 days", 2),
                        ("4 days", 4),
                        ("1 week", 7),
                        ("2 weeks", 14),
                        ("1 month", 30),
                        ("1 year", 365),
                    ];
                    ui.horizontal(|ui| {
                        ui.add_sized([58.0, 20.0], egui::Label::new("Lead Time"));
                        egui::ComboBox::from_id_salt(("lead_time_combo", id.0))
                            .width((ui.available_width() - 4.0).max(100.0))
                            .selected_text(&self.lead_time_preset)
                            .show_ui(ui, |ui| {
                                for (label, days) in lead_presets {
                                    if ui
                                        .selectable_label(self.lead_time_preset == label, label)
                                        .clicked()
                                    {
                                        self.lead_time_preset = label.to_owned();
                                        let anchor_due = due_date.unwrap_or(today);
                                        let new_start = anchor_due - ChronoDuration::days(days);
                                        self.update_dates(id, Some(new_start), Some(anchor_due));
                                    }
                                }
                            });
                    });

                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut self.use_time, "Use time").changed() {
                            self.update_times(id);
                        }
                        ui.add_space(12.0);
                        ui.checkbox(&mut self.lock_period, "Lock period");
                    });

                    // Recurrence row
                    let rec_summary = match recurrence {
                        None => "(none)".to_owned(),
                        Some(rec) => {
                            let rule_str = match rec.rule {
                                RecurrenceRule::Daily { every } => {
                                    format!("Daily (every {every})")
                                }
                                RecurrenceRule::Weekly { every, days } => {
                                    let days: Vec<_> = WEEKDAYS
                                        .into_iter()
                                        .filter(|day| days.contains(*day))
                                        .map(|day| day.to_string())
                                        .collect();
                                    if days.is_empty() {
                                        format!("Weekly (every {every})")
                                    } else {
                                        format!("Weekly (every {every}) on {}", days.join(", "))
                                    }
                                }
                                RecurrenceRule::Monthly { every, .. } => {
                                    format!("Monthly (every {every})")
                                }
                                RecurrenceRule::Yearly { every, .. } => {
                                    format!("Yearly (every {every})")
                                }
                                RecurrenceRule::AfterCompletionDays { days } => {
                                    format!("After {days} day(s)")
                                }
                            };
                            match rec.end {
                                RecurrenceEnd::None => rule_str,
                                RecurrenceEnd::Occurrences(count) => {
                                    format!("{rule_str}, {count} left")
                                }
                                RecurrenceEnd::UntilDate(d) => {
                                    format!("{rule_str}, until {d}")
                                }
                            }
                        }
                    };
                    if ui
                        .add(egui::Button::new(format!("Recurrence: {rec_summary}")).frame(false))
                        .clicked()
                    {
                        self.show_recurrence_editor = !self.show_recurrence_editor;
                    }
                    if self.show_recurrence_editor || recurrence.is_some() {
                        egui::Frame::new()
                            .stroke(egui::Stroke::new(1.0_f32, border_col))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                let mut rec_changed = false;
                                egui::ComboBox::from_id_salt(("recurrence_select", id.0))
                                    .selected_text(self.recurrence_kind.label())
                                    .show_ui(ui, |ui| {
                                        for rk in [
                                            RecurrenceKind::None,
                                            RecurrenceKind::Daily,
                                            RecurrenceKind::Weekly,
                                            RecurrenceKind::Monthly,
                                            RecurrenceKind::Yearly,
                                            RecurrenceKind::AfterCompletion,
                                        ] {
                                            if ui
                                                .selectable_value(
                                                    &mut self.recurrence_kind,
                                                    rk,
                                                    rk.label(),
                                                )
                                                .changed()
                                            {
                                                rec_changed = true;
                                            }
                                        }
                                    });
                                if self.recurrence_kind != RecurrenceKind::None {
                                    ui.horizontal(|ui| {
                                        ui.label("Every:");
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut self.recurrence_every)
                                                    .range(1..=365),
                                            )
                                            .changed()
                                        {
                                            rec_changed = true;
                                        }
                                    });
                                    if self.recurrence_kind == RecurrenceKind::Weekly {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label("On:");
                                            for day in WEEKDAYS {
                                                let selected = self.recurrence_days.contains(day);
                                                if ui
                                                    .selectable_label(selected, day.to_string())
                                                    .clicked()
                                                {
                                                    self.recurrence_days.toggle(day);
                                                    rec_changed = true;
                                                }
                                            }
                                        });
                                    }
                                    if matches!(
                                        self.recurrence_kind,
                                        RecurrenceKind::Monthly | RecurrenceKind::Yearly
                                    ) {
                                        ui.horizontal(|ui| {
                                            if ui
                                                .radio_value(
                                                    &mut self.recurrence_policy,
                                                    InvalidDatePolicy::ClampToLastDay,
                                                    "Clamp",
                                                )
                                                .changed()
                                            {
                                                rec_changed = true;
                                            }
                                            if ui
                                                .radio_value(
                                                    &mut self.recurrence_policy,
                                                    InvalidDatePolicy::SkipInvalidDates,
                                                    "Skip",
                                                )
                                                .changed()
                                            {
                                                rec_changed = true;
                                            }
                                        });
                                    }

                                    // Range of recurrence (Occurrences / End date)
                                    ui.separator();
                                    ui.label(egui::RichText::new("Range of Recurrence").strong());
                                    ui.horizontal(|ui| {
                                        if ui
                                            .radio_value(
                                                &mut self.recurrence_end_mode,
                                                RecurrenceEndMode::Infinite,
                                                "No end date",
                                            )
                                            .changed()
                                        {
                                            rec_changed = true;
                                        }
                                    });
                                    ui.horizontal(|ui| {
                                        if ui
                                            .radio_value(
                                                &mut self.recurrence_end_mode,
                                                RecurrenceEndMode::Occurrences,
                                                "End after:",
                                            )
                                            .changed()
                                        {
                                            rec_changed = true;
                                        }
                                        if ui
                                            .add_enabled(
                                                self.recurrence_end_mode
                                                    == RecurrenceEndMode::Occurrences,
                                                egui::DragValue::new(
                                                    &mut self.recurrence_end_count,
                                                )
                                                .range(1..=999),
                                            )
                                            .changed()
                                        {
                                            rec_changed = true;
                                        }
                                        ui.label("occurrences");
                                    });
                                    ui.horizontal(|ui| {
                                        if ui
                                            .radio_value(
                                                &mut self.recurrence_end_mode,
                                                RecurrenceEndMode::UntilDate,
                                                "End by:",
                                            )
                                            .changed()
                                        {
                                            rec_changed = true;
                                        }
                                        let until_edit = ui.add_enabled(
                                            self.recurrence_end_mode
                                                == RecurrenceEndMode::UntilDate,
                                            egui::TextEdit::singleline(
                                                &mut self.recurrence_end_date_draft,
                                            )
                                            .hint_text("YYYY-MM-DD")
                                            .desired_width(90.0),
                                        );
                                        if until_edit.lost_focus()
                                            && self.recurrence_end_mode
                                                == RecurrenceEndMode::UntilDate
                                        {
                                            rec_changed = true;
                                        }
                                    });

                                    // Subtasks & Triggers
                                    ui.separator();
                                    ui.label(egui::RichText::new("Subtasks & Triggers").strong());
                                    ui.horizontal(|ui| {
                                        ui.label("Reset subtasks:");
                                        let reset_label = match self.recurrence_subtask_reset {
                                            SubtaskResetMode::None => "None (keep as-is)",
                                            SubtaskResetMode::ResetAll => "Reset all to Active",
                                            SubtaskResetMode::ResetIfAllCompleted => {
                                                "Reset if all completed"
                                            }
                                        };
                                        egui::ComboBox::from_id_salt((
                                            "recurrence_subtask_reset",
                                            id.0,
                                        ))
                                        .selected_text(reset_label)
                                        .show_ui(
                                            ui,
                                            |ui| {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.recurrence_subtask_reset,
                                                        SubtaskResetMode::None,
                                                        "None (keep as-is)",
                                                    )
                                                    .changed()
                                                {
                                                    rec_changed = true;
                                                }
                                                if ui
                                                    .selectable_value(
                                                        &mut self.recurrence_subtask_reset,
                                                        SubtaskResetMode::ResetAll,
                                                        "Reset all to Active",
                                                    )
                                                    .changed()
                                                {
                                                    rec_changed = true;
                                                }
                                                if ui
                                                    .selectable_value(
                                                        &mut self.recurrence_subtask_reset,
                                                        SubtaskResetMode::ResetIfAllCompleted,
                                                        "Reset if all completed",
                                                    )
                                                    .changed()
                                                {
                                                    rec_changed = true;
                                                }
                                            },
                                        );
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Recur trigger:");
                                        let trigger_label = match self.recurrence_trigger {
                                            RecurrenceTrigger::OnParentCompletion => {
                                                "On parent completion"
                                            }
                                            RecurrenceTrigger::OnAnySubtaskCompleted => {
                                                "On any subtask completed"
                                            }
                                            RecurrenceTrigger::OnAllSubtasksCompleted => {
                                                "On all subtasks completed"
                                            }
                                        };
                                        egui::ComboBox::from_id_salt(("recurrence_trigger", id.0))
                                            .selected_text(trigger_label)
                                            .show_ui(ui, |ui| {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.recurrence_trigger,
                                                        RecurrenceTrigger::OnParentCompletion,
                                                        "On parent completion",
                                                    )
                                                    .changed()
                                                {
                                                    rec_changed = true;
                                                }
                                                if ui
                                                    .selectable_value(
                                                        &mut self.recurrence_trigger,
                                                        RecurrenceTrigger::OnAnySubtaskCompleted,
                                                        "On any subtask completed",
                                                    )
                                                    .changed()
                                                {
                                                    rec_changed = true;
                                                }
                                                if ui
                                                    .selectable_value(
                                                        &mut self.recurrence_trigger,
                                                        RecurrenceTrigger::OnAllSubtasksCompleted,
                                                        "On all subtasks completed",
                                                    )
                                                    .changed()
                                                {
                                                    rec_changed = true;
                                                }
                                            });
                                    });

                                    if ui
                                        .checkbox(
                                            &mut self.recurrence_create_completed_copy,
                                            "Create completed copy on recurrence",
                                        )
                                        .changed()
                                    {
                                        rec_changed = true;
                                    }
                                }
                                if rec_changed || ui.small_button("Apply recurrence").clicked() {
                                    let every = self.recurrence_every.max(1);
                                    let rule = match self.recurrence_kind {
                                        RecurrenceKind::None => None,
                                        RecurrenceKind::Daily => {
                                            Some(RecurrenceRule::Daily { every })
                                        }
                                        RecurrenceKind::Weekly => Some(RecurrenceRule::Weekly {
                                            every,
                                            days: self.recurrence_days,
                                        }),
                                        RecurrenceKind::Monthly => Some(RecurrenceRule::Monthly {
                                            every,
                                            policy: self.recurrence_policy,
                                        }),
                                        RecurrenceKind::Yearly => Some(RecurrenceRule::Yearly {
                                            every,
                                            policy: self.recurrence_policy,
                                        }),
                                        RecurrenceKind::AfterCompletion => {
                                            Some(RecurrenceRule::AfterCompletionDays {
                                                days: every,
                                            })
                                        }
                                    };
                                    let end = match self.recurrence_end_mode {
                                        RecurrenceEndMode::Infinite => RecurrenceEnd::None,
                                        RecurrenceEndMode::Occurrences => {
                                            RecurrenceEnd::Occurrences(
                                                self.recurrence_end_count.max(1),
                                            )
                                        }
                                        RecurrenceEndMode::UntilDate => {
                                            match parse_optional_date(
                                                &self.recurrence_end_date_draft,
                                            ) {
                                                Ok(Some(d)) => RecurrenceEnd::UntilDate(d),
                                                _ => RecurrenceEnd::None,
                                            }
                                        }
                                    };
                                    if let Err(err) = self.workspace.set_recurrence_options(
                                        id,
                                        rule,
                                        end,
                                        self.recurrence_subtask_reset,
                                        self.recurrence_trigger,
                                        self.recurrence_create_completed_copy,
                                    ) {
                                        self.notice =
                                            Some(format!("Could not save recurrence: {err}"));
                                    } else {
                                        self.mark_dirty();
                                    }
                                }
                                if recurrence.is_some()
                                    && ui.small_button("Skip occurrence").clicked()
                                    && self.workspace.skip_occurrence_at(id, today).is_ok()
                                {
                                    self.refresh_due_draft(id);
                                    self.mark_dirty();
                                }
                                if !occurrences.is_empty() {
                                    for occ in occurrences.iter().rev().take(2) {
                                        let res_str = match occ.resolution {
                                            OccurrenceResolution::Completed => "done",
                                            OccurrenceResolution::Skipped => "skipped",
                                        };
                                        ui.small(format!(
                                            "#{}: {} ({res_str})",
                                            occ.number, occ.resolved_at
                                        ));
                                    }
                                }
                            });
                    }

                    ui.add_space(4.0);
                    // Reminder checkbox + Calendar + Time Picker
                    let mut has_reminder = reminder_at.is_some();
                    if ui.checkbox(&mut has_reminder, "Reminder").changed() {
                        let next_rem = if has_reminder {
                            let base_d = due_date.or(start_date).unwrap_or(today);
                            let t = NaiveTime::from_hms_opt(
                                u32::from(self.reminder_time_hour),
                                u32::from(self.reminder_time_min),
                                0,
                            )
                            .unwrap_or_default();
                            Some(NaiveDateTime::new(base_d, t))
                        } else {
                            None
                        };
                        if self.workspace.set_reminder(id, next_rem).is_ok() {
                            self.reminder_draft = next_rem.map_or_else(String::new, |v| {
                                v.format("%Y-%m-%d %H:%M").to_string()
                            });
                            self.mark_dirty();
                        }
                    }

                    let rem_date = reminder_at.map(|dt| dt.date());
                    let mut rh = reminder_at.map_or(self.reminder_time_hour, |dt| dt.hour() as u8);
                    let mut rm = reminder_at.map_or(self.reminder_time_min, |dt| dt.minute() as u8);
                    let rem_w = (ui.available_width() - 4.0).max(120.0);
                    if let Some((picked_d, new_h, new_m)) = self.render_datetime_picker_combo(
                        ui,
                        ("reminder_cal", id.0),
                        rem_date,
                        &mut rh,
                        &mut rm,
                        true,
                        today,
                        rem_w,
                    ) {
                        self.reminder_time_hour = new_h;
                        self.reminder_time_min = new_m;
                        let next_dt = picked_d.map(|d| {
                            let t = NaiveTime::from_hms_opt(u32::from(new_h), u32::from(new_m), 0)
                                .unwrap_or_default();
                            NaiveDateTime::new(d, t)
                        });
                        if self.workspace.set_reminder(id, next_dt).is_ok() {
                            self.reminder_draft = next_dt.map_or_else(String::new, |v| {
                                v.format("%Y-%m-%d %H:%M").to_string()
                            });
                            self.mark_dirty();
                        }
                    }

                    let is_missed = self.workspace.missed_reminders(now).contains(&id);
                    if is_missed {
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                egui::Color32::from_rgb(220, 38, 38),
                                "🔔 Reminder overdue!",
                            );
                            if ui.small_button("Dismiss").clicked()
                                && self.workspace.dismiss_reminder(id).is_ok()
                            {
                                self.mark_dirty();
                            }
                            ui.menu_button("Snooze", |ui| {
                                if ui.button("5 min").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::minutes(5),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("15 min").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::minutes(15),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("30 min").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::minutes(30),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("1 hour").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::hours(1),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("Tomorrow 9:00 AM").clicked() {
                                    if let Ok(until) =
                                        self.workspace.snooze_reminder_tomorrow_morning(id, now)
                                    {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("1 day").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::days(1),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                            });
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.weak("Alerts: (none)");
                            ui.menu_button("Quick reminder", |ui| {
                                if ui.button("In 15 minutes").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::minutes(15),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("In 1 hour").clicked() {
                                    if let Ok(until) = self.workspace.snooze_reminder_by(
                                        id,
                                        now,
                                        ChronoDuration::hours(1),
                                    ) {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                                if ui.button("Tomorrow 9:00 AM").clicked() {
                                    if let Ok(until) =
                                        self.workspace.snooze_reminder_tomorrow_morning(id, now)
                                    {
                                        self.reminder_draft =
                                            until.format("%Y-%m-%d %H:%M").to_string();
                                        self.mark_dirty();
                                    }
                                    ui.close();
                                }
                            });
                        });
                    }
                });
        }
    }
}
