use super::*;

impl DesktopApp {
    pub(super) fn render_properties_main_bar(&mut self, ui: &mut egui::Ui) -> bool {
        let props_collapsed = self.collapsed_prop_sections.contains("all_props");
        let bar_h = 25.0;
        let (bar_rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), bar_h),
            egui::Sense::hover(),
        );
        let bar_bg = match self.theme {
            AppTheme::Dark => egui::Color32::from_rgb(51, 62, 75),
            AppTheme::Light => egui::Color32::from_rgb(206, 216, 228),
        };
        ui.painter()
            .rect_filled(bar_rect, egui::CornerRadius::ZERO, bar_bg);

        let collapse_btn_rect = egui::Rect::from_min_size(
            egui::pos2(bar_rect.right() - 46.0, bar_rect.top() + 3.0),
            egui::vec2(20.0, 19.0),
        );
        let expand_btn_rect = egui::Rect::from_min_size(
            egui::pos2(bar_rect.right() - 23.0, bar_rect.top() + 3.0),
            egui::vec2(20.0, 19.0),
        );
        let left_bar_rect = egui::Rect::from_min_max(
            bar_rect.min,
            egui::pos2(collapse_btn_rect.left() - 2.0, bar_rect.bottom()),
        );

        let left_resp = ui.interact(
            left_bar_rect,
            ui.id().with("props_main_toggle"),
            egui::Sense::click(),
        );
        let collapse_all_resp = ui
            .interact(
                collapse_btn_rect,
                ui.id().with("props_collapse_all"),
                egui::Sense::click(),
            )
            .on_hover_text("Collapse all sections");
        let expand_all_resp = ui
            .interact(
                expand_btn_rect,
                ui.id().with("props_expand_all"),
                egui::Sense::click(),
            )
            .on_hover_text("Expand all sections");

        let chev_c = egui::pos2(bar_rect.left() + 11.0, bar_rect.center().y);
        let header_fg = match self.theme {
            AppTheme::Dark => egui::Color32::from_rgb(205, 214, 224),
            AppTheme::Light => egui::Color32::from_rgb(35, 45, 58),
        };
        if props_collapsed {
            ui.painter().add(egui::Shape::line(
                vec![
                    egui::pos2(chev_c.x - 2.0, chev_c.y - 4.0),
                    egui::pos2(chev_c.x + 2.5, chev_c.y),
                    egui::pos2(chev_c.x - 2.0, chev_c.y + 4.0),
                ],
                egui::Stroke::new(1.8_f32, header_fg),
            ));
        } else {
            ui.painter().add(egui::Shape::line(
                vec![
                    egui::pos2(chev_c.x - 4.0, chev_c.y - 2.0),
                    egui::pos2(chev_c.x, chev_c.y + 2.5),
                    egui::pos2(chev_c.x + 4.0, chev_c.y - 2.0),
                ],
                egui::Stroke::new(1.8_f32, header_fg),
            ));
        }
        ui.painter().text(
            egui::pos2(bar_rect.left() + 22.0, bar_rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Properties",
            egui::FontId::proportional(13.0),
            header_fg,
        );

        let icon_fg = match self.theme {
            AppTheme::Dark => egui::Color32::from_rgb(150, 162, 175),
            AppTheme::Light => egui::Color32::from_rgb(75, 88, 102),
        };
        for (r, is_plus) in [(collapse_btn_rect, false), (expand_btn_rect, true)] {
            let box_r = egui::Rect::from_min_size(
                egui::pos2(r.left() + 3.0, r.top() + 3.0),
                egui::vec2(10.0, 10.0),
            );
            ui.painter().rect_stroke(
                box_r,
                egui::CornerRadius::ZERO,
                egui::Stroke::new(1.2_f32, icon_fg),
                egui::StrokeKind::Inside,
            );
            let bc = box_r.center();
            ui.painter().line_segment(
                [egui::pos2(bc.x - 2.5, bc.y), egui::pos2(bc.x + 2.5, bc.y)],
                egui::Stroke::new(1.2_f32, icon_fg),
            );
            if is_plus {
                ui.painter().line_segment(
                    [egui::pos2(bc.x, bc.y - 2.5), egui::pos2(bc.x, bc.y + 2.5)],
                    egui::Stroke::new(1.2_f32, icon_fg),
                );
            }
        }

        if left_resp.clicked() {
            if props_collapsed {
                self.collapsed_prop_sections.remove("all_props");
            } else {
                self.collapsed_prop_sections.insert("all_props".to_owned());
            }
        }
        let all_section_keys = [
            "sec_general",
            "sec_timing",
            "sec_project",
            "sec_review",
            "sec_effort",
            "sec_deps",
            "sec_format",
            "sec_stats",
        ];
        if collapse_all_resp.clicked() {
            for k in all_section_keys {
                self.collapsed_prop_sections.insert(k.to_owned());
            }
        }
        if expand_all_resp.clicked() {
            self.collapsed_prop_sections.remove("all_props");
            for k in all_section_keys {
                self.collapsed_prop_sections.remove(k);
            }
        }
        !props_collapsed
    }

    pub(super) fn inspector_editor(&mut self, ui: &mut egui::Ui) {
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
        let dot_col = if is_dark {
            egui::Color32::from_rgb(75, 78, 82)
        } else {
            egui::Color32::from_rgb(190, 195, 202)
        };

        let valid_id = self
            .selected
            .filter(|id| self.workspace.tasks.contains_key(id));
        if valid_id.is_none() {
            self.selected = None;
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.weak("(no selection)");
                    let line_y = ui.cursor().top() + 2.0;
                    let left_x = ui.max_rect().left();
                    let right_x = ui.max_rect().right();
                    let mut x = left_x;
                    while x < right_x {
                        ui.painter().line_segment(
                            [
                                egui::pos2(x, line_y),
                                egui::pos2((x + 2.0).min(right_x), line_y),
                            ],
                            egui::Stroke::new(1.0_f32, dot_col),
                        );
                        x += 5.0;
                    }
                    ui.add_space(6.0);
                    self.render_notes_toolbar(ui, None);
                    ui.add_space(2.0);
                    let mut no_sel_notes = "(no selection)".to_owned();
                    egui::Frame::new()
                        .fill(sunken_bg)
                        .stroke(egui::Stroke::new(1.0_f32, border_col))
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.add_enabled(
                                false,
                                egui::TextEdit::multiline(&mut no_sel_notes)
                                    .desired_rows(3)
                                    .desired_width(ui.available_width())
                                    .frame(false),
                            );
                        });
                });
            if !self.render_properties_main_bar(ui) {
                return;
            }
            egui::ScrollArea::vertical()
                .id_salt("inspector_props_scroll_empty")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (key, title) in [
                        ("sec_general", "General"),
                        ("sec_timing", "Timing & Reminder"),
                        ("sec_project", "Project"),
                        ("sec_review", "Review"),
                        ("sec_effort", "Effort"),
                        ("sec_deps", "Dependencies"),
                        ("sec_format", "Format"),
                        ("sec_stats", "Task Statistics"),
                    ] {
                        if self.render_prop_section_header(ui, key, title) {
                            egui::Frame::new()
                                .inner_margin(egui::Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.weak("(no selection)");
                                });
                        }
                    }
                });
            return;
        }

        let id = valid_id.unwrap();
        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };

        let kind = task.kind;
        let completed = task.status == TaskStatus::Completed;
        let hide_in_actions = task.hide_in_actions;
        let do_not_archive = task.do_not_archive;
        let goal = task.goal;
        let is_trashed = task.deleted_at.is_some();
        let selected_contexts = task.contexts.clone();
        let dependencies = task.dependencies.clone();
        let project_mode = task.project_mode;
        let recurrence = task.recurrence;
        let occurrences = task.occurrences.clone();
        let current_parent = task.parent;
        let siblings = match current_parent {
            Some(parent) => self
                .workspace
                .tasks
                .get(&parent)
                .map_or_else(Vec::new, |parent_task| parent_task.children.clone()),
            None => self.workspace.roots.clone(),
        };
        let position = siblings.iter().position(|sibling| *sibling == id);
        let current_flag = task.flag;
        let today = Local::now().date_naive();
        let now = Local::now().naive_local();
        let start_date = task.dates.start;
        let due_date = task.dates.due;
        let completed_date = task.dates.completed;
        let reminder_at = task.reminder_at;
        let review_date = task.review_date;
        let created_at = task.created_at;
        let modified_at = task.modified_at;
        let children_ids = task.children.clone();

        // Top section: Editable Task Title + dotted underline + Rich-text toolbar + Notes editor (pinned above ScrollArea)
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let title_edit = egui::TextEdit::singleline(&mut self.title_draft)
                        .font(egui::FontId::proportional(14.5))
                        .frame(false)
                        .desired_width(ui.available_width());
                    if ui.add(title_edit).changed() && !self.title_draft.trim().is_empty() {
                        if let Err(error) = self.workspace.set_title(id, self.title_draft.clone()) {
                            self.notice = Some(format!("Could not rename task: {error}"));
                        } else {
                            self.mark_dirty();
                        }
                    }
                });

                // Subtle dotted line under title
                let line_y = ui.cursor().top() + 2.0;
                let left_x = ui.max_rect().left();
                let right_x = ui.max_rect().right();
                let mut x = left_x;
                while x < right_x {
                    ui.painter().line_segment(
                        [
                            egui::pos2(x, line_y),
                            egui::pos2((x + 2.0).min(right_x), line_y),
                        ],
                        egui::Stroke::new(1.0_f32, dot_col),
                    );
                    x += 5.0;
                }
                ui.add_space(6.0);

                // Notes formatting toolbar with crisp vector icons
                self.render_notes_toolbar(ui, Some(id));

                ui.add_space(2.0);
                egui::Frame::new()
                    .fill(sunken_bg)
                    .stroke(egui::Stroke::new(1.0_f32, border_col))
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        let notes_edit_id = egui::Id::new(("task_notes_edit", id.0));
                        let notes_edit = egui::TextEdit::multiline(&mut self.notes_draft)
                            .id(notes_edit_id)
                            .desired_rows(3)
                            .desired_width(ui.available_width())
                            .frame(false)
                            .hint_text("Description, notes, links...");
                        let resp = ui.add(notes_edit);
                        if resp.changed()
                            && self
                                .workspace
                                .set_notes(id, self.notes_draft.clone())
                                .is_ok()
                        {
                            self.mark_dirty();
                        }
                        if let Some(state) =
                            egui::text_edit::TextEditState::load(ui.ctx(), notes_edit_id)
                        {
                            if let Some(r) = state.cursor.char_range() {
                                self.notes_selection = Some([
                                    r.primary.index.min(r.secondary.index),
                                    r.primary.index.max(r.secondary.index),
                                ]);
                            }
                        }
                    });
            });

        if !self.render_properties_main_bar(ui) {
            return;
        }

        let snapshot = EditorSnapshot {
            is_dark,
            sunken_bg,
            border_col,
            id,
            kind,
            completed,
            hide_in_actions,
            do_not_archive,
            goal,
            is_trashed,
            selected_contexts,
            dependencies,
            project_mode,
            recurrence,
            occurrences,
            current_parent,
            siblings,
            position,
            current_flag,
            today,
            now,
            start_date,
            due_date,
            completed_date,
            reminder_at,
            review_date,
            created_at,
            modified_at,
            children_ids,
        };
        egui::ScrollArea::vertical()
            .id_salt("inspector_props_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                self.render_editor_general(ui, &snapshot);
                self.render_editor_timing(ui, &snapshot);
                self.render_editor_project(ui, &snapshot);
                self.render_editor_review(ui, &snapshot);
                self.render_editor_effort(ui, &snapshot);
                self.render_editor_dependencies(ui, &snapshot);
                self.render_editor_format(ui, &snapshot);
                self.render_editor_statistics(ui, &snapshot);
            });
    }
}
