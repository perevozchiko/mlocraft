use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationRecord {
    pub op_id: Uuid,
    pub device_id: Uuid,
    pub timestamp: NaiveDateTime,
    pub lamport_clock: u64,
    pub command: WorkspaceCommand,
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
    },
    UpdateSavedView {
        view_uuid: Uuid,
        name: Option<String>,
        filter: Option<ViewFilter>,
    },
    DeleteSavedView {
        view_uuid: Uuid,
    },
    CreateDashboard {
        dashboard_uuid: Uuid,
        name: String,
        panes: Vec<DashboardPane>,
    },
    UpdateDashboard {
        dashboard_uuid: Uuid,
        name: Option<String>,
        panes: Option<Vec<DashboardPane>>,
    },
    DeleteDashboard {
        dashboard_uuid: Uuid,
    },
    CreateAutomation {
        rule_uuid: Uuid,
        name: String,
        event: AutomationEvent,
        conditions: Vec<AutomationCondition>,
        actions: Vec<AutomationAction>,
    },
    UpdateAutomation {
        rule_uuid: Uuid,
        name: Option<String>,
        enabled: Option<bool>,
    },
    DeleteAutomation {
        rule_uuid: Uuid,
    },
}
