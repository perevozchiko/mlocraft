use super::workspace_sync_links::default_uuid;
use super::*;

impl Workspace {
    pub fn dashboard(&self, id: DashboardId) -> Result<&Dashboard, CoreError> {
        self.dashboards
            .get(&id)
            .ok_or(CoreError::DashboardNotFound(id))
    }

    pub fn dashboard_mut(&mut self, id: DashboardId) -> Result<&mut Dashboard, CoreError> {
        self.dashboards
            .get_mut(&id)
            .ok_or(CoreError::DashboardNotFound(id))
    }

    pub fn add_dashboard(
        &mut self,
        name: impl Into<String>,
        columns: usize,
        panes: Vec<DashboardPane>,
    ) -> Result<DashboardId, CoreError> {
        self.add_dashboard_with_uuid(Uuid::new_v4(), name, columns, panes)
    }

    pub fn add_dashboard_with_uuid(
        &mut self,
        uuid: Uuid,
        name: impl Into<String>,
        columns: usize,
        panes: Vec<DashboardPane>,
    ) -> Result<DashboardId, CoreError> {
        let name = nonempty(name.into())?;
        let id = DashboardId(self.next_dashboard_id);
        self.next_dashboard_id = self
            .next_dashboard_id
            .checked_add(1)
            .ok_or_else(|| CoreError::CorruptData("dashboard ID space exhausted".into()))?;
        let columns = columns.clamp(1, 6);
        self.dashboards.insert(
            id,
            Dashboard {
                id,
                uuid,
                name,
                columns,
                panes,
                hotkey: None,
            },
        );
        Ok(id)
    }

    pub fn update_dashboard(&mut self, dashboard: Dashboard) -> Result<(), CoreError> {
        let name = nonempty(dashboard.name.clone())?;
        if !self.dashboards.contains_key(&dashboard.id) {
            return Err(CoreError::DashboardNotFound(dashboard.id));
        }
        let mut d = dashboard;
        d.name = name;
        d.columns = d.columns.clamp(1, 6);
        self.dashboards.insert(d.id, d);
        Ok(())
    }

    pub fn remove_dashboard(&mut self, id: DashboardId) -> Result<(), CoreError> {
        if self.dashboards.remove(&id).is_some() {
            Ok(())
        } else {
            Err(CoreError::DashboardNotFound(id))
        }
    }

    pub fn duplicate_dashboard(&mut self, id: DashboardId) -> Result<DashboardId, CoreError> {
        let original = self.dashboard(id)?.clone();
        let new_name = format!("Copy of {}", original.name);
        self.add_dashboard(new_name, original.columns, original.panes)
    }

    pub fn query_dashboard_target(
        &self,
        target: &DashboardViewTarget,
        today: NaiveDate,
    ) -> Vec<TaskId> {
        match target {
            DashboardViewTarget::Outline => self
                .roots
                .iter()
                .copied()
                .filter(|id| self.tasks.get(id).is_some_and(|t| t.deleted_at.is_none()))
                .collect(),
            DashboardViewTarget::Inbox => self.inbox_tasks(),
            DashboardViewTarget::Actions => self
                .ranked_actions(today)
                .into_iter()
                .map(|a| a.id)
                .collect(),
            DashboardViewTarget::Projects => self
                .tasks
                .values()
                .filter(|t| t.kind == TaskKind::Project && t.deleted_at.is_none())
                .map(|t| t.id)
                .collect(),
            DashboardViewTarget::Goals => self
                .tasks
                .values()
                .filter(|t| t.goal != GoalKind::None && t.deleted_at.is_none())
                .map(|t| t.id)
                .collect(),
            DashboardViewTarget::Starred => self.starred_tasks(),
            DashboardViewTarget::Review => self.pending_reviews(today),
            DashboardViewTarget::DueSoon => {
                let limit = today + chrono::Duration::days(7);
                self.tasks
                    .values()
                    .filter(|t| {
                        t.deleted_at.is_none()
                            && t.status == TaskStatus::Active
                            && t.dates.due.is_some_and(|d| d <= limit)
                    })
                    .map(|t| t.id)
                    .collect()
            }
            DashboardViewTarget::CompletedRecently => {
                let cutoff = today - chrono::Duration::days(7);
                self.tasks
                    .values()
                    .filter(|t| {
                        t.deleted_at.is_none()
                            && t.status == TaskStatus::Completed
                            && t.dates.completed.is_some_and(|c| c >= cutoff)
                    })
                    .map(|t| t.id)
                    .collect()
            }
            DashboardViewTarget::ModifiedRecently => self.recently_modified(50),
            DashboardViewTarget::Trash => self.trashed_roots(),
            DashboardViewTarget::Saved(id) => self
                .views
                .get(id)
                .map_or_else(Vec::new, |v| self.query(&v.filter, today)),
        }
    }

    pub fn move_task_to_pane(
        &mut self,
        task_id: TaskId,
        pane: &DashboardPane,
        target_parent: Option<TaskId>,
    ) -> Result<(), CoreError> {
        self.task(task_id)?;
        if let Some(flag_id) = pane.assign_flag_on_drop {
            self.set_task_flag(task_id, Some(flag_id))?;
        }
        if let Some(ctx_id) = pane.assign_context_on_drop {
            self.add_task_context(task_id, ctx_id)?;
        }
        if pane.target == DashboardViewTarget::CompletedRecently {
            let today = chrono::Local::now().date_naive();
            self.complete_task_at(task_id, today)?;
        } else if pane.target == DashboardViewTarget::Starred {
            self.set_starred(task_id, true)?;
        }
        if pane.target == DashboardViewTarget::Inbox && target_parent.is_none() {
            let inbox_id = self.ensure_inbox();
            if self.task(task_id)?.parent != Some(inbox_id) {
                self.move_task(task_id, Some(inbox_id), usize::MAX)?;
            }
        } else if let Some(parent_id) = target_parent {
            if self.task(task_id)?.parent != Some(parent_id) {
                self.move_task(task_id, Some(parent_id), usize::MAX)?;
            }
        }
        Ok(())
    }

    pub fn seed_default_dashboards(&mut self) {
        if !self.dashboards.is_empty() {
            return;
        }

        let _ = self.add_dashboard_with_uuid(
            default_uuid("dashboard", "Daily Overview"),
            "Daily Overview",
            2,
            vec![
                DashboardPane {
                    id: 1,
                    title: "Outline".to_string(),
                    target: DashboardViewTarget::Outline,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
                DashboardPane {
                    id: 2,
                    title: "Active Actions".to_string(),
                    target: DashboardViewTarget::Actions,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
            ],
        );

        let _ = self.add_dashboard_with_uuid(
            default_uuid("dashboard", "Kanban Board"),
            "Kanban Board",
            3,
            vec![
                DashboardPane {
                    id: 1,
                    title: "To Do".to_string(),
                    target: DashboardViewTarget::Inbox,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
                DashboardPane {
                    id: 2,
                    title: "In Progress".to_string(),
                    target: DashboardViewTarget::Starred,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
                DashboardPane {
                    id: 3,
                    title: "Done".to_string(),
                    target: DashboardViewTarget::CompletedRecently,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
            ],
        );

        let _ = self.add_dashboard_with_uuid(
            default_uuid("dashboard", "Eisenhower Matrix"),
            "Eisenhower Matrix",
            2,
            vec![
                DashboardPane {
                    id: 1,
                    title: "Urgent & Important".to_string(),
                    target: DashboardViewTarget::Actions,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
                DashboardPane {
                    id: 2,
                    title: "Projects & Goals".to_string(),
                    target: DashboardViewTarget::Goals,
                    assign_flag_on_drop: None,
                    assign_context_on_drop: None,
                },
            ],
        );
    }

    // ==========================================
    // F36: Automation / Triggers & Actions
    // ==========================================
}
