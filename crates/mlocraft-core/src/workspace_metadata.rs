use super::*;

impl Workspace {
    pub fn create_context(&mut self, name: impl Into<String>) -> Result<ContextId, CoreError> {
        self.create_context_with_uuid(Uuid::new_v4(), name)
    }

    pub fn create_context_with_uuid(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
    ) -> Result<ContextId, CoreError> {
        let name = nonempty(name.into())?;
        let id = ContextId(self.next_context_id);
        self.next_context_id = self
            .next_context_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("context ID space exhausted".into()))?;
        self.contexts.insert(
            id,
            Context {
                id,
                uuid,
                name,
                includes: BTreeSet::new(),
                notes: String::new(),
                always_closed: false,
                schedule_hours: String::new(),
                place: None,
            },
        );
        Ok(id)
    }

    pub fn set_context_place(
        &mut self,
        id: ContextId,
        place: Option<Place>,
    ) -> Result<(), CoreError> {
        let context = self
            .contexts
            .get_mut(&id)
            .ok_or(CoreError::ContextNotFound(id))?;
        context.place = place;
        Ok(())
    }

    pub fn rename_context(
        &mut self,
        id: ContextId,
        name: impl Into<String>,
    ) -> Result<(), CoreError> {
        let name = nonempty(name.into())?;
        let context = self
            .contexts
            .get_mut(&id)
            .ok_or(CoreError::ContextNotFound(id))?;
        context.name = name;
        Ok(())
    }

    pub fn set_context_notes(
        &mut self,
        id: ContextId,
        notes: impl Into<String>,
    ) -> Result<(), CoreError> {
        let context = self
            .contexts
            .get_mut(&id)
            .ok_or(CoreError::ContextNotFound(id))?;
        context.notes = notes.into();
        Ok(())
    }

    pub fn set_context_hours(
        &mut self,
        id: ContextId,
        always_closed: bool,
        schedule_hours: impl Into<String>,
    ) -> Result<(), CoreError> {
        let context = self
            .contexts
            .get_mut(&id)
            .ok_or(CoreError::ContextNotFound(id))?;
        context.always_closed = always_closed;
        context.schedule_hours = schedule_hours.into();
        Ok(())
    }

    pub fn context_task_count(&self, id: ContextId) -> usize {
        self.tasks
            .values()
            .filter(|task| task.deleted_at.is_none() && task.contexts.contains(&id))
            .count()
    }

    pub fn context_included_by(&self, id: ContextId) -> Vec<ContextId> {
        self.contexts
            .values()
            .filter(|ctx| ctx.includes.contains(&id))
            .map(|ctx| ctx.id)
            .collect()
    }

    pub fn ensure_default_flags(&mut self) {
        if !self.flags.is_empty() {
            return;
        }
        for (name, color) in [
            ("Red Flag", FlagColor::Red),
            ("Green Flag", FlagColor::Green),
            ("Blue Flag", FlagColor::Blue),
            ("Yellow Flag", FlagColor::Yellow),
            ("Orange Flag", FlagColor::Orange),
            ("Pink Flag", FlagColor::Pink),
            ("Purple Flag", FlagColor::Purple),
        ] {
            let _ = self.create_flag(name, color);
        }
    }

    pub fn create_flag(
        &mut self,
        name: impl Into<String>,
        color: FlagColor,
    ) -> Result<FlagId, CoreError> {
        self.create_flag_with_uuid(Uuid::new_v4(), name, color)
    }

    pub fn create_flag_with_uuid(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
        color: FlagColor,
    ) -> Result<FlagId, CoreError> {
        let name = nonempty(name.into())?;
        let next = self
            .next_flag_id
            .max(self.flags.keys().map(|id| id.0).max().unwrap_or(0) + 1);
        let id = FlagId(next);
        self.next_flag_id = next
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("flag ID space exhausted".into()))?;
        self.flags.insert(
            id,
            Flag {
                id,
                uuid,
                name,
                color,
                hide_in_selector: false,
            },
        );
        Ok(id)
    }

    pub fn rename_flag(&mut self, id: FlagId, name: impl Into<String>) -> Result<(), CoreError> {
        let name = nonempty(name.into())?;
        let flag = self.flags.get_mut(&id).ok_or(CoreError::FlagNotFound(id))?;
        flag.name = name;
        Ok(())
    }

    pub fn set_flag_properties(
        &mut self,
        id: FlagId,
        color: FlagColor,
        hide_in_selector: bool,
    ) -> Result<(), CoreError> {
        let flag = self.flags.get_mut(&id).ok_or(CoreError::FlagNotFound(id))?;
        flag.color = color;
        flag.hide_in_selector = hide_in_selector;
        Ok(())
    }

    pub fn remove_flag(&mut self, id: FlagId) -> Result<(), CoreError> {
        if self.flags.remove(&id).is_none() {
            return Err(CoreError::FlagNotFound(id));
        }
        for task in self.tasks.values_mut() {
            if task.flag == Some(id) {
                task.flag = None;
            }
        }
        for view in self.views.values_mut() {
            if view.filter.flag == Some(id) {
                view.filter.flag = None;
            }
            view.filter.flags.remove(&id);
        }
        Ok(())
    }

    pub fn set_task_flag(&mut self, id: TaskId, flag: Option<FlagId>) -> Result<(), CoreError> {
        if let Some(fid) = flag {
            if !self.flags.contains_key(&fid) {
                return Err(CoreError::FlagNotFound(fid));
            }
        }
        self.task_mut(id)?.flag = flag;
        Ok(())
    }

    pub fn flag_task_count(&self, id: FlagId) -> usize {
        self.tasks
            .values()
            .filter(|task| task.deleted_at.is_none() && task.flag == Some(id))
            .count()
    }

    pub fn remove_context(&mut self, id: ContextId) -> Result<(), CoreError> {
        if self.contexts.remove(&id).is_none() {
            return Err(CoreError::ContextNotFound(id));
        }
        for context in self.contexts.values_mut() {
            context.includes.remove(&id);
        }
        for task in self.tasks.values_mut() {
            task.contexts.remove(&id);
        }
        for view in self.views.values_mut() {
            view.filter.contexts.remove(&id);
        }
        Ok(())
    }

    pub fn add_context_inclusion(
        &mut self,
        parent: ContextId,
        child: ContextId,
    ) -> Result<(), CoreError> {
        if !self.contexts.contains_key(&parent) {
            return Err(CoreError::ContextNotFound(parent));
        }
        if !self.contexts.contains_key(&child) {
            return Err(CoreError::ContextNotFound(child));
        }
        if parent == child {
            return Err(CoreError::SelfContextInclusion);
        }
        if self.context_includes(child, parent) {
            return Err(CoreError::ContextCycle);
        }
        self.contexts
            .get_mut(&parent)
            .expect("checked")
            .includes
            .insert(child);
        Ok(())
    }

    pub fn remove_context_inclusion(
        &mut self,
        parent: ContextId,
        child: ContextId,
    ) -> Result<(), CoreError> {
        if let Some(context) = self.contexts.get_mut(&parent) {
            context.includes.remove(&child);
            Ok(())
        } else {
            Err(CoreError::ContextNotFound(parent))
        }
    }

    pub fn context_includes(&self, from: ContextId, target: ContextId) -> bool {
        let mut stack = self
            .contexts
            .get(&from)
            .map(|c| c.includes.iter().copied().collect::<Vec<_>>())
            .unwrap_or_default();
        let mut seen = BTreeSet::new();
        while let Some(id) = stack.pop() {
            if id == target {
                return true;
            }
            if seen.insert(id) {
                if let Some(c) = self.contexts.get(&id) {
                    stack.extend(c.includes.iter().copied());
                }
            }
        }
        false
    }

    pub fn expanded_contexts(&self, context: ContextId) -> BTreeSet<ContextId> {
        let mut result = BTreeSet::new();
        result.insert(context);
        let mut stack = vec![context];
        while let Some(id) = stack.pop() {
            if let Some(c) = self.contexts.get(&id) {
                for included in &c.includes {
                    if result.insert(*included) {
                        stack.push(*included);
                    }
                }
            }
        }
        result
    }

    pub fn set_task_contexts(
        &mut self,
        id: TaskId,
        contexts: BTreeSet<ContextId>,
    ) -> Result<(), CoreError> {
        for context in &contexts {
            if !self.contexts.contains_key(context) {
                return Err(CoreError::ContextNotFound(*context));
            }
        }
        self.task_mut(id)?.contexts = contexts;
        Ok(())
    }

    pub fn add_task_context(&mut self, id: TaskId, context: ContextId) -> Result<(), CoreError> {
        if !self.contexts.contains_key(&context) {
            return Err(CoreError::ContextNotFound(context));
        }
        self.task_mut(id)?.contexts.insert(context);
        Ok(())
    }

    pub fn remove_task_context(&mut self, id: TaskId, context: ContextId) -> Result<(), CoreError> {
        self.task_mut(id)?.contexts.remove(&context);
        Ok(())
    }

    /// `task` waits for `prerequisite`. Dependencies form a directed acyclic graph.
    pub fn add_dependency(&mut self, task: TaskId, prerequisite: TaskId) -> Result<(), CoreError> {
        self.task(task)?;
        self.task(prerequisite)?;
        if task == prerequisite {
            return Err(CoreError::SelfDependency);
        }
        if self.depends_on(prerequisite, task) {
            return Err(CoreError::DependencyCycle);
        }
        self.task_mut(task)?.dependencies.insert(prerequisite);
        Ok(())
    }

    pub fn remove_dependency(
        &mut self,
        task: TaskId,
        prerequisite: TaskId,
    ) -> Result<(), CoreError> {
        self.task_mut(task)?.dependencies.remove(&prerequisite);
        Ok(())
    }

    pub fn set_task_dependencies(
        &mut self,
        task: TaskId,
        dependencies: BTreeSet<TaskId>,
    ) -> Result<(), CoreError> {
        self.task(task)?;
        for &prerequisite in &dependencies {
            self.task(prerequisite)?;
            if task == prerequisite {
                return Err(CoreError::SelfDependency);
            }
            if self.depends_on(prerequisite, task) {
                return Err(CoreError::DependencyCycle);
            }
        }
        self.task_mut(task)?.dependencies = dependencies;
        Ok(())
    }

    pub fn set_dependency_rule(
        &mut self,
        id: TaskId,
        rule: DependencyRule,
    ) -> Result<(), CoreError> {
        self.task_mut(id)?.dependency_rule = rule;
        Ok(())
    }
}
