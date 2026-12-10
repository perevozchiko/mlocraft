use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadSource {
    Primary,
    Backup,
}

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("task {0:?} does not exist")]
    TaskNotFound(TaskId),
    #[error("context {0:?} does not exist")]
    ContextNotFound(ContextId),
    #[error("view {0:?} does not exist")]
    ViewNotFound(ViewId),
    #[error("flag {0:?} does not exist")]
    FlagNotFound(FlagId),
    #[error("dashboard {0:?} does not exist")]
    DashboardNotFound(DashboardId),
    #[error("automation rule {0:?} does not exist")]
    AutomationNotFound(AutomationRuleId),
    #[error("formatting rule {0:?} does not exist")]
    FormattingRuleNotFound(FormattingRuleId),
    #[error("task with UUID {0} does not exist")]
    TaskUuidNotFound(Uuid),
    #[error("context with UUID {0} does not exist")]
    ContextUuidNotFound(Uuid),
    #[error("flag with UUID {0} does not exist")]
    FlagUuidNotFound(Uuid),
    #[error("view with UUID {0} does not exist")]
    ViewUuidNotFound(Uuid),
    #[error("dashboard with UUID {0} does not exist")]
    DashboardUuidNotFound(Uuid),
    #[error("automation rule with UUID {0} does not exist")]
    AutomationUuidNotFound(Uuid),
    #[error("formatting rule with UUID {0} does not exist")]
    FormattingRuleUuidNotFound(Uuid),
    #[error("a place needs a latitude, a longitude and a radius of up to 100 km")]
    InvalidPlace,
    #[error("the parent must be a project or folder")]
    ParentMustBeProject,
    #[error(
        "moving a project or folder below itself or one of its descendants would create a cycle"
    )]
    HierarchyCycle,
    #[error("adding this dependency would create a cycle")]
    DependencyCycle,
    #[error("a task cannot depend on itself")]
    SelfDependency,
    #[error("adding this context inclusion would create a cycle")]
    ContextCycle,
    #[error("a context cannot include itself")]
    SelfContextInclusion,
    #[error("the title or name cannot be empty")]
    EmptyName,
    #[error("start date cannot be after due date")]
    InvalidDates,
    #[error("cannot promote a root task")]
    CannotPromoteRoot,
    #[error("cannot demote the first sibling")]
    NoPrecedingSibling,
    #[error("the Inbox folder cannot be deleted, moved, or converted")]
    InboxProtected,
    #[error("folders cannot be completed")]
    CannotCompleteFolder,
    #[error("task does not have the requested anchor date")]
    MissingAnchorDate,
    #[error("invalid recurrence: {0}")]
    InvalidRecurrence(&'static str),
    #[error("importance and urgency must be at most 100; effort at most one million points")]
    InvalidScoring,
    #[error("progress can only be calculated for a project")]
    NotProject,
    #[error("recurring completion requires a date; use complete_task_at")]
    RecurrenceNeedsDate,
    #[error("recurrence date exceeds the supported calendar range")]
    RecurrenceExhausted,
    #[error("unsupported workspace file format or version")]
    UnsupportedVersion,
    #[error("invalid workspace data: {0}")]
    CorruptData(String),
    #[error(
        "new snapshot was installed but directory sync failed; backup is still available: {0}"
    )]
    DurabilityUncertain(io::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}
