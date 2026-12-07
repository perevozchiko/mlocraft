use super::*;

impl DesktopApp {
    pub(super) fn render_task_row(
        &mut self,
        ui: &mut egui::Ui,
        id: TaskId,
        depth: usize,
        show_children: bool,
        today: NaiveDate,
        filtered_tree: Option<&FilteredTree>,
    ) {
        if !self.cached_visible_ids.contains(&id) {
            self.cached_visible_ids.push(id);
        }
        let Some(TaskRowData {
            is_trashed,
            is_completed,
            is_next_action,
            has_children,
            is_expanded,
            kind,
            children,
            due,
            goal,
            importance,
            starred,
            context_str,
            has_notes,
            has_recurrence,
            has_deps,
            has_review,
            review_date,
            review_interval_days,
            flag,
            raw_title,
            display_title,
            modified_str,
        }) = self.task_row_data(id, today, filtered_tree)
        else {
            return;
        };
        if self.hide_completed
            && is_completed
            && self.view != View::CompletedRecently
            && self.sidebar_filter_show_actions != "Completed"
        {
            return;
        }
        let is_selected = self.selected == Some(id) || self.multi_selected.contains(&id);
        let is_editing = self.editing_task == Some(id);

        let row_height = 23.0;
        let (rect, row_response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), row_height),
            egui::Sense::click_and_drag(),
        );

        let can_drag = self.save_enabled && self.view != View::Trash && !self.should_flatten_tree();
        if can_drag && self.editing_task != Some(id) && !is_trashed && row_response.drag_started() {
            self.dragging_task = Some(id);
            self.drop_target = None;
        }

        let is_being_dragged = self.dragging_task == Some(id)
            || (self
                .dragging_task
                .is_some_and(|d| self.multi_selected.contains(&d))
                && self.multi_selected.contains(&id));

        if can_drag && self.dragging_task.is_some() && !is_being_dragged {
            if let Some(dragged_id) = self.dragging_task {
                if let Some(pointer_pos) =
                    ui.input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()))
                {
                    if rect.contains(pointer_pos) {
                        let is_descendant = self.workspace.is_ancestor(dragged_id, Some(id))
                            || (self.multi_selected.contains(&dragged_id)
                                && self
                                    .multi_selected
                                    .iter()
                                    .any(|&s| self.workspace.is_ancestor(s, Some(id))));
                        let is_inbox = self.workspace.inbox_id() == Some(dragged_id);

                        let rel_y = (pointer_pos.y - rect.top()) / rect.height();
                        let candidate_pos = if rel_y < 0.28 {
                            DropPosition::Before
                        } else if rel_y > 0.72 {
                            DropPosition::After
                        } else {
                            DropPosition::Into
                        };

                        let valid = match candidate_pos {
                            DropPosition::Into => !is_descendant && !is_inbox,
                            DropPosition::Before | DropPosition::After => {
                                let target_parent =
                                    self.workspace.tasks.get(&id).and_then(|t| t.parent);
                                let cycle = self.workspace.is_ancestor(dragged_id, target_parent)
                                    || (self.multi_selected.contains(&dragged_id)
                                        && self.multi_selected.iter().any(|&s| {
                                            self.workspace.is_ancestor(s, target_parent)
                                        }));
                                let inbox_err = is_inbox && target_parent.is_some();
                                !cycle && !inbox_err
                            }
                        };

                        if valid {
                            self.drop_target = Some(DropTarget {
                                target_id: id,
                                position: candidate_pos,
                                rect,
                                depth,
                            });
                        }
                    }
                }
            }
        }

        let row_hovered = row_response.hovered();

        // Draw subtle row divider line
        let sep_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(236, 238, 241),
            AppTheme::Dark => egui::Color32::from_rgb(48, 50, 52),
        };
        ui.painter().line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            egui::Stroke::new(1.0_f32, sep_color),
        );

        if is_selected {
            let (bg, accent) = match self.theme {
                AppTheme::Light => (
                    egui::Color32::from_rgb(225, 236, 218),
                    egui::Color32::from_rgb(104, 159, 56),
                ),
                AppTheme::Dark => (
                    egui::Color32::from_rgb(52, 54, 56),
                    egui::Color32::from_rgb(215, 230, 215),
                ),
            };
            ui.painter().rect_filled(rect, egui::CornerRadius::ZERO, bg);
            let bar_rect = egui::Rect::from_min_size(rect.min, egui::vec2(3.0, rect.height()));
            ui.painter()
                .rect_filled(bar_rect, egui::CornerRadius::ZERO, accent);
        } else if row_hovered {
            let hover_bg = match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(241, 245, 249),
                AppTheme::Dark => egui::Color32::from_rgb(44, 46, 48),
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, hover_bg);
        }

        if is_being_dragged {
            let overlay = if ui.visuals().dark_mode {
                egui::Color32::from_black_alpha(120)
            } else {
                egui::Color32::from_white_alpha(140)
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, overlay);
        }

        // Clicking on the row background (outside the text label) only selects the task and closes inline edit
        if row_response.clicked() {
            if self.editing_task == Some(id) {
                self.commit_inline_edit();
            } else {
                self.editing_task = None;
            }
            let ctrl_or_cmd = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
            let shift = ui.input(|i| i.modifiers.shift);
            if ctrl_or_cmd {
                self.toggle_multi_select(id);
            } else if shift {
                let v = self.cached_visible_ids.clone();
                self.range_multi_select(id, &v);
            } else {
                self.select(id);
            }
        }

        if row_response.double_clicked() && has_children {
            if is_expanded {
                self.expanded.remove(&id);
            } else {
                self.expanded.insert(id);
            }
            self.profile_dirty = true;
        }

        let is_in_multi = self.multi_selected.len() > 1 && self.multi_selected.contains(&id);
        if row_response.secondary_clicked() && !is_in_multi {
            self.select(id);
        }

        let mut string_action = None;
        let mut custom_action = None;
        row_response.context_menu(|ui| {
            if is_in_multi {
                let count = self.multi_selected.len();
                let sel_ids: Vec<TaskId> = self.multi_selected.iter().copied().collect();
                ui.heading(format!("Batch Actions ({count} tasks)"));
                ui.separator();
                if ui.button(format!("✓ Complete {count} Tasks")).clicked() {
                    let _ = self.workspace.batch_complete(&sel_ids, today);
                    self.mark_dirty();
                    ui.close();
                }
                if ui.button(format!("↺ Reopen {count} Tasks")).clicked() {
                    let _ = self.workspace.batch_reopen(&sel_ids);
                    self.mark_dirty();
                    ui.close();
                }
                if ui.button(format!("★ Star {count} Tasks")).clicked() {
                    let _ = self.workspace.batch_set_starred(&sel_ids, true);
                    self.mark_dirty();
                    ui.close();
                }
                if ui.button(format!("☆ Unstar {count} Tasks")).clicked() {
                    let _ = self.workspace.batch_set_starred(&sel_ids, false);
                    self.mark_dirty();
                    ui.close();
                }
                if ui.button(format!("📋 Duplicate {count} Tasks")).clicked() {
                    let _ = self.workspace.batch_duplicate(&sel_ids);
                    self.mark_dirty();
                    ui.close();
                }
                if ui
                    .button(
                        egui::RichText::new(format!("🗑 Delete {count} Tasks"))
                            .color(egui::Color32::from_rgb(239, 68, 68)),
                    )
                    .clicked()
                {
                    let _ = self.workspace.batch_trash(&sel_ids, today);
                    self.selected = None;
                    self.multi_selected.clear();
                    self.mark_dirty();
                    ui.close();
                }
                ui.menu_button("Set Due Date", |ui| {
                    if let Some(res) = self.render_date_picker_popup_contents(
                        ui,
                        ui.make_persistent_id("batch_due_cal"),
                        None,
                        today,
                    ) {
                        let _ = self.workspace.batch_set_due_date(&sel_ids, res);
                        self.mark_dirty();
                        ui.close();
                    }
                });
                ui.menu_button("Set Start Date", |ui| {
                    if let Some(res) = self.render_date_picker_popup_contents(
                        ui,
                        ui.make_persistent_id("batch_start_cal"),
                        None,
                        today,
                    ) {
                        let _ = self.workspace.batch_set_start_date(&sel_ids, res);
                        self.mark_dirty();
                        ui.close();
                    }
                });
                ui.separator();
            }

            // 1. Creation items
            if ui.button("New task").clicked() {
                string_action = Some("task_new".to_owned());
                ui.close();
            }
            if ui.button("New subtask").clicked() {
                string_action = Some("task_new_subtask".to_owned());
                ui.close();
            }
            if ui.button("New folder").clicked() {
                string_action = Some("task_new_folder".to_owned());
                ui.close();
            }
            if ui.button("New project").clicked() {
                string_action = Some("task_new_project".to_owned());
                ui.close();
            }
            ui.separator();

            // 2. Status & Attributes
            let comp_label = if is_completed {
                "Mark as Incomplete"
            } else {
                "Complete / Uncomplete task"
            };
            if ui.button(comp_label).clicked() {
                string_action = Some("task_complete_toggle".to_owned());
                ui.close();
            }
            if ui.button("Toggle Starred").clicked() {
                string_action = Some("task_starred_toggle".to_owned());
                ui.close();
            }
            ui.menu_button("Set Flag", |ui| {
                if ui.button("Clear Flag").clicked() {
                    string_action = Some("flag:clear".to_owned());
                    ui.close();
                }
                ui.separator();
                for color in ["Red", "Blue", "Green", "Yellow", "Orange", "Purple"] {
                    if ui.button(color).clicked() {
                        string_action = Some(format!("flag:{color}"));
                        ui.close();
                    }
                }
            });
            ui.menu_button("Set Goal", |ui| {
                for (label, key) in [
                    ("None", "none"),
                    ("Week Goal", "week"),
                    ("Month Goal", "month"),
                    ("Year Goal", "year"),
                ] {
                    if ui.button(label).clicked() {
                        string_action = Some(format!("goal:{key}"));
                        ui.close();
                    }
                }
            });
            if ui.button("Mark Reviewed").clicked() {
                string_action = Some("task_mark_reviewed".to_owned());
                ui.close();
            }
            if ui.button("Skip occurrence...").clicked() {
                string_action = Some("task_skip_occurrence".to_owned());
                ui.close();
            }
            ui.menu_button("Set Due Date", |ui| {
                if let Some(res) = self.render_date_picker_popup_contents(
                    ui,
                    ui.make_persistent_id(("ctx_row_due_cal", id.0)),
                    due,
                    today,
                ) {
                    custom_action = Some(TaskContextAction::SetDueDate(res));
                    ui.close();
                }
                ui.separator();
                if ui.button("Set in Inspector...").clicked() {
                    custom_action = Some(TaskContextAction::FocusInspectorTiming);
                    ui.close();
                }
            });
            ui.menu_button("Set Start Date", |ui| {
                let start_date = self.workspace.tasks.get(&id).and_then(|t| t.dates.start);
                if let Some(res) = self.render_date_picker_popup_contents(
                    ui,
                    ui.make_persistent_id(("ctx_row_start_cal", id.0)),
                    start_date,
                    today,
                ) {
                    custom_action = Some(TaskContextAction::SetStartDate(res));
                    ui.close();
                }
                ui.separator();
                if ui.button("Set in Inspector...").clicked() {
                    custom_action = Some(TaskContextAction::FocusInspectorTiming);
                    ui.close();
                }
            });
            ui.separator();

            // 3. Zoom
            if ui
                .add(egui::Button::new("Zoom In").shortcut_text("Cmd/Ctrl+R"))
                .clicked()
            {
                string_action = Some("view_zoom_in".to_owned());
                ui.close();
            }
            if ui
                .add(egui::Button::new("Zoom Out").shortcut_text("Cmd/Ctrl+Alt+R"))
                .clicked()
            {
                string_action = Some("view_zoom_out".to_owned());
                ui.close();
            }
            ui.separator();

            // 4. Clipboard & Editing
            if ui
                .add(egui::Button::new("Cut task").shortcut_text("Cmd/Ctrl+X"))
                .clicked()
            {
                string_action = Some("edit_cut".to_owned());
                ui.close();
            }
            if ui
                .add(egui::Button::new("Copy task").shortcut_text("Cmd/Ctrl+C"))
                .clicked()
            {
                string_action = Some("edit_copy".to_owned());
                ui.close();
            }
            ui.menu_button("Copy As", |ui| {
                if ui.button("Copy as Local Link").clicked() {
                    string_action = Some("edit_copy_local_link".to_owned());
                    ui.close();
                }
                if ui.button("Copy as URL").clicked() {
                    string_action = Some("edit_copy_url".to_owned());
                    ui.close();
                }
                if ui.button("Copy as Text...").clicked() {
                    string_action = Some("edit_copy_text".to_owned());
                    ui.close();
                }
                if ui.button("Copy Task ID").clicked() {
                    custom_action = Some(TaskContextAction::CopyId);
                    ui.close();
                }
            });
            let can_paste = self.task_clipboard.is_some();
            if ui
                .add_enabled(
                    can_paste,
                    egui::Button::new("Paste").shortcut_text("Cmd/Ctrl+V"),
                )
                .clicked()
            {
                string_action = Some("edit_paste".to_owned());
                ui.close();
            }
            ui.menu_button("Paste Task As", |ui| {
                if ui
                    .add_enabled(
                        can_paste,
                        egui::Button::new("Child (Subtask)").shortcut_text("Cmd/Ctrl+Shift+V"),
                    )
                    .clicked()
                {
                    string_action = Some("edit_paste_as_subtask".to_owned());
                    ui.close();
                }
                if ui
                    .add_enabled(can_paste, egui::Button::new("Sibling"))
                    .clicked()
                {
                    string_action = Some("edit_paste".to_owned());
                    ui.close();
                }
                ui.separator();
                if ui.button("Paste Text as Subtasks...").clicked() {
                    string_action = Some("edit_paste_text_subtasks".to_owned());
                    ui.close();
                }
            });
            if ui
                .add(egui::Button::new("Duplicate task").shortcut_text("Cmd/Ctrl+D"))
                .clicked()
            {
                string_action = Some("edit_duplicate".to_owned());
                ui.close();
            }
            if ui
                .add(egui::Button::new("Delete task").shortcut_text("Del"))
                .clicked()
            {
                string_action = Some("edit_delete".to_owned());
                ui.close();
            }
            ui.separator();

            // 5. Structure & Movement
            if ui
                .add(egui::Button::new("Move Up").shortcut_text("Alt+Shift+Up"))
                .clicked()
            {
                string_action = Some("task_move_up".to_owned());
                ui.close();
            }
            if ui
                .add(egui::Button::new("Move Down").shortcut_text("Alt+Shift+Down"))
                .clicked()
            {
                string_action = Some("task_move_down".to_owned());
                ui.close();
            }
            if ui
                .add(egui::Button::new("Promote (Outdent)").shortcut_text("Alt+Shift+Left"))
                .clicked()
            {
                string_action = Some("task_promote".to_owned());
                ui.close();
            }
            if ui
                .add(egui::Button::new("Demote (Indent)").shortcut_text("Alt+Shift+Right"))
                .clicked()
            {
                string_action = Some("task_demote".to_owned());
                ui.close();
            }
            ui.separator();

            // 6. Bookmarks
            ui.menu_button("Bookmarks", |ui| {
                ui.menu_button("Set Bookmark (Ctrl+Shift+0..9)", |ui| {
                    for slot in 0..10 {
                        if ui.button(format!("Bookmark {slot}")).clicked() {
                            string_action = Some(format!("bm_set:{slot}"));
                            ui.close();
                        }
                    }
                });
                ui.menu_button("Go to Bookmark (Ctrl+0..9)", |ui| {
                    for slot in 0..10 {
                        let label = match self.bookmarks[slot]
                            .and_then(|bid| self.workspace.tasks.get(&bid))
                        {
                            Some(t) => format!("Bookmark {slot}: {}", t.title),
                            None => format!("Bookmark {slot}: (empty)"),
                        };
                        let is_set = self.bookmarks[slot].is_some();
                        if ui.add_enabled(is_set, egui::Button::new(label)).clicked() {
                            string_action = Some(format!("bm_goto:{slot}"));
                            ui.close();
                        }
                    }
                });
            });

            // 7. Reminders if present
            let has_reminder = self
                .workspace
                .tasks
                .get(&id)
                .and_then(|t| t.reminder_at)
                .is_some();
            if has_reminder {
                ui.menu_button("Reminder", |ui| {
                    if ui.button("Dismiss Reminder").clicked() {
                        custom_action = Some(TaskContextAction::DismissReminder);
                        ui.close();
                    }
                    ui.menu_button("Snooze", |ui| {
                        if ui.button("5 minutes").clicked() {
                            custom_action = Some(TaskContextAction::SnoozeReminder(
                                ChronoDuration::minutes(5),
                            ));
                            ui.close();
                        }
                        if ui.button("15 minutes").clicked() {
                            custom_action = Some(TaskContextAction::SnoozeReminder(
                                ChronoDuration::minutes(15),
                            ));
                            ui.close();
                        }
                        if ui.button("30 minutes").clicked() {
                            custom_action = Some(TaskContextAction::SnoozeReminder(
                                ChronoDuration::minutes(30),
                            ));
                            ui.close();
                        }
                        if ui.button("1 hour").clicked() {
                            custom_action =
                                Some(TaskContextAction::SnoozeReminder(ChronoDuration::hours(1)));
                            ui.close();
                        }
                        if ui.button("Tomorrow morning (9:00 AM)").clicked() {
                            custom_action = Some(TaskContextAction::SnoozeReminderTomorrow);
                            ui.close();
                        }
                        if ui.button("1 day").clicked() {
                            custom_action =
                                Some(TaskContextAction::SnoozeReminder(ChronoDuration::days(1)));
                            ui.close();
                        }
                    });
                });
            }

            // 8. Advanced
            ui.menu_button("Advanced", |ui| {
                if ui.button("Complete Task and All Subtasks...").clicked() {
                    string_action = Some("task_adv_complete_branch".to_owned());
                    ui.close();
                }
                if ui.button("Uncomplete Task and All Subtasks...").clicked() {
                    string_action = Some("task_adv_uncomplete_branch".to_owned());
                    ui.close();
                }
                if ui.button("Sort Subtasks...").clicked() {
                    string_action = Some("task_adv_sort_subtasks".to_owned());
                    ui.close();
                }
                if ui
                    .button("Clear Contexts for Task and Subtasks...")
                    .clicked()
                {
                    string_action = Some("task_adv_clear_contexts".to_owned());
                    ui.close();
                }
            });

            ui.separator();
            if ui.button("Print / Branch Report...").clicked() {
                custom_action = Some(TaskContextAction::PrintBranchReport);
                ui.close();
            }
        });

        if let Some(action_str) = string_action {
            if !is_in_multi {
                self.select(id);
            }
            self.handle_menu_string_id(&action_str, ui.ctx());
        }
        if let Some(action) = custom_action {
            if !is_in_multi {
                self.select(id);
            }
            match action {
                TaskContextAction::CopyId => {
                    ui.ctx().copy_text(id.0.to_string());
                    self.notice = Some(format!("Copied Task ID: {}", id.0));
                }
                TaskContextAction::DismissReminder => {
                    let _ = self.workspace.dismiss_reminder(id);
                    self.mark_dirty();
                }
                TaskContextAction::SnoozeReminder(dur) => {
                    let now = Local::now().naive_local();
                    let _ = self.workspace.snooze_reminder_by(id, now, dur);
                    self.mark_dirty();
                }
                TaskContextAction::SnoozeReminderTomorrow => {
                    let now = Local::now().naive_local();
                    let _ = self.workspace.snooze_reminder_tomorrow_morning(id, now);
                    self.mark_dirty();
                }
                TaskContextAction::PrintBranchReport => {
                    self.open_report_dialog(Some(id));
                }
                TaskContextAction::SetDueDate(new_due) => {
                    if let Some(task) = self.workspace.tasks.get(&id) {
                        let mut next_start = task.dates.start;
                        if self.lock_period {
                            if let (Some(old_d), Some(new_d), Some(old_s)) =
                                (task.dates.due, new_due, task.dates.start)
                            {
                                let delta = new_d - old_d;
                                next_start = Some(old_s + delta);
                            }
                        }
                        self.update_dates(id, next_start, new_due);
                    }
                }
                TaskContextAction::SetStartDate(new_start) => {
                    if let Some(task) = self.workspace.tasks.get(&id) {
                        let mut next_due = task.dates.due;
                        if self.lock_period {
                            if let (Some(old_s), Some(new_s), Some(old_d)) =
                                (task.dates.start, new_start, task.dates.due)
                            {
                                let delta = new_s - old_s;
                                next_due = Some(old_d + delta);
                            }
                        }
                        self.update_dates(id, new_start, next_due);
                    }
                }
                TaskContextAction::FocusInspectorTiming => {
                    self.show_inspector = true;
                    self.inspector_edit_mode = true;
                    self.collapsed_prop_sections.remove("prop_sec_timing");
                    self.profile_dirty = true;
                }
            }
        }

        let content_rect = rect.shrink2(egui::vec2(6.0, 0.0));
        let layout = TableLayout::new(content_rect.width(), &self.columns);
        let tree_cell_w = if self.view == View::Review {
            let fixed_cols = 85.0 + 95.0 + 95.0 + 100.0 + 45.0 + 24.0 + 6.0 * 6.0;
            (content_rect.width() - fixed_cols).max(120.0)
        } else {
            layout.tree_width
        };
        let mut row_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        row_ui.spacing_mut().item_spacing.x = 6.0;

        table_cell(&mut row_ui, tree_cell_w, row_height, |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(ui.max_rect()));
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.add_space(depth as f32 * 16.0);

            // 6-dot drag grip
            if can_drag && !is_trashed {
                let (grip_rect, grip_resp) =
                    ui.allocate_exact_size(egui::vec2(8.0, 14.0), egui::Sense::click_and_drag());
                if grip_resp.drag_started() && self.editing_task != Some(id) {
                    self.dragging_task = Some(id);
                    self.drop_target = None;
                }
                if grip_resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
                let dot_color = if grip_resp.hovered() || self.dragging_task == Some(id) {
                    if ui.visuals().dark_mode {
                        egui::Color32::from_gray(180)
                    } else {
                        egui::Color32::from_gray(100)
                    }
                } else if row_hovered {
                    if ui.visuals().dark_mode {
                        egui::Color32::from_gray(110)
                    } else {
                        egui::Color32::from_gray(170)
                    }
                } else {
                    egui::Color32::TRANSPARENT
                };
                if dot_color != egui::Color32::TRANSPARENT {
                    let cx = grip_rect.center().x;
                    let cy = grip_rect.center().y;
                    for dx in [-1.5_f32, 1.5_f32] {
                        for dy in [-4.0_f32, 0.0_f32, 4.0_f32] {
                            ui.painter().circle_filled(
                                egui::pos2(cx + dx, cy + dy),
                                1.0,
                                dot_color,
                            );
                        }
                    }
                }
            }

            if show_children && has_children {
                let (disclosure_rect, response) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::click());
                let center = disclosure_rect.center();
                let arrow_color = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(100, 116, 139),
                    AppTheme::Dark => egui::Color32::from_rgb(175, 180, 186),
                };
                let stroke = egui::Stroke::new(1.5_f32, arrow_color);
                if is_expanded {
                    // Expanded branch corner arrow `⌟`
                    let pts = vec![
                        egui::pos2(center.x + 2.5, center.y - 3.0),
                        egui::pos2(center.x + 2.5, center.y + 2.5),
                        egui::pos2(center.x - 3.0, center.y + 2.5),
                    ];
                    ui.painter().add(egui::Shape::line(pts, stroke));
                } else {
                    // Collapsed branch right chevron `›`
                    let pts = vec![
                        egui::pos2(center.x - 2.0, center.y - 3.5),
                        egui::pos2(center.x + 2.0, center.y),
                        egui::pos2(center.x - 2.0, center.y + 3.5),
                    ];
                    ui.painter().add(egui::Shape::line(pts, stroke));
                }
                if response.clicked() {
                    if is_expanded {
                        self.expanded.remove(&id);
                    } else {
                        self.expanded.insert(id);
                    }
                    self.profile_dirty = true;
                }
            } else {
                ui.add_space(18.0);
            }

            if kind == TaskKind::Folder {
                if is_trashed {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    paint_nav_icon(
                        ui.painter(),
                        icon_rect,
                        NavIcon::Trash,
                        ui.visuals().weak_text_color(),
                    );
                }
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(15.0, 13.0), egui::Sense::hover());
                let folder_color = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(120, 130, 142),
                    AppTheme::Dark => egui::Color32::from_rgb(138, 142, 146),
                };
                paint_filled_folder_icon(ui.painter(), icon_rect, folder_color);
            } else if !is_trashed {
                let mut checked = is_completed;
                if ui
                    .add_enabled(self.save_enabled, egui::Checkbox::new(&mut checked, ""))
                    .changed()
                {
                    self.set_completed(id, checked);
                }
            } else {
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                paint_nav_icon(
                    ui.painter(),
                    icon_rect,
                    NavIcon::Trash,
                    ui.visuals().weak_text_color(),
                );
            }

            if let Some((ref flag_name, flag_color)) = flag {
                let (flag_rect, flag_resp) =
                    ui.allocate_exact_size(egui::vec2(12.0, 14.0), egui::Sense::hover());
                paint_flag_icon(ui.painter(), flag_rect, flag_color_rgb(flag_color));
                flag_resp.on_hover_text(flag_name);
            }

            // Row text coloring:
            // - Completed: muted strikethrough
            // - Project (or high-importance Folder): accent blue rgb(82, 162, 242)
            // - Active Next Action: action green rgb(118, 198, 110)
            // - Regular task / regular folder: standard light/dark text
            let is_filtered_ancestor =
                filtered_tree.is_some_and(|tree| !tree.direct_matches.contains(&id));
            let text_color = if is_filtered_ancestor {
                ui.visuals().weak_text_color()
            } else if is_completed {
                match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(148, 163, 184),
                    AppTheme::Dark => egui::Color32::from_rgb(115, 122, 130),
                }
            } else if kind == TaskKind::Project || (kind == TaskKind::Folder && importance >= 80) {
                match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(29, 112, 184),
                    AppTheme::Dark => egui::Color32::from_rgb(82, 162, 242),
                }
            } else if is_next_action {
                match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(21, 128, 61),
                    AppTheme::Dark => egui::Color32::from_rgb(118, 198, 110),
                }
            } else {
                match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(30, 41, 59),
                    AppTheme::Dark => egui::Color32::from_rgb(220, 224, 228),
                }
            };

            let today = Local::now().date_naive();
            let auto_style = self.workspace.evaluate_task_style(id, today);
            let final_text_color = if is_filtered_ancestor {
                text_color
            } else if let Some([r, g, b]) = auto_style.color_rgb {
                egui::Color32::from_rgb(r, g, b)
            } else {
                text_color
            };

            if is_editing {
                let edit_id = ui.make_persistent_id(("inline_task_title", id));
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.inline_title_draft)
                        .id(edit_id)
                        .font(egui::FontId::proportional(13.0))
                        .text_color(final_text_color)
                        .desired_width((ui.available_width() - 6.0).max(80.0))
                        .margin(egui::Margin::symmetric(4, 1)),
                );
                if self.request_inline_focus {
                    response.request_focus();
                    if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), edit_id) {
                        let ccursor =
                            egui::text::CCursor::new(self.inline_title_draft.chars().count());
                        state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
                        state.store(ui.ctx(), edit_id);
                    }
                    self.request_inline_focus = false;
                }
                let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let esc_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if esc_pressed {
                    self.editing_task = None;
                } else if enter_pressed || response.lost_focus() {
                    self.commit_inline_edit();
                }
            } else {
                let mut rich = egui::RichText::new(&display_title)
                    .size(13.0)
                    .color(final_text_color);
                if auto_style.bold {
                    rich = rich.strong();
                }
                if auto_style.italic {
                    rich = rich.italics();
                }
                if auto_style.strikethrough || is_completed {
                    rich = rich.strikethrough();
                }
                let label_resp = ui.add(
                    egui::Label::new(rich)
                        .truncate()
                        .sense(egui::Sense::click_and_drag()),
                );
                if can_drag
                    && label_resp.drag_started()
                    && self.editing_task != Some(id)
                    && !is_trashed
                {
                    self.dragging_task = Some(id);
                    self.drop_target = None;
                }
                // Project progress bar directly beneath the project title in the tree cell
                if kind == TaskKind::Project {
                    if let Ok(progress) = self.workspace.project_progress(id) {
                        if let Some(percent) = progress.percentage() {
                            let track_w = label_resp.rect.width().max(48.0);
                            let bar_y = (label_resp.rect.bottom() + 1.0).min(rect.bottom() - 2.0);
                            let track_rect = egui::Rect::from_min_size(
                                egui::pos2(label_resp.rect.left(), bar_y),
                                egui::vec2(track_w, 2.0),
                            );
                            let track_bg = match self.theme {
                                AppTheme::Dark => egui::Color32::from_rgb(65, 72, 80),
                                AppTheme::Light => egui::Color32::from_rgb(206, 214, 224),
                            };
                            ui.painter().rect_filled(
                                track_rect,
                                egui::CornerRadius::ZERO,
                                track_bg,
                            );
                            let frac = (percent as f32 / 100.0).clamp(0.0, 1.0);
                            if frac > 0.0 {
                                let fill_rect = egui::Rect::from_min_size(
                                    track_rect.min,
                                    egui::vec2(track_w * frac, 2.0),
                                );
                                ui.painter().rect_filled(
                                    fill_rect,
                                    egui::CornerRadius::ZERO,
                                    egui::Color32::from_rgb(56, 146, 224),
                                );
                            }
                        }
                    }
                }
                // Clicking directly on the task title text selects the task AND opens inline editing immediately!
                if label_resp.clicked() {
                    let ctrl_or_cmd = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
                    let shift = ui.input(|i| i.modifiers.shift);
                    if ctrl_or_cmd {
                        self.toggle_multi_select(id);
                    } else if shift {
                        let v = self.cached_visible_ids.clone();
                        self.range_multi_select(id, &v);
                    } else {
                        if self.editing_task.is_some() && self.editing_task != Some(id) {
                            self.commit_inline_edit();
                        }
                        let was_multi = self.multi_selected.len() > 1;
                        self.select(id);
                        if !was_multi && self.save_enabled && !is_trashed {
                            self.editing_task = Some(id);
                            self.inline_title_draft = raw_title;
                            self.request_inline_focus = true;
                        }
                    }
                }
            }
        });

        let mut icons = Vec::new();
        if has_notes {
            icons.push(NavIcon::Notes);
        }
        if kind == TaskKind::Project {
            icons.push(NavIcon::Projects);
        }
        if has_recurrence {
            icons.push(NavIcon::Recurrence);
        }
        if has_deps {
            icons.push(NavIcon::Link);
        }
        if has_review {
            icons.push(NavIcon::Review);
        }

        if self.view == View::Review {
            table_cell(&mut row_ui, 85.0, row_height, |ui| {
                if let Some(days) = review_interval_days {
                    let every_lbl = if days == 7 {
                        "1 week".to_owned()
                    } else if days % 7 == 0 && days > 0 {
                        format!("{} weeks", days / 7)
                    } else if days == 30 {
                        "1 month".to_owned()
                    } else if days % 30 == 0 && days > 0 {
                        format!("{} months", days / 30)
                    } else if days == 1 {
                        "1 day".to_owned()
                    } else {
                        format!("{days} days")
                    };
                    ui.label(
                        egui::RichText::new(every_lbl)
                            .size(11.0)
                            .color(ui.visuals().text_color()),
                    );
                }
            });
            table_cell(&mut row_ui, 95.0, row_height, |ui| {
                if let Some(new_rev) =
                    self.render_interactive_due_cell(ui, ("rev_date", id.0), review_date, today)
                {
                    let _ = self.workspace.set_review(id, new_rev, review_interval_days);
                    self.mark_dirty();
                }
            });
            table_cell(&mut row_ui, 95.0, row_height, |ui| {
                if let (Some(r_date), Some(days)) = (review_date, review_interval_days) {
                    let last = r_date - ChronoDuration::days(i64::from(days));
                    ui.label(
                        egui::RichText::new(last.format("%d.%m.%Y").to_string())
                            .size(11.0)
                            .color(ui.visuals().weak_text_color()),
                    );
                }
            });
            table_cell(&mut row_ui, 100.0, row_height, |ui| {
                if has_review
                    && ui
                        .add_enabled(
                            self.save_enabled,
                            egui::Button::new("Mark Reviewed").small(),
                        )
                        .clicked()
                {
                    let _ = self.workspace.mark_reviewed_at(id, today);
                    self.mark_dirty();
                }
            });
            table_cell(&mut row_ui, 45.0, row_height, |ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for icon in icons {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                    paint_nav_icon(
                        ui.painter(),
                        icon_rect,
                        icon,
                        ui.visuals().weak_text_color(),
                    );
                }
            });
            table_cell(&mut row_ui, 24.0, row_height, |ui| {
                let star_color = if starred {
                    egui::Color32::from_rgb(245, 158, 11)
                } else {
                    ui.visuals().weak_text_color()
                };
                let (star_rect, star_response) =
                    ui.allocate_exact_size(egui::vec2(15.0, 15.0), egui::Sense::click());
                paint_nav_icon(ui.painter(), star_rect, NavIcon::Star, star_color);
                if star_response.clicked() {
                    let _ = self.workspace.toggle_starred(id);
                    self.mark_dirty();
                }
            });
            if show_children && (is_expanded || self.view == View::Review) {
                for child in children.iter().copied() {
                    self.render_task_row(ui, child, depth + 1, true, today, filtered_tree);
                }
            }
            return;
        }

        for column in self.columns.ordered_columns() {
            if !layout.visible(column) {
                continue;
            }
            table_cell(&mut row_ui, column.width(), row_height, |ui| match column {
                TableColumn::Context => {
                    if !context_str.is_empty() {
                        let text = context_str.join("; ");
                        let color = match self.theme {
                            AppTheme::Light => egui::Color32::from_rgb(71, 85, 105),
                            AppTheme::Dark => egui::Color32::from_rgb(175, 180, 186),
                        };
                        ui.label(egui::RichText::new(text).size(11.5).color(color));
                    }
                }
                TableColumn::Icons => {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    for icon in &icons {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                        paint_nav_icon(
                            ui.painter(),
                            icon_rect,
                            *icon,
                            ui.visuals().weak_text_color(),
                        );
                    }
                }
                TableColumn::Goal => self.render_goal_pill(ui, goal),
                TableColumn::Progress => {
                    if kind == TaskKind::Project {
                        self.render_project_progress(ui, id);
                    }
                }
                TableColumn::DueDate => {
                    if self.view == View::ModifiedRecently || self.view == View::CompletedRecently {
                        ui.label(
                            egui::RichText::new(&modified_str)
                                .size(11.0)
                                .color(ui.visuals().weak_text_color()),
                        );
                    } else if let Some(new_due) =
                        self.render_interactive_due_cell(ui, ("row_due", id.0), due, today)
                    {
                        if self.multi_selected.len() > 1 && self.multi_selected.contains(&id) {
                            let sel_ids: Vec<TaskId> =
                                self.multi_selected.iter().copied().collect();
                            let _ = self.workspace.batch_set_due_date(&sel_ids, new_due);
                            self.mark_dirty();
                        } else {
                            self.select(id);
                            if let Some(task) = self.workspace.tasks.get(&id) {
                                let mut next_start = task.dates.start;
                                if self.lock_period {
                                    if let (Some(old_d), Some(new_d), Some(old_s)) =
                                        (task.dates.due, new_due, task.dates.start)
                                    {
                                        let delta = new_d - old_d;
                                        next_start = Some(old_s + delta);
                                    }
                                }
                                self.update_dates(id, next_start, new_due);
                            }
                        }
                    }
                }
                TableColumn::Importance => self.render_importance(ui, importance),
                TableColumn::Star => {
                    let star_color = if starred {
                        egui::Color32::from_rgb(245, 158, 11)
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    let (star_rect, star_response) =
                        ui.allocate_exact_size(egui::vec2(15.0, 15.0), egui::Sense::click());
                    paint_nav_icon(ui.painter(), star_rect, NavIcon::Star, star_color);
                    if star_response.clicked() {
                        let _ = self.workspace.toggle_starred(id);
                        self.mark_dirty();
                    }
                }
            });
        }

        if show_children && (is_expanded || self.view == View::Review) {
            for child in children.iter().copied() {
                self.render_task_row(ui, child, depth + 1, true, today, filtered_tree);
            }
        }
    }

    pub(super) fn cut_selected_task(&mut self) {
        if let Some(id) = self.selected {
            if let Ok(copied) = self.workspace.copy_task_branches(&[id]) {
                self.task_clipboard = Some(copied);
                let today = Local::now().date_naive();
                let _ = self.workspace.trash_task(id, today);
                self.selected = None;
                self.mark_dirty();
                self.notice = Some("Cut task to clipboard.".into());
            }
        }
    }
}
