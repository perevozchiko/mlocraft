use super::*;

impl Workspace {
    /// Compares `self` against a prior state `before`, generating and appending `OperationRecord`s
    /// to `pending_operations` for whatever was created, updated, moved, or deleted. Returns the newly
    /// recorded operations.
    pub fn record_diff_operations(&mut self, before: &Workspace) -> Vec<OperationRecord> {
        self.ensure_v2_migration();
        let mut commands: Vec<WorkspaceCommand> = Vec::new();

        // 1. Contexts: Created & Updated
        for context in self.contexts.values() {
            if let Some(before_ctx) = before.context_by_uuid(context.uuid) {
                if before_ctx.name != context.name
                    || before_ctx.notes != context.notes
                    || before_ctx.always_closed != context.always_closed
                    || before_ctx.schedule_hours != context.schedule_hours
                {
                    commands.push(WorkspaceCommand::UpdateContext {
                        context_uuid: context.uuid,
                        name: Some(context.name.clone()),
                        notes: Some(context.notes.clone()),
                        always_closed: Some(context.always_closed),
                        schedule_hours: Some(context.schedule_hours.clone()),
                    });
                }
                if before_ctx.includes != context.includes {
                    let included_context_uuids = context
                        .includes
                        .iter()
                        .filter_map(|cid| self.contexts.get(cid))
                        .map(|c| c.uuid)
                        .collect();
                    commands.push(WorkspaceCommand::SetContextInclusions {
                        context_uuid: context.uuid,
                        included_context_uuids,
                    });
                }
            } else {
                commands.push(WorkspaceCommand::CreateContext {
                    context_uuid: context.uuid,
                    name: context.name.clone(),
                    notes: context.notes.clone(),
                    always_closed: context.always_closed,
                    schedule_hours: context.schedule_hours.clone(),
                });
                if !context.includes.is_empty() {
                    let included_context_uuids = context
                        .includes
                        .iter()
                        .filter_map(|cid| self.contexts.get(cid))
                        .map(|c| c.uuid)
                        .collect();
                    commands.push(WorkspaceCommand::SetContextInclusions {
                        context_uuid: context.uuid,
                        included_context_uuids,
                    });
                }
            }
        }

        for context in self.contexts.values() {
            let before_place = before
                .context_by_uuid(context.uuid)
                .and_then(|context| context.place);
            if before_place != context.place {
                commands.push(WorkspaceCommand::SetContextPlace {
                    context_uuid: context.uuid,
                    place: context.place,
                });
            }
        }

        // 2. Flags: Created & Updated
        for flag in self.flags.values() {
            if let Some(before_flag) = before.flag_by_uuid(flag.uuid) {
                if before_flag.name != flag.name
                    || before_flag.color != flag.color
                    || before_flag.hide_in_selector != flag.hide_in_selector
                {
                    commands.push(WorkspaceCommand::UpdateFlag {
                        flag_uuid: flag.uuid,
                        name: Some(flag.name.clone()),
                        color: Some(flag.color),
                        hide_in_selector: Some(flag.hide_in_selector),
                    });
                }
            } else {
                commands.push(WorkspaceCommand::CreateFlag {
                    flag_uuid: flag.uuid,
                    name: flag.name.clone(),
                    color: flag.color,
                    hide_in_selector: flag.hide_in_selector,
                });
            }
        }

        // 3. Tasks: Created (parents before children)
        let mut new_task_ids: Vec<TaskId> = self
            .tasks
            .values()
            .filter(|t| before.task_by_uuid(t.uuid).is_none())
            .map(|t| t.id)
            .collect();
        new_task_ids.sort_by_key(|&id| self.task_depth(id));

        for id in new_task_ids {
            let task = &self.tasks[&id];
            let parent_uuid = task
                .parent
                .and_then(|pid| self.tasks.get(&pid))
                .map(|t| t.uuid);
            let contexts = task
                .contexts
                .iter()
                .filter_map(|cid| self.contexts.get(cid))
                .map(|c| c.uuid)
                .collect();
            let flag_uuid = task
                .flag
                .and_then(|fid| self.flags.get(&fid))
                .map(|f| f.uuid);
            if self.inbox_id() == Some(id) {
                commands.push(WorkspaceCommand::EnsureInbox {
                    task_uuid: task.uuid,
                });
            } else {
                commands.push(WorkspaceCommand::CreateTask {
                    task_uuid: task.uuid,
                    parent_uuid,
                    kind: task.kind,
                    title: task.title.clone(),
                    initial_dates: Some(task.dates),
                    contexts,
                    flag_uuid,
                });
            }

            if !task.notes.is_empty() {
                commands.push(WorkspaceCommand::SetTaskNotes {
                    task_uuid: task.uuid,
                    notes: task.notes.clone(),
                });
            }
            if task.status != TaskStatus::Active {
                commands.push(WorkspaceCommand::SetTaskStatus {
                    task_uuid: task.uuid,
                    status: task.status,
                    resolution_date: None,
                });
            }
            if task.starred {
                commands.push(WorkspaceCommand::SetTaskStarred {
                    task_uuid: task.uuid,
                    starred: true,
                });
            }
            if task.importance != 0 {
                commands.push(WorkspaceCommand::SetTaskImportance {
                    task_uuid: task.uuid,
                    importance: task.importance,
                });
            }
            if task.urgency != 0 {
                commands.push(WorkspaceCommand::SetTaskUrgency {
                    task_uuid: task.uuid,
                    urgency: task.urgency,
                });
            }
            if let Some(pts) = task.effort_points {
                commands.push(WorkspaceCommand::SetTaskEffort {
                    task_uuid: task.uuid,
                    effort_points: Some(pts),
                });
            }
            if let Some(ref rec) = task.recurrence {
                commands.push(WorkspaceCommand::SetTaskRecurrence {
                    task_uuid: task.uuid,
                    recurrence: Some(*rec),
                });
            }
            if task.kind == TaskKind::Project && task.project_mode != ProjectMode::Sequential {
                commands.push(WorkspaceCommand::SetTaskProjectMode {
                    task_uuid: task.uuid,
                    project_mode: task.project_mode,
                });
            }
            if task.dependency_rule != DependencyRule::default() {
                commands.push(WorkspaceCommand::SetTaskDependencyRule {
                    task_uuid: task.uuid,
                    rule: task.dependency_rule,
                });
            }
            if !task.dependencies.is_empty() {
                let dependency_uuids = task
                    .dependencies
                    .iter()
                    .filter_map(|did| self.tasks.get(did))
                    .map(|t| t.uuid)
                    .collect();
                commands.push(WorkspaceCommand::SetTaskDependencies {
                    task_uuid: task.uuid,
                    dependency_uuids,
                });
            }
            if task.goal != GoalKind::default() {
                commands.push(WorkspaceCommand::SetTaskGoal {
                    task_uuid: task.uuid,
                    goal: task.goal,
                });
            }
            if task.review_date.is_some() || task.review_interval_days.is_some() {
                commands.push(WorkspaceCommand::SetTaskReview {
                    task_uuid: task.uuid,
                    review_date: task.review_date,
                    review_interval_days: task.review_interval_days,
                });
            }
            if let Some(rem) = task.reminder_at {
                commands.push(WorkspaceCommand::SetTaskReminder {
                    task_uuid: task.uuid,
                    reminder_at: Some(rem),
                });
            }
            if !task.text_tags.is_empty() {
                commands.push(WorkspaceCommand::SetTaskTextTags {
                    task_uuid: task.uuid,
                    text_tags: task.text_tags.clone(),
                });
            }
            if task.time_required_minutes.is_some() {
                commands.push(WorkspaceCommand::SetTaskTimeRequired {
                    task_uuid: task.uuid,
                    minutes: task.time_required_minutes,
                });
            }
            if task.hide_in_actions {
                commands.push(WorkspaceCommand::SetTaskHiddenInActions {
                    task_uuid: task.uuid,
                    hidden: true,
                });
            }
            if task.do_not_archive {
                commands.push(WorkspaceCommand::SetTaskDoNotArchive {
                    task_uuid: task.uuid,
                    do_not_archive: true,
                });
            }
            if let Some(d) = task.deleted_at {
                commands.push(WorkspaceCommand::TrashTask {
                    task_uuid: task.uuid,
                    date: d,
                });
            }
        }

        // Updated existing tasks
        for task in self.tasks.values() {
            if let Some(before_task) = before.task_by_uuid(task.uuid) {
                if before_task.title != task.title {
                    commands.push(WorkspaceCommand::SetTaskTitle {
                        task_uuid: task.uuid,
                        title: task.title.clone(),
                    });
                }
                if before_task.notes != task.notes {
                    commands.push(WorkspaceCommand::SetTaskNotes {
                        task_uuid: task.uuid,
                        notes: task.notes.clone(),
                    });
                }
                if before_task.kind != task.kind {
                    commands.push(WorkspaceCommand::SetTaskKind {
                        task_uuid: task.uuid,
                        kind: task.kind,
                    });
                }
                if before_task.status != task.status {
                    commands.push(WorkspaceCommand::SetTaskStatus {
                        task_uuid: task.uuid,
                        status: task.status,
                        resolution_date: None,
                    });
                }
                if before_task.dates != task.dates {
                    commands.push(WorkspaceCommand::SetTaskDates {
                        task_uuid: task.uuid,
                        dates: task.dates,
                    });
                }
                if before_task.starred != task.starred {
                    commands.push(WorkspaceCommand::SetTaskStarred {
                        task_uuid: task.uuid,
                        starred: task.starred,
                    });
                }
                if before_task.importance != task.importance {
                    commands.push(WorkspaceCommand::SetTaskImportance {
                        task_uuid: task.uuid,
                        importance: task.importance,
                    });
                }
                if before_task.urgency != task.urgency {
                    commands.push(WorkspaceCommand::SetTaskUrgency {
                        task_uuid: task.uuid,
                        urgency: task.urgency,
                    });
                }
                if before_task.effort_points != task.effort_points {
                    commands.push(WorkspaceCommand::SetTaskEffort {
                        task_uuid: task.uuid,
                        effort_points: task.effort_points,
                    });
                }
                if before_task.recurrence != task.recurrence {
                    commands.push(WorkspaceCommand::SetTaskRecurrence {
                        task_uuid: task.uuid,
                        recurrence: task.recurrence,
                    });
                }
                if task.kind == TaskKind::Project && before_task.project_mode != task.project_mode {
                    commands.push(WorkspaceCommand::SetTaskProjectMode {
                        task_uuid: task.uuid,
                        project_mode: task.project_mode,
                    });
                }
                if before_task.dependency_rule != task.dependency_rule {
                    commands.push(WorkspaceCommand::SetTaskDependencyRule {
                        task_uuid: task.uuid,
                        rule: task.dependency_rule,
                    });
                }
                if before_task.flag != task.flag {
                    let flag_uuid = task
                        .flag
                        .and_then(|fid| self.flags.get(&fid))
                        .map(|f| f.uuid);
                    commands.push(WorkspaceCommand::SetTaskFlag {
                        task_uuid: task.uuid,
                        flag_uuid,
                    });
                }
                if before_task.contexts != task.contexts {
                    let context_uuids = task
                        .contexts
                        .iter()
                        .filter_map(|cid| self.contexts.get(cid))
                        .map(|c| c.uuid)
                        .collect();
                    commands.push(WorkspaceCommand::SetTaskContexts {
                        task_uuid: task.uuid,
                        context_uuids,
                    });
                }
                if before_task.dependencies != task.dependencies {
                    let dependency_uuids = task
                        .dependencies
                        .iter()
                        .filter_map(|did| self.tasks.get(did))
                        .map(|t| t.uuid)
                        .collect();
                    commands.push(WorkspaceCommand::SetTaskDependencies {
                        task_uuid: task.uuid,
                        dependency_uuids,
                    });
                }
                if before_task.goal != task.goal {
                    commands.push(WorkspaceCommand::SetTaskGoal {
                        task_uuid: task.uuid,
                        goal: task.goal,
                    });
                }
                if before_task.review_date != task.review_date
                    || before_task.review_interval_days != task.review_interval_days
                {
                    commands.push(WorkspaceCommand::SetTaskReview {
                        task_uuid: task.uuid,
                        review_date: task.review_date,
                        review_interval_days: task.review_interval_days,
                    });
                }
                if before_task.reminder_at != task.reminder_at {
                    if let Some(rem) = task.reminder_at {
                        commands.push(WorkspaceCommand::SetTaskReminder {
                            task_uuid: task.uuid,
                            reminder_at: Some(rem),
                        });
                    } else {
                        commands.push(WorkspaceCommand::DismissTaskReminder {
                            task_uuid: task.uuid,
                        });
                    }
                }
                if before_task.text_tags != task.text_tags {
                    commands.push(WorkspaceCommand::SetTaskTextTags {
                        task_uuid: task.uuid,
                        text_tags: task.text_tags.clone(),
                    });
                }
                if before_task.time_required_minutes != task.time_required_minutes {
                    commands.push(WorkspaceCommand::SetTaskTimeRequired {
                        task_uuid: task.uuid,
                        minutes: task.time_required_minutes,
                    });
                }
                if before_task.hide_in_actions != task.hide_in_actions {
                    commands.push(WorkspaceCommand::SetTaskHiddenInActions {
                        task_uuid: task.uuid,
                        hidden: task.hide_in_actions,
                    });
                }
                if before_task.do_not_archive != task.do_not_archive {
                    commands.push(WorkspaceCommand::SetTaskDoNotArchive {
                        task_uuid: task.uuid,
                        do_not_archive: task.do_not_archive,
                    });
                }
                if before_task.deleted_at != task.deleted_at {
                    if let Some(d) = task.deleted_at {
                        commands.push(WorkspaceCommand::TrashTask {
                            task_uuid: task.uuid,
                            date: d,
                        });
                    } else {
                        commands.push(WorkspaceCommand::RestoreTask {
                            task_uuid: task.uuid,
                        });
                    }
                }

                // Parent and order within siblings
                let before_parent_uuid = before_task
                    .parent
                    .and_then(|pid| before.tasks.get(&pid))
                    .map(|t| t.uuid);
                let after_parent_uuid = task
                    .parent
                    .and_then(|pid| self.tasks.get(&pid))
                    .map(|t| t.uuid);
                let before_index = match before_task.parent {
                    Some(pid) => before
                        .tasks
                        .get(&pid)
                        .and_then(|p| p.children.iter().position(|&cid| cid == before_task.id)),
                    None => before.roots.iter().position(|&rid| rid == before_task.id),
                };
                let after_index = match task.parent {
                    Some(pid) => self
                        .tasks
                        .get(&pid)
                        .and_then(|p| p.children.iter().position(|&cid| cid == task.id)),
                    None => self.roots.iter().position(|&rid| rid == task.id),
                };
                if before_parent_uuid != after_parent_uuid || before_index != after_index {
                    commands.push(WorkspaceCommand::MoveTask {
                        task_uuid: task.uuid,
                        new_parent_uuid: after_parent_uuid,
                        target_index: after_index,
                    });
                }
            }
        }

        // 4. Deleted Tasks
        for before_task in before.tasks.values() {
            if self.task_by_uuid(before_task.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteTask {
                    task_uuid: before_task.uuid,
                });
            }
        }

        // 5. Deleted Contexts
        for before_ctx in before.contexts.values() {
            if self.context_by_uuid(before_ctx.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteContext {
                    context_uuid: before_ctx.uuid,
                });
            }
        }

        // 6. Deleted Flags
        for before_flag in before.flags.values() {
            if self.flag_by_uuid(before_flag.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteFlag {
                    flag_uuid: before_flag.uuid,
                });
            }
        }

        // 7. Views: Created, Updated, Deleted
        for view in self.views.values() {
            if let Some(before_view) = before.view_by_uuid(view.uuid) {
                if before_view != view {
                    let (filter, details) = self.view_to_sync(view);
                    commands.push(WorkspaceCommand::UpdateSavedView {
                        view_uuid: view.uuid,
                        name: Some(view.name.clone()),
                        filter: Some(filter),
                        details: Some(details),
                    });
                }
            } else {
                let (filter, details) = self.view_to_sync(view);
                commands.push(WorkspaceCommand::CreateSavedView {
                    view_uuid: view.uuid,
                    name: view.name.clone(),
                    filter,
                    details: Some(details),
                });
            }
        }
        for before_view in before.views.values() {
            if self.view_by_uuid(before_view.uuid).is_none() {
                commands.push(WorkspaceCommand::DeleteSavedView {
                    view_uuid: before_view.uuid,
                });
            }
        }

        // 8. Dashboards, automations and formatting rules
        commands.extend(self.diff_dashboards_and_rules(before));

        // Every referenced entity must exist before an operation that assigns it.
        // In particular, a new task can depend on another new task whose ID sorts later.
        let (creations, mutations): (Vec<_>, Vec<_>) = commands.into_iter().partition(|command| {
            matches!(
                command,
                WorkspaceCommand::CreateContext { .. }
                    | WorkspaceCommand::CreateFlag { .. }
                    | WorkspaceCommand::EnsureInbox { .. }
                    | WorkspaceCommand::CreateTask { .. }
                    | WorkspaceCommand::CreateSavedView { .. }
            )
        });
        let mut recorded = Vec::with_capacity(creations.len() + mutations.len());
        for cmd in creations.into_iter().chain(mutations) {
            self.sync_state.lamport_clock = self.sync_state.lamport_clock.saturating_add(1);
            let op = OperationRecord {
                op_id: Uuid::new_v4(),
                device_id: self.sync_state.device_id,
                timestamp: chrono::Utc::now().naive_utc(),
                lamport_clock: self.sync_state.lamport_clock,
                command: cmd,
            };
            self.sync_state.applied_operation_ids.insert(op.op_id);
            self.sync_state.pending_operations.push(op.clone());
            recorded.push(op);
        }
        recorded
    }
}
