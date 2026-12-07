use super::*;

impl DesktopApp {
    pub(super) fn render_editor_statistics(
        &mut self,
        ui: &mut egui::Ui,
        snapshot: &EditorSnapshot,
    ) {
        let id = snapshot.id;
        let kind = snapshot.kind;
        let completed = snapshot.completed;
        let is_trashed = snapshot.is_trashed;
        let current_parent = snapshot.current_parent;
        let siblings = snapshot.siblings.clone();
        let position = snapshot.position;
        let today = snapshot.today;
        let now = snapshot.now;
        let completed_date = snapshot.completed_date;
        let created_at = snapshot.created_at;
        let modified_at = snapshot.modified_at;
        let children_ids = snapshot.children_ids.clone();
        // =========================================================================
        // 8. TASK STATISTICS SECTION
        // =========================================================================
        if self.appearance.task_statistics
            && self.render_prop_section_header(ui, "sec_stats", "Task Statistics")
        {
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    let fmt_dt = |dt: Option<NaiveDateTime>| -> String {
                        match dt {
                            Some(at) => format!(
                                "{} ({})",
                                at.format("%m/%d/%Y %-I:%M %p"),
                                relative_age(now, at)
                            ),
                            None => String::new(),
                        }
                    };
                    egui::Grid::new(("stats_grid", id.0))
                        .num_columns(2)
                        .spacing([12.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Created:");
                            ui.label(fmt_dt(created_at));
                            ui.end_row();

                            ui.label("Modified:");
                            ui.label(fmt_dt(modified_at));
                            ui.end_row();

                            ui.label("Completed:");
                            ui.label(completed_date.map_or_else(String::new, |d| d.to_string()));
                            ui.end_row();
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_sized([68.0, 20.0], egui::Button::new("Edit..."))
                            .clicked()
                        {
                            self.show_outline_ops = !self.show_outline_ops;
                        }
                    });

                    // Subtasks count: completed | active | total
                    let total_sub = children_ids.len();
                    let done_sub = children_ids
                        .iter()
                        .filter(|cid| {
                            self.workspace
                                .tasks
                                .get(cid)
                                .is_some_and(|t| t.status == TaskStatus::Completed)
                        })
                        .count();
                    let active_sub = total_sub.saturating_sub(done_sub);

                    egui::Grid::new(("stats_bottom_grid", id.0))
                        .num_columns(2)
                        .spacing([18.0, 4.0])
                        .show(ui, |ui| {
                            ui.label("Subtasks");
                            ui.label(format!("{done_sub} | {active_sub} | {total_sub}"));
                            ui.end_row();

                            ui.label("Action:");
                            match self.workspace.action_blockers(id, today) {
                                Ok(blockers) if blockers.is_empty() => {
                                    ui.label("Active Action");
                                }
                                Ok(blockers) => {
                                    let first_reason = blockers.first().map_or_else(
                                        || "Inactive".to_owned(),
                                        |b| self.blocker_text(b),
                                    );
                                    ui.weak(first_reason);
                                }
                                Err(_) => {
                                    ui.weak("Inactive");
                                }
                            }
                            ui.end_row();
                        });

                    if self.show_outline_ops || is_trashed {
                        ui.separator();
                        ui.label(egui::RichText::new("Outline & Branch Tools").strong());
                        let mut checked = completed;
                        if kind != TaskKind::Folder
                            && ui.checkbox(&mut checked, "Completed").changed()
                        {
                            self.set_completed(id, checked);
                        }
                        let containers: Vec<_> = self
                            .workspace
                            .tasks
                            .values()
                            .filter(|t| {
                                t.id != id
                                    && (t.kind == TaskKind::Project || t.kind == TaskKind::Folder)
                            })
                            .map(|t| (t.id, t.title.clone()))
                            .collect();
                        let parent_label = self.move_parent.map_or_else(
                            || "Root".to_owned(),
                            |p| {
                                self.workspace
                                    .tasks
                                    .get(&p)
                                    .map_or_else(|| "Root".to_owned(), |t| t.title.clone())
                            },
                        );
                        ui.horizontal(|ui| {
                            ui.label("Parent:");
                            egui::ComboBox::from_id_salt(("move_parent_picker", id.0))
                                .selected_text(parent_label)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.move_parent, None, "Root");
                                    for (cid, ctitle) in containers {
                                        ui.selectable_value(
                                            &mut self.move_parent,
                                            Some(cid),
                                            ctitle,
                                        );
                                    }
                                });
                            if ui.small_button("Move").clicked() {
                                let index = match self.move_parent {
                                    Some(parent) => self
                                        .workspace
                                        .tasks
                                        .get(&parent)
                                        .map_or(0, |t| t.children.len()),
                                    None => self.workspace.roots.len(),
                                };
                                self.move_task(id, self.move_parent, index);
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui
                                .add_enabled(
                                    position.is_some_and(|pos| pos > 0),
                                    egui::Button::new("Up"),
                                )
                                .clicked()
                            {
                                if let Some(pos) = position {
                                    self.move_task(id, current_parent, pos - 1);
                                }
                            }
                            if ui
                                .add_enabled(
                                    position.is_some_and(|pos| pos + 1 < siblings.len()),
                                    egui::Button::new("Down"),
                                )
                                .clicked()
                            {
                                if let Some(pos) = position {
                                    self.move_task(id, current_parent, pos + 1);
                                }
                            }
                            if ui.small_button("Promote").clicked()
                                && self.workspace.promote_task(id).is_ok()
                            {
                                self.mark_dirty();
                            }
                            if ui.small_button("Demote").clicked()
                                && self.workspace.demote_task(id).is_ok()
                            {
                                self.mark_dirty();
                            }
                            if ui.small_button("Duplicate").clicked() {
                                if let Ok(new_id) = self.workspace.duplicate_task(id) {
                                    self.select(new_id);
                                    self.mark_dirty();
                                }
                            }
                        });

                        ui.collapsing("Clone from Template", |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Anchor:");
                                egui::ComboBox::from_id_salt(("tmpl_anchor", id.0))
                                    .selected_text(match self.template_anchor_type {
                                        AnchorDateType::Start => "Start",
                                        AnchorDateType::Due => "Due",
                                        AnchorDateType::Review => "Review",
                                    })
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(
                                            &mut self.template_anchor_type,
                                            AnchorDateType::Start,
                                            "Start",
                                        );
                                        ui.selectable_value(
                                            &mut self.template_anchor_type,
                                            AnchorDateType::Due,
                                            "Due",
                                        );
                                        ui.selectable_value(
                                            &mut self.template_anchor_type,
                                            AnchorDateType::Review,
                                            "Review",
                                        );
                                    });
                            });
                            ui.horizontal(|ui| {
                                ui.label("New date:");
                                let cur_tmpl = parse_optional_date(&self.template_new_date_draft)
                                    .ok()
                                    .flatten();
                                if let Some(picked) = self.render_date_picker_combo(
                                    ui,
                                    ("tmpl_cal", id.0),
                                    cur_tmpl,
                                    today,
                                    130.0,
                                ) {
                                    self.template_new_date_draft =
                                        picked.map_or_else(String::new, |d| d.to_string());
                                }
                            });
                            if ui.small_button("Clone branch").clicked() {
                                if let Ok(Some(new_date)) =
                                    parse_optional_date(&self.template_new_date_draft)
                                {
                                    if let Ok(new_id) =
                                        self.workspace.clone_task_branch_with_anchor(
                                            id,
                                            self.template_anchor_type,
                                            new_date,
                                        )
                                    {
                                        self.select(new_id);
                                        self.mark_dirty();
                                    }
                                }
                            }
                        });

                        if is_trashed {
                            ui.horizontal(|ui| {
                                if ui.button("Restore").clicked() {
                                    let _ = self.workspace.restore_task(id);
                                    self.mark_dirty();
                                }
                                if ui.button("Delete permanently").clicked() {
                                    let _ = self.workspace.remove_task(id);
                                    self.selected = None;
                                    self.mark_dirty();
                                }
                            });
                        }
                    }
                });
        }
    }
}
