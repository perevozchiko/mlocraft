use super::*;

impl DesktopApp {
    pub(super) fn inspector(&mut self, ui: &mut egui::Ui) {
        if self.multi_selected.len() > 1 {
            self.render_batch_inspector(ui);
            return;
        }
        let active_blue = egui::Color32::from_rgb(56, 146, 224);
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(8, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    // Tab 1: View Task Properties (Preview mode)
                    let (t1_rect, t1_resp) =
                        ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
                    let t1_col = if !self.inspector_edit_mode {
                        ui.visuals().strong_text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    paint_nav_icon(
                        ui.painter(),
                        t1_rect.shrink2(egui::vec2(4.0, 3.0)),
                        NavIcon::InspectorPropsTab,
                        t1_col,
                    );
                    if !self.inspector_edit_mode {
                        ui.painter().line_segment(
                            [
                                egui::pos2(t1_rect.left() + 2.0, t1_rect.bottom()),
                                egui::pos2(t1_rect.right() - 2.0, t1_rect.bottom()),
                            ],
                            egui::Stroke::new(2.5_f32, active_blue),
                        );
                    }
                    if t1_resp
                        .on_hover_text("View Task Properties (Alt+Q)")
                        .clicked()
                    {
                        self.inspector_edit_mode = false;
                    }

                    // Tab 2: Edit Task Properties (Edit mode)
                    let (t2_rect, t2_resp) =
                        ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
                    let t2_col = if self.inspector_edit_mode {
                        ui.visuals().strong_text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    paint_nav_icon(
                        ui.painter(),
                        t2_rect.shrink2(egui::vec2(4.0, 3.0)),
                        NavIcon::InspectorNotesTab,
                        t2_col,
                    );
                    if self.inspector_edit_mode {
                        ui.painter().line_segment(
                            [
                                egui::pos2(t2_rect.left() + 2.0, t2_rect.bottom()),
                                egui::pos2(t2_rect.right() - 2.0, t2_rect.bottom()),
                            ],
                            egui::Stroke::new(2.5_f32, active_blue),
                        );
                    }
                    if t2_resp
                        .on_hover_text("Edit Task Properties (Alt+Q)")
                        .clicked()
                    {
                        self.inspector_edit_mode = true;
                    }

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
                    });
                });
            });

        if self.inspector_edit_mode {
            self.inspector_editor(ui);
        } else {
            self.render_view_task_properties(ui);
        }
    }

    pub(super) fn render_view_task_properties(&mut self, ui: &mut egui::Ui) {
        let is_dark = self.theme == AppTheme::Dark;
        let dot_col = if is_dark {
            egui::Color32::from_rgb(75, 78, 82)
        } else {
            egui::Color32::from_rgb(190, 195, 202)
        };
        let icon_col = if is_dark {
            egui::Color32::from_rgb(175, 180, 185)
        } else {
            egui::Color32::from_rgb(100, 105, 112)
        };
        let active_blue = egui::Color32::from_rgb(56, 146, 224);

        let valid_id = self
            .selected
            .filter(|id| self.workspace.tasks.contains_key(id));
        let Some(id) = valid_id else {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.weak("(no selection)");
                });
            return;
        };

        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };

        let title = task.title.clone();
        let notes = task.notes.clone();
        let start_date = task.dates.start;
        let due_date = task.dates.due;
        let created_at = task.created_at;
        let modified_at = task.modified_at;
        let today = Local::now().date_naive();
        let now = Local::now().naive_local();
        let contexts = task.contexts.clone();
        let flag = task.flag;
        let goal = task.goal;
        let project_mode = task.project_mode;
        let effort_points = task.effort_points;
        let is_project = task.kind == TaskKind::Project;
        let starred = task.starred;
        let is_completed = task.status == TaskStatus::Completed;

        let action_str = if is_completed {
            "Completed".to_owned()
        } else {
            match self.workspace.action_blockers(id, today) {
                Ok(blockers) if blockers.is_empty() => "Active Action".to_owned(),
                Ok(blockers) => blockers
                    .first()
                    .map_or_else(|| "Inactive".to_owned(), |b| self.blocker_text(b)),
                Err(_) => "Inactive".to_owned(),
            }
        };

        let mut nav_target = None;

        egui::ScrollArea::vertical()
            .id_salt("inspector_view_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        // 1. Task Title (Clicking switches to Edit mode)
                        let title_resp = ui.add(
                            egui::Label::new(
                                egui::RichText::new(&title)
                                    .font(egui::FontId::proportional(15.0))
                                    .strong(),
                            )
                            .sense(egui::Sense::click()),
                        );
                        if title_resp
                            .on_hover_text("Click to edit task properties")
                            .clicked()
                        {
                            self.inspector_edit_mode = true;
                        }

                        // 2. Dotted horizontal line below title
                        let line_y = ui.cursor().top() + 4.0;
                        let left_x = ui.max_rect().left();
                        let right_x = ui.max_rect().right();
                        let mut x = left_x;
                        while x < right_x {
                            ui.painter().line_segment(
                                [
                                    egui::pos2(x, line_y),
                                    egui::pos2((x + 2.5).min(right_x), line_y),
                                ],
                                egui::Stroke::new(1.0_f32, dot_col),
                            );
                            x += 5.5;
                        }
                        ui.add_space(10.0);

                        // 3. Notes Body (rendered formatted notes, clicking empty or double-clicking switches to Edit)
                        if notes.trim().is_empty() {
                            let empty_resp = ui.add(
                                egui::Label::new(
                                    egui::RichText::new("(No notes - click to edit)")
                                        .italics()
                                        .color(ui.visuals().weak_text_color()),
                                )
                                .sense(egui::Sense::click()),
                            );
                            if empty_resp.on_hover_text("Click to edit notes").clicked() {
                                self.inspector_edit_mode = true;
                            }
                        } else if self.appearance.markdown_notes {
                            if let Some(target) = render_markdown_notes(ui, &notes) {
                                nav_target = Some(target);
                            }
                        } else {
                            ui.label(&notes);
                        }

                        // Backlinks
                        let backlinks = self.workspace.find_task_referencing_tasks(id);
                        if !backlinks.is_empty() {
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.weak("Referenced by:");
                                for ref_id in backlinks {
                                    if let Some(ref_task) = self.workspace.tasks.get(&ref_id) {
                                        let resp = ui.link(&ref_task.title);
                                        if resp.clicked() {
                                            nav_target = Some(ref_id);
                                        }
                                        resp.on_hover_text(format!("Jump to task #{}", ref_id.0));
                                    }
                                }
                            });
                        }

                        // Separator before Dates
                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(8.0);

                        // 4. Dates Section (Calendar icon + Start & Due columns)
                        ui.horizontal(|ui| {
                            let (icon_rect, icon_resp) = ui
                                .allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
                            paint_calendar_grid_icon(ui.painter(), icon_rect, icon_col);
                            if icon_resp
                                .on_hover_text("Click to edit task timing and dates (Alt+Q)")
                                .clicked()
                            {
                                self.inspector_edit_mode = true;
                            }
                            ui.add_space(8.0);

                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.strong("Start");
                                        if let Some(new_start) = self.render_interactive_due_cell(
                                            ui,
                                            ("view_prop_start", id.0),
                                            start_date,
                                            today,
                                        ) {
                                            self.update_dates(id, new_start, due_date);
                                        }
                                    });
                                    ui.add_space(20.0);
                                    ui.vertical(|ui| {
                                        ui.strong("Due");
                                        if let Some(new_due) = self.render_interactive_due_cell(
                                            ui,
                                            ("view_prop_due", id.0),
                                            due_date,
                                            today,
                                        ) {
                                            let mut next_start = start_date;
                                            if self.lock_period {
                                                if let (Some(old_d), Some(new_d), Some(old_s)) =
                                                    (due_date, new_due, start_date)
                                                {
                                                    let delta = new_d - old_d;
                                                    next_start = Some(old_s + delta);
                                                }
                                            }
                                            self.update_dates(id, next_start, new_due);
                                        }
                                    });
                                });
                            });
                        });

                        // Separator before Metadata
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);

                        // 5. Metadata / Information Section (Info icon + Created, Modified, Action)
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui
                                .allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                            paint_info_circle_icon(ui.painter(), icon_rect, icon_col);
                            ui.add_space(8.0);

                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.strong("Created");
                                        let created_str = match created_at {
                                            Some(at) => format!(
                                                "{}\n({})",
                                                at.format("%m/%d/%Y %-I:%M %p"),
                                                relative_age(now, at)
                                            ),
                                            None => "-".to_owned(),
                                        };
                                        ui.label(created_str);
                                    });
                                    ui.add_space(32.0);
                                    ui.vertical(|ui| {
                                        ui.strong("Modified");
                                        let modified_str = match modified_at {
                                            Some(at) => format!(
                                                "{}\n({})",
                                                at.format("%m/%d/%Y %-I:%M %p"),
                                                relative_age(now, at)
                                            ),
                                            None => "-".to_owned(),
                                        };
                                        ui.label(modified_str);
                                    });
                                });

                                ui.add_space(6.0);
                                ui.strong("Action");
                                ui.label(&action_str);
                            });
                        });

                        // 6. Additional properties if present (Contexts, Flag, Goal, Project, Effort, Starred)
                        if !contexts.is_empty()
                            || flag.is_some()
                            || goal != GoalKind::None
                            || is_project
                            || effort_points.is_some()
                            || starred
                        {
                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);

                            ui.vertical(|ui| {
                                if !contexts.is_empty() {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.strong("Contexts:");
                                        for cid in &contexts {
                                            if let Some(ctx_obj) = self.workspace.contexts.get(cid)
                                            {
                                                ui.colored_label(
                                                    active_blue,
                                                    format!("@{}", ctx_obj.name),
                                                );
                                            }
                                        }
                                    });
                                    ui.add_space(3.0);
                                }
                                if let Some(fl) = flag {
                                    ui.horizontal(|ui| {
                                        ui.strong("Flag:");
                                        ui.label(format!("{fl:?}"));
                                    });
                                    ui.add_space(3.0);
                                }
                                if goal != GoalKind::None {
                                    ui.horizontal(|ui| {
                                        ui.strong("Goal:");
                                        let g_str = match goal {
                                            GoalKind::Week => "Weekly Goal",
                                            GoalKind::Month => "Monthly Goal",
                                            GoalKind::Year => "Yearly Goal",
                                            GoalKind::None => "",
                                        };
                                        ui.label(g_str);
                                    });
                                    ui.add_space(3.0);
                                }
                                if is_project {
                                    ui.horizontal(|ui| {
                                        ui.strong("Project:");
                                        let pm_str = match project_mode {
                                            ProjectMode::Parallel => "Parallel",
                                            ProjectMode::Sequential => "Sequential",
                                        };
                                        ui.label(pm_str);
                                    });
                                    ui.add_space(3.0);
                                }
                                if let Some(eff) = effort_points {
                                    ui.horizontal(|ui| {
                                        ui.strong("Effort:");
                                        ui.label(format!("{eff} pts"));
                                    });
                                    ui.add_space(3.0);
                                }
                                if starred {
                                    ui.horizontal(|ui| {
                                        ui.strong("Starred:");
                                        ui.label("★ Yes");
                                    });
                                }
                            });
                        }
                    });
            });

        if let Some(target) = nav_target {
            self.navigate_to_task(target);
        }
    }

    pub(super) fn get_active_notes_selection(
        &self,
        ctx: &egui::Context,
        edit_id: egui::Id,
    ) -> [usize; 2] {
        if let Some(state) = egui::text_edit::TextEditState::load(ctx, edit_id) {
            if let Some(r) = state.cursor.char_range() {
                return [
                    r.primary.index.min(r.secondary.index),
                    r.primary.index.max(r.secondary.index),
                ];
            }
        }
        if let Some(sel) = self.notes_selection {
            return sel;
        }
        let len = self.notes_draft.chars().count();
        [len, len]
    }

    pub(super) fn apply_notes_format_action(
        &mut self,
        ctx: &egui::Context,
        id: TaskId,
        edit_id: egui::Id,
        action: NotesFormatAction,
    ) {
        let sel = self.get_active_notes_selection(ctx, edit_id);
        let (new_text, new_sel) = apply_notes_format(&self.notes_draft, Some(sel), action);
        self.notes_draft = new_text;
        let _ = self.workspace.set_notes(id, self.notes_draft.clone());
        self.mark_dirty();
        self.notes_selection = Some(new_sel);
        self.update_notes_edit_cursor(ctx, edit_id);
    }

    pub(super) fn update_notes_edit_cursor(&self, ctx: &egui::Context, edit_id: egui::Id) {
        if let Some([s, e]) = self.notes_selection {
            let mut state = egui::text_edit::TextEditState::load(ctx, edit_id).unwrap_or_default();
            let c_start = egui::text::CCursor::new(s);
            let c_end = egui::text::CCursor::new(e);
            state
                .cursor
                .set_char_range(Some(egui::text::CCursorRange::two(c_start, c_end)));
            state.store(ctx, edit_id);
            ctx.memory_mut(|m| m.request_focus(edit_id));
        }
    }
}
