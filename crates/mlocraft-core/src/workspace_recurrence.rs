use super::*;

impl Workspace {
    pub(super) fn task(&self, id: TaskId) -> Result<&Task, CoreError> {
        self.tasks.get(&id).ok_or(CoreError::TaskNotFound(id))
    }

    pub(super) fn check_parent_recurrence_trigger(
        &mut self,
        parent_id: TaskId,
        date: NaiveDate,
    ) -> Result<(), CoreError> {
        let Some(parent) = self.tasks.get(&parent_id) else {
            return Ok(());
        };
        let Some(rec) = parent.recurrence else {
            return Ok(());
        };
        match rec.trigger {
            RecurrenceTrigger::OnParentCompletion => Ok(()),
            RecurrenceTrigger::OnAnySubtaskCompleted => {
                self.resolve_occurrence(parent_id, date, OccurrenceResolution::Completed)
            }
            RecurrenceTrigger::OnAllSubtasksCompleted => {
                let all_done = parent.children.iter().all(|&child_id| {
                    self.tasks.get(&child_id).is_some_and(|child| {
                        child.status == TaskStatus::Completed || child.deleted_at.is_some()
                    })
                });
                if all_done {
                    self.resolve_occurrence(parent_id, date, OccurrenceResolution::Completed)?;
                }
                Ok(())
            }
        }
    }

    pub(super) fn reset_subtasks_recursive(
        &mut self,
        parent_id: TaskId,
        delta: Option<chrono::Duration>,
    ) {
        let children = self
            .tasks
            .get(&parent_id)
            .map(|t| t.children.clone())
            .unwrap_or_default();
        for child_id in children {
            if let Some(child) = self.tasks.get_mut(&child_id) {
                if child.deleted_at.is_none() {
                    child.status = TaskStatus::Active;
                    child.dates.completed = None;
                    if let Some(delta) = delta {
                        if let Some(due) = child.dates.due {
                            child.dates.due = due.checked_add_signed(delta);
                        }
                        if let Some(start) = child.dates.start {
                            child.dates.start = start.checked_add_signed(delta);
                        }
                        if let Some(rem) = child.reminder_at {
                            child.reminder_at = rem.checked_add_signed(delta);
                            child.reminder_dismissed = false;
                        }
                    }
                }
            }
            self.reset_subtasks_recursive(child_id, delta);
        }
    }

    pub(super) fn create_completed_copy_of_branch(
        &mut self,
        root_id: TaskId,
        completion_date: NaiveDate,
    ) -> Result<TaskId, CoreError> {
        let root_task = self.task(root_id)?;
        let parent = root_task.parent;

        let mut subtree_order = Vec::new();
        self.collect_subtree_order(root_id, &mut subtree_order);

        let mut id_map = BTreeMap::new();
        for &old_id in &subtree_order {
            let new_id = TaskId(self.next_task_id);
            self.next_task_id = self
                .next_task_id
                .checked_add(1)
                .ok_or_else(|| CoreError::CorruptData("task ID space exhausted".into()))?;
            id_map.insert(old_id, new_id);
        }

        for &old_id in &subtree_order {
            let old_task = self.task(old_id)?.clone();
            let new_id = id_map[&old_id];
            let new_parent = if old_id == root_id {
                parent
            } else {
                old_task
                    .parent
                    .map(|p| id_map.get(&p).copied().unwrap_or(p))
            };
            let new_children: Vec<TaskId> = old_task
                .children
                .iter()
                .filter_map(|c| id_map.get(c).copied())
                .collect();
            let new_dependencies: BTreeSet<TaskId> = old_task
                .dependencies
                .iter()
                .map(|dep| id_map.get(dep).copied().unwrap_or(*dep))
                .collect();

            let (new_status, new_dates) = if old_id == root_id {
                (
                    TaskStatus::Completed,
                    TaskDates {
                        start: old_task.dates.start,
                        due: old_task.dates.due,
                        completed: Some(completion_date),
                    },
                )
            } else if old_task.status == TaskStatus::Completed {
                (
                    TaskStatus::Completed,
                    TaskDates {
                        start: old_task.dates.start,
                        due: old_task.dates.due,
                        completed: old_task.dates.completed.or(Some(completion_date)),
                    },
                )
            } else {
                (old_task.status, old_task.dates)
            };

            let new_task = Task {
                id: new_id,
                uuid: Uuid::new_v4(),
                title: old_task.title,
                notes: old_task.notes,
                parent: new_parent,
                children: new_children,
                kind: old_task.kind,
                status: new_status,
                dates: new_dates,
                contexts: old_task.contexts,
                dependencies: new_dependencies,
                dependency_rule: old_task.dependency_rule,
                project_mode: old_task.project_mode,
                importance: old_task.importance,
                urgency: old_task.urgency,
                effort_points: old_task.effort_points,
                recurrence: None,
                occurrences: Vec::new(),
                hide_in_actions: old_task.hide_in_actions,
                goal: old_task.goal,
                review_date: old_task.review_date,
                review_interval_days: old_task.review_interval_days,
                deleted_at: None,
                starred: old_task.starred,
                created_at: old_task.created_at,
                modified_at: Some(chrono::NaiveDateTime::new(
                    completion_date,
                    chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
                )),
                reminder_at: None,
                reminder_dismissed: false,
                flag: old_task.flag,
                do_not_archive: old_task.do_not_archive,
                text_tags: old_task.text_tags,
                time_required_minutes: old_task.time_required_minutes,
            };
            self.tasks.insert(new_id, new_task);
        }

        let root_copy_id = id_map[&root_id];
        let siblings = self.siblings_mut(parent);
        let orig_idx = siblings
            .iter()
            .position(|&child| child == root_id)
            .expect("original task in siblings");
        siblings.insert(orig_idx + 1, root_copy_id);

        Ok(root_copy_id)
    }

    pub(super) fn resolve_occurrence(
        &mut self,
        id: TaskId,
        date: NaiveDate,
        resolution: OccurrenceResolution,
    ) -> Result<(), CoreError> {
        let task = self.task(id)?;
        if task.kind == TaskKind::Folder {
            return Err(CoreError::CannotCompleteFolder);
        }
        if task.status != TaskStatus::Active {
            return Err(CoreError::InvalidRecurrence(
                "only an active occurrence can be resolved",
            ));
        }
        let Some(recurrence) = task.recurrence else {
            let task = self.task_mut(id)?;
            task.status = TaskStatus::Completed;
            task.dates.completed = Some(date);
            if let Some(parent_id) = task.parent {
                self.check_parent_recurrence_trigger(parent_id, date)?;
            }
            return Ok(());
        };

        // If completed copy is enabled and this occurrence is completed, create completed copy of branch
        if recurrence.create_completed_copy && resolution == OccurrenceResolution::Completed {
            self.create_completed_copy_of_branch(id, date)?;
        }

        // Decrement occurrences count if count-based recurrence and completing (not when skipping)
        if resolution == OccurrenceResolution::Completed {
            if let RecurrenceEnd::Occurrences(count) = recurrence.end {
                if count <= 1 {
                    // This was the last occurrence; complete task and clear recurrence
                    let number = self
                        .task(id)?
                        .occurrences
                        .last()
                        .map_or(Some(1), |last| last.number.checked_add(1))
                        .ok_or(CoreError::RecurrenceExhausted)?;
                    let record = OccurrenceRecord {
                        number,
                        title: self.task(id)?.title.clone(),
                        scheduled_for: self.task(id)?.dates.due,
                        resolved_at: date,
                        resolution,
                    };
                    let task = self.task_mut(id)?;
                    task.occurrences.push(record);
                    task.status = TaskStatus::Completed;
                    task.dates.completed = Some(date);
                    task.recurrence = None;
                    if let Some(parent_id) = task.parent {
                        self.check_parent_recurrence_trigger(parent_id, date)?;
                    }
                    return Ok(());
                } else {
                    let task = self.task_mut(id)?;
                    if let Some(rec) = task.recurrence.as_mut() {
                        rec.end = RecurrenceEnd::Occurrences(count - 1);
                    }
                }
            }
        }

        let recurrence = self.task(id)?.recurrence.expect("checked");
        let (next_ordinal, next_due) = recurrence.next_after(date)?;

        // Check if next occurrence exceeds end date
        if let RecurrenceEnd::UntilDate(until) = recurrence.end {
            if next_due > until {
                // Beyond until date; finish recurrence
                let number = self
                    .task(id)?
                    .occurrences
                    .last()
                    .map_or(Some(1), |last| last.number.checked_add(1))
                    .ok_or(CoreError::RecurrenceExhausted)?;
                let record = OccurrenceRecord {
                    number,
                    title: self.task(id)?.title.clone(),
                    scheduled_for: self.task(id)?.dates.due,
                    resolved_at: date,
                    resolution,
                };
                let task = self.task_mut(id)?;
                task.occurrences.push(record);
                task.status = TaskStatus::Completed;
                task.dates.completed = Some(date);
                task.recurrence = None;
                if let Some(parent_id) = task.parent {
                    self.check_parent_recurrence_trigger(parent_id, date)?;
                }
                return Ok(());
            }
        }

        let task = self.task(id)?;
        let next_start = match (task.dates.start, task.dates.due) {
            (Some(start), Some(due)) => {
                let shift = next_due.signed_duration_since(due);
                Some(
                    start
                        .checked_add_signed(shift)
                        .ok_or(CoreError::RecurrenceExhausted)?,
                )
            }
            (start, _) => start,
        };

        let shift_delta = match task.dates.due {
            Some(due) => Some(next_due.signed_duration_since(due)),
            None => {
                if let RecurrenceRule::AfterCompletionDays { days } = recurrence.rule {
                    Some(chrono::Duration::days(i64::from(days)))
                } else {
                    None
                }
            }
        };

        let number = task
            .occurrences
            .last()
            .map_or(Some(1), |last| last.number.checked_add(1))
            .ok_or(CoreError::RecurrenceExhausted)?;
        let record = OccurrenceRecord {
            number,
            title: task.title.clone(),
            scheduled_for: task.dates.due,
            resolved_at: date,
            resolution,
        };

        // Check subtask completion status BEFORE resetting
        let all_subtasks_completed = {
            let non_deleted_children: Vec<_> = task
                .children
                .iter()
                .copied()
                .filter(|&cid| self.tasks.get(&cid).is_some_and(|c| c.deleted_at.is_none()))
                .collect();
            !non_deleted_children.is_empty()
                && non_deleted_children.iter().all(|&cid| {
                    self.tasks
                        .get(&cid)
                        .is_some_and(|c| c.status == TaskStatus::Completed)
                })
        };

        let subtask_reset_mode = recurrence.subtask_reset_mode;

        let task = self.task_mut(id)?;
        task.occurrences.push(record);
        task.dates.start = next_start;
        task.dates.due = Some(next_due);
        task.dates.completed = None;
        if let Some(delta) = shift_delta {
            if let Some(rem) = task.reminder_at {
                task.reminder_at = rem.checked_add_signed(delta);
                task.reminder_dismissed = false;
            }
        }
        let next = task.recurrence.as_mut().expect("recurrence was checked");
        next.ordinal = next_ordinal;
        if next.moves_anchor() {
            next.anchor = Some(next_due);
        }

        // Perform subtask reset based on mode
        match subtask_reset_mode {
            SubtaskResetMode::ResetAll => {
                self.reset_subtasks_recursive(id, shift_delta);
            }
            SubtaskResetMode::ResetIfAllCompleted => {
                if all_subtasks_completed {
                    self.reset_subtasks_recursive(id, shift_delta);
                }
            }
            SubtaskResetMode::None => {}
        }

        // If this recurring task has a parent with trigger, check it
        let parent_id = self.task(id)?.parent;
        if let Some(pid) = parent_id {
            self.check_parent_recurrence_trigger(pid, date)?;
        }

        Ok(())
    }
}
