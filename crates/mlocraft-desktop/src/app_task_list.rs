use super::*;

impl DesktopApp {
    pub(super) fn task_list(&mut self, ui: &mut egui::Ui) {
        let today = Local::now().date_naive();

        ui.horizontal(|ui| {
            let heading = match self.view {
                View::Outline => "View: All tasks >>".to_owned(),
                View::Inbox => "View: Inbox >>".to_owned(),
                View::Actions => "View: Active Actions >>".to_owned(),
                View::ActionsByContext => "View: Active by Context >>".to_owned(),
                View::ActionsByProject => "View: Active by Project >>".to_owned(),
                View::DueSoon => "View: Due Next 7 days >>".to_owned(),
                View::CompletedRecently => "View: Completed Recently >>".to_owned(),
                View::ModifiedRecently => "View: Modified Recently >>".to_owned(),
                View::MissedReminders => "View: Missed Reminders >>".to_owned(),
                View::Projects => "View: Projects >>".to_owned(),
                View::Goals => "View: Goals >>".to_owned(),
                View::Starred => "View: Starred >>".to_owned(),
                View::Review => "View: Review >>".to_owned(),
                View::Trash => "View: Trash >>".to_owned(),
                View::QuickOutline => "Quick Outline".to_owned(),
                View::Export => "Export".to_owned(),
                View::Search => format!("Search: {}", self.search_text),
                View::NewSaved => "New view".to_owned(),
                View::Saved(id) => self
                    .workspace
                    .views
                    .get(&id)
                    .map_or_else(|| "View deleted".to_owned(), |saved| saved.name.clone()),
                View::Dashboard(id) => self.workspace.dashboards.get(&id).map_or_else(
                    || "Dashboard".to_owned(),
                    |d| format!("Dashboard: {}", d.name),
                ),
            };
            ui.label(egui::RichText::new(heading).size(12.0));

            if self.view == View::Actions {
                let modes = [
                    (ActionQueryMode::Active, "Active"),
                    (ActionQueryMode::Available, "Available"),
                    (ActionQueryMode::Next, "Next"),
                    (ActionQueryMode::Completed, "Completed"),
                    (ActionQueryMode::All, "All"),
                ];
                let current = modes
                    .iter()
                    .find(|(mode, _)| *mode == self.action_mode)
                    .map_or("Active", |(_, label)| *label);
                ui.menu_button(format!("Mode: {current}"), |ui| {
                    for (mode, label) in modes {
                        if ui
                            .selectable_label(self.action_mode == mode, label)
                            .clicked()
                        {
                            self.action_mode = mode;
                            self.profile_dirty = true;
                            ui.close();
                        }
                    }
                });
            }
        });

        ui.add_space(4.0);

        if self.view == View::MissedReminders {
            let now = Local::now().naive_local();
            let missed_count = self.workspace.missed_reminders(now).len();
            ui.horizontal(|ui| {
                if ui.button("🔔 Reminders Window...").clicked() {
                    self.open_reminders_window();
                }
                if ui
                    .add_enabled(missed_count > 0, egui::Button::new("Dismiss All"))
                    .clicked()
                {
                    let _ = self.workspace.dismiss_all_reminders(now);
                    self.mark_dirty();
                }
                ui.menu_button("Snooze All", |ui| {
                    if ui
                        .add_enabled(missed_count > 0, egui::Button::new("15 minutes"))
                        .clicked()
                    {
                        let _ = self
                            .workspace
                            .snooze_all_reminders_by(now, ChronoDuration::minutes(15));
                        self.mark_dirty();
                        ui.close();
                    }
                    if ui
                        .add_enabled(missed_count > 0, egui::Button::new("1 hour"))
                        .clicked()
                    {
                        let _ = self
                            .workspace
                            .snooze_all_reminders_by(now, ChronoDuration::hours(1));
                        self.mark_dirty();
                        ui.close();
                    }
                    if ui
                        .add_enabled(missed_count > 0, egui::Button::new("Tomorrow 9:00 AM"))
                        .clicked()
                    {
                        let _ = self.workspace.snooze_all_reminders_tomorrow_morning(now);
                        self.mark_dirty();
                        ui.close();
                    }
                    if ui
                        .add_enabled(missed_count > 0, egui::Button::new("1 day"))
                        .clicked()
                    {
                        let _ = self
                            .workspace
                            .snooze_all_reminders_by(now, ChronoDuration::days(1));
                        self.mark_dirty();
                        ui.close();
                    }
                });
            });
            ui.add_space(4.0);
        }

        if self.view == View::Trash {
            ui.horizontal(|ui| {
                ui.label("Deleted tasks and projects are in Trash.");
                let trashed_count = self.workspace.trashed_roots().len();
                if ui
                    .add_enabled(
                        self.save_enabled && trashed_count > 0,
                        egui::Button::new("Empty Trash"),
                    )
                    .clicked()
                {
                    let count = self.workspace.empty_trash();
                    self.notice = Some(format!("Trash emptied: {count} items removed."));
                    self.mark_dirty();
                }
            });
            ui.separator();
        }

        if let View::Dashboard(dashboard_id) = self.view {
            self.render_dashboard_view(ui, dashboard_id, today);
            return;
        }

        if self.view == View::QuickOutline {
            self.render_quick_outline_view(ui);
            return;
        }

        if self.view == View::Export {
            self.render_export_view(ui);
            return;
        }

        if matches!(self.view, View::NewSaved | View::Saved(_)) {
            self.saved_view_editor(ui);
            ui.separator();
        }

        if self.save_enabled && self.view == View::Inbox {
            ui.horizontal(|ui| {
                let input = ui.add(
                    egui::TextEdit::singleline(&mut self.new_task_title)
                        .hint_text("+ Quick add task (Enter)")
                        .desired_width((ui.available_width() - 100.0).max(120.0)),
                );
                let submitted = ui.button("Add").clicked()
                    || (input.has_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter))
                        && !self.new_task_title.trim().is_empty());
                if submitted {
                    let title = std::mem::take(&mut self.new_task_title);
                    let parent = Some(self.workspace.ensure_inbox());
                    self.create_task(parent, TaskKind::Task, title);
                }
            });
            ui.add_space(4.0);
        }

        self.render_table_header(ui);

        let action_filter_ids = action_filter_ids(
            &self.workspace,
            &self.sidebar_filter_show_actions,
            self.sidebar_filter_only_next,
            today,
            self.sidebar_filter_include_closed_contexts,
        );
        self.cached_visible_ids.clear();
        if self.dragging_task.is_some() {
            self.drop_target = None;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            if matches!(self.view, View::ActionsByContext | View::ActionsByProject) {
                let by_context = self.view == View::ActionsByContext;
                let groups = grouped_action_ids(&self.workspace, today, by_context);
                if groups.is_empty() {
                    ui.weak("No active actions.");
                }
                for (group, ids) in groups {
                    let filtered_ids: Vec<TaskId> = ids
                        .into_iter()
                        .filter(|id| self.passes_sidebar_filter(*id, action_filter_ids.as_ref()))
                        .collect();
                    if filtered_ids.is_empty() {
                        continue;
                    }
                    let prefix = if by_context { "Context" } else { "Project" };
                    let key = format!("{prefix}:{group}");
                    let label = format!("{prefix}: {group}");
                    if self.render_table_group_header(ui, &key, &label, filtered_ids.len()) {
                        for id in filtered_ids {
                            self.render_task_row(ui, id, 0, false, today, None);
                        }
                    }
                }
                return;
            }
            let raw_ids: Vec<TaskId> = match self.view {
                View::Outline => {
                    if let Some(focused) = self.focused_root {
                        vec![focused]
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
                View::MissedReminders => {
                    self.workspace.missed_reminders(Local::now().naive_local())
                }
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
                View::QuickOutline
                | View::Export
                | View::ActionsByContext
                | View::ActionsByProject
                | View::Dashboard(_) => Vec::new(),
            };

            let mut active_filtered_tree: Option<FilteredTree> = None;
            let mut ids: Vec<TaskId> = if !self.should_flatten_tree() {
                match self.view {
                    View::Saved(id) => {
                        if let Some(view) = self.workspace.views.get(&id) {
                            let direct_matches: BTreeSet<TaskId> = self
                                .workspace
                                .direct_matches(&view.filter, today)
                                .into_iter()
                                .filter(|task_id| {
                                    self.passes_sidebar_filter(*task_id, action_filter_ids.as_ref())
                                })
                                .collect();
                            let tree = self.workspace.filtered_tree_from_matches(direct_matches);
                            let roots = tree.roots.clone();
                            active_filtered_tree = Some(tree);
                            roots
                        } else {
                            Vec::new()
                        }
                    }
                    View::NewSaved => {
                        if let Ok(filter) = self.draft_filter() {
                            let direct_matches: BTreeSet<TaskId> = self
                                .workspace
                                .direct_matches(&filter, today)
                                .into_iter()
                                .filter(|task_id| {
                                    self.passes_sidebar_filter(*task_id, action_filter_ids.as_ref())
                                })
                                .collect();
                            let tree = self.workspace.filtered_tree_from_matches(direct_matches);
                            let roots = tree.roots.clone();
                            active_filtered_tree = Some(tree);
                            roots
                        } else {
                            Vec::new()
                        }
                    }
                    View::Outline if self.has_active_sidebar_filter() => {
                        let direct_matches: BTreeSet<TaskId> = self
                            .workspace
                            .tasks
                            .iter()
                            .filter(|(_, t)| t.deleted_at.is_none())
                            .filter(|(&task_id, _)| {
                                self.passes_sidebar_filter(task_id, action_filter_ids.as_ref())
                            })
                            .map(|(&task_id, _)| task_id)
                            .collect();
                        let mut tree = self.workspace.filtered_tree_from_matches(direct_matches);
                        if let Some(focused) = self.focused_root {
                            tree.roots.retain(|&r| r == focused);
                        }
                        let roots = tree.roots.clone();
                        active_filtered_tree = Some(tree);
                        roots
                    }
                    View::Outline | View::Inbox | View::Trash => raw_ids,
                    _ => raw_ids
                        .into_iter()
                        .filter(|id| self.passes_sidebar_filter(*id, action_filter_ids.as_ref()))
                        .collect(),
                }
            } else if matches!(self.view, View::Outline | View::Inbox) {
                filtered_tree_ids(&self.workspace, &raw_ids, |id| {
                    self.passes_sidebar_filter(id, action_filter_ids.as_ref())
                })
            } else {
                raw_ids
                    .into_iter()
                    .filter(|id| self.passes_sidebar_filter(*id, action_filter_ids.as_ref()))
                    .collect()
            };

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

            if ids.is_empty() {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    if self.view == View::Search {
                        ui.weak("Enter a search term.");
                    } else if self.view == View::Review {
                        ui.weak("All tasks and projects are reviewed.");
                    } else if self.view == View::Trash {
                        ui.weak("Trash is empty.");
                    } else if self.view == View::Starred {
                        ui.weak("No starred tasks yet. Select the star beside a task.");
                    } else if self.view == View::DueSoon {
                        ui.weak("No tasks due in the next seven days.");
                    } else if self.view == View::MissedReminders {
                        ui.weak("No missed reminders.");
                    } else if self.view == View::ModifiedRecently {
                        ui.weak("No tasks have been modified yet.");
                    } else if self.view == View::CompletedRecently {
                        ui.weak("No tasks completed in the last seven days.");
                    } else {
                        ui.weak("No tasks here yet. Create a new task or project.");
                    }
                });
                return;
            }

            let group_by = self.effective_group_by().to_owned();
            if group_by != "(none)" {
                let mut groups: BTreeMap<String, Vec<TaskId>> = BTreeMap::new();
                for id in &ids {
                    let Some(t) = self.workspace.tasks.get(id) else {
                        continue;
                    };
                    let g_label = match group_by.as_str() {
                        "Due Date" => t
                            .dates
                            .due
                            .map_or_else(|| "(No Due Date)".to_owned(), |d| d.to_string()),
                        "Start Date" => t
                            .dates
                            .start
                            .map_or_else(|| "(No Start Date)".to_owned(), |d| d.to_string()),
                        "Context" => {
                            let names: Vec<_> = t
                                .contexts
                                .iter()
                                .filter_map(|cid| self.workspace.contexts.get(cid))
                                .map(|c| format!("@{}", c.name))
                                .collect();
                            if names.is_empty() {
                                "(none)".to_owned()
                            } else {
                                names.join("; ")
                            }
                        }
                        "Flag" => t
                            .flag
                            .and_then(|fid| self.workspace.flags.get(&fid))
                            .map_or_else(|| "(none)".to_owned(), |f| f.name.clone()),
                        "Folder" => t
                            .parent
                            .and_then(|pid| self.workspace.tasks.get(&pid))
                            .map_or_else(|| "(Root)".to_owned(), |p| p.title.clone()),
                        "Project" => nearest_project_name(&self.workspace, *id),
                        "Goal" => match t.goal {
                            GoalKind::None => "(No Goal)",
                            GoalKind::Week => "Week",
                            GoalKind::Month => "Month",
                            GoalKind::Year => "Year",
                        }
                        .to_owned(),
                        "Project Status" => self.project_status_for(*id).to_owned(),
                        _ => "Tasks".to_owned(),
                    };
                    groups.entry(g_label).or_default().push(*id);
                }
                for (g_name, group_ids) in groups {
                    let key = format!("custom_grp:{group_by}:{g_name}");
                    let label = format!("{group_by}: {g_name}");
                    if self.render_table_group_header(ui, &key, &label, group_ids.len()) {
                        for id in group_ids {
                            self.render_task_row(ui, id, 0, false, today, None);
                        }
                    }
                }
                return;
            }

            if self.view == View::Projects {
                for status_name in ["In Progress", "Not Started", "Suspended", "Completed"] {
                    let group_ids: Vec<TaskId> = ids
                        .iter()
                        .copied()
                        .filter(|id| self.project_status_for(*id) == status_name)
                        .collect();
                    if group_ids.is_empty() {
                        continue;
                    }
                    let key = format!("prj_status:{status_name}");
                    let label = format!("Project Status: {status_name}");
                    if self.render_table_group_header(ui, &key, &label, group_ids.len()) {
                        for id in group_ids {
                            self.render_task_row(
                                ui,
                                id,
                                0,
                                self.sidebar_filter_show_hierarchy,
                                today,
                                None,
                            );
                        }
                    }
                }
                return;
            }

            if self.view == View::ModifiedRecently {
                let mut by_date: Vec<(NaiveDate, Vec<TaskId>)> = Vec::new();
                for id in ids {
                    if let Some(task) = self.workspace.tasks.get(&id) {
                        let date = task
                            .modified_at
                            .or(task.created_at)
                            .map_or(today, |dt| dt.date());
                        if let Some(entry) = by_date.iter_mut().find(|(d, _)| *d == date) {
                            entry.1.push(id);
                        } else {
                            by_date.push((date, vec![id]));
                        }
                    }
                }
                for (date, group_ids) in by_date {
                    let day_label = if date == today {
                        format!("Today ({})", date.format("%b %d"))
                    } else if date == today - ChronoDuration::days(1) {
                        format!("Yesterday ({})", date.format("%b %d"))
                    } else {
                        date.format("%b %d, %Y").to_string()
                    };
                    let key = format!("mod:{date}");
                    let label = format!("Modified Date: {day_label}");
                    if self.render_table_group_header(ui, &key, &label, group_ids.len()) {
                        for id in group_ids {
                            self.render_task_row(ui, id, 0, false, today, None);
                        }
                    }
                }
                return;
            }

            if self.view == View::CompletedRecently {
                let mut by_date: Vec<(NaiveDate, Vec<TaskId>)> = Vec::new();
                for id in ids {
                    if let Some(task) = self.workspace.tasks.get(&id) {
                        let date = task.dates.completed.unwrap_or(today);
                        if let Some(entry) = by_date.iter_mut().find(|(d, _)| *d == date) {
                            entry.1.push(id);
                        } else {
                            by_date.push((date, vec![id]));
                        }
                    }
                }
                for (date, group_ids) in by_date {
                    let day_label = if date == today {
                        format!("Today ({})", date.format("%b %d"))
                    } else if date == today - ChronoDuration::days(1) {
                        format!("Yesterday ({})", date.format("%b %d"))
                    } else {
                        date.format("%b %d, %Y").to_string()
                    };
                    let key = format!("done:{date}");
                    let label = format!("Completed Date: {day_label}");
                    if self.render_table_group_header(ui, &key, &label, group_ids.len()) {
                        for id in group_ids {
                            self.render_task_row(ui, id, 0, false, today, None);
                        }
                    }
                }
                return;
            }

            if self.view == View::Goals {
                for (goal_kind, goal_name) in [
                    (GoalKind::Week, "Week"),
                    (GoalKind::Month, "Month"),
                    (GoalKind::Year, "Year"),
                ] {
                    let group_ids: Vec<TaskId> = ids
                        .iter()
                        .copied()
                        .filter(|id| {
                            self.workspace
                                .tasks
                                .get(id)
                                .is_some_and(|t| t.goal == goal_kind)
                        })
                        .collect();
                    if group_ids.is_empty() {
                        continue;
                    }
                    let key = format!("goal:{goal_name}");
                    let label = format!("Goal: {goal_name}");
                    if self.render_table_group_header(ui, &key, &label, group_ids.len()) {
                        for id in group_ids {
                            self.render_task_row(ui, id, 0, false, today, None);
                        }
                    }
                }
                return;
            }

            let show_children = !self.should_flatten_tree()
                && (matches!(
                    self.view,
                    View::Outline | View::Inbox | View::Trash | View::Review
                ) || active_filtered_tree.is_some());
            for id in ids {
                self.render_task_row(
                    ui,
                    id,
                    0,
                    show_children,
                    today,
                    active_filtered_tree.as_ref(),
                );
            }
            self.handle_drag_drop_lifecycle(ui);
        });
    }

    pub(super) fn project_status_for(&self, id: TaskId) -> &'static str {
        let Some(task) = self.workspace.tasks.get(&id) else {
            return "Not Started";
        };
        match task.status {
            TaskStatus::Completed => "Completed",
            TaskStatus::Canceled => "Suspended",
            TaskStatus::Active => {
                if self
                    .workspace
                    .project_progress(id)
                    .ok()
                    .and_then(|p| p.percentage())
                    .is_some_and(|pct| pct > 0.0)
                {
                    "In Progress"
                } else {
                    "Not Started"
                }
            }
        }
    }

    pub(super) fn has_active_sidebar_filter(&self) -> bool {
        !self.quick_filter_text.trim().is_empty()
            || !self.sidebar_filter_contexts.is_empty()
            || self.sidebar_filter_context_none
            || !self.sidebar_filter_flags.is_empty()
            || self.sidebar_filter_flag_none
            || self.sidebar_filter_only_next
            || self.sidebar_filter_show_actions != "All"
            || self.sidebar_filter_start_from.is_some()
            || self.sidebar_filter_start_to.is_some()
            || self.sidebar_filter_hide_undated
    }

    pub(super) fn should_flatten_tree(&self) -> bool {
        !self.effective_show_hierarchy()
            || self.effective_group_by() != "(none)"
            || self.sidebar_filter_sort_by != "Computed-Score"
    }

    pub(super) fn passes_sidebar_filter(
        &self,
        id: TaskId,
        action_filter_ids: Option<&BTreeSet<TaskId>>,
    ) -> bool {
        let Some(task) = self.workspace.tasks.get(&id) else {
            return false;
        };
        let q = self.quick_filter_text.trim().to_lowercase();
        if !q.is_empty() {
            let in_title = task.title.to_lowercase().contains(&q);
            let in_notes = task.notes.to_lowercase().contains(&q);
            let matched = match self.sidebar_filter_text_scope.as_str() {
                "Title" => in_title,
                "Notes" => in_notes,
                "Contexts" => task.contexts.iter().any(|id| {
                    self.workspace
                        .contexts
                        .get(id)
                        .is_some_and(|context| context.name.to_lowercase().contains(&q))
                }),
                _ => in_title || in_notes,
            };
            if !matched {
                return false;
            }
        }
        if !self.sidebar_filter_contexts.is_empty() || self.sidebar_filter_context_none {
            let matches_none = self.sidebar_filter_context_none && task.contexts.is_empty();
            let matches_set = if self.sidebar_filter_contexts.is_empty() {
                false
            } else if self.sidebar_filter_context_op_and {
                self.sidebar_filter_contexts
                    .iter()
                    .all(|cid| task.contexts.contains(cid))
            } else {
                task.contexts
                    .iter()
                    .any(|cid| self.sidebar_filter_contexts.contains(cid))
            };
            if self.sidebar_filter_context_op_and {
                if self.sidebar_filter_context_none && !self.sidebar_filter_contexts.is_empty() {
                    return false;
                }
                if !(matches_none || matches_set) {
                    return false;
                }
            } else if !(matches_none || matches_set) {
                return false;
            }
        }
        if !self.sidebar_filter_flags.is_empty() || self.sidebar_filter_flag_none {
            let matches_none = self.sidebar_filter_flag_none && task.flag.is_none();
            let matches_flag = task
                .flag
                .is_some_and(|fid| self.sidebar_filter_flags.contains(&fid));
            if !(matches_none || matches_flag) {
                return false;
            }
        }
        if self.sidebar_filter_hide_undated
            && task.dates.start.is_none()
            && task.dates.due.is_none()
        {
            return false;
        }
        if let Some(from) = self.sidebar_filter_start_from {
            if task.dates.start.is_none_or(|s| s < from) {
                return false;
            }
        }
        if let Some(to) = self.sidebar_filter_start_to {
            if task.dates.start.is_none_or(|s| s > to) {
                return false;
            }
        }
        if action_filter_ids.is_some_and(|ids| !ids.contains(&id)) {
            return false;
        }
        true
    }

    pub(super) fn render_table_group_header(
        &mut self,
        ui: &mut egui::Ui,
        group_key: &str,
        label: &str,
        count: usize,
    ) -> bool {
        let is_collapsed = self.collapsed_table_groups.contains(group_key);
        let row_height = 24.0;
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), row_height),
            egui::Sense::click(),
        );
        let blue = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(29, 112, 184),
            AppTheme::Dark => egui::Color32::from_rgb(82, 162, 242),
        };
        if response.hovered() {
            let hover_bg = match self.theme {
                AppTheme::Light => egui::Color32::from_rgb(241, 245, 249),
                AppTheme::Dark => egui::Color32::from_rgb(44, 46, 48),
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::ZERO, hover_bg);
        }
        ui.painter().line_segment(
            [
                egui::pos2(rect.left() + 4.0, rect.bottom() - 1.0),
                egui::pos2(rect.right(), rect.bottom() - 1.0),
            ],
            egui::Stroke::new(1.0_f32, blue),
        );

        let arrow_center = egui::pos2(rect.left() + 10.0, rect.center().y);
        let arrow_color = match self.theme {
            AppTheme::Light => egui::Color32::from_rgb(100, 116, 139),
            AppTheme::Dark => egui::Color32::from_rgb(175, 180, 186),
        };
        let stroke = egui::Stroke::new(1.5_f32, arrow_color);
        if is_collapsed {
            let pts = vec![
                egui::pos2(arrow_center.x - 2.0, arrow_center.y - 3.5),
                egui::pos2(arrow_center.x + 2.0, arrow_center.y),
                egui::pos2(arrow_center.x - 2.0, arrow_center.y + 3.5),
            ];
            ui.painter().add(egui::Shape::line(pts, stroke));
        } else {
            let pts = vec![
                egui::pos2(arrow_center.x + 2.5, arrow_center.y - 3.0),
                egui::pos2(arrow_center.x + 2.5, arrow_center.y + 2.5),
                egui::pos2(arrow_center.x - 3.0, arrow_center.y + 2.5),
            ];
            ui.painter().add(egui::Shape::line(pts, stroke));
        }

        ui.painter().text(
            egui::pos2(rect.left() + 20.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            format!("{label} ({count})"),
            egui::FontId::proportional(12.5),
            blue,
        );

        if response.clicked() {
            if is_collapsed {
                self.collapsed_table_groups.remove(group_key);
            } else {
                self.collapsed_table_groups.insert(group_key.to_owned());
            }
        }
        !is_collapsed
    }

    pub(super) fn render_quick_outline_view(&mut self, ui: &mut egui::Ui) {
        ui.label("Enter an indented outline (4 spaces or Tab per subtask level).");
        ui.label("Lines with children become projects automatically.");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Destination:").strong());
            ui.selectable_value(
                &mut self.quick_outline_target,
                QuickOutlineTarget::Inbox,
                "Add to <Inbox>",
            );
            let sel_label = match self.selected.and_then(|id| self.workspace.tasks.get(&id)) {
                Some(t) => format!("Under selected ({})", t.title),
                None => "Under selected (none)".to_owned(),
            };
            ui.add_enabled_ui(self.selected.is_some(), |ui| {
                ui.selectable_value(
                    &mut self.quick_outline_target,
                    QuickOutlineTarget::Selected,
                    sel_label,
                );
            });
            ui.selectable_value(
                &mut self.quick_outline_target,
                QuickOutlineTarget::Root,
                "Root of outline",
            );
        });
        ui.checkbox(
            &mut self.quick_outline_parse_inline,
            "Parse inline properties (@Context, due:YYYY-MM-DD, start:YYYY-MM-DD, !star, -p, -f, imp:0..100, urg:0..100)",
        );
        ui.add_space(4.0);
        ui.add_sized(
            [ui.available_width(), 200.0],
            egui::TextEdit::multiline(&mut self.quick_outline_text).hint_text(
                "Project 1 -p\n    Task 1.1 @Work due:2026-11-01 !star\n    Task 1.2 @Home\nTask 2",
            ),
        );
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    self.save_enabled && !self.quick_outline_text.trim().is_empty(),
                    egui::Button::new("Import into outline"),
                )
                .clicked()
            {
                let target_parent = match self.quick_outline_target {
                    QuickOutlineTarget::Inbox => Some(self.workspace.ensure_inbox()),
                    QuickOutlineTarget::Selected => self.selected,
                    QuickOutlineTarget::Root => None,
                };
                match self.workspace.import_outline_with_options(
                    target_parent,
                    &self.quick_outline_text,
                    self.quick_outline_parse_inline,
                ) {
                    Ok(ids) => {
                        if let Some(pid) = target_parent {
                            self.expanded.insert(pid);
                        }
                        if let Some(&first_id) = ids.first() {
                            self.select(first_id);
                        }
                        self.notice = Some(format!("Imported {} root item(s).", ids.len()));
                        self.quick_outline_text.clear();
                        self.mark_dirty();
                        if self.quick_outline_target == QuickOutlineTarget::Inbox {
                            self.set_view(View::Inbox);
                        } else {
                            self.set_view(View::Outline);
                        }
                    }
                    Err(error) => {
                        self.notice = Some(format!("Import failed: {error}"));
                    }
                }
            }
            if ui.button("Clear").clicked() {
                self.quick_outline_text.clear();
            }
        });
    }
}
