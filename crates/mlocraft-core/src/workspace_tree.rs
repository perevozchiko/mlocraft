use super::*;

impl Workspace {
    pub fn move_task(
        &mut self,
        id: TaskId,
        new_parent: Option<TaskId>,
        index: usize,
    ) -> Result<(), CoreError> {
        self.task(id)?;
        if self.inbox == Some(id) && new_parent.is_some() {
            return Err(CoreError::InboxProtected);
        }
        self.check_parent(new_parent)?;
        if new_parent == Some(id) || self.is_ancestor(id, new_parent) {
            return Err(CoreError::HierarchyCycle);
        }
        let old_parent = self.task(id)?.parent;
        self.siblings_mut(old_parent).retain(|child| *child != id);
        let siblings = self.siblings_mut(new_parent);
        siblings.insert(index.min(siblings.len()), id);
        self.task_mut(id)?.parent = new_parent;
        self.refresh_inherited_dates(id);
        Ok(())
    }

    /// Moves copied branch roots together, keeping their IDs and relative order.
    /// `after` is a sibling anchor; without one the branches are appended.
    pub fn move_task_branches(
        &mut self,
        roots: &[TaskId],
        parent: Option<TaskId>,
        after: Option<TaskId>,
    ) -> Result<(), CoreError> {
        if roots.is_empty() {
            return Ok(());
        }
        let mut proposed = self.clone();
        for &root in roots {
            if proposed.task(root)?.deleted_at.is_some() {
                return Err(CoreError::CorruptData("cannot move a trashed task".into()));
            }
        }
        if let Some(parent_id) = parent {
            if proposed.task(parent_id)?.deleted_at.is_some() {
                return Err(CoreError::CorruptData(
                    "cannot move into a trashed task".into(),
                ));
            }
            if proposed.task(parent_id)?.kind == TaskKind::Task {
                proposed.set_task_kind(parent_id, TaskKind::Project)?;
            }
        }
        let mut anchor = after;
        for &root in roots {
            if anchor == Some(root) {
                continue;
            }
            let index = if let Some(anchor_id) = anchor {
                let siblings = parent.map_or(&proposed.roots, |parent_id| {
                    &proposed.tasks[&parent_id].children
                });
                let anchor_index = siblings
                    .iter()
                    .position(|id| *id == anchor_id)
                    .ok_or(CoreError::TaskNotFound(anchor_id))?;
                let source_before_anchor = siblings
                    .iter()
                    .position(|id| *id == root)
                    .is_some_and(|source_index| source_index < anchor_index);
                anchor_index + usize::from(!source_before_anchor)
            } else {
                usize::MAX
            };
            proposed.move_task(root, parent, index)?;
            if anchor.is_some() {
                anchor = Some(root);
            }
        }
        *self = proposed;
        Ok(())
    }

    /// Reorders or reparents tasks relative to `target` (before, into, or after).
    /// Preserves existing branch order for multi-selected roots and promotes `target`
    /// from Task to Project if subtasks are moved into it.
    pub fn reorder_or_reparent_tasks(
        &mut self,
        tasks: &[TaskId],
        target: TaskId,
        position: DropPosition,
    ) -> Result<(), CoreError> {
        if tasks.is_empty() {
            return Ok(());
        }
        self.task(target)?;
        for &task_id in tasks {
            if self.task(task_id)?.deleted_at.is_some() {
                return Err(CoreError::CorruptData("cannot move a trashed task".into()));
            }
        }
        if self.task(target)?.deleted_at.is_some() {
            return Err(CoreError::CorruptData(
                "cannot move into a trashed task".into(),
            ));
        }

        // Filter out tasks whose ancestor is already in `tasks` to avoid double-moving
        let mut roots = Vec::new();
        for &task_id in tasks {
            let mut has_selected_ancestor = false;
            let mut curr = self.task(task_id)?.parent;
            while let Some(parent_id) = curr {
                if tasks.contains(&parent_id) {
                    has_selected_ancestor = true;
                    break;
                }
                curr = self.task(parent_id)?.parent;
            }
            if !has_selected_ancestor && !roots.contains(&task_id) {
                roots.push(task_id);
            }
        }
        if roots.is_empty() {
            return Ok(());
        }

        if roots.contains(&target) {
            match position {
                DropPosition::Before | DropPosition::After => return Ok(()),
                DropPosition::Into => return Err(CoreError::HierarchyCycle),
            }
        }

        match position {
            DropPosition::Into => {
                self.move_task_branches(&roots, Some(target), None)?;
            }
            DropPosition::After => {
                let target_parent = self.task(target)?.parent;
                self.move_task_branches(&roots, target_parent, Some(target))?;
            }
            DropPosition::Before => {
                let target_parent = self.task(target)?.parent;
                let siblings = target_parent.map_or(&self.roots, |p| &self.tasks[&p].children);
                let remaining: Vec<TaskId> = siblings
                    .iter()
                    .copied()
                    .filter(|id| !roots.contains(id))
                    .collect();
                let target_pos = remaining
                    .iter()
                    .position(|&id| id == target)
                    .ok_or(CoreError::TaskNotFound(target))?;
                if target_pos == 0 {
                    self.move_task(roots[0], target_parent, 0)?;
                    if roots.len() > 1 {
                        self.move_task_branches(&roots[1..], target_parent, Some(roots[0]))?;
                    }
                } else {
                    let prev_anchor = remaining[target_pos - 1];
                    self.move_task_branches(&roots, target_parent, Some(prev_anchor))?;
                }
            }
        }
        Ok(())
    }

    pub fn remove_task(&mut self, id: TaskId) -> Result<(), CoreError> {
        self.check_not_inbox(id)?;
        let parent = self.task(id)?.parent;
        let mut removed = BTreeSet::new();
        self.collect_subtree(id, &mut removed);
        self.siblings_mut(parent).retain(|child| *child != id);
        for task_id in &removed {
            self.tasks.remove(task_id);
        }
        for task in self.tasks.values_mut() {
            task.dependencies
                .retain(|dependency| !removed.contains(dependency));
        }
        Ok(())
    }

    pub fn promote_task(&mut self, id: TaskId) -> Result<(), CoreError> {
        let task = self.task(id)?;
        let parent_id = task.parent.ok_or(CoreError::CannotPromoteRoot)?;
        let parent_task = self.task(parent_id)?;
        let grandparent_id = parent_task.parent;
        let parent_index = match grandparent_id {
            Some(gp) => self.tasks[&gp]
                .children
                .iter()
                .position(|&child| child == parent_id)
                .expect("parent in grandparent children"),
            None => self
                .roots
                .iter()
                .position(|&root| root == parent_id)
                .expect("parent in roots"),
        };
        self.move_task(id, grandparent_id, parent_index + 1)
    }

    pub fn demote_task(&mut self, id: TaskId) -> Result<(), CoreError> {
        self.check_not_inbox(id)?;
        let task = self.task(id)?;
        let parent = task.parent;
        let siblings = match parent {
            Some(p) => &self.tasks[&p].children,
            None => &self.roots,
        };
        let pos = siblings
            .iter()
            .position(|&child| child == id)
            .expect("task in siblings");
        if pos == 0 {
            return Err(CoreError::NoPrecedingSibling);
        }
        let preceding_id = siblings[pos - 1];
        let preceding = self.task_mut(preceding_id)?;
        if preceding.kind == TaskKind::Task {
            preceding.kind = TaskKind::Project;
        }
        let new_index = self.tasks[&preceding_id].children.len();
        self.move_task(id, Some(preceding_id), new_index)
    }

    pub fn duplicate_task(&mut self, id: TaskId) -> Result<TaskId, CoreError> {
        let root_task = self.task(id)?;
        let parent = root_task.parent;

        let mut subtree_order = Vec::new();
        self.collect_subtree_order(id, &mut subtree_order);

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
            let old_task = self.tasks.get(&old_id).unwrap().clone();
            let new_id = id_map[&old_id];
            let new_parent = if old_id == id {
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
            let new_title = if old_id == id {
                format!("{} (copy)", old_task.title)
            } else {
                old_task.title
            };
            let new_dependencies: BTreeSet<TaskId> = old_task
                .dependencies
                .iter()
                .map(|dep| id_map.get(dep).copied().unwrap_or(*dep))
                .collect();

            let new_task = Task {
                id: new_id,
                uuid: Uuid::new_v4(),
                title: new_title,
                notes: old_task.notes,
                parent: new_parent,
                children: new_children,
                kind: old_task.kind,
                status: old_task.status,
                dates: old_task.dates,
                contexts: old_task.contexts,
                dependencies: new_dependencies,
                dependency_rule: old_task.dependency_rule,
                project_mode: old_task.project_mode,
                importance: old_task.importance,
                urgency: old_task.urgency,
                effort_points: old_task.effort_points,
                recurrence: old_task.recurrence,
                occurrences: old_task.occurrences,
                hide_in_actions: old_task.hide_in_actions,
                goal: old_task.goal,
                review_date: old_task.review_date,
                review_interval_days: old_task.review_interval_days,
                deleted_at: None,
                starred: old_task.starred,
                created_at: None,
                modified_at: None,
                reminder_at: None,
                reminder_dismissed: false,
                flag: old_task.flag,
                do_not_archive: old_task.do_not_archive,
                text_tags: old_task.text_tags,
                time_required_minutes: old_task.time_required_minutes,
            };
            self.tasks.insert(new_id, new_task);
        }

        let root_clone_id = id_map[&id];
        let siblings = self.siblings_mut(parent);
        let orig_idx = siblings
            .iter()
            .position(|&child| child == id)
            .expect("original task in siblings");
        siblings.insert(orig_idx + 1, root_clone_id);
        self.refresh_inherited_dates(root_clone_id);

        Ok(root_clone_id)
    }

    /// Copies whole branches, discarding selected descendants of another selected task.
    pub fn copy_task_branches(&self, selected: &[TaskId]) -> Result<CopiedTasks, CoreError> {
        for &id in selected {
            let task = self.task(id)?;
            if task.deleted_at.is_some() {
                return Err(CoreError::CorruptData("cannot copy a trashed task".into()));
            }
        }
        let selected: BTreeSet<_> = selected.iter().copied().collect();
        let mut roots = Vec::new();
        let mut ids = Vec::new();
        fn visit(
            ws: &Workspace,
            id: TaskId,
            selected: &BTreeSet<TaskId>,
            roots: &mut Vec<TaskId>,
            ids: &mut Vec<TaskId>,
        ) {
            if selected.contains(&id) {
                roots.push(id);
                fn collect_active(ws: &Workspace, id: TaskId, ids: &mut Vec<TaskId>) {
                    let task = &ws.tasks[&id];
                    if task.deleted_at.is_some() {
                        return;
                    }
                    ids.push(id);
                    for &child in &task.children {
                        collect_active(ws, child, ids);
                    }
                }
                collect_active(ws, id, ids);
            } else if let Some(task) = ws.tasks.get(&id) {
                for &child in &task.children {
                    visit(ws, child, selected, roots, ids);
                }
            }
        }
        for &root in &self.roots {
            visit(self, root, &selected, &mut roots, &mut ids);
        }
        let included: BTreeSet<_> = ids.iter().copied().collect();
        let tasks = ids
            .into_iter()
            .map(|id| {
                let mut task = self.tasks[&id].clone();
                task.children.retain(|child| included.contains(child));
                task
            })
            .collect();
        Ok(CopiedTasks { roots, tasks })
    }

    /// Inserts copied branches at `index` in the destination's children or root list.
    /// External task references are kept only when the caller knows the source workspace matches.
    pub fn paste_task_branches(
        &mut self,
        copied: &CopiedTasks,
        parent: Option<TaskId>,
        index: usize,
        keep_external_references: bool,
    ) -> Result<Vec<TaskId>, CoreError> {
        if copied.roots.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(parent_id) = parent {
            let target = self.task(parent_id)?;
            if target.deleted_at.is_some() {
                return Err(CoreError::CorruptData(
                    "cannot paste into a trashed task".into(),
                ));
            }
        }
        let count = u64::try_from(copied.tasks.len())
            .map_err(|_| CoreError::CorruptData("task ID space exhausted".into()))?;
        let next_id = self
            .next_task_id
            .checked_add(count)
            .ok_or_else(|| CoreError::CorruptData("task ID space exhausted".into()))?;
        let mut id_map = BTreeMap::new();
        for (offset, task) in copied.tasks.iter().enumerate() {
            id_map.insert(task.id, TaskId(self.next_task_id + offset as u64));
        }
        let root_set: BTreeSet<_> = copied.roots.iter().copied().collect();
        for source in &copied.tasks {
            let mut task = source.clone();
            task.id = id_map[&source.id];
            task.uuid = Uuid::new_v4();
            task.parent = if root_set.contains(&source.id) {
                parent
            } else {
                source.parent.and_then(|id| id_map.get(&id).copied())
            };
            task.children = source.children.iter().map(|id| id_map[id]).collect();
            task.dependencies = source
                .dependencies
                .iter()
                .filter_map(|id| {
                    id_map.get(id).copied().or_else(|| {
                        (keep_external_references
                            && self
                                .tasks
                                .get(id)
                                .is_some_and(|task| task.deleted_at.is_none()))
                        .then_some(*id)
                    })
                })
                .collect();
            if !keep_external_references {
                task.contexts.clear();
                task.flag = None;
            } else {
                task.contexts.retain(|id| self.contexts.contains_key(id));
                task.flag = task.flag.filter(|id| self.flags.contains_key(id));
            }
            task.deleted_at = None;
            task.created_at = None;
            task.modified_at = None;
            task.reminder_dismissed = false;
            self.tasks.insert(task.id, task);
        }
        self.next_task_id = next_id;
        if let Some(parent_id) = parent {
            let target = self.tasks.get_mut(&parent_id).expect("checked parent");
            if target.kind == TaskKind::Task {
                target.kind = TaskKind::Project;
            }
        }
        let new_roots: Vec<_> = copied.roots.iter().map(|id| id_map[id]).collect();
        let siblings = self.siblings_mut(parent);
        let index = index.min(siblings.len());
        siblings.splice(index..index, new_roots.iter().copied());
        for &root in &new_roots {
            self.refresh_inherited_dates(root);
        }
        Ok(new_roots)
    }

    pub fn clone_task_branch_with_anchor(
        &mut self,
        source_id: TaskId,
        anchor_type: AnchorDateType,
        new_anchor_date: NaiveDate,
    ) -> Result<TaskId, CoreError> {
        let source_task = self.task(source_id)?;
        let parent = source_task.parent;
        let source_anchor_date = match anchor_type {
            AnchorDateType::Start => source_task.dates.start,
            AnchorDateType::Due => source_task.dates.due,
            AnchorDateType::Review => source_task.review_date,
        }
        .ok_or(CoreError::MissingAnchorDate)?;

        let delta = new_anchor_date.signed_duration_since(source_anchor_date);

        let mut subtree_order = Vec::new();
        self.collect_subtree_order(source_id, &mut subtree_order);

        let mut id_map = BTreeMap::new();
        for &old_id in &subtree_order {
            let new_id = TaskId(self.next_task_id);
            self.next_task_id = self
                .next_task_id
                .checked_add(1)
                .ok_or_else(|| CoreError::CorruptData("task ID space exhausted".into()))?;
            id_map.insert(old_id, new_id);
        }

        let shift_date = |d: Option<NaiveDate>| -> Result<Option<NaiveDate>, CoreError> {
            match d {
                Some(date) => date
                    .checked_add_signed(delta)
                    .map(Some)
                    .ok_or(CoreError::RecurrenceExhausted),
                None => Ok(None),
            }
        };

        for &old_id in &subtree_order {
            let old_task = self.tasks.get(&old_id).unwrap().clone();
            let new_id = id_map[&old_id];
            let new_parent = if old_id == source_id {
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

            let mut new_start = shift_date(old_task.dates.start)?;
            let mut new_due = shift_date(old_task.dates.due)?;
            let new_review_date = shift_date(old_task.review_date)?;

            let new_recurrence = match old_task.recurrence {
                Some(mut rec) => {
                    rec.anchor = shift_date(rec.anchor)?;
                    rec.ordinal = 0;
                    if rec.rule.is_calendar() {
                        if let Some(anchor) = rec.anchor {
                            if let (Some(old_s), Some(old_d)) =
                                (old_task.dates.start, old_task.dates.due)
                            {
                                let duration = old_d.signed_duration_since(old_s);
                                new_start = anchor.checked_sub_signed(duration);
                            }
                            new_due = Some(anchor);
                        }
                    }
                    Some(rec)
                }
                None => None,
            };

            let new_task = Task {
                id: new_id,
                uuid: Uuid::new_v4(),
                title: old_task.title,
                notes: old_task.notes,
                parent: new_parent,
                children: new_children,
                kind: old_task.kind,
                status: TaskStatus::Active,
                dates: TaskDates {
                    start: new_start,
                    due: new_due,
                    completed: None,
                    // The copy has the dates it was given.
                    inherit: old_task.dates.inherit && old_id != source_id,
                    ..old_task.dates
                },
                contexts: old_task.contexts,
                dependencies: new_dependencies,
                dependency_rule: old_task.dependency_rule,
                project_mode: old_task.project_mode,
                importance: old_task.importance,
                urgency: old_task.urgency,
                effort_points: old_task.effort_points,
                recurrence: new_recurrence,
                occurrences: Vec::new(),
                hide_in_actions: old_task.hide_in_actions,
                goal: old_task.goal,
                review_date: new_review_date,
                review_interval_days: old_task.review_interval_days,
                deleted_at: None,
                starred: old_task.starred,
                created_at: None,
                modified_at: None,
                reminder_at: None,
                reminder_dismissed: false,
                flag: old_task.flag,
                do_not_archive: old_task.do_not_archive,
                text_tags: old_task.text_tags,
                time_required_minutes: old_task.time_required_minutes,
            };
            self.tasks.insert(new_id, new_task);
        }

        let root_clone_id = id_map[&source_id];
        let siblings = self.siblings_mut(parent);
        let orig_idx = siblings
            .iter()
            .position(|&child| child == source_id)
            .expect("source task in siblings");
        siblings.insert(orig_idx + 1, root_clone_id);
        self.refresh_inherited_dates(root_clone_id);

        Ok(root_clone_id)
    }

    pub fn trash_task(&mut self, id: TaskId, today: NaiveDate) -> Result<(), CoreError> {
        self.task(id)?;
        self.check_not_inbox(id)?;
        let mut subtree = BTreeSet::new();
        self.collect_subtree(id, &mut subtree);
        for tid in subtree {
            if let Some(task) = self.tasks.get_mut(&tid) {
                task.deleted_at = Some(today);
            }
        }
        Ok(())
    }

    pub fn restore_task(&mut self, id: TaskId) -> Result<(), CoreError> {
        let parent = self.task(id)?.parent;
        let mut subtree = BTreeSet::new();
        self.collect_subtree(id, &mut subtree);
        for tid in subtree {
            if let Some(task) = self.tasks.get_mut(&tid) {
                task.deleted_at = None;
            }
        }
        let parent_is_deleted_or_gone = match parent {
            Some(p_id) => match self.tasks.get(&p_id) {
                Some(p_task) => p_task.deleted_at.is_some(),
                None => true,
            },
            None => false,
        };
        if parent_is_deleted_or_gone {
            if let Some(p_id) = parent {
                if let Some(p_task) = self.tasks.get_mut(&p_id) {
                    p_task.children.retain(|child| *child != id);
                }
            }
            self.task_mut(id)?.parent = None;
            if !self.roots.contains(&id) {
                self.roots.push(id);
            }
        }
        Ok(())
    }

    pub fn empty_trash(&mut self) -> usize {
        let count = self
            .tasks
            .values()
            .filter(|task| task.deleted_at.is_some())
            .count();
        while let Some(root_id) = self.trashed_roots().into_iter().next() {
            let _ = self.remove_task(root_id);
        }
        let remaining: Vec<TaskId> = self
            .tasks
            .iter()
            .filter(|(_, task)| task.deleted_at.is_some())
            .map(|(id, _)| *id)
            .collect();
        for tid in remaining {
            let _ = self.remove_task(tid);
        }
        count
    }

    pub fn trashed_roots(&self) -> Vec<TaskId> {
        let mut result = Vec::new();
        for root in &self.roots {
            self.collect_trashed_roots(*root, &mut result);
        }
        result
    }

    // ==========================================
    // FR-005 / FR-035: Batch Operations
    // ==========================================

    pub fn batch_complete(
        &mut self,
        ids: &[TaskId],
        date: NaiveDate,
    ) -> Result<Vec<ExecutedAction>, CoreError> {
        let mut all_actions = Vec::new();
        for &id in ids {
            if self.tasks.contains_key(&id) {
                let mut actions = self.complete_task_with_actions(id, date)?;
                all_actions.append(&mut actions);
            }
        }
        Ok(all_actions)
    }

    pub fn batch_reopen(&mut self, ids: &[TaskId]) -> Result<(), CoreError> {
        for &id in ids {
            if self.tasks.contains_key(&id) {
                self.set_status(id, TaskStatus::Active)?;
            }
        }
        Ok(())
    }

    pub fn batch_set_flag(
        &mut self,
        ids: &[TaskId],
        flag: Option<FlagId>,
    ) -> Result<(), CoreError> {
        for &id in ids {
            if self.tasks.contains_key(&id) {
                self.set_task_flag(id, flag)?;
            }
        }
        Ok(())
    }

    pub fn batch_add_context(
        &mut self,
        ids: &[TaskId],
        context: ContextId,
    ) -> Result<(), CoreError> {
        for &id in ids {
            if self.tasks.contains_key(&id) {
                self.add_task_context(id, context)?;
            }
        }
        Ok(())
    }

    pub fn batch_remove_context(
        &mut self,
        ids: &[TaskId],
        context: ContextId,
    ) -> Result<(), CoreError> {
        for &id in ids {
            if self.tasks.contains_key(&id) {
                self.remove_task_context(id, context)?;
            }
        }
        Ok(())
    }

    pub fn batch_set_starred(&mut self, ids: &[TaskId], starred: bool) -> Result<(), CoreError> {
        for &id in ids {
            if let Some(task) = self.tasks.get_mut(&id) {
                task.starred = starred;
                task.modified_at = Some(chrono::Utc::now().naive_utc());
            }
        }
        Ok(())
    }

    pub fn batch_set_scoring(
        &mut self,
        ids: &[TaskId],
        importance: Option<u8>,
        urgency: Option<u8>,
        effort: Option<Option<u32>>,
    ) -> Result<(), CoreError> {
        for &id in ids {
            if let Some(task) = self.tasks.get_mut(&id) {
                if let Some(imp) = importance {
                    task.importance = imp.min(100);
                }
                if let Some(urg) = urgency {
                    task.urgency = urg.min(100);
                }
                if let Some(eff) = effort {
                    task.effort_points = eff;
                }
                task.modified_at = Some(chrono::Utc::now().naive_utc());
            }
        }
        Ok(())
    }

    pub fn batch_set_due_date(
        &mut self,
        ids: &[TaskId],
        due: Option<NaiveDate>,
    ) -> Result<(), CoreError> {
        self.batch_edit_dates(ids, |dates| {
            dates.due = due;
            if let Some(due) = due {
                dates.start = dates.start.map(|start| start.min(due));
            }
        })
    }

    pub fn batch_set_start_date(
        &mut self,
        ids: &[TaskId],
        start: Option<NaiveDate>,
    ) -> Result<(), CoreError> {
        self.batch_edit_dates(ids, |dates| {
            dates.start = start;
            if let Some(start) = start {
                dates.due = dates.due.map(|due| due.max(start));
            }
        })
    }

    pub fn batch_shift_due_dates(&mut self, ids: &[TaskId], days: i64) -> Result<(), CoreError> {
        let delta = chrono::Duration::days(days);
        self.batch_edit_dates(ids, |dates| {
            if let Some(due) = dates.due.and_then(|due| due.checked_add_signed(delta)) {
                dates.due = Some(due);
                dates.start = dates.start.map(|start| start.min(due));
            }
        })
    }

    /// Edits the dates of all the tasks, or of none if one of them cannot have the
    /// new dates. A task whose dates change stops inheriting them.
    fn batch_edit_dates(
        &mut self,
        ids: &[TaskId],
        edit: impl Fn(&mut TaskDates),
    ) -> Result<(), CoreError> {
        let mut proposed = self.clone();
        for &id in ids {
            let Some(task) = proposed.tasks.get(&id) else {
                continue;
            };
            let mut dates = task.dates;
            edit(&mut dates);
            if dates != task.dates {
                dates.inherit = false;
                proposed.set_dates(id, dates)?;
                proposed.task_mut(id)?.modified_at = Some(chrono::Utc::now().naive_utc());
            }
        }
        *self = proposed;
        Ok(())
    }

    pub fn batch_trash(&mut self, ids: &[TaskId], today: NaiveDate) -> Result<(), CoreError> {
        for &id in ids {
            if self.tasks.contains_key(&id) {
                let _ = self.trash_task(id, today);
            }
        }
        Ok(())
    }

    pub fn batch_duplicate(&mut self, ids: &[TaskId]) -> Result<Vec<TaskId>, CoreError> {
        let mut new_ids = Vec::new();
        for &id in ids {
            if self.tasks.contains_key(&id) {
                let new_id = self.duplicate_task(id)?;
                new_ids.push(new_id);
            }
        }
        Ok(new_ids)
    }

    pub fn batch_move_to_parent(
        &mut self,
        ids: &[TaskId],
        new_parent: Option<TaskId>,
    ) -> Result<(), CoreError> {
        for &id in ids {
            if self.tasks.contains_key(&id) {
                if Some(id) == new_parent {
                    continue;
                }
                self.move_task(id, new_parent, usize::MAX)?;
            }
        }
        Ok(())
    }
}
