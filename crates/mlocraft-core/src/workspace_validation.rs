use super::*;

impl Workspace {
    /// Verifies that a loaded or externally modified workspace is internally consistent.
    pub fn validate(&self) -> Result<(), CoreError> {
        let invalid = |message: &str| CoreError::CorruptData(message.into());
        if self.workspace_id.is_nil() {
            return Err(invalid("workspace has nil UUID"));
        }
        let mut task_uuids = HashSet::new();
        for task in self.tasks.values() {
            if task.uuid.is_nil() {
                return Err(invalid("task has nil UUID"));
            }
            if !task_uuids.insert(task.uuid) {
                return Err(invalid("duplicate task UUID"));
            }
        }
        let mut context_uuids = HashSet::new();
        for ctx in self.contexts.values() {
            if ctx.uuid.is_nil() {
                return Err(invalid("context has nil UUID"));
            }
            if !context_uuids.insert(ctx.uuid) {
                return Err(invalid("duplicate context UUID"));
            }
        }
        let mut flag_uuids = HashSet::new();
        for flag in self.flags.values() {
            if flag.uuid.is_nil() {
                return Err(invalid("flag has nil UUID"));
            }
            if !flag_uuids.insert(flag.uuid) {
                return Err(invalid("duplicate flag UUID"));
            }
        }
        let mut view_uuids = HashSet::new();
        for view in self.views.values() {
            if view.uuid.is_nil() {
                return Err(invalid("view has nil UUID"));
            }
            if !view_uuids.insert(view.uuid) {
                return Err(invalid("duplicate view UUID"));
            }
        }
        let mut dash_uuids = HashSet::new();
        for dash in self.dashboards.values() {
            if dash.uuid.is_nil() {
                return Err(invalid("dashboard has nil UUID"));
            }
            if !dash_uuids.insert(dash.uuid) {
                return Err(invalid("duplicate dashboard UUID"));
            }
        }
        let mut auto_uuids = HashSet::new();
        for auto in self.automations.values() {
            if auto.uuid.is_nil() {
                return Err(invalid("automation rule has nil UUID"));
            }
            if !auto_uuids.insert(auto.uuid) {
                return Err(invalid("duplicate automation rule UUID"));
            }
        }
        let mut formatting_uuids = HashSet::new();
        for rule in &self.formatting_rules {
            if rule.uuid.is_nil() {
                return Err(invalid("formatting rule has nil UUID"));
            }
            if !formatting_uuids.insert(rule.uuid) {
                return Err(invalid("duplicate formatting rule UUID"));
            }
        }
        if self.next_task_id <= self.tasks.keys().map(|id| id.0).max().unwrap_or(0)
            || self.next_context_id <= self.contexts.keys().map(|id| id.0).max().unwrap_or(0)
            || self.next_view_id <= self.views.keys().map(|id| id.0).max().unwrap_or(0)
            || self.next_flag_id <= self.flags.keys().map(|id| id.0).max().unwrap_or(0)
        {
            return Err(invalid("ID counters are not ahead of assigned IDs"));
        }
        let mut visited = HashSet::new();
        self.validate_children(None, &self.roots, &mut visited)?;
        if visited.len() != self.tasks.len() {
            return Err(invalid("some tasks are missing from the hierarchy"));
        }
        for (id, task) in &self.tasks {
            if *id != task.id || task.title.trim().is_empty() {
                return Err(invalid("task key or title is invalid"));
            }
            if task.kind == TaskKind::Task && !task.children.is_empty() {
                return Err(invalid("a plain task has children"));
            }
            if task.kind == TaskKind::Folder && task.status == TaskStatus::Completed {
                return Err(invalid("a folder cannot be marked as completed"));
            }
            check_scoring(task.importance, task.urgency, task.effort_points)?;
            if task
                .dates
                .start
                .zip(task.dates.due)
                .is_some_and(|(start, due)| start > due)
            {
                return Err(CoreError::InvalidDates);
            }
            if let Some(recurrence) = task.recurrence {
                recurrence.rule.validate()?;
                if task.kind == TaskKind::Folder {
                    return Err(invalid("a folder cannot recur"));
                }
                if recurrence.rule.is_calendar() {
                    let anchor = recurrence
                        .anchor
                        .ok_or_else(|| invalid("calendar recurrence has no anchor"))?;
                    if recurrence.candidate(recurrence.ordinal)? != task.dates.due {
                        return Err(invalid("recurrence schedule differs from due date"));
                    }
                    if recurrence.ordinal == 0 && task.dates.due != Some(anchor) {
                        return Err(invalid("first recurrence differs from anchor"));
                    }
                } else if recurrence.anchor.is_some() {
                    return Err(invalid("completion-based recurrence has a calendar anchor"));
                }
            }
            if task.kind == TaskKind::Folder && !task.occurrences.is_empty() {
                return Err(invalid("a folder cannot contain occurrence history"));
            }
            let mut previous_number = 0;
            for record in &task.occurrences {
                if record.number <= previous_number || record.title.trim().is_empty() {
                    return Err(invalid("occurrence history is invalid"));
                }
                previous_number = record.number;
            }
            if task
                .contexts
                .iter()
                .any(|context| !self.contexts.contains_key(context))
            {
                return Err(invalid("task refers to a missing context"));
            }
            if task.flag.is_some_and(|fid| !self.flags.contains_key(&fid)) {
                return Err(invalid("task refers to a missing flag"));
            }
            if task
                .dependencies
                .iter()
                .any(|dependency| !self.tasks.contains_key(dependency))
            {
                return Err(invalid("task refers to a missing prerequisite"));
            }
            if self.depends_on(*id, *id) {
                return Err(invalid("dependency graph has a cycle"));
            }
        }
        for (id, context) in &self.contexts {
            if *id != context.id || context.name.trim().is_empty() {
                return Err(invalid("context key or name is invalid"));
            }
            for included in &context.includes {
                if !self.contexts.contains_key(included) {
                    return Err(invalid("context includes missing context"));
                }
                if *included == *id {
                    return Err(invalid("context includes itself"));
                }
            }
            if self.context_includes(*id, *id) {
                return Err(invalid("context inclusion graph has a cycle"));
            }
        }
        for (id, flag) in &self.flags {
            if *id != flag.id || flag.name.trim().is_empty() {
                return Err(invalid("flag key or name is invalid"));
            }
        }
        for (id, view) in &self.views {
            if *id != view.id || view.name.trim().is_empty() {
                return Err(invalid("view key or name is invalid"));
            }
            self.check_filter(&view.filter)?;
        }
        Ok(())
    }
}
