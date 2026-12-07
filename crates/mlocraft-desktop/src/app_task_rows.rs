use super::*;

impl DesktopApp {
    pub(super) fn render_table_header(&self, ui: &mut egui::Ui) {
        let header_bg = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(241, 243, 246),
            AppTheme::Dark => egui::Color32::from_rgb(38, 40, 42),
        };
        let border_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(222, 226, 230),
            AppTheme::Dark => egui::Color32::from_rgb(56, 58, 62),
        };
        let text_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(71, 85, 105),
            AppTheme::Dark => egui::Color32::from_rgb(176, 180, 186),
        };

        let height = 22.0;
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), height),
            egui::Sense::hover(),
        );
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::ZERO, header_bg);
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, border_color),
        );

        let content_rect = rect.shrink2(egui::vec2(6.0, 0.0));
        let mut header_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        header_ui.spacing_mut().item_spacing.x = 6.0;

        if self.view == View::Review {
            let fixed_cols = 85.0 + 95.0 + 95.0 + 100.0 + 45.0 + 24.0 + 6.0 * 6.0;
            let review_tree_w = (content_rect.width() - fixed_cols).max(120.0);
            table_cell(&mut header_ui, review_tree_w, height, |ui| {
                ui.label("");
            });
            table_cell(&mut header_ui, 85.0, height, |ui| {
                ui.label(
                    egui::RichText::new("Review Every")
                        .size(11.5)
                        .color(text_color),
                );
            });
            table_cell(&mut header_ui, 95.0, height, |ui| {
                ui.label(
                    egui::RichText::new("Next Review")
                        .size(11.5)
                        .color(text_color),
                );
            });
            table_cell(&mut header_ui, 95.0, height, |ui| {
                ui.label(
                    egui::RichText::new("Last Reviewed")
                        .size(11.5)
                        .color(text_color),
                );
            });
            table_cell(&mut header_ui, 100.0, height, |ui| {
                ui.label(
                    egui::RichText::new("Mark Reviewed")
                        .size(11.5)
                        .color(text_color),
                );
            });
            table_cell(&mut header_ui, 45.0, height, |ui| {
                ui.label(egui::RichText::new("Icons").size(11.5).color(text_color));
            });
            table_cell(&mut header_ui, 24.0, height, |ui| {
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                paint_nav_icon(ui.painter(), icon_rect, NavIcon::Star, text_color);
            });
            return;
        }

        let layout = TableLayout::new(content_rect.width(), &self.columns);

        table_cell(&mut header_ui, layout.tree_width, height, |ui| {
            ui.label("");
        });
        let date_col_label = match self.view {
            View::ModifiedRecently => "Modified",
            View::CompletedRecently => "Completed",
            View::MissedReminders => "Next Alert Time",
            _ => "Due Date",
        };
        for column in self.columns.ordered_columns() {
            if !layout.visible(column) {
                continue;
            }
            table_cell(&mut header_ui, column.width(), height, |ui| {
                if column == TableColumn::Star {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    paint_nav_icon(ui.painter(), icon_rect, NavIcon::Star, text_color);
                } else {
                    let label = if column == TableColumn::DueDate {
                        date_col_label
                    } else {
                        column.label()
                    };
                    ui.label(egui::RichText::new(label).size(11.5).color(text_color));
                }
            });
        }
    }

    pub(super) fn render_goal_pill(&self, ui: &mut egui::Ui, goal: GoalKind) {
        match goal {
            GoalKind::None => {}
            GoalKind::Week => {
                let color = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(190, 24, 93),
                    AppTheme::Dark => egui::Color32::from_rgb(244, 114, 182),
                };
                ui.label(egui::RichText::new("Week").size(11.0).color(color).strong());
            }
            GoalKind::Month => {
                let color = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(16, 149, 93),
                    AppTheme::Dark => egui::Color32::from_rgb(52, 211, 153),
                };
                ui.label(
                    egui::RichText::new("Month")
                        .size(11.0)
                        .color(color)
                        .strong(),
                );
            }
            GoalKind::Year => {
                let color = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(37, 99, 235),
                    AppTheme::Dark => egui::Color32::from_rgb(96, 165, 250),
                };
                ui.label(egui::RichText::new("Year").size(11.0).color(color).strong());
            }
        }
    }

    pub(super) fn render_project_progress(&self, ui: &mut egui::Ui, id: TaskId) {
        if let Ok(progress) = self.workspace.project_progress(id) {
            if let Some(percent) = progress.percentage() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("{percent}%")).size(11.0));
                    let progress_fraction = (percent as f32) / 100.0;
                    ui.add(egui::ProgressBar::new(progress_fraction).desired_width(28.0));
                });
                return;
            }
        }
        ui.weak("—");
    }

    pub(super) fn render_date_picker_popup_contents(
        &mut self,
        ui: &mut egui::Ui,
        popup_id: egui::Id,
        current_date: Option<NaiveDate>,
        today: NaiveDate,
    ) -> Option<Option<NaiveDate>> {
        let mut picked = None;

        ui.set_width(224.0);
        ui.set_max_width(224.0);

        let dow = today.weekday().num_days_from_monday();
        let weekend = match dow {
            0..=4 => today + ChronoDuration::days((5 - dow) as i64),
            5 => today + ChronoDuration::days(1),
            _ => today + ChronoDuration::days(6),
        };
        let next_week = today + ChronoDuration::days((7 - dow) as i64);
        let in_2_weeks = today + ChronoDuration::days(14);

        // 1. Quick Presets Section
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if ui
                    .add(egui::Button::new("Today").min_size(egui::vec2(68.0, 20.0)))
                    .on_hover_text("Set to Today")
                    .clicked()
                {
                    self.calendar_year = today.year();
                    self.calendar_month = today.month();
                    picked = Some(Some(today));
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Tomorrow").min_size(egui::vec2(68.0, 20.0)))
                    .on_hover_text("Set to Tomorrow (+1 day)")
                    .clicked()
                {
                    let tmr = today + ChronoDuration::days(1);
                    self.calendar_year = tmr.year();
                    self.calendar_month = tmr.month();
                    picked = Some(Some(tmr));
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Weekend").min_size(egui::vec2(68.0, 20.0)))
                    .on_hover_text("Set to this Weekend")
                    .clicked()
                {
                    self.calendar_year = weekend.year();
                    self.calendar_month = weekend.month();
                    picked = Some(Some(weekend));
                    ui.close();
                }
            });
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if ui
                    .add(egui::Button::new("Next Week").min_size(egui::vec2(68.0, 20.0)))
                    .on_hover_text("Set to Next Monday")
                    .clicked()
                {
                    self.calendar_year = next_week.year();
                    self.calendar_month = next_week.month();
                    picked = Some(Some(next_week));
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("+2 Weeks").min_size(egui::vec2(68.0, 20.0)))
                    .on_hover_text("Set to in 2 Weeks (+14 days)")
                    .clicked()
                {
                    self.calendar_year = in_2_weeks.year();
                    self.calendar_month = in_2_weeks.month();
                    picked = Some(Some(in_2_weeks));
                    ui.close();
                }
                if ui
                    .add(egui::Button::new("Clear").min_size(egui::vec2(68.0, 20.0)))
                    .on_hover_text("Remove date (None)")
                    .clicked()
                {
                    picked = Some(None);
                    ui.close();
                }
            });
        });

        ui.separator();

        // 2. Month & Year Header (compact fixed-width row)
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
                [124.0, 20.0],
                egui::Label::new(
                    egui::RichText::new(format!("{} {}", month_names[m_idx], self.calendar_year))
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

        // 3. Weekday headers + 6x7 day grid
        let first_of_month =
            NaiveDate::from_ymd_opt(self.calendar_year, self.calendar_month, 1).unwrap_or(today);
        let start_offset = i64::from(first_of_month.weekday().num_days_from_monday());
        let grid_start = first_of_month - ChronoDuration::days(start_offset);

        egui::Grid::new(("cal_grid_contents", popup_id))
            .num_columns(7)
            .min_col_width(28.0)
            .max_col_width(28.0)
            .spacing([2.0, 2.0])
            .show(ui, |ui| {
                for wd in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                    ui.add_sized(
                        [28.0, 18.0],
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
                        .min_size(egui::vec2(28.0, 21.0));
                        if is_selected {
                            btn = btn.fill(egui::Color32::from_rgb(35, 128, 220));
                        } else if is_today {
                            btn = btn.stroke(egui::Stroke::new(
                                1.0_f32,
                                egui::Color32::from_rgb(82, 162, 242),
                            ));
                        }
                        if ui.add(btn).clicked() {
                            picked = Some(Some(cell_date));
                            ui.close();
                        }
                    }
                    ui.end_row();
                }
            });

        picked
    }

    pub(super) fn render_interactive_due_cell(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash,
        due: Option<NaiveDate>,
        today: NaiveDate,
    ) -> Option<Option<NaiveDate>> {
        let mut picked = None;
        let pill_w = ui.available_width().max(68.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(pill_w, 19.0), egui::Sense::click());

        let is_hovered = resp.hovered();

        if let Some(due_date) = due {
            let diff = due_date.signed_duration_since(today).num_days();
            let (text, bg_color, text_color) = if diff < 0 {
                let label = if diff == -1 {
                    "Yesterday".to_string()
                } else {
                    format!("{diff} days")
                };
                (
                    label,
                    egui::Color32::from_rgb(211, 47, 47),
                    egui::Color32::WHITE,
                )
            } else if diff == 0 {
                (
                    "Today".to_string(),
                    egui::Color32::from_rgb(217, 119, 6),
                    egui::Color32::WHITE,
                )
            } else if diff == 1 {
                (
                    "Tomorrow".to_string(),
                    egui::Color32::from_rgb(70, 142, 210),
                    egui::Color32::WHITE,
                )
            } else if diff <= 7 {
                (
                    format!("in {diff} days"),
                    egui::Color32::from_rgb(70, 142, 210),
                    egui::Color32::WHITE,
                )
            } else {
                (
                    due_date.format("%d.%m.%Y").to_string(),
                    egui::Color32::TRANSPARENT,
                    match self.theme {
                        AppTheme::Light => egui::Color32::from_rgb(71, 85, 105),
                        AppTheme::Dark => egui::Color32::from_rgb(148, 163, 184),
                    },
                )
            };

            if bg_color != egui::Color32::TRANSPARENT {
                let fill = if is_hovered {
                    bg_color.gamma_multiply(0.85)
                } else {
                    bg_color
                };
                ui.painter()
                    .rect_filled(rect, egui::CornerRadius::same(2), fill);
                ui.painter().text(
                    egui::pos2(rect.left() + 5.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    text,
                    egui::FontId::proportional(11.0),
                    text_color,
                );
            } else {
                if is_hovered {
                    let hover_bg = match self.theme {
                        AppTheme::Light => egui::Color32::from_rgb(225, 230, 238),
                        AppTheme::Dark => egui::Color32::from_rgb(55, 60, 68),
                    };
                    ui.painter()
                        .rect_filled(rect, egui::CornerRadius::same(2), hover_bg);
                }
                ui.painter().text(
                    egui::pos2(rect.left() + 4.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    text,
                    egui::FontId::proportional(11.0),
                    text_color,
                );
            }
        } else {
            if is_hovered {
                let hover_bg = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(235, 240, 248),
                    AppTheme::Dark => egui::Color32::from_rgb(45, 50, 58),
                };
                ui.painter()
                    .rect_filled(rect, egui::CornerRadius::same(2), hover_bg);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "+ date",
                    egui::FontId::proportional(11.0),
                    match self.theme {
                        AppTheme::Light => egui::Color32::from_rgb(100, 140, 200),
                        AppTheme::Dark => egui::Color32::from_rgb(140, 180, 230),
                    },
                );
            } else {
                let weak_col = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(190, 195, 200),
                    AppTheme::Dark => egui::Color32::from_rgb(80, 85, 90),
                };
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "—",
                    egui::FontId::proportional(11.0),
                    weak_col,
                );
            }
        }

        let resp = resp.on_hover_text(if due.is_some() {
            "Click or right-click to change date"
        } else {
            "Click or right-click to set date"
        });

        if resp.clicked() || resp.secondary_clicked() {
            let anchor = due.unwrap_or(today);
            self.calendar_year = anchor.year();
            self.calendar_month = anchor.month();
        }

        let popup_id = ui.make_persistent_id(id_salt);
        resp.context_menu(|ui| {
            if let Some(res) = self.render_date_picker_popup_contents(ui, popup_id, due, today) {
                picked = Some(res);
            }
        });

        egui::Popup::menu(&resp)
            .id(popup_id)
            .width(224.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                if let Some(res) = self.render_date_picker_popup_contents(ui, popup_id, due, today)
                {
                    picked = Some(res);
                }
            });

        picked
    }

    pub(super) fn render_importance(&self, ui: &mut egui::Ui, importance: u8) {
        if importance >= 80 {
            ui.colored_label(
                egui::Color32::from_rgb(220, 38, 38),
                egui::RichText::new("max").strong(),
            );
        } else if importance >= 50 {
            ui.colored_label(
                egui::Color32::from_rgb(234, 88, 12),
                egui::RichText::new("more").strong(),
            );
        } else if importance >= 20 {
            let text_color = match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(71, 85, 105),
                AppTheme::Dark => egui::Color32::from_rgb(148, 163, 184),
            };
            ui.colored_label(text_color, "normal");
        } else if importance > 0 {
            ui.colored_label(egui::Color32::from_rgb(37, 99, 235), "little");
        } else {
            ui.weak("—");
        }
    }
}
