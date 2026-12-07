use super::*;

impl DesktopApp {
    pub(super) fn render_date_picker_combo(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash,
        current_date: Option<NaiveDate>,
        today: NaiveDate,
        width: f32,
    ) -> Option<Option<NaiveDate>> {
        let mut dummy_hr = 9u8;
        let mut dummy_min = 0u8;
        self.render_datetime_picker_combo(
            ui,
            id_salt,
            current_date,
            &mut dummy_hr,
            &mut dummy_min,
            false,
            today,
            width,
        )
        .map(|(d, _, _)| d)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_datetime_picker_combo(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash,
        current_date: Option<NaiveDate>,
        hour: &mut u8,
        minute: &mut u8,
        with_time: bool,
        today: NaiveDate,
        width: f32,
    ) -> Option<(Option<NaiveDate>, u8, u8)> {
        let mut result: Option<(Option<NaiveDate>, u8, u8)> = None;
        let is_dark = self.theme == AppTheme::Dark;
        let field_bg = if is_dark {
            egui::Color32::from_rgb(20, 22, 24)
        } else {
            egui::Color32::from_rgb(255, 255, 255)
        };
        let border_col = if is_dark {
            egui::Color32::from_rgb(76, 80, 84)
        } else {
            egui::Color32::from_rgb(185, 192, 200)
        };
        let btn_bg = if is_dark {
            egui::Color32::from_rgb(235, 237, 240)
        } else {
            egui::Color32::from_rgb(228, 232, 236)
        };
        let arrow_col = egui::Color32::from_rgb(45, 48, 52);
        let text_col = if is_dark {
            egui::Color32::from_rgb(225, 228, 232)
        } else {
            egui::Color32::from_rgb(24, 28, 32)
        };

        let display_str = match current_date {
            Some(d) if with_time => {
                let ampm = if *hour >= 12 { "PM" } else { "AM" };
                let h12 = match *hour % 12 {
                    0 => 12,
                    h => h,
                };
                format!(
                    "{}/{}/{} {}:{:02} {}",
                    d.month(),
                    d.day(),
                    d.year(),
                    h12,
                    *minute,
                    ampm
                )
            }
            Some(d) => d.format("%Y-%m-%d").to_string(),
            None => "(none)".to_owned(),
        };

        let total_w = width.max(90.0);
        let btn_w = 19.0;
        let box_w = total_w - btn_w;
        let row_h = 21.0;

        let (rect, resp) = ui.allocate_exact_size(egui::vec2(total_w, row_h), egui::Sense::click());
        let box_rect = egui::Rect::from_min_size(rect.min, egui::vec2(box_w, row_h));
        let btn_rect = egui::Rect::from_min_size(
            egui::pos2(rect.min.x + box_w, rect.min.y),
            egui::vec2(btn_w, row_h),
        );

        ui.painter()
            .rect_filled(box_rect, egui::CornerRadius::ZERO, field_bg);
        ui.painter().rect_stroke(
            rect,
            egui::CornerRadius::ZERO,
            egui::Stroke::new(1.0_f32, border_col),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            egui::pos2(box_rect.left() + 6.0, box_rect.center().y),
            egui::Align2::LEFT_CENTER,
            &display_str,
            egui::FontId::proportional(12.0),
            text_col,
        );

        let btn_fill = if resp.hovered() {
            egui::Color32::from_rgb(210, 224, 242)
        } else {
            btn_bg
        };
        ui.painter()
            .rect_filled(btn_rect.shrink(1.0), egui::CornerRadius::ZERO, btn_fill);
        let ac = btn_rect.center();
        ui.painter().add(egui::Shape::line(
            vec![
                egui::pos2(ac.x - 3.5, ac.y - 1.5),
                egui::pos2(ac.x, ac.y + 2.0),
                egui::pos2(ac.x + 3.5, ac.y - 1.5),
            ],
            egui::Stroke::new(1.4_f32, arrow_col),
        ));

        if resp.clicked() {
            let anchor = current_date.unwrap_or(today);
            self.calendar_year = anchor.year();
            self.calendar_month = anchor.month();
        }

        let popup_id = ui.make_persistent_id(id_salt);
        egui::Popup::menu(&resp)
            .id(popup_id)
            .width(214.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(210.0);
                ui.set_max_width(210.0);
                let month_names = [
                    "January",
                    "February",
                    "March",
                    "April",
                    "May",
                    "June",
                    "July",
                    "August",
                    "September",
                    "October",
                    "November",
                    "December",
                ];
                let m_idx = (self.calendar_month.saturating_sub(1) as usize).min(11);

                // Month & Year Header (compact fixed-width row)
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if ui
                        .add_sized([20.0, 20.0], egui::Button::new("«"))
                        .on_hover_text("Previous year")
                        .clicked()
                    {
                        self.calendar_year -= 1;
                    }
                    if ui
                        .add_sized([20.0, 20.0], egui::Button::new("‹"))
                        .on_hover_text("Previous month")
                        .clicked()
                    {
                        if self.calendar_month <= 1 {
                            self.calendar_month = 12;
                            self.calendar_year -= 1;
                        } else {
                            self.calendar_month -= 1;
                        }
                    }
                    ui.add_sized(
                        [114.0, 20.0],
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "{} {}",
                                month_names[m_idx], self.calendar_year
                            ))
                            .strong()
                            .size(12.0),
                        ),
                    );
                    if ui
                        .add_sized([20.0, 20.0], egui::Button::new("›"))
                        .on_hover_text("Next month")
                        .clicked()
                    {
                        if self.calendar_month >= 12 {
                            self.calendar_month = 1;
                            self.calendar_year += 1;
                        } else {
                            self.calendar_month += 1;
                        }
                    }
                    if ui
                        .add_sized([20.0, 20.0], egui::Button::new("»"))
                        .on_hover_text("Next year")
                        .clicked()
                    {
                        self.calendar_year += 1;
                    }
                });
                ui.separator();

                // Weekday headers + 6x7 day grid
                let first_of_month =
                    NaiveDate::from_ymd_opt(self.calendar_year, self.calendar_month, 1)
                        .unwrap_or(today);
                let start_offset = i64::from(first_of_month.weekday().num_days_from_monday());
                let grid_start = first_of_month - ChronoDuration::days(start_offset);

                egui::Grid::new(("cal_grid", popup_id))
                    .num_columns(7)
                    .min_col_width(27.0)
                    .max_col_width(27.0)
                    .spacing([2.0, 2.0])
                    .show(ui, |ui| {
                        for wd in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                            ui.add_sized(
                                [27.0, 18.0],
                                egui::Label::new(egui::RichText::new(wd).weak().size(11.0)),
                            );
                        }
                        ui.end_row();

                        for week in 0..6 {
                            for dow in 0..7 {
                                let cell_date = grid_start + ChronoDuration::days(week * 7 + dow);
                                let in_month = cell_date.month() == self.calendar_month;
                                let is_selected = current_date == Some(cell_date);
                                let is_today = cell_date == today;

                                let label_col = if is_selected {
                                    egui::Color32::WHITE
                                } else if !in_month {
                                    egui::Color32::from_rgb(115, 120, 128)
                                } else if dow >= 5 {
                                    egui::Color32::from_rgb(130, 180, 240)
                                } else {
                                    ui.visuals().text_color()
                                };

                                let mut btn = egui::Button::new(
                                    egui::RichText::new(cell_date.day().to_string())
                                        .size(11.5)
                                        .color(label_col),
                                )
                                .min_size(egui::vec2(27.0, 21.0));
                                if is_selected {
                                    btn = btn.fill(egui::Color32::from_rgb(35, 128, 220));
                                } else if is_today {
                                    btn = btn.stroke(egui::Stroke::new(
                                        1.0_f32,
                                        egui::Color32::from_rgb(82, 162, 242),
                                    ));
                                }
                                if ui.add(btn).clicked() {
                                    result = Some((Some(cell_date), *hour, *minute));
                                    if !with_time {
                                        ui.close();
                                    }
                                }
                            }
                            ui.end_row();
                        }
                    });

                // Optional Time Picker section
                if with_time {
                    ui.separator();
                    let active_d = result
                        .and_then(|(d, _, _)| d)
                        .or(current_date)
                        .unwrap_or(today);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.label(egui::RichText::new("Time:").strong());
                        let mut h_val = *hour;
                        let mut m_val = *minute;
                        let h_changed = ui
                            .add(
                                egui::DragValue::new(&mut h_val)
                                    .range(0..=23)
                                    .speed(0.2)
                                    .custom_formatter(|n, _| format!("{:02}", n as i32)),
                            )
                            .changed();
                        ui.label(":");
                        let m_changed = ui
                            .add(
                                egui::DragValue::new(&mut m_val)
                                    .range(0..=59)
                                    .speed(0.5)
                                    .custom_formatter(|n, _| format!("{:02}", n as i32)),
                            )
                            .changed();
                        if h_changed || m_changed {
                            *hour = h_val;
                            *minute = m_val;
                            result = Some((Some(active_d), *hour, *minute));
                        }
                        if ui.small_button("+15m").clicked() {
                            let total = (u32::from(*hour) * 60 + u32::from(*minute) + 15) % 1440;
                            *hour = (total / 60) as u8;
                            *minute = (total % 60) as u8;
                            result = Some((Some(active_d), *hour, *minute));
                        }
                        if ui.small_button("+1h").clicked() {
                            *hour = (*hour + 1) % 24;
                            result = Some((Some(active_d), *hour, *minute));
                        }
                    });
                    egui::Grid::new(("time_presets_grid", popup_id))
                        .num_columns(4)
                        .spacing([4.0, 2.0])
                        .show(ui, |ui| {
                            for (idx, (ph, pm, plabel)) in [
                                (8u8, 0u8, "8:00 AM"),
                                (9, 0, "9:00 AM"),
                                (12, 0, "12:00 PM"),
                                (14, 0, "2:00 PM"),
                                (17, 0, "5:00 PM"),
                                (18, 0, "6:00 PM"),
                                (20, 0, "8:00 PM"),
                                (21, 0, "9:00 PM"),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                let sel = *hour == ph && *minute == pm;
                                if ui
                                    .selectable_label(sel, egui::RichText::new(plabel).size(10.5))
                                    .clicked()
                                {
                                    *hour = ph;
                                    *minute = pm;
                                    result = Some((Some(active_d), *hour, *minute));
                                }
                                if idx % 4 == 3 {
                                    ui.end_row();
                                }
                            }
                        });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if ui.small_button("Today").clicked() {
                        self.calendar_year = today.year();
                        self.calendar_month = today.month();
                        result = Some((Some(today), *hour, *minute));
                        ui.close();
                    }
                    if ui.small_button("Tomorrow").clicked() {
                        let tmr = today + ChronoDuration::days(1);
                        result = Some((Some(tmr), *hour, *minute));
                        ui.close();
                    }
                    if ui.small_button("+7d").clicked() {
                        let nw = today + ChronoDuration::days(7);
                        result = Some((Some(nw), *hour, *minute));
                        ui.close();
                    }
                    if ui.small_button("Clear").clicked() {
                        result = Some((None, *hour, *minute));
                        ui.close();
                    }
                    if with_time {
                        if let Ok(Some(parsed_dt)) = parse_optional_datetime(&self.reminder_draft) {
                            let _ = parsed_dt;
                        }
                        if ui.small_button("OK").clicked() {
                            ui.close();
                        }
                    }
                });
            });

        result
    }
}
