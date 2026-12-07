use super::*;

/// All populated fields are combined with AND. Multiple selected contexts
/// require every context to be present on the task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewFilter {
    pub statuses: Option<BTreeSet<TaskStatus>>,
    pub contexts: BTreeSet<ContextId>,
    #[serde(default)]
    pub context_mode: ContextFilterMode,
    #[serde(default)]
    pub context_none: bool,
    pub due_from: Option<NaiveDate>,
    pub due_to: Option<NaiveDate>,
    #[serde(default)]
    pub start_from: Option<NaiveDate>,
    #[serde(default)]
    pub start_to: Option<NaiveDate>,
    #[serde(default, alias = "hide_undated_start")]
    pub hide_undated: bool,
    pub text: Option<String>,
    #[serde(default)]
    pub text_scope: TextScope,
    #[serde(default)]
    pub sort_by: ViewSort,
    #[serde(default)]
    pub group_by: ViewGroup,
    pub only_next_actions: bool,
    #[serde(default)]
    pub action_mode: Option<ActionQueryMode>,
    pub include_projects: bool,
    #[serde(default)]
    pub include_folders: bool,
    #[serde(default)]
    pub goal: Option<GoalKind>,
    #[serde(default)]
    pub starred: Option<bool>,
    #[serde(default)]
    pub flag: Option<FlagId>,
    #[serde(default)]
    pub flags: BTreeSet<FlagId>,
    #[serde(default)]
    pub flag_none: bool,
    #[serde(default)]
    pub hierarchy: ViewHierarchy,
    #[serde(default)]
    pub include_closed_contexts: bool,
    #[serde(default)]
    pub secondary_sort_by: Option<ViewSort>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedView {
    pub id: ViewId,
    #[serde(default)]
    pub uuid: Uuid,
    pub name: String,
    pub filter: ViewFilter,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub hotkey: Option<String>,
}

/// Portable representation of a saved view definition for export/import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedViewExport {
    pub name: String,
    pub filter: ViewFilter,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub hotkey: Option<String>,
}

/// Container package for exporting multiple view definitions to JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedViewsExportPackage {
    pub format: String,
    pub exported_at: String,
    pub views: Vec<SavedViewExport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReportFormat {
    #[default]
    Html,
    Markdown,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "type", content = "target")]
pub enum ReportScope {
    #[default]
    FullWorkspace,
    Branch(TaskId),
    ExplicitTasks(Vec<TaskId>),
}

fn default_report_title() -> String {
    "MLoCraft Tasks Report".to_string()
}

/// Options configuring printed and exported reports (HTML, Markdown, Plain Text).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportOptions {
    #[serde(default = "default_report_title")]
    pub title: String,
    #[serde(default)]
    pub scope: ReportScope,
    #[serde(default)]
    pub format: ReportFormat,
    #[serde(default = "default_true")]
    pub include_notes: bool,
    #[serde(default = "default_true")]
    pub include_contexts: bool,
    #[serde(default = "default_true")]
    pub include_flags: bool,
    #[serde(default = "default_true")]
    pub include_dates: bool,
    #[serde(default = "default_true")]
    pub include_status: bool,
    #[serde(default = "default_true")]
    pub include_effort: bool,
    #[serde(default)]
    pub include_priority: bool,
    #[serde(default)]
    pub hide_private: bool,
    #[serde(default = "default_true")]
    pub show_hierarchy: bool,
}

impl Default for ReportOptions {
    fn default() -> Self {
        Self {
            title: default_report_title(),
            scope: ReportScope::FullWorkspace,
            format: ReportFormat::Html,
            include_notes: true,
            include_contexts: true,
            include_flags: true,
            include_dates: true,
            include_status: true,
            include_effort: true,
            include_priority: false,
            hide_private: false,
            show_hierarchy: true,
        }
    }
}

/// An item formatted for reporting with its hierarchical depth.
#[derive(Debug, Clone)]
pub struct ReportItem<'a> {
    pub task: &'a Task,
    pub depth: usize,
}
