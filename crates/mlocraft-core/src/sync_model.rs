use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationRecord {
    pub op_id: Uuid,
    pub device_id: Uuid,
    pub timestamp: NaiveDateTime,
    pub lamport_clock: u64,
    pub command: WorkspaceCommand,
}

/// The parts of a saved view that its filter cannot carry to another device.
///
/// Context and flag IDs differ between devices, so a synced filter leaves them out
/// and they travel here as UUIDs. Operations recorded before this existed have no
/// details, and their filters hold the IDs of the device that recorded them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewDetails {
    #[serde(default)]
    pub contexts: BTreeSet<Uuid>,
    #[serde(default)]
    pub flag: Option<Uuid>,
    #[serde(default)]
    pub flags: BTreeSet<Uuid>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub order: i32,
    #[serde(default)]
    pub hotkey: Option<String>,
}

/// What a synced dashboard, automation or formatting rule refers to: the UUIDs by the
/// IDs of the device that recorded the operation. IDs differ between devices.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityLinks {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub contexts: BTreeMap<ContextId, Uuid>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub flags: BTreeMap<FlagId, Uuid>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub views: BTreeMap<ViewId, Uuid>,
}

/// A pulled operation that could not be applied to this workspace.
#[derive(Debug)]
pub struct SkippedOperation {
    pub op_id: Uuid,
    pub error: CoreError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncState {
    #[serde(default)]
    pub device_id: Uuid,
    #[serde(default)]
    pub server_cursor: u64,
    #[serde(default)]
    pub lamport_clock: u64,
    #[serde(default)]
    pub pending_operations: Vec<OperationRecord>,
    #[serde(default)]
    pub applied_operation_ids: BTreeSet<Uuid>,
}

impl Default for SyncState {
    fn default() -> Self {
        Self {
            device_id: Uuid::nil(),
            server_cursor: 0,
            lamport_clock: 0,
            pending_operations: Vec::new(),
            applied_operation_ids: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkspaceCommand {
    EnsureInbox {
        task_uuid: Uuid,
    },
    CreateTask {
        task_uuid: Uuid,
        parent_uuid: Option<Uuid>,
        kind: TaskKind,
        title: String,
        initial_dates: Option<TaskDates>,
        contexts: Vec<Uuid>,
        flag_uuid: Option<Uuid>,
    },
    SetTaskTitle {
        task_uuid: Uuid,
        title: String,
    },
    SetTaskNotes {
        task_uuid: Uuid,
        notes: String,
    },
    SetTaskKind {
        task_uuid: Uuid,
        kind: TaskKind,
    },
    SetTaskStatus {
        task_uuid: Uuid,
        status: TaskStatus,
        resolution_date: Option<NaiveDate>,
    },
    CompleteTask {
        task_uuid: Uuid,
        resolution_date: NaiveDate,
    },
    ReopenTask {
        task_uuid: Uuid,
    },
    SetTaskDates {
        task_uuid: Uuid,
        dates: TaskDates,
    },
    MoveTask {
        task_uuid: Uuid,
        new_parent_uuid: Option<Uuid>,
        target_index: Option<usize>,
    },
    TrashTask {
        task_uuid: Uuid,
        date: NaiveDate,
    },
    RestoreTask {
        task_uuid: Uuid,
    },
    DeleteTask {
        task_uuid: Uuid,
    },
    SetTaskStarred {
        task_uuid: Uuid,
        starred: bool,
    },
    SetTaskFlag {
        task_uuid: Uuid,
        flag_uuid: Option<Uuid>,
    },
    SetTaskImportance {
        task_uuid: Uuid,
        importance: u8,
    },
    SetTaskUrgency {
        task_uuid: Uuid,
        urgency: u8,
    },
    SetTaskEffort {
        task_uuid: Uuid,
        effort_points: Option<u32>,
    },
    SetTaskRecurrence {
        task_uuid: Uuid,
        recurrence: Option<Recurrence>,
    },
    SetTaskProjectMode {
        task_uuid: Uuid,
        project_mode: ProjectMode,
    },
    SetTaskDependencyRule {
        task_uuid: Uuid,
        rule: DependencyRule,
    },
    SetTaskDependencies {
        task_uuid: Uuid,
        dependency_uuids: Vec<Uuid>,
    },
    SetTaskContexts {
        task_uuid: Uuid,
        context_uuids: Vec<Uuid>,
    },
    SetTaskGoal {
        task_uuid: Uuid,
        goal: GoalKind,
    },
    SetTaskReview {
        task_uuid: Uuid,
        review_date: Option<NaiveDate>,
        review_interval_days: Option<u32>,
    },
    SetTaskReminder {
        task_uuid: Uuid,
        reminder_at: Option<NaiveDateTime>,
    },
    DismissTaskReminder {
        task_uuid: Uuid,
    },
    SetTaskTextTags {
        task_uuid: Uuid,
        text_tags: Vec<String>,
    },
    SetTaskTimeRequired {
        task_uuid: Uuid,
        minutes: Option<u32>,
    },
    SetTaskHiddenInActions {
        task_uuid: Uuid,
        hidden: bool,
    },
    SetTaskDoNotArchive {
        task_uuid: Uuid,
        do_not_archive: bool,
    },
    CreateContext {
        context_uuid: Uuid,
        name: String,
        notes: String,
        always_closed: bool,
        schedule_hours: String,
    },
    UpdateContext {
        context_uuid: Uuid,
        name: Option<String>,
        notes: Option<String>,
        always_closed: Option<bool>,
        schedule_hours: Option<String>,
    },
    SetContextInclusions {
        context_uuid: Uuid,
        included_context_uuids: Vec<Uuid>,
    },
    SetContextPlace {
        context_uuid: Uuid,
        place: Option<Place>,
    },
    DeleteContext {
        context_uuid: Uuid,
    },
    CreateFlag {
        flag_uuid: Uuid,
        name: String,
        color: FlagColor,
        hide_in_selector: bool,
    },
    UpdateFlag {
        flag_uuid: Uuid,
        name: Option<String>,
        color: Option<FlagColor>,
        hide_in_selector: Option<bool>,
    },
    DeleteFlag {
        flag_uuid: Uuid,
    },
    CreateSavedView {
        view_uuid: Uuid,
        name: String,
        filter: ViewFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        details: Option<ViewDetails>,
    },
    UpdateSavedView {
        view_uuid: Uuid,
        name: Option<String>,
        filter: Option<ViewFilter>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        details: Option<ViewDetails>,
    },
    DeleteSavedView {
        view_uuid: Uuid,
    },
    CreateDashboard {
        dashboard: Dashboard,
        links: EntityLinks,
    },
    UpdateDashboard {
        dashboard: Dashboard,
        links: EntityLinks,
    },
    DeleteDashboard {
        dashboard_uuid: Uuid,
    },
    CreateAutomation {
        rule: AutomationRule,
        links: EntityLinks,
    },
    UpdateAutomation {
        rule: AutomationRule,
        links: EntityLinks,
    },
    CreateFormattingRule {
        rule: FormattingRule,
        links: EntityLinks,
    },
    UpdateFormattingRule {
        rule: FormattingRule,
        links: EntityLinks,
    },
    DeleteFormattingRule {
        rule_uuid: Uuid,
    },
    /// Formatting rules apply in order.
    SetFormattingRuleOrder {
        rule_uuids: Vec<Uuid>,
    },
    DeleteAutomation {
        rule_uuid: Uuid,
    },
}
