use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum View {
    Outline,
    Inbox,
    Actions,
    Projects,
    Goals,
    Starred,
    Review,
    ActionsByContext,
    ActionsByProject,
    DueSoon,
    CompletedRecently,
    ModifiedRecently,
    MissedReminders,
    Trash,
    QuickOutline,
    Export,
    Search,
    NewSaved,
    Saved(ViewId),
    Dashboard(DashboardId),
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
#[serde(rename_all = "lowercase")]
pub(super) enum AppTheme {
    Light,
    #[default]
    Dark,
}

fn default_true() -> bool {
    true
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct DesktopProfile {
    #[serde(default)]
    pub(super) sync_server_url: String,
    #[serde(default)]
    pub(super) sync_username: String,
    #[serde(default)]
    pub(super) selected_saved_view: Option<u64>,
    #[serde(default)]
    pub(super) theme: AppTheme,
    #[serde(default = "default_true")]
    pub(super) show_inspector: bool,
    #[serde(default = "default_true")]
    pub(super) show_views_pane: bool,
    #[serde(default)]
    pub(super) tabs: Vec<TabState>,
    #[serde(default)]
    pub(super) active_tab: usize,
    #[serde(default)]
    pub(super) columns: ColumnPrefs,
    #[serde(default)]
    pub(super) appearance: AppearancePrefs,
    #[serde(default)]
    pub(super) views_prefs: ViewsPrefs,
    #[serde(default)]
    pub(super) recent_files: Vec<PathBuf>,
    #[serde(default)]
    pub(super) bookmarks: [Option<TaskId>; 10],
    #[serde(default = "default_true")]
    pub(super) show_reminder_alerts: bool,
    #[serde(default)]
    pub(super) auto_open_reminders: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(super) struct AppearancePrefs {
    #[serde(default = "default_true")]
    pub(super) importance_urgency: bool,
    #[serde(default = "default_true")]
    pub(super) effort: bool,
    #[serde(default = "default_true")]
    pub(super) contexts: bool,
    #[serde(default = "default_true")]
    pub(super) project: bool,
    #[serde(default = "default_true")]
    pub(super) goals: bool,
    #[serde(default = "default_true")]
    pub(super) dependency: bool,
    #[serde(default = "default_true")]
    pub(super) timing_reminder: bool,
    #[serde(default = "default_true")]
    pub(super) review: bool,
    #[serde(default = "default_true")]
    pub(super) task_format: bool,
    #[serde(default = "default_true")]
    pub(super) task_statistics: bool,
    #[serde(default = "default_true")]
    pub(super) markdown_notes: bool,
}

impl Default for AppearancePrefs {
    fn default() -> Self {
        Self {
            importance_urgency: true,
            effort: true,
            contexts: true,
            project: true,
            goals: true,
            dependency: true,
            timing_reminder: true,
            review: true,
            task_format: true,
            task_statistics: true,
            markdown_notes: true,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(super) struct ViewsPrefs {
    #[serde(default = "default_true")]
    pub(super) show_counters: bool,
    #[serde(default)]
    pub(super) hide_if_zero: bool,
    #[serde(default)]
    pub(super) ignore_folders: bool,
    #[serde(default)]
    pub(super) hidden_views: BTreeSet<String>,
    #[serde(default)]
    pub(super) collapsed_groups: BTreeSet<String>,
}

impl Default for ViewsPrefs {
    fn default() -> Self {
        Self {
            show_counters: true,
            // New profiles follow the reference behaviour: zero counters stay hidden
            // and the rarely used "Recent" group starts collapsed.
            hide_if_zero: true,
            ignore_folders: false,
            hidden_views: BTreeSet::new(),
            collapsed_groups: BTreeSet::from(["recent".to_owned()]),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct TabState {
    pub(super) view: View,
    #[serde(default)]
    pub(super) title: String,
    #[serde(default)]
    pub(super) selected: Option<TaskId>,
    #[serde(default)]
    pub(super) focused_root: Option<TaskId>,
    #[serde(default)]
    pub(super) expanded: BTreeSet<TaskId>,
    #[serde(default)]
    pub(super) action_mode: ActionQueryMode,
    #[serde(default)]
    pub(super) search_text: String,
    #[serde(default)]
    pub(super) nav_history: Vec<TaskId>,
    #[serde(default)]
    pub(super) nav_history_idx: usize,
    #[serde(default)]
    pub(super) show_counter: bool,
    #[serde(default)]
    pub(super) pinned: bool,
    #[serde(default)]
    pub(super) filter: TabFilter,
    #[serde(default)]
    pub(super) multi_selected: BTreeSet<TaskId>,
}

fn default_none_str() -> String {
    "(none)".to_owned()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct TabFilter {
    pub(super) open: bool,
    pub(super) text: String,
    pub(super) contexts: BTreeSet<ContextId>,
    pub(super) only_next: bool,
    pub(super) show_actions: String,
    pub(super) show_hierarchy: bool,
    #[serde(default)]
    pub(super) hierarchy_override: bool,
    pub(super) text_scope: String,
    pub(super) context_op_and: bool,
    pub(super) context_none: bool,
    pub(super) include_closed_contexts: bool,
    pub(super) flags: BTreeSet<FlagId>,
    pub(super) flag_none: bool,
    pub(super) start_from: Option<NaiveDate>,
    pub(super) start_to: Option<NaiveDate>,
    pub(super) hide_undated: bool,
    pub(super) group_by: String,
    #[serde(default)]
    pub(super) group_override: bool,
    pub(super) sort_by: String,
    #[serde(default = "default_none_str")]
    pub(super) secondary_sort_by: String,
    pub(super) hide_completed: bool,
}

impl Default for TabFilter {
    fn default() -> Self {
        Self {
            open: false,
            text: String::new(),
            contexts: BTreeSet::new(),
            only_next: false,
            show_actions: "All".to_owned(),
            show_hierarchy: true,
            hierarchy_override: false,
            text_scope: "Title, Notes".to_owned(),
            context_op_and: false,
            context_none: false,
            include_closed_contexts: true,
            flags: BTreeSet::new(),
            flag_none: false,
            start_from: None,
            start_to: None,
            hide_undated: false,
            group_by: "(none)".to_owned(),
            group_override: false,
            sort_by: "Computed-Score".to_owned(),
            secondary_sort_by: "(none)".to_owned(),
            hide_completed: false,
        }
    }
}

impl TabState {
    pub(super) fn new(view: View) -> Self {
        Self {
            view,
            title: Self::default_title(view).to_owned(),
            selected: None,
            focused_root: None,
            expanded: BTreeSet::new(),
            action_mode: ActionQueryMode::Active,
            search_text: String::new(),
            nav_history: Vec::new(),
            nav_history_idx: 0,
            show_counter: false,
            pinned: false,
            filter: TabFilter::default(),
            multi_selected: BTreeSet::new(),
        }
    }

    pub(super) fn default_title(view: View) -> &'static str {
        match view {
            View::Actions => "To-Do (doing)",
            View::Outline => "Outline (planning)",
            View::Dashboard(_) => "Dashboard",
            _ => "New tab",
        }
    }

    pub(super) fn validate(&mut self, workspace: &Workspace) {
        if matches!(self.view, View::Saved(id) if !workspace.views.contains_key(&id))
            || matches!(self.view, View::Dashboard(id) if !workspace.dashboards.contains_key(&id))
            || self.view == View::NewSaved
        {
            self.view = View::Outline;
        }
        if self.title.trim().is_empty() {
            self.title = Self::default_title(self.view).to_owned();
        }
        let selecting_trash = self.view == View::Trash;
        self.selected = self.selected.filter(|id| {
            workspace
                .tasks
                .get(id)
                .is_some_and(|task| selecting_trash || task.deleted_at.is_none())
        });
        self.focused_root = self.focused_root.filter(|id| {
            workspace
                .tasks
                .get(id)
                .is_some_and(|task| task.deleted_at.is_none())
        });
        self.expanded.retain(|id| {
            workspace
                .tasks
                .get(id)
                .is_some_and(|task| task.deleted_at.is_none())
        });
        self.nav_history.retain(|id| {
            workspace
                .tasks
                .get(id)
                .is_some_and(|task| task.deleted_at.is_none())
        });
        self.nav_history_idx = self
            .nav_history_idx
            .min(self.nav_history.len().saturating_sub(1));
        self.filter
            .contexts
            .retain(|id| workspace.contexts.contains_key(id));
        self.filter
            .flags
            .retain(|id| workspace.flags.contains_key(id));
    }
}
