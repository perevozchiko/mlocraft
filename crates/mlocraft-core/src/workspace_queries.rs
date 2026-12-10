use super::*;

impl Workspace {
    /// Returns leaf tasks that are available now. Tree order is preserved.
    /// Sequential projects expose only their first unfinished child; parallel
    /// projects expose all eligible children. Start dates and unfinished
    /// prerequisites suppress an action.
    pub fn next_actions(&self, today: NaiveDate) -> Vec<TaskId> {
        self.next_actions_ext(today, false)
    }

    pub fn next_actions_ext(&self, today: NaiveDate, include_closed_contexts: bool) -> Vec<TaskId> {
        let mut result = Vec::new();
        for root in &self.roots {
            self.collect_next(*root, today, include_closed_contexts, &mut result);
        }
        result
    }

    /// Evaluates the transparent ranking breakdown and total score for a task.
    pub fn rank_task_breakdown(
        &self,
        id: TaskId,
        today: NaiveDate,
    ) -> Option<(i64, RankBreakdown)> {
        let task = self.tasks.get(&id)?;
        let mut ancestors = 0i64;
        let mut divisor = 2i64;
        let mut parent = task.parent;
        while let Some(parent_id) = parent {
            let ancestor = &self.tasks[&parent_id];
            ancestors +=
                (2 * i64::from(ancestor.importance) + i64::from(ancestor.urgency)) / divisor;
            divisor = divisor.saturating_mul(2);
            parent = ancestor.parent;
        }
        let due_date = match task.dates.due {
            Some(due) => {
                let days_until = due.signed_duration_since(today).num_days();
                if days_until <= 0 {
                    80 + (-days_until).min(30) * 2
                } else if days_until <= 7 {
                    70 - days_until * 10
                } else {
                    0
                }
            }
            None => 0,
        };
        let breakdown = RankBreakdown {
            own_importance: i64::from(task.importance) * 3,
            own_urgency: i64::from(task.urgency) * 2,
            ancestors,
            due_date,
            effort_penalty: i64::from(task.effort_points.unwrap_or(0) / 10).min(60),
        };
        let score = breakdown.own_importance
            + breakdown.own_urgency
            + breakdown.ancestors
            + breakdown.due_date
            - breakdown.effort_penalty;
        Some((score, breakdown))
    }

    /// Sorts the same actionable tasks by MloCraft's own transparent score.
    /// Ties retain the tree order returned by [`Self::next_actions`].
    /// The actions that can be done at a point: those with a context whose place is there,
    /// or with a context that such a context includes.
    pub fn nearby_actions(&self, latitude: f64, longitude: f64, today: NaiveDate) -> Vec<TaskId> {
        let mut here = BTreeSet::new();
        for context in self.contexts.values() {
            if context
                .place
                .is_some_and(|place| place.contains(latitude, longitude))
            {
                here.extend(self.expanded_contexts(context.id));
            }
        }
        self.ranked_actions(today)
            .into_iter()
            .map(|action| action.id)
            .filter(|id| !self.tasks[id].contexts.is_disjoint(&here))
            .collect()
    }

    pub fn ranked_actions(&self, today: NaiveDate) -> Vec<RankedAction> {
        let mut ranked: Vec<_> = self
            .next_actions(today)
            .into_iter()
            .filter_map(|id| {
                self.rank_task_breakdown(id, today)
                    .map(|(score, breakdown)| RankedAction {
                        id,
                        score,
                        breakdown,
                    })
            })
            .collect();
        ranked.sort_by_key(|action| std::cmp::Reverse(action.score));
        ranked
    }

    /// Calculates progress from descendant plain tasks. Canceled tasks and
    /// canceled subprojects are omitted. Project-level effort is not counted.
    pub fn project_progress(&self, id: TaskId) -> Result<ProjectProgress, CoreError> {
        let project = self.task(id)?;
        if project.kind != TaskKind::Project {
            return Err(CoreError::NotProject);
        }
        let mut progress = ProjectProgress {
            completed_weight: 0,
            total_weight: 0,
            completed_tasks: 0,
            total_tasks: 0,
        };
        self.collect_progress(id, &mut progress)?;
        Ok(progress)
    }

    /// Returns all blockers in a stable hierarchy-first order. An empty list
    /// means the task is a next action on `today`. The same evaluator powers
    /// [`Self::next_actions`].
    pub fn action_blockers(
        &self,
        id: TaskId,
        today: NaiveDate,
    ) -> Result<Vec<ActionBlocker>, CoreError> {
        let mut lineage = Vec::new();
        let mut seen = BTreeSet::new();
        let mut current = Some(id);
        while let Some(node) = current {
            if !seen.insert(node) {
                return Err(CoreError::CorruptData("hierarchy has a cycle".into()));
            }
            let task = self.task(node)?;
            lineage.push(node);
            current = task.parent;
        }
        lineage.reverse();
        let mut blockers = Vec::new();
        for (index, node) in lineage.iter().copied().enumerate() {
            let task = self.task(node)?;
            if task.deleted_at.is_some() {
                blockers.push(ActionBlocker::Deleted { task: node });
            }
            if task.hide_in_actions {
                if node == id {
                    blockers.push(ActionBlocker::HiddenInActions);
                } else {
                    blockers.push(ActionBlocker::HiddenAncestorInActions { ancestor: node });
                }
            }
            if index > 0 {
                let parent_id = lineage[index - 1];
                let parent = self.task(parent_id)?;
                if parent.kind == TaskKind::Project
                    && parent.project_mode == ProjectMode::Sequential
                {
                    let first = parent.children.iter().copied().find(|child| {
                        self.tasks.get(child).is_some_and(|candidate| {
                            candidate.deleted_at.is_none() && candidate.status == TaskStatus::Active
                        })
                    });
                    if let Some(preceding) = first.filter(|first| *first != node) {
                        blockers.push(ActionBlocker::SequentialSibling {
                            project: parent_id,
                            preceding,
                        });
                    }
                }
            }
            if task.status != TaskStatus::Active {
                if node == id {
                    blockers.push(ActionBlocker::InactiveTask {
                        status: task.status,
                    });
                } else {
                    blockers.push(ActionBlocker::InactiveAncestor {
                        ancestor: node,
                        status: task.status,
                    });
                }
            }
            if let Some(starts_on) = task.dates.start.filter(|start| *start > today) {
                blockers.push(ActionBlocker::StartDate {
                    task: node,
                    starts_on,
                });
            }
            if !task.contexts.is_empty()
                && task
                    .contexts
                    .iter()
                    .all(|cid| self.contexts.get(cid).is_some_and(|c| c.always_closed))
            {
                blockers.push(ActionBlocker::ClosedContexts {
                    task: node,
                    contexts: task.contexts.iter().copied().collect(),
                });
            }
            self.dependency_blockers(task, today, &mut blockers)?;
        }
        match self.task(id)?.kind {
            TaskKind::Task => {}
            TaskKind::Project => blockers.push(ActionBlocker::Project),
            TaskKind::Folder => blockers.push(ActionBlocker::Folder),
        }
        Ok(blockers)
    }

    /// Compares two tasks using a specific [`ViewSort`] criterion.
    pub fn compare_tasks_by_sort(
        &self,
        a: TaskId,
        b: TaskId,
        sort: ViewSort,
        today: NaiveDate,
    ) -> std::cmp::Ordering {
        let left = &self.tasks[&a];
        let right = &self.tasks[&b];
        match sort {
            ViewSort::Default => std::cmp::Ordering::Equal,
            ViewSort::DueDate => (
                left.dates.due.is_none(),
                left.dates.due,
                left.dates.due_time,
            )
                .cmp(&(
                    right.dates.due.is_none(),
                    right.dates.due,
                    right.dates.due_time,
                )),
            ViewSort::StartDate => (
                left.dates.start.is_none(),
                left.dates.start,
                left.dates.start_time,
            )
                .cmp(&(
                    right.dates.start.is_none(),
                    right.dates.start,
                    right.dates.start_time,
                )),
            ViewSort::Importance => right.importance.cmp(&left.importance),
            ViewSort::Urgency => right.urgency.cmp(&left.urgency),
            ViewSort::Priority => {
                let left_score = self.rank_task_breakdown(a, today).map_or(0, |(s, _)| s);
                let right_score = self.rank_task_breakdown(b, today).map_or(0, |(s, _)| s);
                right_score.cmp(&left_score)
            }
            ViewSort::ReviewDate => (left.review_date.is_none(), left.review_date)
                .cmp(&(right.review_date.is_none(), right.review_date)),
            ViewSort::Caption => left.title.to_lowercase().cmp(&right.title.to_lowercase()),
            ViewSort::Starred => right.starred.cmp(&left.starred),
            ViewSort::Created => left.created_at.cmp(&right.created_at),
            ViewSort::Modified => right.modified_at.cmp(&left.modified_at),
        }
    }

    /// Returns matching nodes in depth-first tree order unless a sort is selected.
    /// If [`ViewHierarchy::Tree`] is requested without sorting or grouping, all visible
    /// matches and their ancestor lineage are returned in depth-first order.
    pub fn query(&self, filter: &ViewFilter, today: NaiveDate) -> Vec<TaskId> {
        if filter.hierarchy == ViewHierarchy::Tree
            && filter.sort_by == ViewSort::Default
            && filter.group_by == ViewGroup::None
        {
            return self.filtered_tree(filter, today).to_depth_first_vec(self);
        }
        let action_mode = filter
            .action_mode
            .or(filter.only_next_actions.then_some(ActionQueryMode::Next));
        let actions = action_mode
            .filter(|mode| *mode != ActionQueryMode::All)
            .map(|mode| {
                self.query_actions_ext(mode, today, filter.include_closed_contexts)
                    .into_iter()
                    .collect::<BTreeSet<_>>()
            });
        let search = filter.text.as_ref().map(|value| value.to_lowercase());
        let mut matches = Vec::new();
        for root in &self.roots {
            self.query_tree(
                *root,
                filter,
                search.as_deref(),
                actions.as_ref(),
                &mut matches,
            );
        }
        if filter.sort_by != ViewSort::Default
            || filter
                .secondary_sort_by
                .is_some_and(|s| s != ViewSort::Default)
        {
            matches.sort_by(|a, b| {
                let mut ordering = self.compare_tasks_by_sort(*a, *b, filter.sort_by, today);
                if ordering == std::cmp::Ordering::Equal {
                    if let Some(sec) = filter.secondary_sort_by {
                        ordering = self.compare_tasks_by_sort(*a, *b, sec, today);
                    }
                }
                if ordering == std::cmp::Ordering::Equal {
                    a.cmp(b)
                } else {
                    ordering
                }
            });
        }
        matches
    }

    /// Returns the matching task IDs that directly satisfy the filter (excluding ancestors that do not match).
    pub fn direct_matches(&self, filter: &ViewFilter, today: NaiveDate) -> BTreeSet<TaskId> {
        let action_mode = filter
            .action_mode
            .or(filter.only_next_actions.then_some(ActionQueryMode::Next));
        let actions = action_mode
            .filter(|mode| *mode != ActionQueryMode::All)
            .map(|mode| {
                self.query_actions_ext(mode, today, filter.include_closed_contexts)
                    .into_iter()
                    .collect::<BTreeSet<_>>()
            });
        let search = filter.text.as_ref().map(|value| value.to_lowercase());
        let mut matches = Vec::new();
        for root in &self.roots {
            self.query_tree(
                *root,
                filter,
                search.as_deref(),
                actions.as_ref(),
                &mut matches,
            );
        }
        matches.into_iter().collect()
    }

    /// Builds a [`FilteredTree`] from a set of directly matching tasks, ensuring all
    /// ancestors required to display them in hierarchy are included.
    pub fn filtered_tree_from_matches(&self, direct_matches: BTreeSet<TaskId>) -> FilteredTree {
        let mut visible_nodes = BTreeSet::new();
        for &id in &direct_matches {
            visible_nodes.insert(id);
            let mut curr = self.tasks.get(&id).and_then(|t| t.parent);
            while let Some(parent_id) = curr {
                if let Some(parent) = self.tasks.get(&parent_id) {
                    if parent.deleted_at.is_some() {
                        break;
                    }
                    visible_nodes.insert(parent_id);
                    curr = parent.parent;
                } else {
                    break;
                }
            }
        }

        let roots = self
            .roots
            .iter()
            .copied()
            .filter(|id| visible_nodes.contains(id))
            .collect();

        FilteredTree {
            visible_nodes,
            direct_matches,
            roots,
        }
    }

    /// Evaluates `filter` hierarchically, returning directly matched tasks and their
    /// ancestor lineage up to the root.
    pub fn filtered_tree(&self, filter: &ViewFilter, today: NaiveDate) -> FilteredTree {
        let direct_matches = self.direct_matches(filter, today);
        self.filtered_tree_from_matches(direct_matches)
    }

    /// Evaluates tasks based on the requested [`ActionQueryMode`].
    pub fn query_actions(&self, mode: ActionQueryMode, today: NaiveDate) -> Vec<TaskId> {
        self.query_actions_ext(mode, today, false)
    }

    /// Evaluates tasks based on the requested [`ActionQueryMode`], optionally ignoring
    /// schedule-based context closures.
    pub fn query_actions_ext(
        &self,
        mode: ActionQueryMode,
        today: NaiveDate,
        include_closed_contexts: bool,
    ) -> Vec<TaskId> {
        match mode {
            ActionQueryMode::Active => self.next_actions_ext(today, include_closed_contexts),
            ActionQueryMode::Available => {
                let mut result = Vec::new();
                for root in &self.roots {
                    self.collect_available(*root, today, include_closed_contexts, &mut result);
                }
                result
            }
            ActionQueryMode::Next => {
                let mut result = Vec::new();
                for root in &self.roots {
                    let mut found = None;
                    self.find_first_active(*root, today, include_closed_contexts, &mut found);
                    if let Some(id) = found {
                        result.push(id);
                    }
                }
                result
            }
            ActionQueryMode::Completed => {
                let mut result = Vec::new();
                for root in &self.roots {
                    self.collect_by_status(*root, TaskStatus::Completed, &mut result);
                }
                result
            }
            ActionQueryMode::All => {
                let mut result = Vec::new();
                for root in &self.roots {
                    self.collect_all_tasks(*root, &mut result);
                }
                result
            }
        }
    }

    pub(super) fn collect_available(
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
                let is_available = blockers.iter().all(|b| {
                    (include_closed_contexts && matches!(b, ActionBlocker::ClosedContexts { .. }))
                        || matches!(
                            b,
                            ActionBlocker::SequentialSibling { .. }
                                | ActionBlocker::WaitingForDependencies { .. }
                                | ActionBlocker::MissingCompletionDate { .. }
                                | ActionBlocker::DependencyDelay { .. }
                                | ActionBlocker::DependencyDelayOutOfRange { .. }
                        )
                });
                if is_available {
                    result.push(id);
                }
            }
        } else {
            for child in &task.children {
                self.collect_available(*child, today, include_closed_contexts, result);
            }
        }
    }

    pub(super) fn find_first_active(
        &self,
        id: TaskId,
        today: NaiveDate,
        include_closed_contexts: bool,
        found: &mut Option<TaskId>,
    ) {
        if found.is_some() {
            return;
        }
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
                    *found = Some(id);
                }
            }
        } else {
            for child in &task.children {
                self.find_first_active(*child, today, include_closed_contexts, found);
                if found.is_some() {
                    return;
                }
            }
        }
    }

    pub(super) fn collect_by_status(
        &self,
        id: TaskId,
        status: TaskStatus,
        result: &mut Vec<TaskId>,
    ) {
        let Some(task) = self.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            return;
        }
        if task.kind == TaskKind::Task && task.status == status {
            result.push(id);
        }
        for child in &task.children {
            self.collect_by_status(*child, status, result);
        }
    }

    pub(super) fn collect_all_tasks(&self, id: TaskId, result: &mut Vec<TaskId>) {
        let Some(task) = self.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            return;
        }
        if task.kind == TaskKind::Task {
            result.push(id);
        }
        for child in &task.children {
            self.collect_all_tasks(*child, result);
        }
    }
}
