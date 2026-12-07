use super::*;

impl DesktopApp {
    pub(super) fn task_label(&self, id: TaskId) -> String {
        self.workspace.tasks.get(&id).map_or_else(
            || format!("#{}", id.0),
            |task| format!("#{} {}", id.0, task.title),
        )
    }

    pub(super) fn blocker_text(&self, blocker: &ActionBlocker) -> String {
        match blocker {
            ActionBlocker::Deleted { task } => {
                format!("{} is in Trash.", self.task_label(*task))
            }
            ActionBlocker::Project => "This is a project; its tasks can be active actions.".into(),
            ActionBlocker::Folder => "A folder is a container, not an action.".into(),
            ActionBlocker::HiddenInActions => "This task is hidden from Actions.".into(),
            ActionBlocker::HiddenAncestorInActions { ancestor } => {
                format!(
                    "Parent {} is hidden from Actions.",
                    self.task_label(*ancestor)
                )
            }
            ActionBlocker::InactiveTask { status } => {
                format!("Task status is {}.", status_label(*status))
            }
            ActionBlocker::InactiveAncestor { ancestor, status } => format!(
                "Parent {} has status {}.",
                self.task_label(*ancestor),
                status_label(*status)
            ),
            ActionBlocker::StartDate { task, starts_on } => format!(
                "{} becomes available on {}.",
                self.task_label(*task),
                starts_on
            ),
            ActionBlocker::WaitingForDependencies {
                task,
                mode,
                pending,
            } => {
                let condition = match mode {
                    DependencyMode::All => "all prerequisites",
                    DependencyMode::Any => "any prerequisite",
                };
                let names = pending
                    .iter()
                    .map(|id| self.task_label(*id))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "{} is waiting for {condition} to complete: {names}.",
                    self.task_label(*task)
                )
            }
            ActionBlocker::MissingCompletionDate {
                task,
                prerequisites,
            } => {
                let names = prerequisites
                    .iter()
                    .map(|id| self.task_label(*id))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "{} needs completion dates for its delay: {names}.",
                    self.task_label(*task)
                )
            }
            ActionBlocker::DependencyDelay { task, ready_on } => format!(
                "{} becomes available after the delay: {}.",
                self.task_label(*task),
                ready_on
            ),
            ActionBlocker::DependencyDelayOutOfRange { task } => format!(
                "The delay for {} exceeds the supported date range.",
                self.task_label(*task)
            ),
            ActionBlocker::SequentialSibling { project, preceding } => format!(
                "In sequential project {}, complete {} first.",
                self.task_label(*project),
                self.task_label(*preceding)
            ),
            ActionBlocker::ClosedContexts { task, contexts } => {
                let names = contexts
                    .iter()
                    .filter_map(|cid| self.workspace.contexts.get(cid))
                    .map(|c| format!("@{}", c.name))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(
                    "{} has only closed contexts ({names}).",
                    self.task_label(*task)
                )
            }
        }
    }

    pub(super) fn outline_badge(&self) -> String {
        let ignore_folders = self.views_prefs.ignore_folders;
        self.workspace
            .tasks
            .values()
            .filter(|t| {
                t.deleted_at.is_none()
                    && Some(t.id) != self.workspace.inbox_id()
                    && (!ignore_folders || t.kind != TaskKind::Folder)
            })
            .count()
            .to_string()
    }

    pub(super) fn view_key(view: View) -> Option<&'static str> {
        match view {
            View::Inbox => Some("inbox"),
            View::Starred => Some("starred"),
            View::Outline => Some("outline"),
            View::Projects => Some("projects"),
            View::Goals => Some("goals"),
            View::Review => Some("review"),
            View::Actions => Some("actions"),
            View::ActionsByContext => Some("actions_by_context"),
            View::ActionsByProject => Some("actions_by_project"),
            View::DueSoon => Some("due_soon"),
            View::MissedReminders => Some("missed_reminders"),
            View::CompletedRecently => Some("completed_recently"),
            View::ModifiedRecently => Some("modified_recently"),
            _ => None,
        }
    }

    pub(super) fn view_badge(&self, view: View, today: NaiveDate) -> Option<String> {
        match view {
            View::Inbox => Some(self.inbox_badge()),
            View::Starred => Some(self.starred_badge()),
            View::Outline => Some(self.outline_badge()),
            View::Projects => Some(self.projects_badge()),
            View::Goals => Some(self.goals_badge()),
            View::Review => Some(self.review_badge(today)),
            View::Actions => Some(self.actions_badge(today)),
            _ => None,
        }
    }

    pub(super) fn actions_badge(&self, today: NaiveDate) -> String {
        self.workspace
            .query_actions(ActionQueryMode::Active, today)
            .len()
            .to_string()
    }

    pub(super) fn projects_badge(&self) -> String {
        self.workspace
            .tasks
            .values()
            .filter(|t| t.kind == TaskKind::Project && t.deleted_at.is_none())
            .count()
            .to_string()
    }

    pub(super) fn goals_badge(&self) -> String {
        self.workspace
            .tasks
            .values()
            .filter(|t| t.goal != GoalKind::None && t.deleted_at.is_none())
            .count()
            .to_string()
    }

    pub(super) fn starred_badge(&self) -> String {
        self.workspace
            .tasks
            .values()
            .filter(|t| t.starred && t.deleted_at.is_none())
            .count()
            .to_string()
    }

    pub(super) fn review_badge(&self, today: NaiveDate) -> String {
        self.workspace.pending_reviews(today).len().to_string()
    }

    pub(super) fn inbox_badge(&self) -> String {
        self.workspace.inbox_tasks().len().to_string()
    }

    pub(super) fn trash_badge(&self) -> String {
        self.workspace.trashed_roots().len().to_string()
    }
}
