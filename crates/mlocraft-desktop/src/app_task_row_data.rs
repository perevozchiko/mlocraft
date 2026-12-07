use super::*;

pub(super) struct TaskRowData {
    pub is_trashed: bool,
    pub is_completed: bool,
    pub is_next_action: bool,
    pub has_children: bool,
    pub is_expanded: bool,
    pub kind: TaskKind,
    pub children: Vec<TaskId>,
    pub due: Option<NaiveDate>,
    pub goal: GoalKind,
    pub importance: u8,
    pub starred: bool,
    pub context_str: Vec<String>,
    pub has_notes: bool,
    pub has_recurrence: bool,
    pub has_deps: bool,
    pub has_review: bool,
    pub review_date: Option<NaiveDate>,
    pub review_interval_days: Option<u32>,
    pub flag: Option<(String, FlagColor)>,
    pub raw_title: String,
    pub display_title: String,
    pub modified_str: String,
}

impl DesktopApp {
    pub(super) fn task_row_data(
        &self,
        id: TaskId,
        today: NaiveDate,
        filtered_tree: Option<&FilteredTree>,
    ) -> Option<TaskRowData> {
        let task = self.workspace.tasks.get(&id)?;
        let is_trashed = task.deleted_at.is_some();
        let is_completed = task.status == TaskStatus::Completed;
        let is_next_action = !is_trashed
            && !is_completed
            && kind_is_actionable(task.kind)
            && self
                .workspace
                .action_blockers(id, today)
                .is_ok_and(|b| b.is_empty());
        let children = if let Some(tree) = filtered_tree {
            tree.visible_children(&self.workspace, id)
        } else {
            visible_children(&self.workspace, &task.children, self.view == View::Trash)
        };
        let has_children = !children.is_empty();
        let is_expanded = self.expanded.contains(&id);
        let kind = task.kind;
        let due = task.dates.due;
        let goal = task.goal;
        let importance = task.importance;
        let starred = task.starred;
        let has_notes = !task.notes.trim().is_empty();
        let has_recurrence = task.recurrence.is_some();
        let has_deps = !task.dependencies.is_empty();
        let has_review = task.review_date.is_some();
        let review_date = task.review_date;
        let review_interval_days = task.review_interval_days;
        let flag = task
            .flag
            .and_then(|fid| self.workspace.flags.get(&fid))
            .map(|f| (f.name.clone(), f.color));

        let raw_title = task.title.clone();
        let display_title = if self.view == View::Actions && kind == TaskKind::Task {
            if let Some(parent_id) = task.parent {
                if let Some(parent_task) = self.workspace.tasks.get(&parent_id) {
                    if parent_task.kind == TaskKind::Project {
                        format!("[Prj:{}] - {}", parent_task.title, task.title)
                    } else {
                        task.title.clone()
                    }
                } else {
                    task.title.clone()
                }
            } else {
                task.title.clone()
            }
        } else {
            task.title.clone()
        };

        let modified_str = task
            .modified_at
            .or(task.created_at)
            .map_or_else(String::new, |dt| dt.format("%d.%m.%Y %H:%M").to_string());

        let context_str: Vec<_> = task
            .contexts
            .iter()
            .filter_map(|cid| {
                self.workspace
                    .contexts
                    .get(cid)
                    .map(|c| format!("@{}", c.name))
            })
            .collect();

        Some(TaskRowData {
            is_trashed,
            is_completed,
            is_next_action,
            has_children,
            is_expanded,
            kind,
            children,
            due,
            goal,
            importance,
            starred,
            context_str,
            has_notes,
            has_recurrence,
            has_deps,
            has_review,
            review_date,
            review_interval_days,
            flag,
            raw_title,
            display_title,
            modified_str,
        })
    }
}
