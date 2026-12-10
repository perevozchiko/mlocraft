use super::*;

impl Workspace {
    /// Applies operations pulled from the server, in order.
    ///
    /// The server has already accepted every pulled operation, so one that
    /// fails here must not stop the rest: the client would then pull the same
    /// page again and fail on it forever. Each failing operation is skipped,
    /// leaving the workspace as it was before it, and is marked as applied so a
    /// repeated pull does not try it again. The workspace stays valid.
    ///
    /// Of edits to the same thing the one that the server got last stays. This
    /// device's own pulled operations are therefore carried out again in their
    /// place among the others, and the queued ones after all of them.
    pub fn apply_remote_operations(&mut self, ops: &[OperationRecord]) -> Vec<SkippedOperation> {
        if ops.is_empty() {
            return Vec::new();
        }
        let queued = self.sync_state.pending_operations.clone();

        // Usual case: every operation applies. Try the whole page on one copy.
        let mut all = self.clone();
        if ops.iter().all(|op| all.apply_pulled_operation(op).is_ok())
            && queued.iter().all(|op| all.repeat_operation(op).is_ok())
            && all.validate().is_ok()
        {
            *self = all;
            return Vec::new();
        }

        // Some operation fails: apply one at a time and skip the failing ones.
        let mut skipped = Vec::new();
        for op in ops {
            let is_new = !self.is_operation_applied(&op.op_id);
            let mut candidate = self.clone();
            match candidate
                .apply_pulled_operation(op)
                .and_then(|_| candidate.validate())
            {
                Ok(()) => *self = candidate,
                Err(error) if is_new => {
                    self.sync_state.applied_operation_ids.insert(op.op_id);
                    skipped.push(SkippedOperation {
                        op_id: op.op_id,
                        error,
                    });
                }
                // It is in effect already.
                Err(_) => {}
            }
        }
        for op in &queued {
            let mut candidate = self.clone();
            if candidate
                .repeat_operation(op)
                .and_then(|_| candidate.validate())
                .is_ok()
            {
                *self = candidate;
            }
        }
        skipped
    }

    fn apply_pulled_operation(&mut self, op: &OperationRecord) -> Result<(), CoreError> {
        let is_own = op.device_id == self.sync_state.device_id;
        if !self.apply_remote_operation(op)? && is_own {
            self.repeat_operation(op)?;
        }
        Ok(())
    }

    /// Carries out an operation that has been applied before.
    fn repeat_operation(&mut self, op: &OperationRecord) -> Result<(), CoreError> {
        match op.command {
            // It would complete the next occurrence of a recurring task.
            WorkspaceCommand::CompleteTask { .. } => Ok(()),
            _ => self.execute_command_internal(&op.command, true),
        }
    }

    /// Applies a remote operation from another device or server, enforcing idempotency.
    /// Returns `Ok(true)` if applied, or `Ok(false)` if already seen.
    pub fn apply_remote_operation(&mut self, op: &OperationRecord) -> Result<bool, CoreError> {
        if self.sync_state.applied_operation_ids.contains(&op.op_id) {
            return Ok(false);
        }
        self.execute_command_internal(&op.command, true)?;
        self.sync_state.lamport_clock = self
            .sync_state
            .lamport_clock
            .max(op.lamport_clock)
            .saturating_add(1);
        self.sync_state.applied_operation_ids.insert(op.op_id);
        Ok(true)
    }

    pub(super) fn execute_command_internal(
        &mut self,
        command: &WorkspaceCommand,
        is_remote: bool,
    ) -> Result<(), CoreError> {
        match command {
            WorkspaceCommand::EnsureInbox { task_uuid } => {
                if let Some(id) = self.inbox_id() {
                    if self.tasks[&id].uuid != *task_uuid {
                        return Err(CoreError::CorruptData(
                            "sync Inbox UUID differs from local Inbox".into(),
                        ));
                    }
                } else if self.task_id_by_uuid(*task_uuid).is_some() {
                    return Err(CoreError::CorruptData(
                        "sync Inbox UUID belongs to another task".into(),
                    ));
                } else {
                    let (id, _) = self.create_task_with_uuid_and_actions(
                        *task_uuid,
                        None,
                        TaskKind::Folder,
                        "<Inbox>",
                    )?;
                    self.inbox = Some(id);
                }
            }
            WorkspaceCommand::CreateTask {
                task_uuid,
                parent_uuid,
                kind,
                title,
                initial_dates,
                contexts,
                flag_uuid,
            } => {
                if self.task_id_by_uuid(*task_uuid).is_some() {
                    return Ok(());
                }
                let parent = match parent_uuid {
                    Some(pu) => match self.task_id_by_uuid(*pu) {
                        Some(p) => Some(p),
                        None => {
                            if is_remote {
                                None
                            } else {
                                return Err(CoreError::TaskUuidNotFound(*pu));
                            }
                        }
                    },
                    None => None,
                };
                let (id, _) = self.create_task_with_uuid_and_actions(
                    *task_uuid,
                    parent,
                    *kind,
                    title.clone(),
                )?;
                if let Some(dates) = initial_dates {
                    self.set_dates(id, *dates)?;
                }
                if !contexts.is_empty() {
                    let c_ids: BTreeSet<ContextId> = contexts
                        .iter()
                        .filter_map(|cu| self.context_id_by_uuid(*cu))
                        .collect();
                    self.set_task_contexts(id, c_ids)?;
                }
                if let Some(fu) = flag_uuid {
                    if let Some(fid) = self.flag_id_by_uuid(*fu) {
                        self.set_task_flag(id, Some(fid))?;
                    }
                }
            }
            WorkspaceCommand::SetTaskTitle { task_uuid, title } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_title(id, title.clone())?;
            }
            WorkspaceCommand::SetTaskNotes { task_uuid, notes } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_notes(id, notes.clone())?;
            }
            WorkspaceCommand::SetTaskKind { task_uuid, kind } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_task_kind(id, *kind)?;
            }
            WorkspaceCommand::SetTaskStatus {
                task_uuid,
                status,
                resolution_date,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                match status {
                    TaskStatus::Completed => {
                        let d =
                            resolution_date.unwrap_or_else(|| chrono::Local::now().date_naive());
                        self.complete_task_at(id, d)?;
                    }
                    TaskStatus::Canceled => {
                        self.set_status(id, TaskStatus::Canceled)?;
                    }
                    TaskStatus::Active => {
                        self.set_status(id, TaskStatus::Active)?;
                    }
                }
            }
            WorkspaceCommand::CompleteTask {
                task_uuid,
                resolution_date,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.complete_task_at(id, *resolution_date)?;
            }
            WorkspaceCommand::ReopenTask { task_uuid } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_status(id, TaskStatus::Active)?;
            }
            WorkspaceCommand::SetTaskDates { task_uuid, dates } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_dates(id, *dates)?;
            }
            WorkspaceCommand::MoveTask {
                task_uuid,
                new_parent_uuid,
                target_index,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let new_parent = match new_parent_uuid {
                    Some(pu) => match self.task_id_by_uuid(*pu) {
                        Some(p) => Some(p),
                        None => {
                            if is_remote {
                                None
                            } else {
                                return Err(CoreError::TaskUuidNotFound(*pu));
                            }
                        }
                    },
                    None => None,
                };
                let idx = target_index.unwrap_or_else(|| self.siblings(new_parent).len());
                let res = self.move_task(id, new_parent, idx);
                if let Err(e) = res {
                    if is_remote {
                        return Ok(());
                    } else {
                        return Err(e);
                    }
                }
            }
            WorkspaceCommand::TrashTask { task_uuid, date } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.trash_task(id, *date)?;
            }
            WorkspaceCommand::RestoreTask { task_uuid } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.restore_task(id)?;
            }
            WorkspaceCommand::DeleteTask { task_uuid } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => return Ok(()),
                };
                self.remove_task(id)?;
            }
            WorkspaceCommand::SetTaskStarred { task_uuid, starred } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_starred(id, *starred)?;
            }
            WorkspaceCommand::SetTaskFlag {
                task_uuid,
                flag_uuid,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let fid = match flag_uuid {
                    Some(fu) => self.flag_id_by_uuid(*fu),
                    None => None,
                };
                self.set_task_flag(id, fid)?;
            }
            WorkspaceCommand::SetTaskImportance {
                task_uuid,
                importance,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let t = self.task(id)?;
                let (u, e) = (t.urgency, t.effort_points);
                self.set_scoring(id, *importance, u, e)?;
            }
            WorkspaceCommand::SetTaskUrgency { task_uuid, urgency } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let t = self.task(id)?;
                let (imp, e) = (t.importance, t.effort_points);
                self.set_scoring(id, imp, *urgency, e)?;
            }
            WorkspaceCommand::SetTaskEffort {
                task_uuid,
                effort_points,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let t = self.task(id)?;
                let (imp, u) = (t.importance, t.urgency);
                self.set_scoring(id, imp, u, *effort_points)?;
            }
            WorkspaceCommand::SetTaskRecurrence {
                task_uuid,
                recurrence,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_task_recurrence(id, *recurrence)?;
            }
            WorkspaceCommand::SetTaskProjectMode {
                task_uuid,
                project_mode,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                if let Err(e) = self.set_project_mode(id, *project_mode) {
                    if !is_remote {
                        return Err(e);
                    }
                }
            }
            WorkspaceCommand::SetTaskDependencyRule { task_uuid, rule } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_dependency_rule(id, *rule)?;
            }
            WorkspaceCommand::SetTaskDependencies {
                task_uuid,
                dependency_uuids,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let deps: BTreeSet<TaskId> = dependency_uuids
                    .iter()
                    .filter_map(|du| self.task_id_by_uuid(*du))
                    .collect();
                self.set_task_dependencies(id, deps)?;
            }
            WorkspaceCommand::SetTaskContexts {
                task_uuid,
                context_uuids,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                let ctxs: BTreeSet<ContextId> = context_uuids
                    .iter()
                    .filter_map(|cu| self.context_id_by_uuid(*cu))
                    .collect();
                self.set_task_contexts(id, ctxs)?;
            }
            WorkspaceCommand::SetTaskGoal { task_uuid, goal } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_goal(id, *goal)?;
            }
            WorkspaceCommand::SetTaskReview {
                task_uuid,
                review_date,
                review_interval_days,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_review(id, *review_date, *review_interval_days)?;
            }
            WorkspaceCommand::SetTaskReminder {
                task_uuid,
                reminder_at,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_reminder(id, *reminder_at)?;
            }
            WorkspaceCommand::DismissTaskReminder { task_uuid } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.dismiss_reminder(id)?;
            }
            WorkspaceCommand::SetTaskTextTags {
                task_uuid,
                text_tags,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_text_tags(id, text_tags.clone())?;
            }
            WorkspaceCommand::SetTaskTimeRequired { task_uuid, minutes } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_time_required_minutes(id, *minutes)?;
            }
            WorkspaceCommand::SetTaskHiddenInActions { task_uuid, hidden } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                self.set_hide_in_actions(id, *hidden)?;
            }
            WorkspaceCommand::SetTaskDoNotArchive {
                task_uuid,
                do_not_archive,
            } => {
                let id = match self.task_id_by_uuid(*task_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::TaskUuidNotFound(*task_uuid));
                        }
                    }
                };
                if let Some(t) = self.tasks.get_mut(&id) {
                    t.do_not_archive = *do_not_archive;
                }
            }
            WorkspaceCommand::CreateContext {
                context_uuid,
                name,
                notes,
                always_closed,
                schedule_hours,
            } => {
                if self.context_id_by_uuid(*context_uuid).is_some() {
                    return Ok(());
                }
                let id = self.create_context_with_uuid(*context_uuid, name.clone())?;
                if let Some(ctx) = self.contexts.get_mut(&id) {
                    ctx.notes = notes.clone();
                    ctx.always_closed = *always_closed;
                    ctx.schedule_hours = schedule_hours.clone();
                }
            }
            WorkspaceCommand::UpdateContext {
                context_uuid,
                name,
                notes,
                always_closed,
                schedule_hours,
            } => {
                let id = match self.context_id_by_uuid(*context_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::ContextUuidNotFound(*context_uuid));
                        }
                    }
                };
                if let Some(n) = name {
                    self.rename_context(id, n.clone())?;
                }
                if let Some(ctx) = self.contexts.get_mut(&id) {
                    if let Some(n) = notes {
                        ctx.notes = n.clone();
                    }
                    if let Some(ac) = always_closed {
                        ctx.always_closed = *ac;
                    }
                    if let Some(sh) = schedule_hours {
                        ctx.schedule_hours = sh.clone();
                    }
                }
            }
            WorkspaceCommand::SetContextPlace {
                context_uuid,
                place,
            } => {
                let Some(id) = self.context_id_by_uuid(*context_uuid) else {
                    if is_remote {
                        return Ok(());
                    }
                    return Err(CoreError::ContextUuidNotFound(*context_uuid));
                };
                self.set_context_place(id, *place)?;
            }
            WorkspaceCommand::SetContextInclusions {
                context_uuid,
                included_context_uuids,
            } => {
                let id = match self.context_id_by_uuid(*context_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::ContextUuidNotFound(*context_uuid));
                        }
                    }
                };
                let incs: BTreeSet<ContextId> = included_context_uuids
                    .iter()
                    .filter_map(|u| self.context_id_by_uuid(*u))
                    .collect();
                for &inc in &incs {
                    if inc == id {
                        if is_remote {
                            continue;
                        } else {
                            return Err(CoreError::SelfContextInclusion);
                        }
                    }
                    if self.context_includes(inc, id) {
                        if is_remote {
                            continue;
                        } else {
                            return Err(CoreError::ContextCycle);
                        }
                    }
                }
                if let Some(ctx) = self.contexts.get_mut(&id) {
                    ctx.includes = incs;
                }
            }
            WorkspaceCommand::DeleteContext { context_uuid } => {
                let id = match self.context_id_by_uuid(*context_uuid) {
                    Some(id) => id,
                    None => return Ok(()),
                };
                self.remove_context(id)?;
            }
            WorkspaceCommand::CreateFlag {
                flag_uuid,
                name,
                color,
                hide_in_selector,
            } => {
                if self.flag_id_by_uuid(*flag_uuid).is_some() {
                    return Ok(());
                }
                let id = self.create_flag_with_uuid(*flag_uuid, name.clone(), *color)?;
                if let Some(flag) = self.flags.get_mut(&id) {
                    flag.hide_in_selector = *hide_in_selector;
                }
            }
            WorkspaceCommand::UpdateFlag {
                flag_uuid,
                name,
                color,
                hide_in_selector,
            } => {
                let id = match self.flag_id_by_uuid(*flag_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::FlagUuidNotFound(*flag_uuid));
                        }
                    }
                };
                if let Some(n) = name {
                    self.rename_flag(id, n.clone())?;
                }
                if let Some(c) = color {
                    self.set_flag_properties(id, *c, hide_in_selector.unwrap_or(false))?;
                } else if let Some(his) = hide_in_selector {
                    if let Some(flag) = self.flags.get_mut(&id) {
                        flag.hide_in_selector = *his;
                    }
                }
            }
            WorkspaceCommand::DeleteFlag { flag_uuid } => {
                let id = match self.flag_id_by_uuid(*flag_uuid) {
                    Some(id) => id,
                    None => return Ok(()),
                };
                self.remove_flag(id)?;
            }
            WorkspaceCommand::CreateSavedView {
                view_uuid,
                name,
                filter,
                details,
            } => {
                if self.view_id_by_uuid(*view_uuid).is_some() {
                    return Ok(());
                }
                let filter = self.view_filter_from_sync(filter, details.as_ref());
                let details = details.clone().unwrap_or_default();
                self.create_saved_view_with_uuid_full(
                    *view_uuid,
                    name.clone(),
                    filter,
                    details.group,
                    details.order,
                    details.hotkey,
                )?;
            }
            WorkspaceCommand::UpdateSavedView {
                view_uuid,
                name,
                filter,
                details,
            } => {
                let id = match self.view_id_by_uuid(*view_uuid) {
                    Some(id) => id,
                    None => {
                        if is_remote {
                            return Ok(());
                        } else {
                            return Err(CoreError::ViewUuidNotFound(*view_uuid));
                        }
                    }
                };
                let mut view = self.views[&id].clone();
                if let Some(name) = name {
                    view.name = name.clone();
                }
                if let Some(filter) = filter {
                    view.filter = self.view_filter_from_sync(filter, details.as_ref());
                }
                if let Some(details) = details.clone() {
                    view.group = details.group;
                    view.order = details.order;
                    view.hotkey = details.hotkey;
                }
                self.update_saved_view_full(
                    id,
                    view.name,
                    view.filter,
                    view.group,
                    view.order,
                    view.hotkey,
                )?;
            }
            WorkspaceCommand::DeleteSavedView { view_uuid } => {
                let id = match self.view_id_by_uuid(*view_uuid) {
                    Some(id) => id,
                    None => return Ok(()),
                };
                self.remove_saved_view(id)?;
            }
            WorkspaceCommand::CreateDashboard { dashboard, links } => {
                if self.dashboard_id_by_uuid(dashboard.uuid).is_some() {
                    return Ok(());
                }
                let mut dashboard = self.entity_from_sync(dashboard, links);
                dashboard.id = self.add_dashboard_with_uuid(
                    dashboard.uuid,
                    dashboard.name.clone(),
                    dashboard.columns,
                    Vec::new(),
                )?;
                self.update_dashboard(dashboard)?;
            }
            WorkspaceCommand::UpdateDashboard { dashboard, links } => {
                let Some(id) = self.dashboard_id_by_uuid(dashboard.uuid) else {
                    if is_remote {
                        return Ok(());
                    }
                    return Err(CoreError::DashboardUuidNotFound(dashboard.uuid));
                };
                let mut dashboard = self.entity_from_sync(dashboard, links);
                dashboard.id = id;
                self.update_dashboard(dashboard)?;
            }
            WorkspaceCommand::DeleteDashboard { dashboard_uuid } => {
                let id = match self.dashboard_id_by_uuid(*dashboard_uuid) {
                    Some(id) => id,
                    None => return Ok(()),
                };
                self.remove_dashboard(id)?;
            }
            WorkspaceCommand::CreateAutomation { rule, links } => {
                if self.automation_id_by_uuid(rule.uuid).is_some() {
                    return Ok(());
                }
                let mut rule = self.entity_from_sync(rule, links);
                rule.id = self.add_automation_rule_with_uuid(
                    rule.uuid,
                    rule.name.clone(),
                    rule.event,
                    rule.condition.clone(),
                    Vec::new(),
                )?;
                self.update_automation_rule(rule)?;
            }
            WorkspaceCommand::UpdateAutomation { rule, links } => {
                let Some(id) = self.automation_id_by_uuid(rule.uuid) else {
                    if is_remote {
                        return Ok(());
                    }
                    return Err(CoreError::AutomationUuidNotFound(rule.uuid));
                };
                let mut rule = self.entity_from_sync(rule, links);
                rule.id = id;
                self.update_automation_rule(rule)?;
            }
            WorkspaceCommand::CreateFormattingRule { rule, links } => {
                if self.formatting_rule_id_by_uuid(rule.uuid).is_some() {
                    return Ok(());
                }
                let mut rule = self.entity_from_sync(rule, links);
                rule.id = self.add_formatting_rule_with_uuid(
                    rule.uuid,
                    rule.name.clone(),
                    rule.condition.clone(),
                    rule.style.clone(),
                )?;
                self.update_formatting_rule(rule)?;
            }
            WorkspaceCommand::UpdateFormattingRule { rule, links } => {
                let Some(id) = self.formatting_rule_id_by_uuid(rule.uuid) else {
                    if is_remote {
                        return Ok(());
                    }
                    return Err(CoreError::FormattingRuleUuidNotFound(rule.uuid));
                };
                let mut rule = self.entity_from_sync(rule, links);
                rule.id = id;
                self.update_formatting_rule(rule)?;
            }
            WorkspaceCommand::DeleteFormattingRule { rule_uuid } => {
                if let Some(id) = self.formatting_rule_id_by_uuid(*rule_uuid) {
                    self.remove_formatting_rule(id)?;
                }
            }
            WorkspaceCommand::SetFormattingRuleOrder { rule_uuids } => {
                // Rules that the other device did not know stay at the end.
                self.formatting_rules.sort_by_key(|rule| {
                    rule_uuids
                        .iter()
                        .position(|uuid| *uuid == rule.uuid)
                        .unwrap_or(usize::MAX)
                });
            }
            WorkspaceCommand::DeleteAutomation { rule_uuid } => {
                let id = match self.automation_id_by_uuid(*rule_uuid) {
                    Some(id) => id,
                    None => return Ok(()),
                };
                self.remove_automation_rule(id)?;
            }
        }
        Ok(())
    }
}
