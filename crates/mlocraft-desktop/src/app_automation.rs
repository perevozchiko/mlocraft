use super::*;

impl DesktopApp {
    pub(super) fn dispatch_executed_actions(&mut self, actions: &[ExecutedAction]) {
        for action in actions {
            match &action.action {
                AutomationAction::ShowNotification { message } => {
                    self.notification_toasts
                        .push((message.clone(), Instant::now()));
                }
                AutomationAction::PlaySound { sound_name } => {
                    self.notice = Some(format!("🔔 [{sound_name}] {}", action.task_title));
                    print!("\x07");
                }
                AutomationAction::OpenUrl { url } => {
                    self.notice = Some(format!("🌐 Open URL: {url}"));
                }
                AutomationAction::ExecuteCommand { command } => {
                    self.notice = Some(format!("⚙ Executed: {command}"));
                }
                _ => {}
            }
        }
    }

    pub(super) fn render_manage_dashboards_modal(&mut self, ctx: &egui::Context) {
        if !self.show_manage_dashboards_modal {
            return;
        }
        let mut open = self.show_manage_dashboards_modal;
        let mut to_delete = None;
        let mut to_duplicate = None;
        let mut to_open = None;

        egui::Window::new("Manage Dashboards")
            .open(&mut open)
            .resizable(true)
            .default_size([650.0, 420.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Dashboards");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ New Dashboard...").clicked() {
                            self.new_dashboard_name =
                                format!("Dashboard {}", self.workspace.dashboards.len() + 1);
                            self.new_dashboard_columns = 2;
                            self.new_dashboard_preset = "Daily Overview".to_owned();
                            self.show_new_dashboard_modal = true;
                        }
                    });
                });
                ui.separator();

                if self.workspace.dashboards.is_empty() {
                    ui.label(
                        egui::RichText::new(
                            "No dashboards created yet. Click '+ New Dashboard...' to create one.",
                        )
                        .italics(),
                    );
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        let dashboard_entries: Vec<(DashboardId, Dashboard)> = self
                            .workspace
                            .dashboards
                            .iter()
                            .map(|(k, v)| (*k, v.clone()))
                            .collect();

                        for (id, d) in dashboard_entries {
                            egui::Frame::group(ui.style())
                                .inner_margin(6.0)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(&d.name).strong().size(14.0));
                                        ui.colored_label(
                                            egui::Color32::from_rgb(148, 163, 184),
                                            format!(
                                                "({} columns, {} panes)",
                                                d.columns,
                                                d.panes.len()
                                            ),
                                        );

                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui.button("Delete").clicked() {
                                                    to_delete = Some(id);
                                                }
                                                if ui.button("Duplicate").clicked() {
                                                    to_duplicate = Some(id);
                                                }
                                                if ui.button("Open").clicked() {
                                                    to_open = Some(id);
                                                }
                                            },
                                        );
                                    });

                                    ui.horizontal(|ui| {
                                        ui.label("Panes:");
                                        for p in &d.panes {
                                            ui.colored_label(
                                                egui::Color32::from_rgb(59, 130, 246),
                                                format!("[{}]", p.title),
                                            );
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    });
                }
            });

        if let Some(id) = to_delete {
            let _ = self.workspace.remove_dashboard(id);
            if self.view == View::Dashboard(id) {
                self.view = View::Outline;
            }
            self.mark_dirty();
        }
        if let Some(id) = to_duplicate {
            if let Ok(new_id) = self.workspace.duplicate_dashboard(id) {
                self.set_view(View::Dashboard(new_id));
                self.mark_dirty();
            }
        }
        if let Some(id) = to_open {
            self.set_view(View::Dashboard(id));
            open = false;
        }

        self.show_manage_dashboards_modal = open;
    }

    pub(super) fn render_new_dashboard_modal(&mut self, ctx: &egui::Context) {
        if !self.show_new_dashboard_modal {
            return;
        }
        let mut open = self.show_new_dashboard_modal;
        let mut create_clicked = false;
        let mut cancel_clicked = false;

        egui::Window::new("New Dashboard")
            .open(&mut open)
            .resizable(false)
            .default_size([400.0, 260.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut self.new_dashboard_name);
                });

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Columns:");
                    for c in 1..=4 {
                        ui.selectable_value(&mut self.new_dashboard_columns, c, c.to_string());
                    }
                });

                ui.add_space(4.0);
                ui.label("Preset Layout:");
                for preset in [
                    "Daily Overview",
                    "Kanban Board",
                    "Eisenhower Matrix",
                    "Blank",
                ] {
                    ui.radio_value(&mut self.new_dashboard_preset, preset.to_string(), preset);
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Create Dashboard").clicked() {
                        create_clicked = true;
                    }
                    if ui.button("Cancel").clicked() {
                        cancel_clicked = true;
                    }
                });
            });

        if cancel_clicked {
            open = false;
        }

        if create_clicked {
            let panes = match self.new_dashboard_preset.as_str() {
                "Kanban Board" => vec![
                    DashboardPane {
                        id: 1,
                        title: "To Do".to_string(),
                        target: DashboardViewTarget::Inbox,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                    DashboardPane {
                        id: 2,
                        title: "In Progress".to_string(),
                        target: DashboardViewTarget::Starred,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                    DashboardPane {
                        id: 3,
                        title: "Done".to_string(),
                        target: DashboardViewTarget::CompletedRecently,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                ],
                "Eisenhower Matrix" => vec![
                    DashboardPane {
                        id: 1,
                        title: "Urgent & Important".to_string(),
                        target: DashboardViewTarget::Actions,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                    DashboardPane {
                        id: 2,
                        title: "Important Goals".to_string(),
                        target: DashboardViewTarget::Goals,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                ],
                "Blank" => Vec::new(),
                _ => vec![
                    DashboardPane {
                        id: 1,
                        title: "Outline".to_string(),
                        target: DashboardViewTarget::Outline,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                    DashboardPane {
                        id: 2,
                        title: "Active Actions".to_string(),
                        target: DashboardViewTarget::Actions,
                        assign_flag_on_drop: None,
                        assign_context_on_drop: None,
                    },
                ],
            };

            let cols = if self.new_dashboard_preset == "Kanban Board" {
                3
            } else {
                self.new_dashboard_columns.clamp(1, 4)
            };

            if let Ok(id) = self
                .workspace
                .add_dashboard(&self.new_dashboard_name, cols, panes)
            {
                self.set_view(View::Dashboard(id));
                self.mark_dirty();
                open = false;
            }
        }

        self.show_new_dashboard_modal = open;
    }
}
