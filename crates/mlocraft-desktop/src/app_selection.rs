use super::*;

impl DesktopApp {
    pub(super) fn select(&mut self, id: TaskId) {
        self.multi_selected.clear();
        self.multi_selected.insert(id);
        if self.selected != Some(id) {
            if self.nav_history_idx < self.nav_history.len() {
                self.nav_history.truncate(self.nav_history_idx + 1);
            }
            self.nav_history.push(id);
            self.nav_history_idx = self.nav_history.len().saturating_sub(1);
        }
        self.select_internal(id);
    }

    pub(super) fn toggle_multi_select(&mut self, id: TaskId) {
        if self.multi_selected.contains(&id) {
            self.multi_selected.remove(&id);
            if self.selected == Some(id) {
                self.selected = self.multi_selected.iter().next().copied();
                if let Some(new_id) = self.selected {
                    self.select_internal(new_id);
                }
            }
        } else {
            self.multi_selected.insert(id);
            self.select_internal(id);
        }
        self.profile_dirty = true;
    }

    pub(super) fn range_multi_select(&mut self, target_id: TaskId, visible_ids: &[TaskId]) {
        if let Some(anchor) = self.selected {
            if let (Some(pos1), Some(pos2)) = (
                visible_ids.iter().position(|&x| x == anchor),
                visible_ids.iter().position(|&x| x == target_id),
            ) {
                let (start, end) = if pos1 <= pos2 {
                    (pos1, pos2)
                } else {
                    (pos2, pos1)
                };
                for &id in &visible_ids[start..=end] {
                    self.multi_selected.insert(id);
                }
                self.select_internal(target_id);
                self.profile_dirty = true;
                return;
            }
        }
        self.select(target_id);
    }

    pub(super) fn select_all_visible(&mut self, visible_ids: &[TaskId]) {
        if visible_ids.is_empty() {
            return;
        }
        self.multi_selected = visible_ids.iter().copied().collect();
        if let Some(&first) = visible_ids.first() {
            self.select_internal(first);
        }
        self.profile_dirty = true;
    }

    pub(super) fn clear_multi_selection(&mut self) {
        if self.multi_selected.len() > 1 {
            if let Some(id) = self.selected {
                self.multi_selected.clear();
                self.multi_selected.insert(id);
            } else {
                self.multi_selected.clear();
            }
            self.profile_dirty = true;
        }
    }

    pub(super) fn select_internal(&mut self, id: TaskId) {
        self.selected = Some(id);
        self.profile_dirty = true;
        self.dependency_search.clear();
        if let Some(task) = self.workspace.tasks.get(&id) {
            self.move_parent = task.parent;
            self.dependency_mode = task.dependency_rule.mode;
            self.dependency_delay_days = task.dependency_rule.delay_days;
            self.importance_draft = task.importance;
            self.urgency_draft = task.urgency;
            self.effort_draft = task
                .effort_points
                .map_or_else(String::new, |value| value.to_string());
            self.title_draft = task.title.clone();
            self.notes_draft = task.notes.clone();
            self.notes_selection = None;
            self.reminder_draft = task
                .reminder_at
                .map_or_else(String::new, |at| at.format("%Y-%m-%d %H:%M").to_string());
            self.start_draft = task
                .dates
                .start
                .map_or_else(String::new, |date| date.to_string());
            self.due_draft = task
                .dates
                .due
                .map_or_else(String::new, |date| date.to_string());
            self.review_date_draft = task
                .review_date
                .map_or_else(String::new, |date| date.to_string());
            self.review_interval_draft = task
                .review_interval_days
                .map_or_else(String::new, |days| days.to_string());
            self.template_new_date_draft = task
                .dates
                .due
                .or(task.dates.start)
                .or(task.review_date)
                .map_or_else(String::new, |date| date.to_string());
            self.effort_slider_val = task.effort_points.unwrap_or(50).min(100);
            if let Some(at) = task.reminder_at {
                self.reminder_time_hour = at.hour() as u8;
                self.reminder_time_min = at.minute() as u8;
            }
            if let Some(days) = task.review_interval_days {
                if days % 365 == 0 && days >= 365 {
                    self.review_every_count = days / 365;
                    self.review_every_unit = "years".to_owned();
                } else if days % 30 == 0 && days >= 30 {
                    self.review_every_count = days / 30;
                    self.review_every_unit = "months".to_owned();
                } else if days % 7 == 0 && days >= 7 {
                    self.review_every_count = days / 7;
                    self.review_every_unit = "weeks".to_owned();
                } else {
                    self.review_every_count = days.max(1);
                    self.review_every_unit = "days".to_owned();
                }
            } else {
                self.review_every_count = 1;
                self.review_every_unit = "weeks".to_owned();
            }
            self.project_status_label = match task.status {
                TaskStatus::Completed => "Completed".to_owned(),
                TaskStatus::Canceled => "Suspended".to_owned(),
                TaskStatus::Active => {
                    if self
                        .workspace
                        .project_progress(id)
                        .ok()
                        .and_then(|p| p.percentage())
                        .is_some_and(|pct| pct > 0.0)
                    {
                        "In Progress".to_owned()
                    } else {
                        "Not Started".to_owned()
                    }
                }
            };
            (
                self.recurrence_kind,
                self.recurrence_every,
                self.recurrence_policy,
            ) = match task.recurrence.map(|recurrence| recurrence.rule) {
                None => (RecurrenceKind::None, 1, InvalidDatePolicy::ClampToLastDay),
                Some(RecurrenceRule::Daily { every }) => (
                    RecurrenceKind::Daily,
                    every,
                    InvalidDatePolicy::ClampToLastDay,
                ),
                Some(RecurrenceRule::Weekly { every, .. }) => (
                    RecurrenceKind::Weekly,
                    every,
                    InvalidDatePolicy::ClampToLastDay,
                ),
                Some(RecurrenceRule::Monthly { every, policy }) => {
                    (RecurrenceKind::Monthly, every, policy)
                }
                Some(RecurrenceRule::Yearly { every, policy }) => {
                    (RecurrenceKind::Yearly, every, policy)
                }
                Some(RecurrenceRule::AfterCompletionDays { days }) => (
                    RecurrenceKind::AfterCompletion,
                    days,
                    InvalidDatePolicy::ClampToLastDay,
                ),
            };
            let (start_time, due_time) = (task.dates.start_time, task.dates.due_time);
            self.inherit_parent_dates = task.dates.inherit;
            self.use_time = start_time.is_some() || due_time.is_some();
            let hour_and_minute = |time: Option<NaiveTime>, default| {
                time.map_or(default, |time| (time.hour() as u8, time.minute() as u8))
            };
            (self.start_time_hour, self.start_time_min) = hour_and_minute(start_time, (9, 0));
            (self.due_time_hour, self.due_time_min) = hour_and_minute(due_time, (18, 0));
            self.recurrence_days = match task.recurrence.map(|recurrence| recurrence.rule) {
                Some(RecurrenceRule::Weekly { days, .. }) => days,
                _ => WeekdaySet::default(),
            };
            if let Some(rec) = task.recurrence {
                self.recurrence_subtask_reset = rec.subtask_reset_mode;
                self.recurrence_trigger = rec.trigger;
                self.recurrence_create_completed_copy = rec.create_completed_copy;
                match rec.end {
                    RecurrenceEnd::None => {
                        self.recurrence_end_mode = RecurrenceEndMode::Infinite;
                        self.recurrence_end_count = 10;
                        self.recurrence_end_date_draft = String::new();
                    }
                    RecurrenceEnd::Occurrences(count) => {
                        self.recurrence_end_mode = RecurrenceEndMode::Occurrences;
                        self.recurrence_end_count = count;
                        self.recurrence_end_date_draft = String::new();
                    }
                    RecurrenceEnd::UntilDate(date) => {
                        self.recurrence_end_mode = RecurrenceEndMode::UntilDate;
                        self.recurrence_end_count = 10;
                        self.recurrence_end_date_draft = date.to_string();
                    }
                }
            } else {
                self.recurrence_subtask_reset = SubtaskResetMode::None;
                self.recurrence_trigger = RecurrenceTrigger::OnParentCompletion;
                self.recurrence_create_completed_copy = false;
                self.recurrence_end_mode = RecurrenceEndMode::Infinite;
                self.recurrence_end_count = 10;
                self.recurrence_end_date_draft = String::new();
            }
        }
    }

    pub(super) fn nav_back(&mut self) {
        if self.nav_history_idx > 0 && !self.nav_history.is_empty() {
            self.nav_history_idx -= 1;
            let id = self.nav_history[self.nav_history_idx];
            self.select_internal(id);
        }
    }

    pub(super) fn nav_forward(&mut self) {
        if self.nav_history_idx + 1 < self.nav_history.len() {
            self.nav_history_idx += 1;
            let id = self.nav_history[self.nav_history_idx];
            self.select_internal(id);
        }
    }

    pub fn navigate_to_task(&mut self, target_id: TaskId) {
        let Some(task) = self.workspace.tasks.get(&target_id) else {
            self.notice = Some(format!("Linked task #{} not found.", target_id.0));
            return;
        };
        if task.deleted_at.is_some() {
            self.notice = Some(format!("Linked task #{} is in Trash.", target_id.0));
            self.set_view(View::Trash);
            self.select(target_id);
            return;
        }

        // Expand all ancestors
        let mut curr = task.parent;
        while let Some(pid) = curr {
            self.expanded.insert(pid);
            curr = self.workspace.tasks.get(&pid).and_then(|p| p.parent);
        }

        // If in Trash view, switch to Outline so the task is visible
        if self.view == View::Trash {
            self.set_view(View::Outline);
        }

        self.select(target_id);
        self.profile_dirty = true;
        self.notice = Some(format!(
            "Navigated to task: {}",
            self.workspace.tasks[&target_id].title
        ));
    }

    pub fn set_bookmark(&mut self, slot: usize) {
        if slot >= 10 {
            return;
        }
        if let Some(selected) = self.selected {
            if let Some(task) = self.workspace.tasks.get(&selected) {
                if task.deleted_at.is_none() {
                    self.bookmarks[slot] = Some(selected);
                    self.profile_dirty = true;
                    self.notice = Some(format!("Bookmark {slot} set to: {}", task.title));
                }
            }
        } else {
            self.notice = Some("No task selected to bookmark.".into());
        }
    }

    pub fn clear_bookmark(&mut self, slot: usize) {
        if slot < 10 && self.bookmarks[slot].is_some() {
            self.bookmarks[slot] = None;
            self.profile_dirty = true;
            self.notice = Some(format!("Bookmark {slot} cleared."));
        }
    }

    pub fn jump_to_bookmark(&mut self, slot: usize) {
        if slot >= 10 {
            return;
        }
        if let Some(task_id) = self.bookmarks[slot] {
            let info = self
                .workspace
                .tasks
                .get(&task_id)
                .map(|t| (t.deleted_at.is_none(), t.title.clone()));
            if let Some((not_deleted, title)) = info {
                if not_deleted {
                    self.navigate_to_task(task_id);
                    self.notice = Some(format!("Jumped to Bookmark {slot}: {title}"));
                    return;
                }
            }
            self.bookmarks[slot] = None;
            self.profile_dirty = true;
            self.notice = Some(format!(
                "Bookmark {slot} points to a deleted task and was cleared."
            ));
        } else {
            self.notice = Some(format!("Bookmark {slot} is not set."));
        }
    }

    pub fn jump_next_bookmark(&mut self) {
        let current_slot = self
            .selected
            .and_then(|sel| self.bookmarks.iter().position(|b| *b == Some(sel)));
        let start = current_slot.map_or(0, |s| (s + 1) % 10);
        for offset in 0..10 {
            let slot = (start + offset) % 10;
            if self.bookmarks[slot].is_some() {
                self.jump_to_bookmark(slot);
                return;
            }
        }
        self.notice = Some("No bookmarks are set.".into());
    }

    pub fn jump_prev_bookmark(&mut self) {
        let current_slot = self
            .selected
            .and_then(|sel| self.bookmarks.iter().position(|b| *b == Some(sel)));
        let start = current_slot.map_or(9, |s| if s == 0 { 9 } else { s - 1 });
        for offset in 0..10 {
            let slot = (start + 10 - offset) % 10;
            if self.bookmarks[slot].is_some() {
                self.jump_to_bookmark(slot);
                return;
            }
        }
        self.notice = Some("No bookmarks are set.".into());
    }

    pub(super) fn selection_path(&self) -> Vec<(TaskId, String)> {
        let mut path = Vec::new();
        let mut current = self.selected;
        let mut seen = BTreeSet::new();
        while let Some(id) = current {
            if !seen.insert(id) {
                break;
            }
            if let Some(task) = self.workspace.tasks.get(&id) {
                path.push((id, task.title.clone()));
                current = task.parent;
            } else {
                break;
            }
        }
        path.reverse();
        path
    }

    pub(super) fn move_selected_sibling(&mut self, offset: isize) {
        let Some(id) = self.selected else { return };
        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };
        let parent = task.parent;
        let siblings = match parent {
            Some(p) => self
                .workspace
                .tasks
                .get(&p)
                .map_or_else(Vec::new, |pt| pt.children.clone()),
            None => self.workspace.roots.clone(),
        };
        let Some(current_idx) = siblings.iter().position(|&s| s == id) else {
            return;
        };
        let max_idx = siblings.len().saturating_sub(1) as isize;
        let new_idx = (current_idx as isize + offset).clamp(0, max_idx) as usize;
        if new_idx != current_idx {
            self.move_task(id, parent, new_idx);
        }
    }

    pub(super) fn default_new_item_parent(&self) -> Option<TaskId> {
        if self.view == View::Inbox {
            return Some(self.workspace.inbox_id().unwrap_or(TaskId(1)));
        }
        if let Some(sel) = self.selected {
            if Some(sel) == self.workspace.inbox_id() {
                return Some(sel);
            }
            if let Some(task) = self.workspace.tasks.get(&sel) {
                return task.parent;
            }
        }
        None
    }

    pub(super) fn create_task(&mut self, parent: Option<TaskId>, kind: TaskKind, title: String) {
        if self.editing_task.is_some() {
            self.commit_inline_edit();
        }
        match self
            .workspace
            .create_task_with_actions(parent, kind, title.clone())
        {
            Ok((id, actions)) => {
                if let Some(parent) = parent {
                    self.expanded.insert(parent);
                }
                self.select(id);
                self.editing_task = Some(id);
                self.inline_title_draft = title;
                self.request_inline_focus = true;
                self.dispatch_executed_actions(&actions);
                self.mark_dirty();
            }
            Err(error) => self.notice = Some(format!("Could not create item: {error}")),
        }
    }

    pub(super) fn set_completed(&mut self, id: TaskId, completed: bool) {
        if let Some(task) = self.workspace.tasks.get(&id) {
            if task.kind == TaskKind::Folder {
                self.notice = Some("Folders are containers and cannot be completed.".into());
                return;
            }
        }
        let today = Local::now().date_naive();
        if completed {
            match self.workspace.complete_task_with_actions(id, today) {
                Ok(actions) => {
                    self.refresh_due_draft(id);
                    self.dispatch_executed_actions(&actions);
                    self.mark_dirty();
                }
                Err(error) => self.notice = Some(format!("Could not change status: {error}")),
            }
        } else {
            match self.workspace.set_status_at(id, TaskStatus::Active, today) {
                Ok(()) => {
                    self.refresh_due_draft(id);
                    self.mark_dirty();
                }
                Err(error) => self.notice = Some(format!("Could not change status: {error}")),
            }
        }
    }

    pub(super) fn refresh_due_draft(&mut self, id: TaskId) {
        if self.selected == Some(id) {
            if let Some(task) = self.workspace.tasks.get(&id) {
                self.inherit_parent_dates = task.dates.inherit;
                self.due_draft = task
                    .dates
                    .due
                    .map_or_else(String::new, |date| date.to_string());
                self.start_draft = task
                    .dates
                    .start
                    .map_or_else(String::new, |date| date.to_string());
            }
        }
    }

    pub(super) fn update_dates(
        &mut self,
        id: TaskId,
        new_start: Option<NaiveDate>,
        new_due: Option<NaiveDate>,
    ) {
        if let Some(task) = self.workspace.tasks.get(&id) {
            let mut adjusted_start = new_start;
            let mut adjusted_due = new_due;
            if let (Some(s), Some(d)) = (adjusted_start, adjusted_due) {
                if s > d {
                    if task.dates.due != new_due {
                        adjusted_start = Some(d);
                    } else {
                        adjusted_due = Some(s);
                    }
                }
            }
            let updated = TaskDates {
                start: adjusted_start,
                due: adjusted_due,
                inherit: false,
                ..task.dates
            };
            match self.workspace.set_dates(id, updated) {
                Ok(()) => {
                    self.refresh_due_draft(id);
                    self.mark_dirty();
                }
                Err(error) => self.notice = Some(format!("Could not change dates: {error}")),
            }
        }
    }

    /// Starts or stops taking the dates of a task from its ancestors.
    pub(super) fn update_date_inheritance(&mut self, id: TaskId) {
        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };
        let updated = TaskDates {
            inherit: self.inherit_parent_dates,
            ..task.dates
        };
        match self.workspace.set_dates(id, updated) {
            Ok(()) => {
                self.refresh_due_draft(id);
                self.mark_dirty();
            }
            Err(error) => self.notice = Some(format!("Could not inherit dates: {error}")),
        }
    }

    /// Saves the times of the timing editor, or removes them when it does not use time.
    pub(super) fn update_times(&mut self, id: TaskId) {
        let Some(task) = self.workspace.tasks.get(&id) else {
            return;
        };
        let time = |hour: u8, minute: u8| {
            NaiveTime::from_hms_opt(hour.into(), minute.into(), 0).filter(|_| self.use_time)
        };
        let updated = TaskDates {
            start_time: time(self.start_time_hour, self.start_time_min),
            due_time: time(self.due_time_hour, self.due_time_min),
            inherit: false,
            ..task.dates
        };
        match self.workspace.set_dates(id, updated) {
            Ok(()) => {
                self.refresh_due_draft(id);
                self.mark_dirty();
            }
            Err(error) => self.notice = Some(format!("Could not change times: {error}")),
        }
    }

    pub(super) fn restore_backup(&mut self) {
        let backup = backup_file_path(&self.file_path);
        match Workspace::load_json(&backup) {
            Ok(workspace) => {
                self.workspace = workspace;
                self.save_enabled = true;
                self.backup_available = false;
                self.selected = None;
                self.mark_dirty();
                self.notice = Some("Data restored from backup.".into());
            }
            Err(error) => {
                self.notice = Some(format!("Could not restore backup: {error}"));
            }
        }
    }

    pub(super) fn move_task(&mut self, id: TaskId, parent: Option<TaskId>, index: usize) {
        match self.workspace.move_task(id, parent, index) {
            Ok(()) => {
                self.move_parent = parent;
                if let Some(parent) = parent {
                    self.expanded.insert(parent);
                }
                self.mark_dirty();
            }
            Err(CoreError::HierarchyCycle) => {
                self.notice = Some("A project cannot be moved into itself or a descendant.".into())
            }
            Err(error) => self.notice = Some(format!("Could not move task: {error}")),
        }
    }

    pub(super) fn apply_drag_and_drop(&mut self) {
        let Some(dragged_id) = self.dragging_task.take() else {
            return;
        };
        let Some(drop_target) = self.drop_target.take() else {
            return;
        };
        if !self.save_enabled {
            return;
        }

        let tasks_to_move =
            if self.multi_selected.contains(&dragged_id) && self.multi_selected.len() > 1 {
                let mut sel: Vec<TaskId> = self.multi_selected.iter().copied().collect();
                sel.sort_by_key(|id| {
                    self.cached_visible_ids
                        .iter()
                        .position(|x| x == id)
                        .unwrap_or(usize::MAX)
                });
                sel
            } else {
                vec![dragged_id]
            };

        match self.workspace.reorder_or_reparent_tasks(
            &tasks_to_move,
            drop_target.target_id,
            drop_target.position,
        ) {
            Ok(()) => {
                if drop_target.position == DropPosition::Into {
                    self.expanded.insert(drop_target.target_id);
                }
                self.mark_dirty();
            }
            Err(CoreError::HierarchyCycle) => {
                self.notice =
                    Some("A task or project cannot be moved into itself or a descendant.".into());
            }
            Err(CoreError::InboxProtected) => {
                self.notice = Some(
                    "The Inbox folder cannot be placed inside another task or project.".into(),
                );
            }
            Err(error) => {
                self.notice = Some(format!("Could not move task: {error}"));
            }
        }
    }

    pub(super) fn drop_onto_root_end(&mut self) {
        let Some(dragged_id) = self.dragging_task.take() else {
            return;
        };
        self.drop_target = None;
        if !self.save_enabled {
            return;
        }
        let tasks_to_move =
            if self.multi_selected.contains(&dragged_id) && self.multi_selected.len() > 1 {
                let mut sel: Vec<TaskId> = self.multi_selected.iter().copied().collect();
                sel.sort_by_key(|id| {
                    self.cached_visible_ids
                        .iter()
                        .position(|x| x == id)
                        .unwrap_or(usize::MAX)
                });
                sel
            } else {
                vec![dragged_id]
            };
        match self
            .workspace
            .move_task_branches(&tasks_to_move, None, None)
        {
            Ok(()) => {
                self.mark_dirty();
            }
            Err(error) => {
                self.notice = Some(format!("Could not move to end: {error}"));
            }
        }
    }

    pub(super) fn render_drag_preview(&self, ctx: &egui::Context, pointer_pos: egui::Pos2) {
        let Some(dragged_id) = self.dragging_task else {
            return;
        };
        let is_multi = self.multi_selected.contains(&dragged_id) && self.multi_selected.len() > 1;
        let title = if is_multi {
            format!("Move {} tasks", self.multi_selected.len())
        } else {
            self.workspace
                .tasks
                .get(&dragged_id)
                .map(|t| t.title.as_str())
                .unwrap_or("Task")
                .to_owned()
        };

        let hint = match self.drop_target.as_ref().map(|t| t.position) {
            Some(DropPosition::Before) => " (before)",
            Some(DropPosition::After) => " (after)",
            Some(DropPosition::Into) => " (as subtask ↳)",
            None => "",
        };

        egui::Area::new(egui::Id::new("task_drag_preview_area"))
            .interactable(false)
            .order(egui::Order::Tooltip)
            .fixed_pos(pointer_pos + egui::vec2(16.0, 16.0))
            .show(ctx, |ui| {
                let bg = if ui.visuals().dark_mode {
                    egui::Color32::from_rgb(36, 40, 48)
                } else {
                    egui::Color32::from_rgb(255, 255, 255)
                };
                let border = egui::Color32::from_rgb(0, 120, 215);
                egui::Frame::popup(ui.style())
                    .fill(bg)
                    .stroke(egui::Stroke::new(1.5_f32, border))
                    .corner_radius(egui::CornerRadius::same(4))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 2],
                        blur: 8,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(60),
                    })
                    .inner_margin(egui::Margin::symmetric(8, 4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("⇄")
                                    .size(13.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(0, 120, 215)),
                            );
                            ui.label(egui::RichText::new(&title).size(12.0).strong());
                            if !hint.is_empty() {
                                ui.label(
                                    egui::RichText::new(hint)
                                        .size(11.0)
                                        .color(egui::Color32::from_rgb(0, 120, 215)),
                                );
                            }
                        });
                    });
            });
    }

    pub(super) fn handle_drag_drop_lifecycle(&mut self, ui: &mut egui::Ui) {
        if self.dragging_task.is_none() {
            return;
        }

        // Cancel on Escape key
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.dragging_task = None;
            self.drop_target = None;
            ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
            return;
        }

        // Draw drop indicators on top of all rows if target exists
        if let Some(target) = self.drop_target {
            let accent_color = egui::Color32::from_rgb(0, 120, 215);
            let left_indent = target.rect.left() + (target.depth as f32) * 16.0 + 8.0;
            match target.position {
                DropPosition::Before => {
                    let line_y = target.rect.top();
                    ui.painter().line_segment(
                        [
                            egui::pos2(left_indent, line_y),
                            egui::pos2(target.rect.right(), line_y),
                        ],
                        egui::Stroke::new(2.5_f32, accent_color),
                    );
                    ui.painter().circle_filled(
                        egui::pos2(left_indent, line_y),
                        4.0_f32,
                        accent_color,
                    );
                }
                DropPosition::After => {
                    let line_y = target.rect.bottom();
                    ui.painter().line_segment(
                        [
                            egui::pos2(left_indent, line_y),
                            egui::pos2(target.rect.right(), line_y),
                        ],
                        egui::Stroke::new(2.5_f32, accent_color),
                    );
                    ui.painter().circle_filled(
                        egui::pos2(left_indent, line_y),
                        4.0_f32,
                        accent_color,
                    );
                }
                DropPosition::Into => {
                    let fill_color = egui::Color32::from_rgba_unmultiplied(0, 120, 215, 38);
                    ui.painter()
                        .rect_filled(target.rect, egui::CornerRadius::same(2), fill_color);
                    ui.painter().rect_stroke(
                        target.rect,
                        egui::CornerRadius::same(2),
                        egui::Stroke::new(1.5_f32, accent_color),
                        egui::StrokeKind::Inside,
                    );
                }
            }
        }

        let pointer_pos = ui.input(|i| i.pointer.interact_pos().or_else(|| i.pointer.hover_pos()));
        let released = ui.input(|i| i.pointer.any_released());

        if released {
            if self.drop_target.is_some() {
                self.apply_drag_and_drop();
            } else if let Some(pos) = pointer_pos {
                let table_rect = ui.min_rect();
                if table_rect.contains(pos) || pos.y > table_rect.bottom() {
                    self.drop_onto_root_end();
                } else {
                    self.dragging_task = None;
                    self.drop_target = None;
                }
            } else {
                self.dragging_task = None;
                self.drop_target = None;
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
        } else if let Some(pos) = pointer_pos {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            self.render_drag_preview(ui.ctx(), pos);
        }
    }
}
