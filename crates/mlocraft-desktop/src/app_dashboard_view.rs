use super::*;

impl DesktopApp {
    pub(super) fn render_dashboard_view(
        &mut self,
        ui: &mut egui::Ui,
        dashboard_id: DashboardId,
        today: NaiveDate,
    ) {
        let Some(dashboard) = self.workspace.dashboards.get(&dashboard_id).cloned() else {
            self.view = View::Outline;
            return;
        };

        // Top Toolbar
        ui.horizontal(|ui| {
            ui.heading(format!("Dashboard: {}", dashboard.name));
            ui.add_space(8.0);

            // Columns selector
            ui.label("Columns:");
            let mut cols = dashboard.columns;
            for c in 1..=4 {
                if ui.selectable_label(cols == c, c.to_string()).clicked() {
                    cols = c;
                    let mut updated = dashboard.clone();
                    updated.columns = cols;
                    let _ = self.workspace.update_dashboard(updated);
                    self.mark_dirty();
                }
            }

            ui.separator();
            if ui.button("+ Add Pane").clicked() {
                let mut updated = dashboard.clone();
                let next_pane_id = updated.panes.iter().map(|p| p.id).max().unwrap_or(0) + 1;
                updated.panes.push(DashboardPane {
                    id: next_pane_id,
                    title: format!("Pane {}", updated.panes.len() + 1),
                    target: DashboardViewTarget::Actions,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                });
                let _ = self.workspace.update_dashboard(updated);
                self.mark_dirty();
            }

            if ui.button("Manage Dashboards...").clicked() {
                self.show_manage_dashboards_modal = true;
            }
        });

        ui.separator();

        if dashboard.panes.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(40.0);
                ui.label(egui::RichText::new("This dashboard has no panes configured.").italics());
                if ui.button("+ Add First Pane").clicked() {
                    let mut updated = dashboard.clone();
                    updated.panes.push(DashboardPane {
                        id: 1,
                        title: "Active Actions".into(),
                        target: DashboardViewTarget::Actions,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    });
                    let _ = self.workspace.update_dashboard(updated);
                    self.mark_dirty();
                }
            });
            return;
        }

        let num_panes = dashboard.panes.len();
        let num_cols = dashboard.columns.clamp(1, 4).min(num_panes);

        ui.columns(num_cols, |columns_ui| {
            for (pane_idx, pane) in dashboard.panes.iter().enumerate() {
                let col_ui = &mut columns_ui[pane_idx % num_cols];
                egui::Frame::group(col_ui.style())
                    .fill(if self.theme == AppTheme::Dark {
                        egui::Color32::from_rgb(24, 28, 36)
                    } else {
                        egui::Color32::from_rgb(248, 250, 252)
                    })
                    .corner_radius(6.0)
                    .inner_margin(8.0)
                    .show(col_ui, |ui| {
                        // Header
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&pane.title).strong().size(14.0));
                            let target_tasks =
                                self.workspace.query_dashboard_target(&pane.target, today);
                            ui.colored_label(
                                egui::Color32::from_rgb(148, 163, 184),
                                format!("({})", target_tasks.len()),
                            );

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Settings / Configure popup button
                                    let cfg_btn = ui.button("⚙").on_hover_text("Configure Pane");
                                    let popup_id = ui.make_persistent_id(format!(
                                        "pane_cfg_{}_{}",
                                        dashboard_id.0, pane.id
                                    ));

                                    let mut pending_target: Option<DashboardViewTarget> = None;
                                    let mut pending_flag: Option<Option<FlagId>> = None;
                                    let mut pending_ctx: Option<Option<ContextId>> = None;
                                    let mut pending_remove = false;

                                    egui::Popup::menu(&cfg_btn)
                                        .id(popup_id)
                                        .width(220.0)
                                        .show(|ui| {
                                            ui.label(
                                                egui::RichText::new("Pane Settings").strong(),
                                            );
                                            ui.separator();

                                            let mut p_title = pane.title.clone();
                                            ui.label("Title:");
                                            if ui.text_edit_singleline(&mut p_title).changed() {
                                                let mut updated = dashboard.clone();
                                                if let Some(target_p) =
                                                    updated.panes.get_mut(pane_idx)
                                                {
                                                    target_p.title = p_title;
                                                    let _ =
                                                        self.workspace.update_dashboard(updated);
                                                    self.mark_dirty();
                                                }
                                            }

                                            ui.add_space(4.0);
                                            ui.label("Target View:");
                                            let mut cur_target = pane.target.clone();
                                            egui::ComboBox::from_id_salt(format!(
                                                "target_combo_{}",
                                                pane.id
                                            ))
                                            .selected_text(
                                                cur_target.default_title(&self.workspace),
                                            )
                                            .show_ui(ui, |ui| {
                                                for tgt in [
                                                    DashboardViewTarget::Outline,
                                                    DashboardViewTarget::Inbox,
                                                    DashboardViewTarget::Actions,
                                                    DashboardViewTarget::Starred,
                                                    DashboardViewTarget::DueSoon,
                                                    DashboardViewTarget::CompletedRecently,
                                                    DashboardViewTarget::Projects,
                                                    DashboardViewTarget::Goals,
                                                    DashboardViewTarget::Review,
                                                    DashboardViewTarget::ModifiedRecently,
                                                    DashboardViewTarget::Trash,
                                                ] {
                                                    let label =
                                                        tgt.default_title(&self.workspace);
                                                    if ui
                                                        .selectable_value(
                                                            &mut cur_target,
                                                            tgt.clone(),
                                                            label,
                                                        )
                                                        .clicked()
                                                    {
                                                        pending_target = Some(tgt);
                                                    }
                                                }
                                                for (vid, v) in &self.workspace.views {
                                                    let tgt = DashboardViewTarget::Saved(*vid);
                                                    if ui
                                                        .selectable_value(
                                                            &mut cur_target,
                                                            tgt.clone(),
                                                            format!("Saved: {}", v.name),
                                                        )
                                                        .clicked()
                                                    {
                                                        pending_target = Some(tgt);
                                                    }
                                                }
                                            });

                                            ui.add_space(4.0);
                                            ui.label("On Drop: Assign Flag:");
                                            let mut cur_flag = pane.assign_flag_on_drop;
                                            egui::ComboBox::from_id_salt(format!(
                                                "flag_combo_{}",
                                                pane.id
                                            ))
                                            .selected_text(
                                                cur_flag
                                                    .and_then(|fid| {
                                                        self.workspace.flags.get(&fid)
                                                    })
                                                    .map_or("(None)", |f| &f.name),
                                            )
                                            .show_ui(ui, |ui| {
                                                if ui
                                                    .selectable_value(
                                                        &mut cur_flag,
                                                        None,
                                                        "(None)",
                                                    )
                                                    .clicked()
                                                {
                                                    pending_flag = Some(None);
                                                }
                                                for (fid, f) in &self.workspace.flags {
                                                    if ui
                                                        .selectable_value(
                                                            &mut cur_flag,
                                                            Some(*fid),
                                                            &f.name,
                                                        )
                                                        .clicked()
                                                    {
                                                        pending_flag = Some(Some(*fid));
                                                    }
                                                }
                                            });

                                            ui.add_space(4.0);
                                            ui.label("On Drop: Assign Context:");
                                            let mut cur_ctx = pane.assign_context_on_drop;
                                            egui::ComboBox::from_id_salt(format!(
                                                "ctx_combo_{}",
                                                pane.id
                                            ))
                                            .selected_text(
                                                cur_ctx
                                                    .and_then(|cid| {
                                                        self.workspace.contexts.get(&cid)
                                                    })
                                                    .map_or("(None)", |c| &c.name),
                                            )
                                            .show_ui(ui, |ui| {
                                                if ui
                                                    .selectable_value(
                                                        &mut cur_ctx,
                                                        None,
                                                        "(None)",
                                                    )
                                                    .clicked()
                                                {
                                                    pending_ctx = Some(None);
                                                }
                                                for (cid, c) in &self.workspace.contexts {
                                                    if ui
                                                        .selectable_value(
                                                            &mut cur_ctx,
                                                            Some(*cid),
                                                            format!("@{}", c.name),
                                                        )
                                                        .clicked()
                                                    {
                                                        pending_ctx = Some(Some(*cid));
                                                    }
                                                }
                                            });

                                            ui.separator();
                                            if ui.button("❌ Remove Pane").clicked() {
                                                pending_remove = true;
                                                ui.close();
                                            }
                                        });

                                    if let Some(tgt) = pending_target {
                                        let mut updated = dashboard.clone();
                                        if let Some(target_p) = updated.panes.get_mut(pane_idx) {
                                            target_p.target = tgt;
                                            let _ = self.workspace.update_dashboard(updated);
                                            self.mark_dirty();
                                        }
                                    }
                                    if let Some(flag_opt) = pending_flag {
                                        let mut updated = dashboard.clone();
                                        if let Some(target_p) = updated.panes.get_mut(pane_idx) {
                                            target_p.assign_flag_on_drop = flag_opt;
                                            let _ = self.workspace.update_dashboard(updated);
                                            self.mark_dirty();
                                        }
                                    }
                                    if let Some(ctx_opt) = pending_ctx {
                                        let mut updated = dashboard.clone();
                                        if let Some(target_p) = updated.panes.get_mut(pane_idx) {
                                            target_p.assign_context_on_drop = ctx_opt;
                                            let _ = self.workspace.update_dashboard(updated);
                                            self.mark_dirty();
                                        }
                                    }
                                    if pending_remove {
                                        let mut updated = dashboard.clone();
                                        updated.panes.remove(pane_idx);
                                        let _ = self.workspace.update_dashboard(updated);
                                        self.mark_dirty();
                                    }

                                    // Quick Add Task button
                                    if ui
                                        .button("+ Task")
                                        .on_hover_text("Add new task to this pane")
                                        .clicked()
                                    {
                                        let parent = if pane.target == DashboardViewTarget::Inbox {
                                            Some(self.workspace.ensure_inbox())
                                        } else {
                                            None
                                        };
                                        let default_name = format!("New task ({})", pane.title);
                                        if let Ok(tid) = self.workspace.create_task(
                                            parent,
                                            TaskKind::Task,
                                            default_name,
                                        ) {
                                            if let Some(fid) = pane.assign_flag_on_drop {
                                                let _ = self
                                                    .workspace
                                                    .set_task_flag(tid, Some(fid));
                                            }
                                            if let Some(cid) = pane.assign_context_on_drop {
                                                let _ = self
                                                    .workspace
                                                    .add_task_context(tid, cid);
                                            }
                                            self.select(tid);
                                            self.mark_dirty();
                                        }
                                    }
                                },
                            );
                        });

                        // Show indicators if automatic assignment is active
                        if pane.assign_flag_on_drop.is_some()
                            || pane.assign_context_on_drop.is_some()
                        {
                            ui.horizontal(|ui| {
                                if let Some(fid) = pane.assign_flag_on_drop {
                                    if let Some(f) = self.workspace.flags.get(&fid) {
                                        ui.colored_label(
                                            egui::Color32::from_rgb(16, 185, 129),
                                            format!("🚩 Sets: {}", f.name),
                                        );
                                    }
                                }
                                if let Some(cid) = pane.assign_context_on_drop {
                                    if let Some(c) = self.workspace.contexts.get(&cid) {
                                        ui.colored_label(
                                            egui::Color32::from_rgb(59, 130, 246),
                                            format!("@{}", c.name),
                                        );
                                    }
                                }
                            });
                        }

                        ui.separator();

                        // Scrollable list of tasks in this pane
                        let target_tasks =
                            self.workspace.query_dashboard_target(&pane.target, today);
                        egui::ScrollArea::vertical()
                            .id_salt(format!("scroll_pane_{}_{}", dashboard_id.0, pane.id))
                            .max_height(ui.available_height() - 10.0)
                            .show(ui, |ui| {
                                if target_tasks.is_empty() {
                                    ui.add_space(20.0);
                                    ui.centered_and_justified(|ui| {
                                        ui.label(
                                            egui::RichText::new("No tasks")
                                                .italics()
                                                .color(egui::Color32::GRAY),
                                        );
                                    });
                                } else {
                                    for tid in target_tasks {
                                        let Some(task) =
                                            self.workspace.tasks.get(&tid).cloned()
                                        else {
                                            continue;
                                        };
                                        let is_selected = self.selected == Some(tid);
                                        let is_completed = task.dates.completed.is_some()
                                            || task.status == TaskStatus::Completed;

                                        egui::Frame::new()
                                            .fill(if is_selected {
                                                if self.theme == AppTheme::Dark {
                                                    egui::Color32::from_rgb(37, 56, 88)
                                                } else {
                                                    egui::Color32::from_rgb(219, 234, 254)
                                                }
                                            } else {
                                                egui::Color32::TRANSPARENT
                                            })
                                            .corner_radius(4.0)
                                            .inner_margin(4.0)
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    // Completion Checkbox
                                                    let mut done = is_completed;
                                                    if ui.checkbox(&mut done, "").changed() {
                                                        self.set_completed(tid, done);
                                                    }

                                                    // Star icon
                                                    let star_label =
                                                        if task.starred { "★" } else { "☆" };
                                                    if ui
                                                        .colored_label(
                                                            if task.starred {
                                                                egui::Color32::from_rgb(
                                                                    234, 179, 8,
                                                                )
                                                            } else {
                                                                egui::Color32::GRAY
                                                            },
                                                            star_label,
                                                        )
                                                        .clicked()
                                                    {
                                                        let _ = self
                                                            .workspace
                                                            .set_starred(tid, !task.starred);
                                                        self.mark_dirty();
                                                    }

                                                    // Flag icon
                                                    if let Some(fid) = task.flag {
                                                        if let Some(f) =
                                                            self.workspace.flags.get(&fid)
                                                        {
                                                            ui.colored_label(
                                                                egui::Color32::from_rgb(
                                                                    239, 68, 68,
                                                                ),
                                                                "⚑",
                                                            )
                                                            .on_hover_text(&f.name);
                                                        }
                                                    }

                                                    // Title label
                                                    let auto_style = self.workspace.evaluate_task_style(tid, today);
                                                    let text_color = if is_completed {
                                                        egui::Color32::GRAY
                                                    } else if let Some([r, g, b]) = auto_style.color_rgb {
                                                        egui::Color32::from_rgb(r, g, b)
                                                    } else if self.theme == AppTheme::Dark {
                                                        egui::Color32::WHITE
                                                    } else {
                                                        egui::Color32::BLACK
                                                    };
                                                    let mut title_text = egui::RichText::new(
                                                        &task.title,
                                                    )
                                                    .color(text_color);
                                                    if auto_style.bold || task.kind == TaskKind::Project {
                                                        title_text = title_text.strong();
                                                    }
                                                    if auto_style.italic {
                                                        title_text = title_text.italics();
                                                    }
                                                    if auto_style.strikethrough || is_completed {
                                                        title_text = title_text.strikethrough();
                                                    }

                                                    let title_resp = ui.selectable_label(
                                                        is_selected,
                                                        title_text,
                                                    );
                                                    if title_resp.clicked() {
                                                        self.select(tid);
                                                    }
                                                    if title_resp.double_clicked() {
                                                        self.set_view(View::Outline);
                                                        self.select(tid);
                                                    }

                                                    // Contexts chips
                                                    for cid in &task.contexts {
                                                        if let Some(c) =
                                                            self.workspace.contexts.get(cid)
                                                        {
                                                            ui.colored_label(
                                                                egui::Color32::from_rgb(
                                                                    96, 165, 250,
                                                                ),
                                                                format!("@{}", c.name),
                                                            );
                                                        }
                                                    }

                                                    // Due date chip
                                                    if let Some(due) = task.dates.due {
                                                        let due_color = if due < today {
                                                            egui::Color32::from_rgb(239, 68, 68)
                                                        } else if due
                                                            <= today + ChronoDuration::days(3)
                                                        {
                                                            egui::Color32::from_rgb(249, 115, 22)
                                                        } else {
                                                            egui::Color32::GRAY
                                                        };
                                                        ui.colored_label(
                                                            due_color,
                                                            format!("📅 {due}"),
                                                        );
                                                    }

                                                    // Move / Kanban shift dropdown
                                                    if dashboard.panes.len() > 1 {
                                                        ui.with_layout(
                                                            egui::Layout::right_to_left(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                let move_btn = ui
                                                                    .small_button("→")
                                                                    .on_hover_text(
                                                                        "Move to another pane / column",
                                                                    );
                                                                let move_popup_id = ui
                                                                    .make_persistent_id(format!(
                                                                        "mv_{}_{}",
                                                                        tid.0, pane.id
                                                                    ));
                                                                egui::Popup::menu(&move_btn)
                                                                    .id(move_popup_id)
                                                                    .width(180.0)
                                                                    .show(|ui| {
                                                                        ui.label("Move task to:");
                                                                        ui.separator();
                                                                        for (other_idx, other_pane) in
                                                                            dashboard
                                                                                .panes
                                                                                .iter()
                                                                                .enumerate()
                                                                        {
                                                                            if other_idx == pane_idx {
                                                                                continue;
                                                                            }
                                                                            if ui
                                                                                .button(
                                                                                    &other_pane
                                                                                        .title,
                                                                                )
                                                                                .clicked()
                                                                            {
                                                                                let _ = self
                                                                                    .workspace
                                                                                    .move_task_to_pane(
                                                                                        tid,
                                                                                        other_pane,
                                                                                        None,
                                                                                    );
                                                                                self.mark_dirty();
                                                                                ui.close();
                                                                            }
                                                                        }
                                                                    });
                                                            },
                                                        );
                                                    }
                                                });
                                            });
                                        ui.add_space(2.0);
                                    }
                                }
                            });
                    });
            }
        });
    }
}
