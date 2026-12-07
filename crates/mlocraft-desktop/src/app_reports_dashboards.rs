use super::*;

impl DesktopApp {
    pub fn open_report_dialog(&mut self, branch: Option<TaskId>) {
        self.show_report_modal = true;
        if let Some(bid) = branch {
            self.report_target_branch = Some(bid);
            self.report_scope_kind = 2;
            if let Some(task) = self.workspace.tasks.get(&bid) {
                self.report_title = format!("Branch: {}", task.title);
            }
        } else {
            self.report_target_branch = self.selected;
            self.report_scope_kind = 1;
            let (_, view_title) = self.active_view_icon_and_title();
            self.report_title = format!("MLoCraft Report - {}", view_title);
        }
        self.report_preview_text = self.build_report_content();
    }

    pub fn current_view_task_ids(&self) -> Vec<TaskId> {
        let today = Local::now().date_naive();
        let raw_ids: Vec<TaskId> = match self.view {
            View::Outline => {
                if let Some(focused) = self.focused_root {
                    let mut res = vec![focused];
                    fn collect_children(ws: &Workspace, id: TaskId, out: &mut Vec<TaskId>) {
                        if let Some(t) = ws.tasks.get(&id) {
                            if t.deleted_at.is_some() {
                                return;
                            }
                            for c in &t.children {
                                out.push(*c);
                                collect_children(ws, *c, out);
                            }
                        }
                    }
                    collect_children(&self.workspace, focused, &mut res);
                    res
                } else {
                    self.workspace
                        .roots
                        .iter()
                        .copied()
                        .filter(|id| {
                            self.workspace
                                .tasks
                                .get(id)
                                .is_some_and(|t| t.deleted_at.is_none())
                        })
                        .collect()
                }
            }
            View::Inbox => self.workspace.inbox_tasks(),
            View::Actions => {
                if self.action_mode == ActionQueryMode::Active {
                    self.workspace
                        .ranked_actions(today)
                        .into_iter()
                        .map(|a| a.id)
                        .collect()
                } else {
                    self.workspace.query_actions(self.action_mode, today)
                }
            }
            View::DueSoon => due_soon_ids(&self.workspace, today),
            View::CompletedRecently => completed_recently_ids(&self.workspace, today),
            View::ModifiedRecently => self.workspace.recently_modified(50),
            View::MissedReminders => self.workspace.missed_reminders(Local::now().naive_local()),
            View::Projects => self
                .workspace
                .tasks
                .values()
                .filter(|t| t.kind == TaskKind::Project && t.deleted_at.is_none())
                .map(|t| t.id)
                .collect(),
            View::Goals => self
                .workspace
                .tasks
                .values()
                .filter(|t| t.goal != GoalKind::None && t.deleted_at.is_none())
                .map(|t| t.id)
                .collect(),
            View::Starred => self.workspace.starred_tasks(),
            View::Review => self.workspace.pending_reviews(today),
            View::Trash => self.workspace.trashed_roots(),
            View::Search => {
                let query = self.search_text.trim();
                if query.is_empty() {
                    Vec::new()
                } else {
                    self.workspace.query(
                        &ViewFilter {
                            text: Some(query.to_owned()),
                            include_projects: true,
                            include_folders: true,
                            ..ViewFilter::default()
                        },
                        today,
                    )
                }
            }
            View::NewSaved => self
                .draft_filter()
                .map_or_else(|_| Vec::new(), |f| self.workspace.query(&f, today)),
            View::Saved(id) => self
                .workspace
                .views
                .get(&id)
                .map_or_else(Vec::new, |v| self.workspace.query(&v.filter, today)),
            View::Dashboard(id) => self
                .workspace
                .dashboards
                .get(&id)
                .map_or_else(Vec::new, |d| {
                    d.panes
                        .iter()
                        .flat_map(|p| self.workspace.query_dashboard_target(&p.target, today))
                        .collect()
                }),
            View::QuickOutline | View::Export | View::ActionsByContext | View::ActionsByProject => {
                self.workspace.query_actions(ActionQueryMode::Active, today)
            }
        };

        let action_filter_ids = action_filter_ids(
            &self.workspace,
            &self.sidebar_filter_show_actions,
            self.sidebar_filter_only_next,
            today,
            self.sidebar_filter_include_closed_contexts,
        );
        let mut ids: Vec<TaskId> = raw_ids
            .into_iter()
            .filter(|id| self.passes_sidebar_filter(*id, action_filter_ids.as_ref()))
            .collect();

        let filter_sort = view_sort_from_label(&self.sidebar_filter_sort_by);
        let filter_sec_sort = match self.sidebar_filter_secondary_sort_by.as_str() {
            "(none)" | "" => None,
            other => Some(view_sort_from_label(other)),
        };
        if self.sidebar_filter_sort_by != "Computed-Score" || filter_sec_sort.is_some() {
            ids.sort_by(|a, b| {
                let mut ord = if self.sidebar_filter_sort_by != "Computed-Score" {
                    self.workspace
                        .compare_tasks_by_sort(*a, *b, filter_sort, today)
                } else {
                    std::cmp::Ordering::Equal
                };
                if ord == std::cmp::Ordering::Equal {
                    if let Some(sec) = filter_sec_sort {
                        ord = self.workspace.compare_tasks_by_sort(*a, *b, sec, today);
                    }
                }
                if ord == std::cmp::Ordering::Equal {
                    ord = a.cmp(b);
                }
                ord
            });
        }

        ids
    }

    pub fn build_report_content(&self) -> String {
        let scope = match self.report_scope_kind {
            0 => ReportScope::FullWorkspace,
            1 => {
                let ids = self.current_view_task_ids();
                ReportScope::ExplicitTasks(ids)
            }
            2 => {
                if let Some(bid) = self.report_target_branch.or(self.selected) {
                    ReportScope::Branch(bid)
                } else {
                    ReportScope::FullWorkspace
                }
            }
            _ => ReportScope::FullWorkspace,
        };
        let options = ReportOptions {
            title: if self.report_title.trim().is_empty() {
                "MLoCraft Tasks Report".to_string()
            } else {
                self.report_title.trim().to_string()
            },
            scope,
            format: self.report_format,
            include_notes: self.report_include_notes,
            include_contexts: self.report_include_contexts,
            include_flags: self.report_include_flags,
            include_dates: self.report_include_dates,
            include_status: self.report_include_status,
            include_effort: self.report_include_effort,
            include_priority: self.report_include_priority,
            hide_private: self.report_hide_private,
            show_hierarchy: self.report_show_hierarchy,
        };
        self.workspace.generate_report(&options)
    }
}
