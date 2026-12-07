use super::*;

impl DesktopApp {
    pub(super) fn render_rapid_task_entry_window(&mut self, ctx: &egui::Context) {
        if !self.show_rapid_task_entry {
            return;
        }
        let mut open = self.show_rapid_task_entry;
        let mut close_clicked = false;
        let mut add_task = false;

        egui::Window::new("Rapid Task Entry")
            .open(&mut open)
            .resizable(false)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Quickly capture tasks into your workspace:").weak());
                ui.add_space(4.0);

                let text_edit = egui::TextEdit::singleline(&mut self.rapid_task_title)
                    .hint_text("Enter task title (supports @Context, -Start, =Due, *Effort)...");
                let resp = ui.add_sized([ui.available_width(), 26.0], text_edit);
                resp.request_focus();

                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    add_task = true;
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label("Add to:");
                    let sel_label = if let Some(pid) = self.rapid_task_parent {
                        if let Some(t) = self.workspace.tasks.get(&pid) {
                            format!("Task: {}", t.title)
                        } else {
                            "Root (Top Level)".to_string()
                        }
                    } else {
                        "Root (Top Level)".to_string()
                    };

                    egui::ComboBox::from_id_salt("rapid_entry_parent_combo")
                        .selected_text(sel_label)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.rapid_task_parent,
                                None,
                                "Root (Top Level)",
                            );
                            if let Some(inbox_id) = self.workspace.inbox_id() {
                                ui.selectable_value(
                                    &mut self.rapid_task_parent,
                                    Some(inbox_id),
                                    "Inbox",
                                );
                            }
                            if let Some(sel) = self.selected {
                                if let Some(t) = self.workspace.tasks.get(&sel) {
                                    let name = format!("Selected: {}", t.title);
                                    ui.selectable_value(
                                        &mut self.rapid_task_parent,
                                        Some(sel),
                                        name,
                                    );
                                }
                            }
                        });
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Add Task (Enter)").clicked() {
                        add_task = true;
                    }
                    if ui.button("Done (Esc)").clicked() {
                        close_clicked = true;
                    }
                });
            });

        if add_task && !self.rapid_task_title.trim().is_empty() {
            let title = self.rapid_task_title.trim().to_string();
            let parent = self.rapid_task_parent;
            match self
                .workspace
                .import_outline_with_options(parent, &title, true)
            {
                Ok(created) => {
                    if let Some(&first_id) = created.first() {
                        self.select(first_id);
                    }
                    self.mark_dirty();
                    self.notice = Some(format!("Added task \"{title}\"."));
                    self.rapid_task_title.clear();
                }
                Err(err) => {
                    self.notice = Some(format!("Failed to add task: {err}"));
                }
            }
        }

        if close_clicked {
            open = false;
        }
        self.show_rapid_task_entry = open;
    }

    pub(super) fn render_keyboard_shortcuts_window(&mut self, ctx: &egui::Context) {
        if !self.show_shortcuts_modal {
            return;
        }
        let mut open = self.show_shortcuts_modal;
        let mut close_clicked = false;
        egui::Window::new("Keyboard Shortcuts")
            .open(&mut open)
            .resizable(true)
            .default_size([560.0, 480.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Navigation");
                    egui::Grid::new("shortcuts_nav_grid")
                        .striped(true)
                        .min_col_width(180.0)
                        .show(ui, |ui| {
                            ui.strong("Up / Down");
                            ui.label("Navigate tasks");
                            ui.end_row();
                            ui.strong("Left / Right");
                            ui.label("Collapse / Expand selected subtasks");
                            ui.end_row();
                            ui.strong("Alt+Up / Alt+Down");
                            ui.label("Select previous / next sibling");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+Alt+Up / Down");
                            ui.label("Select previous / next project");
                            ui.end_row();
                            ui.strong("Alt+F1");
                            ui.label("Toggle Task Views Pane");
                            ui.end_row();
                            ui.strong("Alt+F2");
                            ui.label("Toggle Properties Pane");
                            ui.end_row();
                            ui.strong("Alt+Q");
                            ui.label("Toggle View / Edit Task Properties");
                            ui.end_row();
                            ui.strong("Alt+1");
                            ui.label("Jump to Task Notes in Properties");
                            ui.end_row();
                            ui.strong("F12");
                            ui.label("Toggle Full Screen");
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    ui.heading("Task Operations");
                    egui::Grid::new("shortcuts_tasks_grid")
                        .striped(true)
                        .min_col_width(180.0)
                        .show(ui, |ui| {
                            ui.strong("Space");
                            ui.label("Complete / Uncomplete selected task");
                            ui.end_row();
                            ui.strong("Ins / Alt+Enter");
                            ui.label("New Task");
                            ui.end_row();
                            ui.strong("Shift+Alt+Enter");
                            ui.label("New Subtask");
                            ui.end_row();
                            ui.strong("Del / Backspace");
                            ui.label("Delete task");
                            ui.end_row();
                            ui.strong("Alt+Shift+Up / Down");
                            ui.label("Move task up / down");
                            ui.end_row();
                            ui.strong("Alt+Shift+Left / Right");
                            ui.label("Promote (outdent) / Demote (indent)");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+D");
                            ui.label("Duplicate task");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+R");
                            ui.label("Zoom In to selected task branch");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+Alt+R");
                            ui.label("Zoom Out to full workspace");
                            ui.end_row();
                        });

                    ui.add_space(10.0);
                    ui.heading("Search, Views & Tools");
                    egui::Grid::new("shortcuts_tools_grid")
                        .striped(true)
                        .min_col_width(180.0)
                        .show(ui, |ui| {
                            ui.strong("Cmd/Ctrl+F");
                            ui.label("Find / Search");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+L");
                            ui.label("Quick Text Filter");
                            ui.end_row();
                            ui.strong("F5");
                            ui.label("Refresh workspace");
                            ui.end_row();
                            ui.strong("F6 / F7");
                            ui.label("Collapse All / Expand All");
                            ui.end_row();
                            ui.strong("F8");
                            ui.label("Manage Contexts");
                            ui.end_row();
                            ui.strong("F9");
                            ui.label("Sync Now");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+Shift+0..9");
                            ui.label("Set Bookmark 0..9");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+0..9");
                            ui.label("Jump to Bookmark 0..9");
                            ui.end_row();
                            ui.strong("Cmd/Ctrl+. / Cmd/Ctrl+,");
                            ui.label("Next / Previous Bookmark");
                            ui.end_row();
                        });
                });
                ui.add_space(8.0);
                if ui.button("Close").clicked() {
                    close_clicked = true;
                }
            });
        if close_clicked {
            open = false;
        }
        self.show_shortcuts_modal = open;
    }

    pub(super) fn render_sync_log_window(&mut self, ctx: &egui::Context) {
        if !self.show_sync_log_modal {
            return;
        }
        let mut open = self.show_sync_log_modal;
        let mut do_sync = false;
        let mut clear_log = false;

        egui::Window::new("Synchronization Log")
            .open(&mut open)
            .resizable(true)
            .default_size([540.0, 360.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Sync Now (F9)").clicked() {
                        do_sync = true;
                    }
                    if ui.button("Clear Log").clicked() {
                        clear_log = true;
                    }
                });
                ui.separator();

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.sync_logs.is_empty() {
                            ui.weak("No synchronization events recorded.");
                        } else {
                            for entry in &self.sync_logs {
                                ui.monospace(entry);
                            }
                        }
                    });
            });

        if do_sync {
            self.persist(false);
            self.sync_logs.push(format!(
                "[{}] Sync completed successfully.",
                Local::now().format("%Y-%m-%d %H:%M:%S")
            ));
            self.notice = Some("Synchronization completed.".into());
        }
        if clear_log {
            self.sync_logs.clear();
        }
        self.show_sync_log_modal = open;
    }

    pub(super) fn render_help_topics_window(&mut self, ctx: &egui::Context) {
        if !self.show_help_modal {
            return;
        }
        let mut open = self.show_help_modal;
        let mut close_clicked = false;
        egui::Window::new("Help Topics - MLoCraft")
            .open(&mut open)
            .resizable(true)
            .default_size([680.0, 480.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("MLoCraft Help & User Guide");
                    ui.label("MLoCraft is an independent, high-performance, keyboard-driven task manager and outliner inspired by classic GTD workflows.");
                    ui.add_space(8.0);

                    ui.collapsing("1. Task Hierarchy & Outlining", |ui| {
                        ui.label("• Tasks can be nested infinitely to form projects, subtasks, and checklists.");
                        ui.label("• Use Alt+Shift+Left / Right to promote or demote tasks within the hierarchy.");
                        ui.label("• Folders are organization containers; Projects can be Parallel (all tasks active) or Sequential (one task active at a time).");
                    });

                    ui.collapsing("2. Views & To-Do Sorting", |ui| {
                        ui.label("• Outline: Displays the entire hierarchy of all your tasks.");
                        ui.label("• Active Actions: The core To-Do view, showing only tasks that are unblocked and ready for immediate action.");
                        ui.label("• Inbox: Tasks without a parent or explicitly categorized as inbox items.");
                        ui.label("• Starred: Quick focus list for prioritized items.");
                        ui.label("• Goals & Review: Periodic review views for weekly, monthly, and yearly goals.");
                    });

                    ui.collapsing("3. Contexts & Flags", |ui| {
                        ui.label("• Contexts (@Home, @Work, @Computer, @Errands) specify where or under what conditions an action can be performed.");
                        ui.label("• Contexts support opening hours and days of week; outside open hours, actions are automatically deferred.");
                        ui.label("• Flags provide fast visual tagging by color.");
                    });

                    ui.collapsing("4. Due Dates, Start Dates & Recurrence", |ui| {
                        ui.label("• Start dates defer tasks until the designated date.");
                        ui.label("• Due dates trigger urgent highlighting and overdue reminders.");
                        ui.label("• Recurrence rules support daily, weekly, monthly, yearly patterns, with regeneration based on due date or completion date.");
                    });

                    ui.collapsing("5. Triggers & Auto-Formatting", |ui| {
                        ui.label("• Triggers & Actions automate workflows when tasks are completed or modified.");
                        ui.label("• Auto-formatting rules style task titles with custom colors, bold, italics, or strikethrough based on condition filters.");
                    });

                    ui.collapsing("6. Native macOS & Cross-Platform Integration", |ui| {
                        ui.label("• On macOS, menus integrate directly into the native system top bar (NSApp.mainMenu).");
                        ui.label("• In-window menu bar can be toggled on/off in Options -> Appearance.");
                    });
                });
                ui.add_space(8.0);
                if ui.button("Close").clicked() {
                    close_clicked = true;
                }
            });
        if close_clicked {
            open = false;
        }
        self.show_help_modal = open;
    }

    pub(super) fn render_about_modal(&mut self, ctx: &egui::Context) {
        if !self.show_about_modal {
            return;
        }
        let mut open = self.show_about_modal;
        let mut close_clicked = false;
        egui::Window::new("About MLoCraft")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_size([480.0, 300.0])
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.heading("MLoCraft");
                    ui.label(
                        egui::RichText::new("Version 0.1.0")
                            .color(ui.visuals().weak_text_color())
                            .size(12.0),
                    );
                    ui.label(
                        egui::RichText::new("Independent Keyboard-Driven GTD Outliner")
                            .strong()
                            .size(13.0),
                    );
                });
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                ui.label(
                    "MLoCraft is an independently developed task manager written in Rust. \
                     It provides hierarchical task outlining, sequential and parallel projects, \
                     open-hours contexts, rule-based formatting, and multi-pane dashboards.",
                );
                ui.add_space(12.0);

                ui.group(|ui| {
                    ui.label(egui::RichText::new("Legal Notice").strong().size(12.0));
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(
                            "MLoCraft is an independently developed task manager written in Rust. \
                             It is not affiliated with, endorsed by, or sponsored by MyLifeOrganized or its developers.",
                        )
                        .size(11.5)
                        .color(ui.visuals().weak_text_color()),
                    );
                });

                ui.add_space(14.0);
                ui.vertical_centered(|ui| {
                    if ui.button("Close").clicked() {
                        close_clicked = true;
                    }
                });
                ui.add_space(4.0);
            });
        if close_clicked {
            open = false;
        }
        self.show_about_modal = open;
    }
}
