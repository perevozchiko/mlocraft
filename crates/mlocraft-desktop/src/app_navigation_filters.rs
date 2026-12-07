use super::*;

impl DesktopApp {
    pub(super) fn render_sidebar_filter_pane(
        &mut self,
        ui: &mut egui::Ui,
        today: NaiveDate,
        header_bg: egui::Color32,
        header_fg: egui::Color32,
        header_icon_color: egui::Color32,
    ) {
        let (active_icon, active_title) = self.active_view_icon_and_title();
        egui::Frame::new()
            .fill(header_bg)
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ic_rect, _) =
                        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    paint_nav_icon(ui.painter(), ic_rect, active_icon, header_fg);
                    ui.label(
                        egui::RichText::new(active_title)
                            .size(14.0)
                            .strong()
                            .color(header_fg),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (pane_rect, pane_resp) =
                            ui.allocate_exact_size(egui::vec2(18.0, 20.0), egui::Sense::click());
                        ui.painter().rect_stroke(
                            pane_rect,
                            egui::CornerRadius::same(1),
                            egui::Stroke::new(1.2_f32, header_fg.gamma_multiply(0.75)),
                            egui::StrokeKind::Inside,
                        );
                        paint_nav_icon(
                            ui.painter(),
                            pane_rect.shrink(2.0),
                            NavIcon::PaneToggleDown,
                            header_icon_color,
                        );
                        if pane_resp.on_hover_text("Show Views list").clicked() {
                            self.sidebar_filter_open = false;
                        }
                    });
                });
            });

        // `v Filter` slate-blue header bar with `[-]` and `[+]` buttons
        let bar_h = 25.0;
        let (f_rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), bar_h),
            egui::Sense::hover(),
        );
        let f_bg = match self.theme {
            AppTheme::Dark => egui::Color32::from_rgb(47, 56, 68),
            AppTheme::Light => egui::Color32::from_rgb(200, 210, 224),
        };
        ui.painter()
            .rect_filled(f_rect, egui::CornerRadius::ZERO, f_bg);

        let collapse_btn_rect = egui::Rect::from_min_size(
            egui::pos2(f_rect.right() - 46.0, f_rect.top() + 3.0),
            egui::vec2(20.0, 19.0),
        );
        let expand_btn_rect = egui::Rect::from_min_size(
            egui::pos2(f_rect.right() - 23.0, f_rect.top() + 3.0),
            egui::vec2(20.0, 19.0),
        );
        let left_f_rect = egui::Rect::from_min_max(
            f_rect.min,
            egui::pos2(collapse_btn_rect.left() - 2.0, f_rect.bottom()),
        );
        let left_f_resp = ui.interact(
            left_f_rect,
            ui.id().with("sidebar_filter_main_bar"),
            egui::Sense::click(),
        );
        let col_all_resp = ui
            .interact(
                collapse_btn_rect,
                ui.id().with("flt_collapse_all"),
                egui::Sense::click(),
            )
            .on_hover_text("Collapse all filter sections");
        let exp_all_resp = ui
            .interact(
                expand_btn_rect,
                ui.id().with("flt_expand_all"),
                egui::Sense::click(),
            )
            .on_hover_text("Expand all filter sections");

        // Vector down-chevron `v`
        let chev_c = egui::pos2(f_rect.left() + 11.0, f_rect.center().y);
        ui.painter().add(egui::Shape::line(
            vec![
                egui::pos2(chev_c.x - 4.0, chev_c.y - 2.0),
                egui::pos2(chev_c.x, chev_c.y + 2.5),
                egui::pos2(chev_c.x + 4.0, chev_c.y - 2.0),
            ],
            egui::Stroke::new(1.8_f32, header_fg),
        ));
        let active_cnt = self.active_sidebar_filter_count();
        let flt_title = if active_cnt > 0 {
            format!("Filter ({active_cnt})")
        } else {
            "Filter".to_owned()
        };
        ui.painter().text(
            egui::pos2(f_rect.left() + 22.0, f_rect.center().y),
            egui::Align2::LEFT_CENTER,
            flt_title,
            egui::FontId::proportional(13.0),
            header_fg,
        );

        for (r, is_plus) in [(collapse_btn_rect, false), (expand_btn_rect, true)] {
            let box_r = egui::Rect::from_min_size(
                egui::pos2(r.left() + 3.0, r.top() + 3.0),
                egui::vec2(10.0, 10.0),
            );
            ui.painter().rect_stroke(
                box_r,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(1.2_f32, header_icon_color),
                egui::StrokeKind::Inside,
            );
            let bc = box_r.center();
            ui.painter().line_segment(
                [egui::pos2(bc.x - 2.5, bc.y), egui::pos2(bc.x + 2.5, bc.y)],
                egui::Stroke::new(1.2_f32, header_icon_color),
            );
            if is_plus {
                ui.painter().line_segment(
                    [egui::pos2(bc.x, bc.y - 2.5), egui::pos2(bc.x, bc.y + 2.5)],
                    egui::Stroke::new(1.2_f32, header_icon_color),
                );
            }
        }

        let all_flt_keys = [
            "flt_general",
            "flt_text",
            "flt_contexts",
            "flt_flags",
            "flt_start_date",
            "flt_advanced",
            "flt_group_sort",
        ];
        if left_f_resp.clicked() {
            self.sidebar_filter_open = false;
            return;
        }
        if col_all_resp.clicked() {
            for k in all_flt_keys {
                self.collapsed_prop_sections.insert(k.to_owned());
            }
        }
        if exp_all_resp.clicked() {
            for k in all_flt_keys {
                self.collapsed_prop_sections.remove(k);
            }
        }

        let is_dark = self.theme == AppTheme::Dark;
        let sunken_bg = if is_dark {
            egui::Color32::from_rgb(20, 22, 24)
        } else {
            egui::Color32::from_rgb(255, 255, 255)
        };
        let border_col = if is_dark {
            egui::Color32::from_rgb(76, 80, 84)
        } else {
            egui::Color32::from_rgb(185, 192, 200)
        };

        let scroll_h = (ui.available_height() - 36.0).max(80.0);
        egui::ScrollArea::vertical()
            .id_salt("sidebar_full_filter_scroll")
            .max_height(scroll_h)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // 1. General
                if self.render_prop_section_header(ui, "flt_general", "General") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_sized([88.0, 20.0], egui::Label::new("Show Actions:"));
                                egui::ComboBox::from_id_salt("flt_show_actions_combo")
                                    .width((ui.available_width() - 4.0).max(80.0))
                                    .selected_text(&self.sidebar_filter_show_actions)
                                    .show_ui(ui, |ui| {
                                        for opt in [
                                            "All",
                                            "Active",
                                            "Available",
                                            "Next Actions",
                                            "Completed",
                                        ] {
                                            if ui
                                                .selectable_label(
                                                    self.sidebar_filter_show_actions == opt,
                                                    opt,
                                                )
                                                .clicked()
                                            {
                                                self.sidebar_filter_show_actions = opt.to_owned();
                                                self.sidebar_filter_only_next =
                                                    opt == "Next Actions";
                                            }
                                        }
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.add_sized([88.0, 20.0], egui::Label::new("Show Hierarchy:"));
                                let effective_hier = self.effective_show_hierarchy();
                                let hier_txt = if effective_hier { "Yes" } else { "No" };
                                egui::ComboBox::from_id_salt("flt_show_hier_combo")
                                    .width((ui.available_width() - 4.0).max(80.0))
                                    .selected_text(hier_txt)
                                    .show_ui(ui, |ui| {
                                        if ui.selectable_label(effective_hier, "Yes").clicked() {
                                            self.sidebar_filter_show_hierarchy = true;
                                            self.sidebar_filter_hierarchy_override = true;
                                            if let View::Saved(id) = self.view {
                                                let today = Local::now().date_naive();
                                                if let Ok(tree) =
                                                    self.workspace.query_saved_view_tree(id, today)
                                                {
                                                    expand_filtered_tree_ancestors(
                                                        &mut self.expanded,
                                                        &tree,
                                                        &self.workspace,
                                                    );
                                                }
                                            }
                                        }
                                        if ui.selectable_label(!effective_hier, "No").clicked() {
                                            self.sidebar_filter_show_hierarchy = false;
                                            self.sidebar_filter_hierarchy_override = true;
                                        }
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.add_sized([88.0, 20.0], egui::Label::new("Show Completed:"));
                                let comp_txt = if !self.hide_completed { "Yes" } else { "No" };
                                egui::ComboBox::from_id_salt("flt_show_comp_combo")
                                    .width((ui.available_width() - 4.0).max(80.0))
                                    .selected_text(comp_txt)
                                    .show_ui(ui, |ui| {
                                        if ui
                                            .selectable_label(!self.hide_completed, "Yes")
                                            .clicked()
                                        {
                                            self.hide_completed = false;
                                        }
                                        if ui.selectable_label(self.hide_completed, "No").clicked()
                                        {
                                            self.hide_completed = true;
                                        }
                                    });
                            });
                        });
                }

                // 2. Text
                if self.render_prop_section_header(ui, "flt_text", "Text") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.quick_filter_text)
                                    .hint_text("Type text to filter...")
                                    .desired_width(ui.available_width()),
                            );
                            ui.add_space(3.0);
                            egui::ComboBox::from_id_salt("flt_text_scope_combo")
                                .width((ui.available_width() - 4.0).max(100.0))
                                .selected_text(&self.sidebar_filter_text_scope)
                                .show_ui(ui, |ui| {
                                    for scope in ["Title, Notes", "Title", "Notes", "Contexts"] {
                                        if ui
                                            .selectable_label(
                                                self.sidebar_filter_text_scope == scope,
                                                scope,
                                            )
                                            .clicked()
                                        {
                                            self.sidebar_filter_text_scope = scope.to_owned();
                                        }
                                    }
                                });
                        });
                }

                // 3. Contexts
                if self.render_prop_section_header(ui, "flt_contexts", "Contexts") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let op_lbl = if self.sidebar_filter_context_op_and {
                                        "AND"
                                    } else {
                                        "OR"
                                    };
                                    if ui
                                        .add(egui::Button::new(op_lbl).frame(false))
                                        .on_hover_text("Toggle AND / OR context operation")
                                        .clicked()
                                    {
                                        self.sidebar_filter_context_op_and =
                                            !self.sidebar_filter_context_op_and;
                                    }
                                    ui.weak("Operation:");
                                },
                            );
                            egui::Frame::new()
                                .fill(sunken_bg)
                                .stroke(egui::Stroke::new(1.0_f32, border_col))
                                .inner_margin(egui::Margin::same(4))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    let all_selected = self.sidebar_filter_contexts.is_empty()
                                        && !self.sidebar_filter_context_none;
                                    if ui.selectable_label(all_selected, "(all)").clicked() {
                                        self.sidebar_filter_contexts.clear();
                                        self.sidebar_filter_context_none = false;
                                    }
                                    if ui
                                        .checkbox(&mut self.sidebar_filter_context_none, "(none)")
                                        .changed()
                                        && self.sidebar_filter_context_none
                                    {
                                        self.sidebar_filter_contexts.clear();
                                    }
                                    let contexts: Vec<_> = self
                                        .workspace
                                        .contexts
                                        .values()
                                        .filter(|c| {
                                            self.sidebar_filter_include_closed_contexts
                                                || !c.always_closed
                                        })
                                        .map(|c| (c.id, c.name.clone()))
                                        .collect();
                                    for (cid, cname) in contexts {
                                        let mut on = self.sidebar_filter_contexts.contains(&cid);
                                        if ui.checkbox(&mut on, format!("@{cname}")).changed() {
                                            if on {
                                                self.sidebar_filter_context_none = false;
                                                self.sidebar_filter_contexts.insert(cid);
                                            } else {
                                                self.sidebar_filter_contexts.remove(&cid);
                                            }
                                        }
                                    }
                                });
                            ui.add_space(2.0);
                            ui.checkbox(
                                &mut self.sidebar_filter_include_closed_contexts,
                                "Include closed",
                            );
                        });
                }

                // 4. Flags
                if self.render_prop_section_header(ui, "flt_flags", "Flags") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            egui::Frame::new()
                                .fill(sunken_bg)
                                .stroke(egui::Stroke::new(1.0_f32, border_col))
                                .inner_margin(egui::Margin::same(4))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    let all_flags = self.sidebar_filter_flags.is_empty()
                                        && !self.sidebar_filter_flag_none;
                                    if ui.selectable_label(all_flags, "(all)").clicked() {
                                        self.sidebar_filter_flags.clear();
                                        self.sidebar_filter_flag_none = false;
                                    }
                                    if ui
                                        .checkbox(&mut self.sidebar_filter_flag_none, "(none)")
                                        .changed()
                                        && self.sidebar_filter_flag_none
                                    {
                                        self.sidebar_filter_flags.clear();
                                    }
                                    let flags: Vec<_> = self
                                        .workspace
                                        .flags
                                        .values()
                                        .map(|f| (f.id, f.name.clone(), f.color))
                                        .collect();
                                    for (fid, fname, fcol) in flags {
                                        let mut on = self.sidebar_filter_flags.contains(&fid);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            if ui.checkbox(&mut on, "").changed() {
                                                if on {
                                                    self.sidebar_filter_flag_none = false;
                                                    self.sidebar_filter_flags.insert(fid);
                                                } else {
                                                    self.sidebar_filter_flags.remove(&fid);
                                                }
                                            }
                                            let (fl_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(12.0, 13.0),
                                                egui::Sense::hover(),
                                            );
                                            paint_flag_icon(
                                                ui.painter(),
                                                fl_rect,
                                                flag_color_rgb(fcol),
                                            );
                                            if ui
                                                .add(
                                                    egui::Label::new(&fname)
                                                        .sense(egui::Sense::click()),
                                                )
                                                .clicked()
                                            {
                                                if on {
                                                    self.sidebar_filter_flags.remove(&fid);
                                                } else {
                                                    self.sidebar_filter_flag_none = false;
                                                    self.sidebar_filter_flags.insert(fid);
                                                }
                                            }
                                        });
                                    }
                                });
                        });
                }

                // 5. Start Date
                if self.render_prop_section_header(ui, "flt_start_date", "Start Date") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                ui.add_sized([36.0, 20.0], egui::Label::new("From"));
                                let mut has_from = self.sidebar_filter_start_from.is_some();
                                if ui.checkbox(&mut has_from, "").changed() {
                                    self.sidebar_filter_start_from = has_from.then_some(today);
                                }
                                let pw = (ui.available_width() - 2.0).max(90.0);
                                if let Some(picked) = self.render_date_picker_combo(
                                    ui,
                                    "flt_start_from_cal",
                                    self.sidebar_filter_start_from,
                                    today,
                                    pw,
                                ) {
                                    self.sidebar_filter_start_from = picked;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                ui.add_sized([36.0, 20.0], egui::Label::new("To"));
                                let mut has_to = self.sidebar_filter_start_to.is_some();
                                if ui.checkbox(&mut has_to, "").changed() {
                                    self.sidebar_filter_start_to = has_to.then_some(today);
                                }
                                let pw = (ui.available_width() - 2.0).max(90.0);
                                if let Some(picked) = self.render_date_picker_combo(
                                    ui,
                                    "flt_start_to_cal",
                                    self.sidebar_filter_start_to,
                                    today,
                                    pw,
                                ) {
                                    self.sidebar_filter_start_to = picked;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.menu_button("presets", |ui| {
                                    if ui.button("Today").clicked() {
                                        self.sidebar_filter_start_from = Some(today);
                                        self.sidebar_filter_start_to = Some(today);
                                        ui.close();
                                    }
                                    if ui.button("Next 7 days").clicked() {
                                        self.sidebar_filter_start_from = Some(today);
                                        self.sidebar_filter_start_to =
                                            Some(today + ChronoDuration::days(7));
                                        ui.close();
                                    }
                                    if ui.button("Clear dates").clicked() {
                                        self.sidebar_filter_start_from = None;
                                        self.sidebar_filter_start_to = None;
                                        ui.close();
                                    }
                                });
                                ui.checkbox(&mut self.sidebar_filter_hide_undated, "Hide Undated");
                            });
                        });
                }

                // 6. Advanced
                if self.render_prop_section_header(ui, "flt_advanced", "Advanced") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            if ui
                                .add_sized(
                                    [ui.available_width(), 22.0],
                                    egui::Button::new("Open saved view editor..."),
                                )
                                .clicked()
                            {
                                self.new_saved_draft();
                            }
                        });
                }

                // 7. Group & Sort
                if self.render_prop_section_header(ui, "flt_group_sort", "Group & Sort") {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.add_sized([62.0, 20.0], egui::Label::new("Group by..."));
                                let effective_group = self.effective_group_by().to_owned();
                                egui::ComboBox::from_id_salt("flt_group_by_combo")
                                    .width((ui.available_width() - 4.0).max(80.0))
                                    .selected_text(&effective_group)
                                    .show_ui(ui, |ui| {
                                        for g in [
                                            "(none)",
                                            "Context",
                                            "Project",
                                            "Folder",
                                            "Flag",
                                            "Goal",
                                            "Project Status",
                                        ] {
                                            if ui
                                                .selectable_label(effective_group == g, g)
                                                .clicked()
                                            {
                                                self.sidebar_filter_group_by = g.to_owned();
                                                self.sidebar_filter_group_override = true;
                                            }
                                        }
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.add_sized([62.0, 20.0], egui::Label::new("Sort..."));
                                egui::ComboBox::from_id_salt("flt_sort_by_combo")
                                    .width((ui.available_width() - 4.0).max(80.0))
                                    .selected_text(&self.sidebar_filter_sort_by)
                                    .show_ui(ui, |ui| {
                                        for s in [
                                            "Computed-Score",
                                            "Due Date",
                                            "Start Date",
                                            "Priority",
                                            "Importance",
                                            "Urgency",
                                            "Caption (A-Z)",
                                            "Starred",
                                            "Review Date",
                                            "Created Date",
                                            "Modified Date",
                                        ] {
                                            if ui
                                                .selectable_label(
                                                    self.sidebar_filter_sort_by == s,
                                                    s,
                                                )
                                                .clicked()
                                            {
                                                self.sidebar_filter_sort_by = s.to_owned();
                                            }
                                        }
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.add_sized([62.0, 20.0], egui::Label::new("2nd Sort..."));
                                egui::ComboBox::from_id_salt("flt_sec_sort_by_combo")
                                    .width((ui.available_width() - 4.0).max(80.0))
                                    .selected_text(&self.sidebar_filter_secondary_sort_by)
                                    .show_ui(ui, |ui| {
                                        for s in [
                                            "(none)",
                                            "Due Date",
                                            "Start Date",
                                            "Priority",
                                            "Importance",
                                            "Urgency",
                                            "Caption (A-Z)",
                                            "Starred",
                                            "Review Date",
                                            "Created Date",
                                            "Modified Date",
                                        ] {
                                            if ui
                                                .selectable_label(
                                                    self.sidebar_filter_secondary_sort_by == s,
                                                    s,
                                                )
                                                .clicked()
                                            {
                                                self.sidebar_filter_secondary_sort_by =
                                                    s.to_owned();
                                            }
                                        }
                                    });
                            });
                        });
                }
            });

        // Bottom `[ Save View As... ]` bar
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let save_w = if active_cnt > 0 {
                        (ui.available_width() - 56.0).max(90.0)
                    } else {
                        ui.available_width()
                    };
                    if ui
                        .add_sized([save_w, 24.0], egui::Button::new("Save View As..."))
                        .on_hover_text("Opens a saved view editor with the current text, contexts, flags, start dates, and action filter.")
                        .clicked()
                    {
                        self.saved_name = "Custom view".to_owned();
                        self.saved_text = self.quick_filter_text.clone();
                        self.saved_text_scope = match self.sidebar_filter_text_scope.as_str() {
                            "Title" => TextScope::Title,
                            "Notes" => TextScope::Notes,
                            "Contexts" => TextScope::Contexts,
                            _ => TextScope::TitleAndNotes,
                        };
                        self.saved_sort_by = view_sort_from_label(&self.sidebar_filter_sort_by);
                        self.saved_secondary_sort_by =
                            match self.sidebar_filter_secondary_sort_by.as_str() {
                                "(none)" | "" => None,
                                other => Some(view_sort_from_label(other)),
                            };
                        self.saved_group_by = view_group_from_label(self.effective_group_by());
                        self.saved_group_name.clear();
                        self.saved_order = 0;
                        self.saved_hotkey.clear();
                        self.saved_due_from.clear();
                        self.saved_due_to.clear();
                        self.saved_start_from = self.sidebar_filter_start_from.map_or_else(
                            String::new,
                            |date| date.to_string(),
                        );
                        self.saved_start_to = self.sidebar_filter_start_to.map_or_else(
                            String::new,
                            |date| date.to_string(),
                        );
                        self.saved_hide_undated = self.sidebar_filter_hide_undated;
                        self.saved_contexts = self.sidebar_filter_contexts.clone();
                        self.saved_context_mode = if self.sidebar_filter_context_op_and {
                            ContextFilterMode::All
                        } else {
                            ContextFilterMode::Any
                        };
                        self.saved_context_none = self.sidebar_filter_context_none;
                        self.saved_include_closed_contexts =
                            self.sidebar_filter_include_closed_contexts;
                        self.saved_action_mode = if self.sidebar_filter_only_next {
                            Some(ActionQueryMode::Next)
                        } else {
                            match self.sidebar_filter_show_actions.as_str() {
                                "Active" => Some(ActionQueryMode::Active),
                                "Available" => Some(ActionQueryMode::Available),
                                "Next Actions" => Some(ActionQueryMode::Next),
                                "Completed" => Some(ActionQueryMode::Completed),
                                _ => None,
                            }
                        };
                        self.saved_flags = self.sidebar_filter_flags.clone();
                        self.saved_flag_none = self.sidebar_filter_flag_none;
                        self.saved_include_projects = true;
                        self.saved_include_folders = true;
                        self.saved_hierarchy = if self.effective_show_hierarchy() {
                            ViewHierarchy::Tree
                        } else {
                            ViewHierarchy::Flat
                        };
                        self.set_view(View::NewSaved);
                    }
                    if active_cnt > 0
                        && ui
                            .add_sized([48.0, 24.0], egui::Button::new("Reset"))
                            .clicked()
                    {
                        self.reset_sidebar_filter();
                    }
                });
            });
    }
}
