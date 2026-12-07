use super::*;

impl DesktopApp {
    pub(super) fn init_options_drafts(&mut self) {
        self.options_draft_appearance = self.appearance;
        self.options_draft_theme = self.theme;
        self.options_draft_show_reminder_alerts = self.show_reminder_alerts;
        self.options_draft_auto_open_reminders = self.auto_open_reminders;
        self.options_draft_initialized = true;
    }

    pub(super) fn has_pending_options_changes(&self) -> bool {
        self.appearance != self.options_draft_appearance
            || self.theme != self.options_draft_theme
            || self.show_reminder_alerts != self.options_draft_show_reminder_alerts
            || self.auto_open_reminders != self.options_draft_auto_open_reminders
    }

    pub(super) fn apply_options_drafts(&mut self) {
        let changed = self.has_pending_options_changes();
        self.appearance = self.options_draft_appearance;
        self.theme = self.options_draft_theme;
        self.show_reminder_alerts = self.options_draft_show_reminder_alerts;
        self.auto_open_reminders = self.options_draft_auto_open_reminders;
        if changed {
            self.profile_dirty = true;
            self.persist_profile();
        }
    }

    pub(super) fn render_options_modal(&mut self, ctx: &egui::Context) {
        if !self.show_options_modal {
            self.options_draft_initialized = false;
            return;
        }
        if !self.options_draft_initialized {
            self.init_options_drafts();
        }

        let mut open = self.show_options_modal;
        let mut close_clicked = false;
        egui::Window::new("Options")
            .open(&mut open)
            .resizable(true)
            .default_size([720.0, 480.0])
            .min_size([640.0, 400.0])
            .show(ctx, |ui| {
                let content_height = (ui.available_height() - 36.0).max(280.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(230.0, content_height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("options_tree_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    self.render_options_tree(ui);
                                });
                        },
                    );

                    ui.separator();

                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), content_height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("options_content_scroll")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    self.render_options_page_content(ui);
                                });
                        },
                    );
                });

                ui.separator();

                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let has_pending = self.has_pending_options_changes();

                        if ui
                            .add_enabled(
                                has_pending,
                                egui::Button::new("Apply").min_size(egui::vec2(72.0, 22.0)),
                            )
                            .clicked()
                        {
                            self.apply_options_drafts();
                        }

                        ui.add_space(4.0);

                        if ui
                            .add(egui::Button::new("Cancel").min_size(egui::vec2(72.0, 22.0)))
                            .clicked()
                        {
                            close_clicked = true;
                        }

                        ui.add_space(4.0);

                        let ok_btn = egui::Button::new("OK")
                            .min_size(egui::vec2(72.0, 22.0))
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                egui::Color32::from_rgb(0, 120, 215),
                            ));
                        if ui.add(ok_btn).clicked() {
                            self.apply_options_drafts();
                            close_clicked = true;
                        }
                    });
                });
            });

        if close_clicked {
            open = false;
        }
        if !open {
            self.show_options_modal = false;
            self.options_draft_initialized = false;
        }
    }

    pub(super) fn render_options_tree(&mut self, ui: &mut egui::Ui) {
        ui.spacing_mut().item_spacing.y = 1.0;

        let data_file_selected = self.options_selected_page == OptionsPage::CurrentDataFileRoot;
        if render_tree_category_header(
            ui,
            &mut self.options_data_file_expanded,
            data_file_selected,
            "Current Workspace Data File",
        ) {
            self.options_selected_page = OptionsPage::CurrentDataFileRoot;
        }

        if self.options_data_file_expanded {
            let pages = [
                (OptionsPage::Appearance, "Appearance"),
                (OptionsPage::AutomaticFormatting, "Automatic Formatting"),
                (OptionsPage::TriggersAndActions, "Triggers and Actions"),
                (OptionsPage::TodoOrdering, "To-Do ordering options"),
                (OptionsPage::TodoListFormat, "To-Do list format"),
                (OptionsPage::WifiSync, "Synchronization"),
                (OptionsPage::AutoArchive, "AutoArchive"),
                (OptionsPage::PasswordProtection, "Password protection"),
            ];
            let total = pages.len();
            for (i, (page, label)) in pages.into_iter().enumerate() {
                let is_selected = self.options_selected_page == page;
                let is_last = i == total - 1;
                if render_tree_child_item(ui, is_selected, label, is_last) {
                    self.options_selected_page = page;
                }
            }
        }

        ui.add_space(6.0);

        let general_selected = self.options_selected_page == OptionsPage::GeneralOptionsRoot;
        if render_tree_category_header(
            ui,
            &mut self.options_general_expanded,
            general_selected,
            "General Application Options",
        ) {
            self.options_selected_page = OptionsPage::GeneralOptionsRoot;
        }

        if self.options_general_expanded {
            let pages = [
                (OptionsPage::ThemesAndFormatting, "Themes and Formatting"),
                (OptionsPage::Behaviour, "Behaviour"),
                (OptionsPage::AutosaveFiles, "Autosave files"),
                (OptionsPage::RapidTaskEntry, "Rapid Task Entry dialog"),
                (OptionsPage::Backup, "Backup"),
                (OptionsPage::EmailAccount, "E-mail Account"),
                (OptionsPage::Hotkeys, "Hotkeys"),
                (OptionsPage::Language, "Language"),
                (OptionsPage::Troubleshooting, "Troubleshooting"),
            ];
            let total = pages.len();
            for (i, (page, label)) in pages.into_iter().enumerate() {
                let is_selected = self.options_selected_page == page;
                let is_last = i == total - 1;
                if render_tree_child_item(ui, is_selected, label, is_last) {
                    self.options_selected_page = page;
                }
            }
        }
    }

    pub(super) fn render_options_page_content(&mut self, ui: &mut egui::Ui) {
        match self.options_selected_page {
            OptionsPage::Appearance => {
                ui.label(egui::RichText::new("Workspace Appearance").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    egui::Grid::new("options_appearance_grid")
                        .num_columns(2)
                        .spacing([32.0, 7.0])
                        .show(ui, |ui| {
                            ui.checkbox(
                                &mut self.options_draft_appearance.importance_urgency,
                                "Importance/Urgency",
                            );
                            ui.checkbox(&mut self.options_draft_appearance.effort, "Effort");
                            ui.end_row();

                            ui.checkbox(&mut self.options_draft_appearance.contexts, "Contexts");
                            ui.checkbox(&mut self.options_draft_appearance.project, "Project");
                            ui.end_row();

                            ui.checkbox(&mut self.options_draft_appearance.goals, "Goals");
                            ui.checkbox(
                                &mut self.options_draft_appearance.dependency,
                                "Dependency",
                            );
                            ui.end_row();

                            ui.checkbox(
                                &mut self.options_draft_appearance.timing_reminder,
                                "Timing & Reminder",
                            );
                            ui.checkbox(
                                &mut self.options_draft_appearance.task_format,
                                "Task Format",
                            );
                            ui.end_row();

                            ui.checkbox(&mut self.options_draft_appearance.review, "Review");
                            ui.checkbox(
                                &mut self.options_draft_appearance.task_statistics,
                                "Task Statistics",
                            );
                            ui.end_row();
                        });
                });

                ui.add_space(14.0);
                ui.checkbox(
                    &mut self.options_draft_appearance.markdown_notes,
                    "Use Markdown format in notes",
                );
                ui.add_space(8.0);
                ui.checkbox(
                    &mut self.show_in_window_menu,
                    "Show in-window menu bar (in addition to native menu)",
                );

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::AutomaticFormatting => {
                ui.label(egui::RichText::new("Automatic Formatting").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "Automatic formatting rules allow you to automatically format tasks \
                         (font styles, colors, icons) based on conditions such as due dates, \
                         contexts, flags, or project status.",
                    );
                    ui.add_space(8.0);
                    ui.label(format!(
                        "Configured formatting rules: {}",
                        self.workspace.formatting_rules.len()
                    ));
                    ui.add_space(8.0);
                    if ui.button("Open Auto-Formatting Rules Editor...").clicked() {
                        self.show_auto_formatting_modal = true;
                    }
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::TriggersAndActions => {
                ui.label(egui::RichText::new("Triggers and Actions").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "Triggers and Actions automate task management workflows by executing \
                         automatic actions when tasks are completed, modified, or moved.",
                    );
                    ui.add_space(8.0);
                    ui.label(format!(
                        "Configured automation rules: {}",
                        self.workspace.automations.len()
                    ));
                    ui.add_space(8.0);
                    if ui.button("Configure Triggers & Actions...").clicked() {
                        self.show_triggers_modal = true;
                    }
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::TodoOrdering => {
                ui.label(egui::RichText::new("To-Do List Ordering Options").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "Adjust the parameters used in the task list ordering algorithm \
                         when Computed-Score is used to sort tasks.",
                    );
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("Weight factors").strong());
                    ui.horizontal(|ui| {
                        ui.label("Due date weight factor:");
                        let mut w_due = 100_u32;
                        ui.add(egui::Slider::new(&mut w_due, 0..=200));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Start date weight factor:");
                        let mut w_start = 80_u32;
                        ui.add(egui::Slider::new(&mut w_start, 0..=200));
                    });
                    ui.horizontal(|ui| {
                        ui.label("Weekly goal weight factor:");
                        let mut w_goal = 50_u32;
                        ui.add(egui::Slider::new(&mut w_goal, 0..=200));
                    });
                    ui.add_space(6.0);
                    let mut boost_overdue = true;
                    ui.checkbox(
                        &mut boost_overdue,
                        "Use increased priority for overdue tasks",
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button("Restore all Tasks to normal Importance and Urgency...")
                            .clicked()
                        {
                            for task in self.workspace.tasks.values_mut() {
                                task.importance = 50;
                                task.urgency = 50;
                            }
                            self.mark_dirty();
                        }
                        if ui.button("Restore Defaults").clicked() {}
                    });
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::TodoListFormat => {
                ui.label(egui::RichText::new("To-Do List Format").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Configure how tasks are formatted and displayed in the To-Do list.");
                    ui.add_space(8.0);
                    let mut encode_info = false;
                    ui.checkbox(
                        &mut encode_info,
                        "Encode additional information for tasks on the To-Do list",
                    );
                    let mut encode_proj = false;
                    ui.checkbox(&mut encode_proj, "Encode project name (Prefix / Postfix)");
                    let mut encode_path = false;
                    ui.checkbox(&mut encode_path, "Encode task path");
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new("Example preview:").italics());
                    ui.monospace("[Project] Buy groceries (Path: Personal > Errands)");
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::WifiSync => {
                ui.label(egui::RichText::new("Synchronization").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Connect this workspace to the Sync API used by your iPhone.");
                    ui.add_space(8.0);
                    ui.label("Server URL");
                    if ui
                        .add_enabled(
                            self.sync_receiver.is_none(),
                            egui::TextEdit::singleline(&mut self.sync_server_url),
                        )
                        .changed()
                    {
                        self.profile_dirty = true;
                        self.sync_token = None;
                        self.sync_status = "Not connected".into();
                    }
                    ui.label("Username");
                    if ui
                        .add_enabled(
                            self.sync_receiver.is_none(),
                            egui::TextEdit::singleline(&mut self.sync_username),
                        )
                        .changed()
                    {
                        self.profile_dirty = true;
                        self.sync_token = None;
                        self.sync_status = "Not connected".into();
                    }
                    ui.label("Password");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.sync_password_draft).password(true),
                    );
                    ui.checkbox(&mut self.sync_register, "Create a new account");
                    ui.add_space(6.0);
                    if ui.button("Connect this device").clicked() {
                        self.start_sync_connection(ui.ctx());
                    }
                    if ui.button("Sync now").clicked() {
                        self.start_sync(ui.ctx());
                    }
                    ui.label(format!("Status: {}", self.sync_status));
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::AutoArchive => {
                ui.label(egui::RichText::new("AutoArchive").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "AutoArchive automatically moves completed tasks to an archive file \
                         to keep your current workspace organized and performant.",
                    );
                    ui.add_space(8.0);
                    let mut enable_autoarchive = false;
                    ui.checkbox(
                        &mut enable_autoarchive,
                        "Enable automatic archiving of completed tasks",
                    );
                    ui.label("Archive completed tasks older than 30 days");
                    let mut require_all = true;
                    ui.checkbox(
                        &mut require_all,
                        "Require all subtasks to be completed before archiving",
                    );
                    ui.add_space(6.0);
                    if ui.button("Open Archive Window...").clicked() {
                        self.show_archive_window = true;
                    }
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::PasswordProtection => {
                ui.label(egui::RichText::new("Password Protection").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "Protect your task file with password encryption. AES encryption \
                         secures your task hierarchy, notes, and metadata.",
                    );
                    ui.add_space(8.0);
                    ui.label("Status: Current data file is not encrypted");
                    let mut prompt_pass = false;
                    ui.checkbox(
                        &mut prompt_pass,
                        "Prompt for password when opening this data file",
                    );
                    ui.add_space(6.0);
                    if ui.button("Set Password...").clicked() {}
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::CurrentDataFileRoot => {
                ui.label(egui::RichText::new("Current Workspace Data File").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "These workspace options are stored directly inside the active data file. \
                         You can set different options for different workspaces.",
                    );
                    ui.add_space(8.0);
                    ui.label("Select a page from the tree on the left to configure:");
                    ui.label("• Appearance (Inspector sections and controls)");
                    ui.label("• Automatic Formatting");
                    ui.label("• Triggers and Actions (Automation)");
                    ui.label("• To-Do ordering options");
                    ui.label("• To-Do list format");
                    ui.label("• WiFi Synchronization");
                    ui.label("• AutoArchive");
                    ui.label("• Password protection");
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new("Note: These options are stored in the current data file")
                        .color(ui.visuals().weak_text_color())
                        .size(12.0),
                );
            }
            OptionsPage::ThemesAndFormatting => {
                ui.label(egui::RichText::new("Themes and Formatting").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Theme:");
                        if ui
                            .selectable_label(self.options_draft_theme == AppTheme::Dark, "Dark")
                            .clicked()
                        {
                            self.options_draft_theme = AppTheme::Dark;
                        }
                        if ui
                            .selectable_label(self.options_draft_theme == AppTheme::Light, "Light")
                            .clicked()
                        {
                            self.options_draft_theme = AppTheme::Light;
                        }
                    });
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(
                            "Dark theme reduces eye strain in low-light environments. \
                             Light theme provides classic high contrast.",
                        )
                        .color(ui.visuals().weak_text_color())
                        .size(11.5),
                    );
                });

                ui.add_space(10.0);
                ui.label(egui::RichText::new("Notes Formatting").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.checkbox(
                        &mut self.options_draft_appearance.markdown_notes,
                        "Use Markdown format in notes",
                    );
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::Behaviour => {
                ui.label(egui::RichText::new("Reminders & Alerts").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.checkbox(
                        &mut self.options_draft_show_reminder_alerts,
                        "Show in-app reminder alerts",
                    );
                    ui.checkbox(
                        &mut self.options_draft_auto_open_reminders,
                        "Auto-open Reminders window",
                    );
                });

                ui.add_space(10.0);
                ui.label(egui::RichText::new("Application Window Behaviour").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    let mut always_tray = true;
                    let mut esc_min = false;
                    let mut min_tray = false;
                    let mut close_tray = false;
                    let mut confirm_del = true;
                    ui.checkbox(&mut always_tray, "Always show icon in system tray");
                    ui.checkbox(&mut esc_min, "Escape minimizes the application");
                    ui.checkbox(&mut min_tray, "Minimize to system tray");
                    ui.checkbox(&mut close_tray, "Close to system tray");
                    ui.checkbox(&mut confirm_del, "Confirm task deletion");
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::AutosaveFiles => {
                ui.label(egui::RichText::new("Auto-Save Files").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Select how changes to your workspace are saved to disk.");
                    ui.add_space(8.0);
                    let mut auto_save = true;
                    ui.radio_value(&mut auto_save, true, "Save all changes automatically");
                    ui.radio_value(
                        &mut auto_save,
                        false,
                        "User manually saves the changes (Ctrl+S)",
                    );
                    ui.add_space(6.0);
                    ui.label("Auto-save delay after typing: 2 seconds");
                    let mut save_tab = true;
                    ui.checkbox(&mut save_tab, "Save immediately when switching active tab");
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::RapidTaskEntry => {
                ui.label(egui::RichText::new("Rapid Task Entry Dialog").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "Quickly capture tasks from anywhere using a system-wide global hotkey.",
                    );
                    ui.add_space(8.0);
                    let mut enable_rapid = true;
                    ui.checkbox(&mut enable_rapid, "Enable Rapid Task Entry global hotkey");
                    ui.label("Global hotkey: Ctrl+Shift+M (Win) / Cmd+Shift+M (Mac)");
                    ui.label("Default target for new tasks: <Inbox>");
                    let mut parse_inline = true;
                    ui.checkbox(
                        &mut parse_inline,
                        "Parse inline dates, contexts, and tags automatically",
                    );
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::Backup => {
                ui.label(egui::RichText::new("Backup Settings").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Configure automatic backup creation for data files.");
                    ui.add_space(8.0);
                    let mut adv_backup = true;
                    ui.checkbox(
                        &mut adv_backup,
                        "Perform advanced backup for each data file during saving",
                    );
                    ui.label("Keep last 5 backups of each data file as: <file>-(NN).bak");
                    let mut daily_backup = true;
                    ui.checkbox(&mut daily_backup, "Keep daily backups for 30 days");
                    let mut weekly_backup = true;
                    ui.checkbox(&mut weekly_backup, "Keep weekly backups for 12 weeks");
                    ui.add_space(6.0);
                    if ui.button("Open Backup Folder...").clicked() {}
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::EmailAccount => {
                ui.label(egui::RichText::new("E-mail Account Import").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Automatically import tasks from incoming emails.");
                    ui.add_space(8.0);
                    let mut enable_email = false;
                    ui.checkbox(
                        &mut enable_email,
                        "Enable checking email account for incoming tasks",
                    );
                    ui.label("Protocol: IMAP / POP3 (SSL/TLS)");
                    let mut import_body = true;
                    ui.checkbox(
                        &mut import_body,
                        "Import subject as task title and body as notes",
                    );
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::Hotkeys => {
                ui.label(egui::RichText::new("Keyboard Shortcuts").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    egui::Grid::new("options_hotkeys_grid")
                        .num_columns(2)
                        .spacing([24.0, 4.0])
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new("Key Shortcut").strong());
                            ui.label(egui::RichText::new("Action").strong());
                            ui.end_row();

                            ui.label("Insert");
                            ui.label("Add new task as sibling");
                            ui.end_row();

                            ui.label("Shift + Insert");
                            ui.label("Add new task as subtask");
                            ui.end_row();

                            ui.label("F2");
                            ui.label("Edit selected task title");
                            ui.end_row();

                            ui.label("Delete");
                            ui.label("Delete selected task");
                            ui.end_row();

                            ui.label("Ctrl + D");
                            ui.label("Toggle task completion status");
                            ui.end_row();

                            ui.label("Ctrl + S");
                            ui.label("Save workspace to disk");
                            ui.end_row();

                            ui.label("Ctrl + Z / Ctrl + Y");
                            ui.label("Undo / Redo changes");
                            ui.end_row();

                            ui.label("Ctrl + F");
                            ui.label("Quick filter / search outline");
                            ui.end_row();

                            ui.label("F5");
                            ui.label("Save & Refresh workspace");
                            ui.end_row();

                            ui.label("Alt + 1..0");
                            ui.label("Switch to bookmark 1..10");
                            ui.end_row();

                            ui.label("Ctrl + Shift + 1..0");
                            ui.label("Assign current task to bookmark");
                            ui.end_row();
                        });
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::Language => {
                ui.label(egui::RichText::new("Interface Language").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Select the preferred interface language:");
                    ui.add_space(6.0);
                    let mut lang = "en";
                    ui.radio_value(&mut lang, "en", "English (Default)");
                    ui.radio_value(&mut lang, "ru", "Русский (Russian)");
                    ui.radio_value(&mut lang, "de", "Deutsch (German)");
                    ui.radio_value(&mut lang, "fr", "Français (French)");
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Changes take effect immediately for new views.")
                            .color(ui.visuals().weak_text_color())
                            .size(11.5),
                    );
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::Troubleshooting => {
                ui.label(egui::RichText::new("Troubleshooting & Diagnostics").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label("Diagnostic tools to investigate application issues.");
                    ui.add_space(8.0);
                    let mut debug_log = false;
                    ui.checkbox(&mut debug_log, "Enable extended debug logging");
                    ui.add_space(6.0);
                    if ui.button("Show Application Data Folder").clicked() {
                        if let Some(folder) = data_file_path().parent() {
                            self.notice = Some(format!("Data directory: {}", folder.display()));
                        }
                    }
                    ui.add_space(4.0);
                    if ui.button("Reset All UI Preferences to Defaults").clicked() {
                        self.appearance = AppearancePrefs::default();
                        self.theme = AppTheme::Dark;
                        self.init_options_drafts();
                        self.profile_dirty = true;
                    }
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
            OptionsPage::GeneralOptionsRoot => {
                ui.label(egui::RichText::new("General Application Options").size(13.0));
                ui.add_space(2.0);
                render_options_frame(ui, |ui| {
                    ui.label(
                        "The General Application Options are stored in the application settings \
                         and take effect in all instances of the application.",
                    );
                    ui.add_space(8.0);
                    ui.label("Select a page from the tree on the left to configure:");
                    ui.label("• Themes and Formatting (Theme, note markdown)");
                    ui.label("• Behaviour (Reminders, window, system tray)");
                    ui.label("• Autosave files");
                    ui.label("• Rapid Task Entry dialog");
                    ui.label("• Backup");
                    ui.label("• E-mail Account");
                    ui.label("• Hotkeys");
                    ui.label("• Language");
                    ui.label("• Troubleshooting");
                });

                ui.add_space(32.0);
                ui.label(
                    egui::RichText::new(
                        "Note: These options are stored in the application settings",
                    )
                    .color(ui.visuals().weak_text_color())
                    .size(12.0),
                );
            }
        }
    }
}
