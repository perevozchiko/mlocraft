use super::*;

impl Workspace {
    pub(super) fn task_mut(&mut self, id: TaskId) -> Result<&mut Task, CoreError> {
        self.tasks.get_mut(&id).ok_or(CoreError::TaskNotFound(id))
    }

    pub(super) fn check_parent(&self, parent: Option<TaskId>) -> Result<(), CoreError> {
        if let Some(parent) = parent {
            let kind = self.task(parent)?.kind;
            if kind != TaskKind::Project && kind != TaskKind::Folder {
                return Err(CoreError::ParentMustBeProject);
            }
        }
        Ok(())
    }

    pub(crate) fn siblings(&self, parent: Option<TaskId>) -> &[TaskId] {
        match parent {
            Some(parent) => self
                .tasks
                .get(&parent)
                .map(|t| t.children.as_slice())
                .unwrap_or(&[]),
            None => &self.roots,
        }
    }

    pub(super) fn siblings_mut(&mut self, parent: Option<TaskId>) -> &mut Vec<TaskId> {
        match parent {
            Some(parent) => {
                &mut self
                    .tasks
                    .get_mut(&parent)
                    .expect("validated parent")
                    .children
            }
            None => &mut self.roots,
        }
    }

    pub fn is_ancestor(&self, candidate: TaskId, mut node: Option<TaskId>) -> bool {
        while let Some(id) = node {
            if id == candidate {
                return true;
            }
            node = self.tasks.get(&id).and_then(|task| task.parent);
        }
        false
    }

    pub(super) fn collect_subtree(&self, id: TaskId, result: &mut BTreeSet<TaskId>) {
        result.insert(id);
        for child in &self.tasks[&id].children {
            self.collect_subtree(*child, result);
        }
    }

    pub(super) fn collect_subtree_order(&self, id: TaskId, list: &mut Vec<TaskId>) {
        list.push(id);
        if let Some(task) = self.tasks.get(&id) {
            for child in &task.children {
                self.collect_subtree_order(*child, list);
            }
        }
    }

    pub(super) fn collect_pending_reviews(
        &self,
        id: TaskId,
        today: NaiveDate,
        result: &mut Vec<TaskId>,
    ) {
        let Some(task) = self.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            return;
        }
        if task.status == TaskStatus::Active && task.review_date.is_some_and(|d| d <= today) {
            result.push(id);
        }
        for child in &task.children {
            self.collect_pending_reviews(*child, today, result);
        }
    }

    pub(super) fn collect_trashed_roots(&self, id: TaskId, result: &mut Vec<TaskId>) {
        let Some(task) = self.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            let parent_not_trashed = match task.parent {
                Some(p) => self
                    .tasks
                    .get(&p)
                    .is_none_or(|parent| parent.deleted_at.is_none()),
                None => true,
            };
            if parent_not_trashed {
                result.push(id);
            }
        } else {
            for child in &task.children {
                self.collect_trashed_roots(*child, result);
            }
        }
    }

    pub fn depends_on(&self, from: TaskId, target: TaskId) -> bool {
        let mut stack = self
            .tasks
            .get(&from)
            .map(|task| task.dependencies.iter().copied().collect::<Vec<_>>())
            .unwrap_or_default();
        let mut seen = BTreeSet::new();
        while let Some(id) = stack.pop() {
            if id == target {
                return true;
            }
            if seen.insert(id) {
                if let Some(task) = self.tasks.get(&id) {
                    stack.extend(task.dependencies.iter().copied());
                }
            }
        }
        false
    }

    pub(super) fn collect_next(
        &self,
        id: TaskId,
        today: NaiveDate,
        include_closed_contexts: bool,
        result: &mut Vec<TaskId>,
    ) {
        let Some(task) = self.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            return;
        }
        if task.kind == TaskKind::Task {
            if let Ok(blockers) = self.action_blockers(id, today) {
                let is_active = blockers.iter().all(|b| {
                    include_closed_contexts && matches!(b, ActionBlocker::ClosedContexts { .. })
                });
                if is_active {
                    result.push(id);
                }
            }
        } else {
            for child in &task.children {
                self.collect_next(*child, today, include_closed_contexts, result);
            }
        }
    }

    pub(super) fn dependency_blockers(
        &self,
        task: &Task,
        today: NaiveDate,
        blockers: &mut Vec<ActionBlocker>,
    ) -> Result<(), CoreError> {
        if task.dependencies.is_empty() {
            return Ok(());
        }
        let mut completed = Vec::new();
        let mut pending = Vec::new();
        for id in &task.dependencies {
            let prerequisite = self.task(*id)?;
            if prerequisite.deleted_at.is_none() && prerequisite.status == TaskStatus::Completed {
                completed.push((*id, prerequisite.dates.completed));
            } else {
                pending.push(*id);
            }
        }
        let mode = task.dependency_rule.mode;
        let waiting = match mode {
            DependencyMode::All => !pending.is_empty(),
            DependencyMode::Any => completed.is_empty(),
        };
        if waiting {
            blockers.push(ActionBlocker::WaitingForDependencies {
                task: task.id,
                mode,
                pending: if mode == DependencyMode::All {
                    pending
                } else {
                    task.dependencies.iter().copied().collect()
                },
            });
            return Ok(());
        }
        if task.dependency_rule.delay_days == 0 {
            return Ok(());
        }
        let missing: Vec<_> = completed
            .iter()
            .filter_map(|(id, date)| date.is_none().then_some(*id))
            .collect();
        let base = match mode {
            DependencyMode::All => {
                if !missing.is_empty() {
                    blockers.push(ActionBlocker::MissingCompletionDate {
                        task: task.id,
                        prerequisites: missing,
                    });
                    return Ok(());
                }
                completed.iter().filter_map(|(_, date)| *date).max()
            }
            DependencyMode::Any => completed.iter().filter_map(|(_, date)| *date).min(),
        };
        let Some(base) = base else {
            blockers.push(ActionBlocker::MissingCompletionDate {
                task: task.id,
                prerequisites: missing,
            });
            return Ok(());
        };
        let Some(ready_on) =
            base.checked_add_signed(Duration::days(i64::from(task.dependency_rule.delay_days)))
        else {
            blockers.push(ActionBlocker::DependencyDelayOutOfRange { task: task.id });
            return Ok(());
        };
        if ready_on > today {
            blockers.push(ActionBlocker::DependencyDelay {
                task: task.id,
                ready_on,
            });
            if mode == DependencyMode::Any && !missing.is_empty() {
                blockers.push(ActionBlocker::MissingCompletionDate {
                    task: task.id,
                    prerequisites: missing,
                });
            }
        }
        Ok(())
    }

    pub(super) fn collect_progress(
        &self,
        id: TaskId,
        progress: &mut ProjectProgress,
    ) -> Result<(), CoreError> {
        let task = self.task(id)?;
        if task.deleted_at.is_some() {
            return Ok(());
        }
        if task.status == TaskStatus::Canceled {
            return Ok(());
        }
        if task.kind == TaskKind::Project || task.kind == TaskKind::Folder {
            for child in &task.children {
                self.collect_progress(*child, progress)?;
            }
        } else {
            let weight = u64::from(task.effort_points.unwrap_or(1));
            progress.total_weight = progress
                .total_weight
                .checked_add(weight)
                .ok_or_else(|| CoreError::CorruptData("project effort total overflowed".into()))?;
            progress.total_tasks = progress
                .total_tasks
                .checked_add(1)
                .ok_or_else(|| CoreError::CorruptData("project task count overflowed".into()))?;
            if task.status == TaskStatus::Completed {
                progress.completed_weight = progress
                    .completed_weight
                    .checked_add(weight)
                    .ok_or_else(|| CoreError::CorruptData("completed effort overflowed".into()))?;
                progress.completed_tasks =
                    progress.completed_tasks.checked_add(1).ok_or_else(|| {
                        CoreError::CorruptData("completed task count overflowed".into())
                    })?;
            }
        }
        Ok(())
    }

    pub(super) fn task_matches_contexts(
        &self,
        task_contexts: &BTreeSet<ContextId>,
        filter: &ViewFilter,
    ) -> bool {
        if filter.contexts.is_empty() {
            return !filter.context_none || task_contexts.is_empty();
        }
        if filter.context_none {
            if filter.context_mode == ContextFilterMode::All {
                return false;
            }
            if task_contexts.is_empty() {
                return true;
            }
        }
        match filter.context_mode {
            ContextFilterMode::All => filter.contexts.iter().all(|f| {
                let expanded = self.expanded_contexts(*f);
                task_contexts.iter().any(|tc| expanded.contains(tc))
            }),
            ContextFilterMode::Any => filter.contexts.iter().any(|f| {
                let expanded = self.expanded_contexts(*f);
                task_contexts.iter().any(|tc| expanded.contains(tc))
            }),
        }
    }

    pub(super) fn query_tree(
        &self,
        id: TaskId,
        filter: &ViewFilter,
        search: Option<&str>,
        actions: Option<&BTreeSet<TaskId>>,
        result: &mut Vec<TaskId>,
    ) {
        let task = &self.tasks[&id];
        if task.deleted_at.is_some() {
            return;
        }
        let kind_allowed = match task.kind {
            TaskKind::Task => true,
            TaskKind::Project => filter.include_projects,
            TaskKind::Folder => filter.include_folders,
        };
        let matches = kind_allowed
            && filter
                .statuses
                .as_ref()
                .is_none_or(|statuses| statuses.contains(&task.status))
            && self.task_matches_contexts(&task.contexts, filter)
            && filter
                .due_from
                .is_none_or(|from| task.dates.due.is_some_and(|due| due >= from))
            && filter
                .due_to
                .is_none_or(|to| task.dates.due.is_some_and(|due| due <= to))
            && filter
                .start_from
                .is_none_or(|from| task.dates.start.is_some_and(|start| start >= from))
            && filter
                .start_to
                .is_none_or(|to| task.dates.start.is_some_and(|start| start <= to))
            && (!filter.hide_undated || task.dates.start.is_some() || task.dates.due.is_some())
            && search.is_none_or(|text| match filter.text_scope {
                TextScope::TitleAndNotes => {
                    task.title.to_lowercase().contains(text)
                        || task.notes.to_lowercase().contains(text)
                }
                TextScope::Title => task.title.to_lowercase().contains(text),
                TextScope::Notes => task.notes.to_lowercase().contains(text),
                TextScope::Contexts => task.contexts.iter().any(|id| {
                    self.contexts
                        .get(id)
                        .is_some_and(|context| context.name.to_lowercase().contains(text))
                }),
            })
            && actions.is_none_or(|ids| ids.contains(&id))
            && filter.goal.is_none_or(|g| task.goal == g)
            && filter.starred.is_none_or(|s| task.starred == s)
            && filter.flag.is_none_or(|f| task.flag == Some(f))
            && if filter.flags.is_empty() && !filter.flag_none {
                true
            } else {
                task.flag.is_some_and(|flag| filter.flags.contains(&flag))
                    || (filter.flag_none && task.flag.is_none())
            };
        if matches {
            result.push(id);
        }
        for child in &task.children {
            self.query_tree(*child, filter, search, actions, result);
        }
    }

    pub(super) fn check_filter(&self, filter: &ViewFilter) -> Result<(), CoreError> {
        for context in &filter.contexts {
            if !self.contexts.contains_key(context) {
                return Err(CoreError::ContextNotFound(*context));
            }
        }
        if let Some(flag) = filter.flag {
            if !self.flags.contains_key(&flag) {
                return Err(CoreError::FlagNotFound(flag));
            }
        }
        for flag in &filter.flags {
            if !self.flags.contains_key(flag) {
                return Err(CoreError::FlagNotFound(*flag));
            }
        }
        if filter
            .due_from
            .zip(filter.due_to)
            .is_some_and(|(from, to)| from > to)
        {
            return Err(CoreError::InvalidDates);
        }
        if filter
            .start_from
            .zip(filter.start_to)
            .is_some_and(|(from, to)| from > to)
        {
            return Err(CoreError::InvalidDates);
        }
        Ok(())
    }

    pub(super) fn validate_children(
        &self,
        parent: Option<TaskId>,
        children: &[TaskId],
        visited: &mut HashSet<TaskId>,
    ) -> Result<(), CoreError> {
        for id in children {
            let task = self
                .tasks
                .get(id)
                .ok_or_else(|| CoreError::CorruptData("hierarchy refers to missing task".into()))?;
            if task.parent != parent || !visited.insert(*id) {
                return Err(CoreError::CorruptData(
                    "hierarchy has a cycle, duplicate, or wrong parent".into(),
                ));
            }
            self.validate_children(Some(*id), &task.children, visited)?;
        }
        Ok(())
    }

    /// Returns the list of tasks whose notes contain links referencing `target_id`.
    pub fn find_task_referencing_tasks(&self, target_id: TaskId) -> Vec<TaskId> {
        let mut referencing = Vec::new();
        for task in self.tasks.values() {
            if task.id == target_id || task.deleted_at.is_some() || task.notes.trim().is_empty() {
                continue;
            }
            if extract_task_links(&task.notes).contains(&target_id) {
                referencing.push(task.id);
            }
        }
        referencing.sort();
        referencing
    }
}
