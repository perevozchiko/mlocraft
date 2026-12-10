use super::*;

impl Workspace {
    /// Returns the Inbox folder, creating it on first use. Plain active root tasks that predate
    /// the Inbox are moved into it so they keep appearing in the Inbox view.
    pub fn ensure_inbox(&mut self) -> TaskId {
        self.seed_defaults();
        if let Some(id) = self.inbox_id() {
            return id;
        }
        let loose: Vec<TaskId> = self
            .roots
            .iter()
            .copied()
            .filter(|id| {
                self.tasks.get(id).is_some_and(|task| {
                    task.kind == TaskKind::Task
                        && task.status == TaskStatus::Active
                        && task.deleted_at.is_none()
                })
            })
            .collect();
        let id = self
            .create_task(None, TaskKind::Folder, "<Inbox>")
            .expect("a fixed non-empty title at the root is always valid");
        self.inbox = Some(id);
        for task_id in loose {
            // Plain root tasks have no cycle risk and the Inbox is a folder.
            let _ = self.move_task(task_id, Some(id), usize::MAX);
        }
        id
    }

    /// Active, non-deleted plain tasks directly inside the Inbox.
    pub fn inbox_tasks(&self) -> Vec<TaskId> {
        let Some(inbox) = self.inbox_id() else {
            return Vec::new();
        };
        self.tasks[&inbox]
            .children
            .iter()
            .copied()
            .filter(|id| {
                self.tasks.get(id).is_some_and(|task| {
                    task.kind == TaskKind::Task
                        && task.status == TaskStatus::Active
                        && task.deleted_at.is_none()
                })
            })
            .collect()
    }

    /// Records creation and modification times by comparing with the state before the edit.
    /// New tasks get both stamps; tasks whose content changed get a new modification stamp.
    pub fn stamp_modified(&mut self, before: &Workspace, now: NaiveDateTime) {
        for (id, task) in self.tasks.iter_mut() {
            match before.tasks.get(id) {
                None => {
                    task.created_at.get_or_insert(now);
                    task.modified_at = Some(now);
                }
                Some(old) if old != task => task.modified_at = Some(now),
                Some(_) => {}
            }
        }
    }

    /// Non-deleted tasks ordered by most recent modification, newest first.
    pub fn recently_modified(&self, limit: usize) -> Vec<TaskId> {
        let mut items: Vec<(NaiveDateTime, TaskId)> = self
            .tasks
            .values()
            .filter(|task| task.deleted_at.is_none() && Some(task.id) != self.inbox)
            .filter_map(|task| task.modified_at.map(|at| (at, task.id)))
            .collect();
        items.sort_by(|a, b| b.cmp(a));
        items.into_iter().take(limit).map(|(_, id)| id).collect()
    }

    pub fn create_task(
        &mut self,
        parent: Option<TaskId>,
        kind: TaskKind,
        title: impl Into<String>,
    ) -> Result<TaskId, CoreError> {
        self.create_task_with_actions(parent, kind, title)
            .map(|(id, _)| id)
    }

    pub fn create_task_with_actions(
        &mut self,
        parent: Option<TaskId>,
        kind: TaskKind,
        title: impl Into<String>,
    ) -> Result<(TaskId, Vec<ExecutedAction>), CoreError> {
        self.create_task_with_uuid_and_actions(Uuid::new_v4(), parent, kind, title)
    }

    pub fn create_task_with_uuid(
        &mut self,
        uuid: Uuid,
        parent: Option<TaskId>,
        kind: TaskKind,
        title: impl Into<String>,
    ) -> Result<TaskId, CoreError> {
        self.create_task_with_uuid_and_actions(uuid, parent, kind, title)
            .map(|(id, _)| id)
    }

    pub fn create_task_with_uuid_and_actions(
        &mut self,
        uuid: Uuid,
        parent: Option<TaskId>,
        kind: TaskKind,
        title: impl Into<String>,
    ) -> Result<(TaskId, Vec<ExecutedAction>), CoreError> {
        let title = nonempty(title.into())?;
        if let Some(pid) = parent {
            let parent_task = self.task_mut(pid)?;
            if parent_task.kind == TaskKind::Task {
                parent_task.kind = TaskKind::Project;
            }
        }
        self.check_parent(parent)?;
        let id = TaskId(self.next_task_id);
        self.next_task_id = self
            .next_task_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("task ID space exhausted".into()))?;
        self.tasks.insert(
            id,
            Task {
                id,
                uuid,
                title,
                notes: String::new(),
                parent,
                children: Vec::new(),
                kind,
                status: TaskStatus::Active,
                dates: TaskDates::default(),
                contexts: BTreeSet::new(),
                dependencies: BTreeSet::new(),
                dependency_rule: DependencyRule::default(),
                project_mode: ProjectMode::Parallel,
                importance: 0,
                urgency: 0,
                effort_points: None,
                recurrence: None,
                occurrences: Vec::new(),
                hide_in_actions: false,
                goal: GoalKind::None,
                review_date: None,
                review_interval_days: None,
                deleted_at: None,
                starred: false,
                created_at: None,
                modified_at: None,
                reminder_at: None,
                reminder_dismissed: false,
                flag: None,
                do_not_archive: false,
                text_tags: Vec::new(),
                time_required_minutes: None,
            },
        );
        self.siblings_mut(parent).push(id);
        let actions = self.trigger_automation(AutomationEvent::TaskCreated, id);
        Ok((id, actions))
    }

    pub fn set_title(&mut self, id: TaskId, title: impl Into<String>) -> Result<(), CoreError> {
        let title = nonempty(title.into())?;
        self.task_mut(id)?.title = title;
        Ok(())
    }

    pub fn set_notes(&mut self, id: TaskId, notes: impl Into<String>) -> Result<(), CoreError> {
        self.task_mut(id)?.notes = notes.into();
        Ok(())
    }

    pub fn set_hide_in_actions(&mut self, id: TaskId, hide: bool) -> Result<(), CoreError> {
        self.task_mut(id)?.hide_in_actions = hide;
        Ok(())
    }

    pub fn set_starred(&mut self, id: TaskId, starred: bool) -> Result<(), CoreError> {
        self.task_mut(id)?.starred = starred;
        Ok(())
    }

    pub fn set_do_not_archive(&mut self, id: TaskId, value: bool) -> Result<(), CoreError> {
        self.task_mut(id)?.do_not_archive = value;
        Ok(())
    }

    pub fn toggle_starred(&mut self, id: TaskId) -> Result<bool, CoreError> {
        let task = self.task_mut(id)?;
        task.starred = !task.starred;
        Ok(task.starred)
    }

    pub fn starred_tasks(&self) -> Vec<TaskId> {
        let mut result = Vec::new();
        for root in &self.roots {
            self.collect_starred(*root, &mut result);
        }
        result
    }

    pub(super) fn collect_starred(&self, id: TaskId, result: &mut Vec<TaskId>) {
        let Some(task) = self.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            return;
        }
        if task.starred {
            result.push(id);
        }
        for child in &task.children {
            self.collect_starred(*child, result);
        }
    }

    pub fn set_goal(&mut self, id: TaskId, goal: GoalKind) -> Result<(), CoreError> {
        self.task_mut(id)?.goal = goal;
        Ok(())
    }

    pub fn set_text_tags(&mut self, id: TaskId, tags: Vec<String>) -> Result<(), CoreError> {
        self.task_mut(id)?.text_tags = tags;
        Ok(())
    }

    pub fn set_time_required_minutes(
        &mut self,
        id: TaskId,
        minutes: Option<u32>,
    ) -> Result<(), CoreError> {
        self.task_mut(id)?.time_required_minutes = minutes;
        Ok(())
    }

    pub fn set_review(
        &mut self,
        id: TaskId,
        review_date: Option<NaiveDate>,
        interval_days: Option<u32>,
    ) -> Result<(), CoreError> {
        let task = self.task_mut(id)?;
        task.review_date = review_date;
        task.review_interval_days = interval_days;
        Ok(())
    }

    /// Sets or clears the reminder and re-arms it.
    pub fn set_reminder(&mut self, id: TaskId, at: Option<NaiveDateTime>) -> Result<(), CoreError> {
        let task = self.task_mut(id)?;
        task.reminder_at = at;
        task.reminder_dismissed = false;
        Ok(())
    }

    /// Acknowledges a fired reminder without changing its time.
    pub fn dismiss_reminder(&mut self, id: TaskId) -> Result<(), CoreError> {
        self.task_mut(id)?.reminder_dismissed = true;
        Ok(())
    }

    /// Snoozes an active reminder to an explicit future date and time, re-arming it.
    pub fn snooze_reminder(&mut self, id: TaskId, until: NaiveDateTime) -> Result<(), CoreError> {
        let task = self.task_mut(id)?;
        task.reminder_at = Some(until);
        task.reminder_dismissed = false;
        Ok(())
    }

    /// Snoozes an active reminder by adding a duration from `now`, re-arming it.
    pub fn snooze_reminder_by(
        &mut self,
        id: TaskId,
        now: NaiveDateTime,
        duration: chrono::Duration,
    ) -> Result<NaiveDateTime, CoreError> {
        let until = now
            .checked_add_signed(duration)
            .ok_or(CoreError::InvalidDates)?;
        self.snooze_reminder(id, until)?;
        Ok(until)
    }

    /// Snoozes an active reminder until tomorrow at 9:00 AM.
    pub fn snooze_reminder_tomorrow_morning(
        &mut self,
        id: TaskId,
        now: NaiveDateTime,
    ) -> Result<NaiveDateTime, CoreError> {
        let tomorrow = now.date().succ_opt().ok_or(CoreError::InvalidDates)?;
        let time = chrono::NaiveTime::from_hms_opt(9, 0, 0).unwrap();
        let until = NaiveDateTime::new(tomorrow, time);
        self.snooze_reminder(id, until)?;
        Ok(until)
    }

    /// Dismisses all currently missed reminders. Returns the count of dismissed reminders.
    pub fn dismiss_all_reminders(&mut self, now: NaiveDateTime) -> Result<usize, CoreError> {
        let ids = self.missed_reminders(now);
        let count = ids.len();
        for id in ids {
            self.dismiss_reminder(id)?;
        }
        Ok(count)
    }

    /// Snoozes all currently missed reminders by adding a duration from `now`.
    pub fn snooze_all_reminders_by(
        &mut self,
        now: NaiveDateTime,
        duration: chrono::Duration,
    ) -> Result<usize, CoreError> {
        let ids = self.missed_reminders(now);
        let count = ids.len();
        for id in ids {
            self.snooze_reminder_by(id, now, duration)?;
        }
        Ok(count)
    }

    /// Snoozes all currently missed reminders until tomorrow at 9:00 AM.
    pub fn snooze_all_reminders_tomorrow_morning(
        &mut self,
        now: NaiveDateTime,
    ) -> Result<usize, CoreError> {
        let ids = self.missed_reminders(now);
        let count = ids.len();
        for id in ids {
            self.snooze_reminder_tomorrow_morning(id, now)?;
        }
        Ok(count)
    }

    /// Active, non-deleted tasks whose armed reminder time has passed, oldest reminder first.
    pub fn missed_reminders(&self, now: NaiveDateTime) -> Vec<TaskId> {
        let mut items: Vec<(NaiveDateTime, TaskId)> = self
            .tasks
            .values()
            .filter(|task| {
                task.deleted_at.is_none()
                    && task.status == TaskStatus::Active
                    && !task.reminder_dismissed
            })
            .filter_map(|task| {
                task.reminder_at
                    .filter(|at| *at <= now)
                    .map(|at| (at, task.id))
            })
            .collect();
        items.sort();
        items.into_iter().map(|(_, id)| id).collect()
    }

    pub fn mark_reviewed_at(&mut self, id: TaskId, today: NaiveDate) -> Result<(), CoreError> {
        self.mark_reviewed_at_with_actions(id, today).map(|_| ())
    }

    pub fn mark_reviewed_at_with_actions(
        &mut self,
        id: TaskId,
        today: NaiveDate,
    ) -> Result<Vec<ExecutedAction>, CoreError> {
        let task = self.task_mut(id)?;
        task.review_date = match task.review_interval_days {
            Some(days) => Some(
                today
                    .checked_add_signed(Duration::days(i64::from(days)))
                    .ok_or(CoreError::RecurrenceExhausted)?,
            ),
            None => None,
        };
        let actions = self.trigger_automation(AutomationEvent::TaskReviewed, id);
        Ok(actions)
    }

    pub fn pending_reviews(&self, today: NaiveDate) -> Vec<TaskId> {
        let mut result = Vec::new();
        for root in &self.roots {
            self.collect_pending_reviews(*root, today, &mut result);
        }
        result
    }

    pub fn set_task_kind(&mut self, id: TaskId, kind: TaskKind) -> Result<(), CoreError> {
        if kind != TaskKind::Folder {
            self.check_not_inbox(id)?;
        }
        let task = self.task(id)?;
        if kind == TaskKind::Task && !task.children.is_empty() {
            return Err(CoreError::ParentMustBeProject);
        }
        if kind == TaskKind::Folder && task.recurrence.is_some() {
            return Err(CoreError::InvalidRecurrence("folders cannot recur"));
        }
        let task = self.task_mut(id)?;
        task.kind = kind;
        if kind == TaskKind::Folder && task.status == TaskStatus::Completed {
            task.status = TaskStatus::Active;
            task.dates.completed = None;
        }
        Ok(())
    }

    pub fn set_status(&mut self, id: TaskId, status: TaskStatus) -> Result<(), CoreError> {
        let task = self.task(id)?;
        if task.kind == TaskKind::Folder && status == TaskStatus::Completed {
            return Err(CoreError::CannotCompleteFolder);
        }
        let task = self.task_mut(id)?;
        if task.recurrence.is_some() && status == TaskStatus::Completed {
            return Err(CoreError::RecurrenceNeedsDate);
        }
        task.status = status;
        if status != TaskStatus::Completed {
            task.dates.completed = None;
        }
        self.refresh_inherited_dates(id);
        Ok(())
    }

    /// Changes status using a caller-supplied date, avoiding a hidden clock in
    /// the domain model. Only completed tasks retain a completion date.
    pub fn set_status_at(
        &mut self,
        id: TaskId,
        status: TaskStatus,
        date: NaiveDate,
    ) -> Result<(), CoreError> {
        let task = self.task(id)?;
        if task.kind == TaskKind::Folder && status == TaskStatus::Completed {
            return Err(CoreError::CannotCompleteFolder);
        }
        if status == TaskStatus::Completed && task.recurrence.is_some() {
            return self.complete_task_at(id, date);
        }
        let task = self.task_mut(id)?;
        task.status = status;
        task.dates.completed = (status == TaskStatus::Completed).then_some(date);
        self.refresh_inherited_dates(id);
        if status == TaskStatus::Completed {
            if let Some(parent_id) = self.task(id)?.parent {
                self.check_parent_recurrence_trigger(parent_id, date)?;
            }
        }
        Ok(())
    }

    pub fn set_dates(&mut self, id: TaskId, mut dates: TaskDates) -> Result<(), CoreError> {
        let task = self.task(id)?;
        // A recurring task has its own schedule.
        dates.inherit &= task.recurrence.is_none();
        if dates.inherit && task.status == TaskStatus::Active && task.parent.is_some() {
            dates = TaskDates {
                completed: dates.completed,
                ..self.inherited_dates(id)
            };
        }
        // A time belongs to its date.
        dates.start_time = dates.start_time.filter(|_| dates.start.is_some());
        dates.due_time = dates.due_time.filter(|_| dates.due.is_some());
        if dates
            .start
            .zip(dates.due)
            .is_some_and(|(start, due)| start > due)
        {
            return Err(CoreError::InvalidDates);
        }
        let task = self.task_mut(id)?;
        if let Some(recurrence) = &mut task.recurrence {
            if recurrence.rule.is_calendar() {
                let due = dates.due.ok_or(CoreError::InvalidRecurrence(
                    "calendar recurrence requires a due date",
                ))?;
                if task.dates.due != Some(due) {
                    recurrence.anchor = Some(due);
                    recurrence.ordinal = 0;
                }
            }
        }
        task.dates = dates;
        self.refresh_inherited_dates(id);
        Ok(())
    }

    /// The dates of the nearest ancestors that have a start and a due date.
    fn inherited_dates(&self, id: TaskId) -> TaskDates {
        let mut dates = TaskDates {
            inherit: true,
            ..Default::default()
        };
        let mut next = self.tasks.get(&id).and_then(|task| task.parent);
        while let Some(task) = next.and_then(|id| self.tasks.get(&id)) {
            if dates.start.is_none() {
                (dates.start, dates.start_time) = (task.dates.start, task.dates.start_time);
            }
            if dates.due.is_none() {
                (dates.due, dates.due_time) = (task.dates.due, task.dates.due_time);
            }
            next = task.parent;
        }
        // Dates of different ancestors may contradict each other.
        if dates
            .start
            .zip(dates.due)
            .is_some_and(|(start, due)| start > due)
        {
            (dates.start, dates.start_time) = (dates.due, dates.due_time);
        }
        dates
    }

    /// Updates the active tasks of a branch that inherit their dates.
    pub(super) fn refresh_inherited_dates(&mut self, root: TaskId) {
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            let Some(task) = self.tasks.get(&id) else {
                continue;
            };
            // Children come after their parent, whose dates they may inherit.
            pending.extend(&task.children);
            if task.dates.inherit
                && task.status == TaskStatus::Active
                && task.recurrence.is_none()
                && task.parent.is_some()
            {
                let dates = TaskDates {
                    completed: task.dates.completed,
                    ..self.inherited_dates(id)
                };
                if let Some(task) = self.tasks.get_mut(&id) {
                    task.dates = dates;
                }
            }
        }
    }

    /// Enables or changes repetition for an active task or project with default options.
    pub fn set_recurrence(
        &mut self,
        id: TaskId,
        rule: Option<RecurrenceRule>,
    ) -> Result<(), CoreError> {
        let (end, reset_mode, trigger, completed_copy) = match self.task(id)?.recurrence {
            Some(rec) => (
                rec.end,
                rec.subtask_reset_mode,
                rec.trigger,
                rec.create_completed_copy,
            ),
            None => (
                RecurrenceEnd::None,
                SubtaskResetMode::None,
                RecurrenceTrigger::OnParentCompletion,
                false,
            ),
        };
        self.set_recurrence_options(id, rule, end, reset_mode, trigger, completed_copy)
    }

    /// Enables or changes repetition with full advanced options (stop conditions,
    /// subtask reset modes, triggers, and completed copy creation).
    pub fn set_recurrence_options(
        &mut self,
        id: TaskId,
        rule: Option<RecurrenceRule>,
        end: RecurrenceEnd,
        subtask_reset_mode: SubtaskResetMode,
        trigger: RecurrenceTrigger,
        create_completed_copy: bool,
    ) -> Result<(), CoreError> {
        let task = self.task_mut(id)?;
        if let Some(rule) = rule {
            rule.validate()?;
            if task.kind == TaskKind::Folder || task.status != TaskStatus::Active {
                return Err(CoreError::InvalidRecurrence(
                    "recurrence requires an active task or project",
                ));
            }
            let anchor = if rule.is_calendar() {
                Some(task.dates.due.ok_or(CoreError::InvalidRecurrence(
                    "calendar recurrence requires a due date",
                ))?)
            } else {
                None
            };
            task.dates.inherit = false;
            task.recurrence = Some(Recurrence {
                rule,
                anchor,
                ordinal: 0,
                end,
                subtask_reset_mode,
                trigger,
                create_completed_copy,
            });
        } else {
            task.recurrence = None;
        }
        Ok(())
    }

    pub fn set_task_recurrence(
        &mut self,
        id: TaskId,
        recurrence: Option<Recurrence>,
    ) -> Result<(), CoreError> {
        let task = self.task_mut(id)?;
        if let Some(ref rec) = recurrence {
            rec.rule.validate()?;
            if task.kind == TaskKind::Folder || task.status != TaskStatus::Active {
                return Err(CoreError::InvalidRecurrence(
                    "recurrence requires an active task or project",
                ));
            }
        }
        let task = self.task_mut(id)?;
        task.dates.inherit &= recurrence.is_none();
        task.recurrence = recurrence;
        Ok(())
    }

    /// Resolves the current instance. A non-recurring task becomes completed;
    /// a recurring task records the instance and remains active with a new due
    /// date. Calendar rules preserve their anchor and skip past missed dates.
    pub fn complete_task_at(&mut self, id: TaskId, date: NaiveDate) -> Result<(), CoreError> {
        self.complete_task_with_actions(id, date).map(|_| ())
    }

    pub fn complete_task_with_actions(
        &mut self,
        id: TaskId,
        date: NaiveDate,
    ) -> Result<Vec<ExecutedAction>, CoreError> {
        let is_proj = self
            .tasks
            .get(&id)
            .is_some_and(|t| t.kind == TaskKind::Project);
        self.resolve_occurrence(id, date, OccurrenceResolution::Completed)?;
        let mut executed = self.trigger_automation(AutomationEvent::TaskCompleted, id);
        if is_proj {
            let mut proj_actions = self.trigger_automation(AutomationEvent::ProjectCompleted, id);
            executed.append(&mut proj_actions);
        }
        if let Some(parent_id) = self.tasks.get(&id).and_then(|t| t.parent) {
            if let Some(parent) = self.tasks.get(&parent_id) {
                if parent.kind == TaskKind::Project && parent.dates.completed.is_none() {
                    let all_children_done = parent.children.iter().all(|c| {
                        self.tasks.get(c).is_some_and(|ct| {
                            ct.dates.completed.is_some() || ct.deleted_at.is_some()
                        })
                    });
                    if all_children_done {
                        let mut proj_actions =
                            self.trigger_automation(AutomationEvent::ProjectCompleted, parent_id);
                        executed.append(&mut proj_actions);
                    }
                }
            }
        }
        Ok(executed)
    }

    /// Records a skipped recurring instance and schedules its successor.
    /// For `AfterCompletionDays`, the skip date serves as the new base date.
    pub fn skip_occurrence_at(&mut self, id: TaskId, date: NaiveDate) -> Result<(), CoreError> {
        if self.task(id)?.recurrence.is_none() {
            return Err(CoreError::InvalidRecurrence(
                "only recurring tasks have skippable occurrences",
            ));
        }
        self.resolve_occurrence(id, date, OccurrenceResolution::Skipped)
    }

    pub fn set_project_mode(&mut self, id: TaskId, mode: ProjectMode) -> Result<(), CoreError> {
        let task = self.task_mut(id)?;
        if task.kind != TaskKind::Project {
            return Err(CoreError::ParentMustBeProject);
        }
        task.project_mode = mode;
        Ok(())
    }

    /// Scores are user supplied, not derived from a proprietary algorithm.
    /// `effort_points` measures abstract effort, never elapsed time.
    pub fn set_scoring(
        &mut self,
        id: TaskId,
        importance: u8,
        urgency: u8,
        effort_points: Option<u32>,
    ) -> Result<(), CoreError> {
        check_scoring(importance, urgency, effort_points)?;
        let task = self.task_mut(id)?;
        task.importance = importance;
        task.urgency = urgency;
        task.effort_points = effort_points;
        Ok(())
    }
}
