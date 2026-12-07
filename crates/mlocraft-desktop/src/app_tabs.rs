use super::*;

impl DesktopApp {
    pub(super) fn set_view(&mut self, view: View) {
        self.selected_view_group = None;
        self.editing_task = None;
        if self.view != view {
            self.view = view;
            if let View::Saved(id) = view {
                self.load_saved_draft(id);
                if self
                    .workspace
                    .views
                    .get(&id)
                    .is_some_and(|v| v.filter.hierarchy == ViewHierarchy::Tree)
                {
                    let today = Local::now().date_naive();
                    if let Ok(tree) = self.workspace.query_saved_view_tree(id, today) {
                        expand_filtered_tree_ancestors(&mut self.expanded, &tree, &self.workspace);
                    }
                }
            }
            self.profile_dirty = true;
        }
    }

    pub(super) fn commit_inline_edit(&mut self) {
        let Some(id) = self.editing_task.take() else {
            return;
        };
        let new_title = self.inline_title_draft.trim().to_owned();
        if !new_title.is_empty() {
            let changed = self
                .workspace
                .tasks
                .get(&id)
                .is_some_and(|t| t.title != new_title);
            if changed && self.workspace.set_title(id, new_title.clone()).is_ok() {
                if self.selected == Some(id) {
                    self.title_draft = new_title;
                }
                self.mark_dirty();
            }
        }
    }

    pub(super) fn capture_active_tab(&mut self) {
        self.tabs[self.active_tab] = TabState {
            view: self.view,
            title: self.tabs[self.active_tab].title.clone(),
            selected: self.selected,
            focused_root: self.focused_root,
            expanded: self.expanded.clone(),
            action_mode: self.action_mode,
            search_text: self.search_text.clone(),
            nav_history: self.nav_history.clone(),
            nav_history_idx: self.nav_history_idx,
            show_counter: self.tabs[self.active_tab].show_counter,
            pinned: self.tabs[self.active_tab].pinned,
            filter: self.capture_tab_filter(),
            multi_selected: self.multi_selected.clone(),
        };
    }

    pub(super) fn capture_tab_filter(&self) -> TabFilter {
        TabFilter {
            open: self.sidebar_filter_open,
            text: self.quick_filter_text.clone(),
            contexts: self.sidebar_filter_contexts.clone(),
            only_next: self.sidebar_filter_only_next,
            show_actions: self.sidebar_filter_show_actions.clone(),
            show_hierarchy: self.sidebar_filter_show_hierarchy,
            hierarchy_override: self.sidebar_filter_hierarchy_override,
            text_scope: self.sidebar_filter_text_scope.clone(),
            context_op_and: self.sidebar_filter_context_op_and,
            context_none: self.sidebar_filter_context_none,
            include_closed_contexts: self.sidebar_filter_include_closed_contexts,
            flags: self.sidebar_filter_flags.clone(),
            flag_none: self.sidebar_filter_flag_none,
            start_from: self.sidebar_filter_start_from,
            start_to: self.sidebar_filter_start_to,
            hide_undated: self.sidebar_filter_hide_undated,
            group_by: self.sidebar_filter_group_by.clone(),
            group_override: self.sidebar_filter_group_override,
            sort_by: self.sidebar_filter_sort_by.clone(),
            secondary_sort_by: self.sidebar_filter_secondary_sort_by.clone(),
            hide_completed: self.hide_completed,
        }
    }

    pub(super) fn apply_tab_filter(&mut self, filter: &TabFilter) {
        self.sidebar_filter_open = filter.open;
        self.quick_filter_text = filter.text.clone();
        self.sidebar_filter_contexts = filter.contexts.clone();
        self.sidebar_filter_only_next = filter.only_next;
        self.sidebar_filter_show_actions = filter.show_actions.clone();
        self.sidebar_filter_show_hierarchy = filter.show_hierarchy;
        self.sidebar_filter_hierarchy_override = filter.hierarchy_override;
        self.sidebar_filter_text_scope = filter.text_scope.clone();
        self.sidebar_filter_context_op_and = filter.context_op_and;
        self.sidebar_filter_context_none = filter.context_none;
        self.sidebar_filter_include_closed_contexts = filter.include_closed_contexts;
        self.sidebar_filter_flags = filter.flags.clone();
        self.sidebar_filter_flag_none = filter.flag_none;
        self.sidebar_filter_start_from = filter.start_from;
        self.sidebar_filter_start_to = filter.start_to;
        self.sidebar_filter_hide_undated = filter.hide_undated;
        self.sidebar_filter_group_by = filter.group_by.clone();
        self.sidebar_filter_group_override = filter.group_override;
        self.sidebar_filter_sort_by = filter.sort_by.clone();
        self.sidebar_filter_secondary_sort_by = filter.secondary_sort_by.clone();
        self.hide_completed = filter.hide_completed;
    }

    pub(super) fn activate_tab(&mut self, index: usize) {
        self.tabs[index].validate(&self.workspace);
        let state = self.tabs[index].clone();
        self.active_tab = index;
        self.view = state.view;
        self.focused_root = state.focused_root;
        self.expanded = state.expanded;
        self.action_mode = state.action_mode;
        self.search_text = state.search_text;
        self.apply_tab_filter(&state.filter);
        self.nav_history = state.nav_history;
        self.nav_history_idx = state.nav_history_idx;
        self.selected = None;
        self.multi_selected = state.multi_selected.clone();
        if let Some(id) = state.selected {
            self.select_internal(id);
        }
        if let View::Saved(id) = self.view {
            self.load_saved_draft(id);
            if self.expanded.is_empty()
                && self
                    .workspace
                    .views
                    .get(&id)
                    .is_some_and(|v| v.filter.hierarchy == ViewHierarchy::Tree)
            {
                let today = Local::now().date_naive();
                if let Ok(tree) = self.workspace.query_saved_view_tree(id, today) {
                    expand_filtered_tree_ancestors(&mut self.expanded, &tree, &self.workspace);
                }
            }
        }
        self.profile_dirty = true;
    }

    pub(super) fn switch_tab(&mut self, index: usize) {
        if index != self.active_tab && index < self.tabs.len() {
            self.capture_active_tab();
            self.activate_tab(index);
        }
    }

    pub(super) fn new_tab(&mut self) {
        self.capture_active_tab();
        let mut tab = TabState::new(View::Outline);
        tab.title = "New tab".into();
        expand_root_branches(&mut tab, &self.workspace);
        self.tabs.push(tab);
        self.activate_tab(self.tabs.len() - 1);
    }

    pub(super) fn close_tab(&mut self, index: usize) {
        if self.tabs.len() == 1 || index >= self.tabs.len() || self.tabs[index].pinned {
            return;
        }
        self.capture_active_tab();
        self.tabs.remove(index);
        if index == self.active_tab {
            self.activate_tab(index.saturating_sub(1));
        } else if index < self.active_tab {
            self.active_tab -= 1;
            self.profile_dirty = true;
        } else {
            self.profile_dirty = true;
        }
    }

    pub(super) fn set_tab_pinned(&mut self, index: usize, pinned: bool) {
        if index >= self.tabs.len() || self.tabs[index].pinned == pinned {
            return;
        }
        self.capture_active_tab();
        let mut tab = self.tabs.remove(index);
        tab.pinned = pinned;
        let destination = self.tabs.iter().take_while(|tab| tab.pinned).count();
        self.tabs.insert(destination, tab);
        self.active_tab = if self.active_tab == index {
            destination
        } else {
            let after_removal = if self.active_tab > index {
                self.active_tab - 1
            } else {
                self.active_tab
            };
            if after_removal >= destination {
                after_removal + 1
            } else {
                after_removal
            }
        };
        self.profile_dirty = true;
    }

    pub(super) fn load_saved_draft(&mut self, id: ViewId) {
        let Some(view) = self.workspace.views.get(&id) else {
            return;
        };
        self.saved_name = view.name.clone();
        self.saved_text = view.filter.text.clone().unwrap_or_default();
        self.saved_text_scope = view.filter.text_scope;
        self.saved_sort_by = view.filter.sort_by;
        self.saved_secondary_sort_by = view.filter.secondary_sort_by;
        self.saved_group_by = view.filter.group_by;
        self.saved_group_name = view.group.clone().unwrap_or_default();
        self.saved_order = view.order;
        self.saved_hotkey = view.hotkey.clone().unwrap_or_default();
        self.saved_due_from = view
            .filter
            .due_from
            .map_or_else(String::new, |date| date.to_string());
        self.saved_due_to = view
            .filter
            .due_to
            .map_or_else(String::new, |date| date.to_string());
        self.saved_start_from = view
            .filter
            .start_from
            .map_or_else(String::new, |date| date.to_string());
        self.saved_start_to = view
            .filter
            .start_to
            .map_or_else(String::new, |date| date.to_string());
        self.saved_hide_undated = view.filter.hide_undated;
        self.saved_contexts = view.filter.contexts.clone();
        self.saved_context_mode = view.filter.context_mode;
        self.saved_context_none = view.filter.context_none;
        self.saved_include_closed_contexts = view.filter.include_closed_contexts;
        self.saved_flags = view.filter.flags.clone();
        if let Some(flag) = view.filter.flag {
            self.saved_flags.insert(flag);
        }
        self.saved_flag_none = view.filter.flag_none;
        self.saved_action_mode = view.filter.action_mode.or(view
            .filter
            .only_next_actions
            .then_some(ActionQueryMode::Next));
        self.saved_statuses = view.filter.statuses.clone();
        self.saved_goal = view.filter.goal;
        self.saved_starred = view.filter.starred;
        self.saved_include_projects = view.filter.include_projects;
        self.saved_include_folders = view.filter.include_folders;
        self.saved_hierarchy = view.filter.hierarchy;
    }

    pub(super) fn new_saved_draft(&mut self) {
        self.saved_name = "New view".into();
        self.saved_text.clear();
        self.saved_text_scope = TextScope::TitleAndNotes;
        self.saved_sort_by = ViewSort::Default;
        self.saved_secondary_sort_by = None;
        self.saved_group_by = ViewGroup::None;
        self.saved_group_name.clear();
        self.saved_order = 0;
        self.saved_hotkey.clear();
        self.saved_due_from.clear();
        self.saved_due_to.clear();
        self.saved_start_from.clear();
        self.saved_start_to.clear();
        self.saved_hide_undated = false;
        self.saved_contexts.clear();
        self.saved_context_mode = ContextFilterMode::All;
        self.saved_context_none = false;
        self.saved_include_closed_contexts = true;
        self.saved_flags.clear();
        self.saved_flag_none = false;
        self.saved_action_mode = None;
        self.saved_statuses = None;
        self.saved_goal = None;
        self.saved_starred = None;
        self.saved_include_projects = false;
        self.saved_include_folders = false;
        self.saved_hierarchy = ViewHierarchy::Flat;
        self.set_view(View::NewSaved);
    }

    pub(super) fn draft_filter(&self) -> Result<ViewFilter, &'static str> {
        let due_from = parse_optional_date(&self.saved_due_from).map_err(|_| "Due from")?;
        let due_to = parse_optional_date(&self.saved_due_to).map_err(|_| "Due to")?;
        let start_from = parse_optional_date(&self.saved_start_from).map_err(|_| "Start from")?;
        let start_to = parse_optional_date(&self.saved_start_to).map_err(|_| "Start to")?;
        if due_from.zip(due_to).is_some_and(|(from, to)| from > to) {
            return Err("Date range");
        }
        if start_from.zip(start_to).is_some_and(|(from, to)| from > to) {
            return Err("Start date range");
        }
        let text = self.saved_text.trim();
        let text = if text.is_empty() {
            None
        } else {
            Some(text.to_owned())
        };
        Ok(ViewFilter {
            statuses: self.saved_statuses.clone(),
            contexts: self.saved_contexts.clone(),
            context_mode: self.saved_context_mode,
            context_none: self.saved_context_none,
            include_closed_contexts: self.saved_include_closed_contexts,
            due_from,
            due_to,
            start_from,
            start_to,
            hide_undated: self.saved_hide_undated,
            text,
            text_scope: self.saved_text_scope,
            sort_by: self.saved_sort_by,
            secondary_sort_by: self.saved_secondary_sort_by,
            group_by: self.saved_group_by,
            only_next_actions: false,
            action_mode: self.saved_action_mode,
            include_projects: self.saved_include_projects,
            include_folders: self.saved_include_folders,
            goal: self.saved_goal,
            starred: self.saved_starred,
            flag: None,
            flags: self.saved_flags.clone(),
            flag_none: self.saved_flag_none,
            hierarchy: self.saved_hierarchy,
        })
    }

    pub(super) fn save_view(&mut self) {
        let filter = match self.draft_filter() {
            Ok(filter) => filter,
            Err(field) => {
                self.notice = Some(format!("Invalid value in {field}."));
                return;
            }
        };
        let group = if self.saved_group_name.trim().is_empty() {
            None
        } else {
            Some(self.saved_group_name.trim().to_owned())
        };
        let hotkey = if self.saved_hotkey.trim().is_empty() {
            None
        } else {
            Some(self.saved_hotkey.trim().to_owned())
        };
        match self.view {
            View::NewSaved => match self.workspace.create_saved_view_full(
                &self.saved_name,
                filter,
                group,
                self.saved_order,
                hotkey,
            ) {
                Ok(id) => {
                    self.sidebar_filter_group_by = "(none)".to_owned();
                    self.sidebar_filter_group_override = false;
                    self.sidebar_filter_show_hierarchy = true;
                    self.sidebar_filter_hierarchy_override = false;
                    self.set_view(View::Saved(id));
                    self.mark_dirty();
                }
                Err(error) => self.notice = Some(format!("Could not save view: {error}")),
            },
            View::Saved(id) => match self.workspace.update_saved_view_full(
                id,
                &self.saved_name,
                filter,
                group,
                self.saved_order,
                hotkey,
            ) {
                Ok(()) => {
                    self.sidebar_filter_hierarchy_override = false;
                    self.sidebar_filter_group_override = false;
                    if self
                        .workspace
                        .views
                        .get(&id)
                        .is_some_and(|v| v.filter.hierarchy == ViewHierarchy::Tree)
                    {
                        let today = Local::now().date_naive();
                        if let Ok(tree) = self.workspace.query_saved_view_tree(id, today) {
                            expand_filtered_tree_ancestors(
                                &mut self.expanded,
                                &tree,
                                &self.workspace,
                            );
                        }
                    }
                    self.notice = Some("View updated.".into());
                    self.mark_dirty();
                }
                Err(error) => self.notice = Some(format!("Could not update view: {error}")),
            },
            _ => {}
        }
    }

    pub(super) fn duplicate_view(&mut self, id: ViewId) {
        match self.workspace.duplicate_saved_view(id) {
            Ok(new_id) => {
                self.set_view(View::Saved(new_id));
                self.load_saved_draft(new_id);
                self.notice = Some("View duplicated.".into());
                self.mark_dirty();
            }
            Err(error) => self.notice = Some(format!("Could not duplicate view: {error}")),
        }
    }
}
