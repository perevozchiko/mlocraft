//! C ABI for the serial Swift workspace store. Caller frees strings with `mlocraft_string_free`.
use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use mlocraft_core::{
    ActionBlocker, ActionQueryMode, AnchorDateType, ArchiveOptions, ArchiveScope, AutomationRule,
    ContextId, Dashboard, DashboardId, DashboardPane, DependencyMode, DependencyRule, DropPosition,
    FlagId, FormattingRule, GoalKind, InvalidDatePolicy, OperationRecord, Place, ProjectMode,
    Recurrence, RecurrenceEnd, RecurrenceRule, RecurrenceTrigger, SubtaskResetMode, TaskDates,
    TaskId, TaskKind, TaskTextStyle, UndoHistory, Uuid, ViewFilter, ViewGroup, ViewId, WeekdaySet,
    Workspace, FILE_VERSION,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    ffi::{c_char, CStr, CString},
    path::PathBuf,
};

pub struct Handle {
    path: PathBuf,
    workspace: Workspace,
    history: UndoHistory,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct RecurrenceDTO {
    pub frequency: String,
    pub every: u32,
    #[serde(default = "default_none_str")]
    pub end_type: String,
    pub end_occurrences: Option<u32>,
    pub end_date: Option<NaiveDate>,
    #[serde(default)]
    pub subtask_reset_mode: Option<String>,
    #[serde(default)]
    pub trigger: Option<String>,
    #[serde(default)]
    pub create_completed_copy: Option<bool>,
    /// Days of a weekly rule: ISO numbers from 1 (Monday) to 7 (Sunday). Left out if none.
    #[serde(default, skip_serializing_if = "WeekdaySet::is_empty")]
    pub weekdays: WeekdaySet,
}

fn default_none_str() -> String {
    "none".to_string()
}

fn recurrence_to_dto(rec: &Recurrence) -> RecurrenceDTO {
    let (frequency, every) = match rec.rule {
        RecurrenceRule::Daily { every } => ("daily".to_string(), every),
        RecurrenceRule::Weekly { every, .. } => ("weekly".to_string(), every),
        RecurrenceRule::Monthly { every, .. } => ("monthly".to_string(), every),
        RecurrenceRule::Yearly { every, .. } => ("yearly".to_string(), every),
        RecurrenceRule::AfterCompletionDays { days } => ("after_completion".to_string(), days),
    };
    let (end_type, end_occurrences, end_date) = match rec.end {
        RecurrenceEnd::None => ("none".to_string(), None, None),
        RecurrenceEnd::Occurrences(count) => ("occurrences".to_string(), Some(count), None),
        RecurrenceEnd::UntilDate(d) => ("until_date".to_string(), None, Some(d)),
    };
    let subtask_reset_mode = match rec.subtask_reset_mode {
        SubtaskResetMode::None => None,
        SubtaskResetMode::ResetAll => Some("reset_all".to_string()),
        SubtaskResetMode::ResetIfAllCompleted => Some("reset_if_all_completed".to_string()),
    };
    let trigger = match rec.trigger {
        RecurrenceTrigger::OnParentCompletion => None,
        RecurrenceTrigger::OnAnySubtaskCompleted => Some("on_any_subtask_completed".to_string()),
        RecurrenceTrigger::OnAllSubtasksCompleted => Some("on_all_subtasks_completed".to_string()),
    };
    RecurrenceDTO {
        frequency,
        every,
        end_type,
        end_occurrences,
        end_date,
        subtask_reset_mode,
        trigger,
        create_completed_copy: if rec.create_completed_copy {
            Some(true)
        } else {
            None
        },
        weekdays: match rec.rule {
            RecurrenceRule::Weekly { days, .. } => days,
            _ => WeekdaySet::default(),
        },
    }
}

fn dto_to_recurrence(
    dto: &RecurrenceDTO,
) -> (
    RecurrenceRule,
    RecurrenceEnd,
    SubtaskResetMode,
    RecurrenceTrigger,
    bool,
) {
    let every = dto.every.max(1);
    let rule = match dto.frequency.as_str() {
        "weekly" => RecurrenceRule::Weekly {
            every,
            days: dto.weekdays,
        },
        "monthly" => RecurrenceRule::Monthly {
            every,
            policy: InvalidDatePolicy::ClampToLastDay,
        },
        "yearly" => RecurrenceRule::Yearly {
            every,
            policy: InvalidDatePolicy::ClampToLastDay,
        },
        "after_completion" => RecurrenceRule::AfterCompletionDays { days: every },
        _ => RecurrenceRule::Daily { every },
    };
    let end = match dto.end_type.as_str() {
        "occurrences" => RecurrenceEnd::Occurrences(dto.end_occurrences.unwrap_or(1).max(1)),
        "until_date" => match dto.end_date {
            Some(d) => RecurrenceEnd::UntilDate(d),
            None => RecurrenceEnd::None,
        },
        _ => RecurrenceEnd::None,
    };
    let reset_mode = match dto.subtask_reset_mode.as_deref() {
        Some("reset_all") => SubtaskResetMode::ResetAll,
        Some("reset_if_all_completed") => SubtaskResetMode::ResetIfAllCompleted,
        _ => SubtaskResetMode::None,
    };
    let trigger = match dto.trigger.as_deref() {
        Some("on_any_subtask_completed") => RecurrenceTrigger::OnAnySubtaskCompleted,
        Some("on_all_subtasks_completed") => RecurrenceTrigger::OnAllSubtasksCompleted,
        _ => RecurrenceTrigger::OnParentCompletion,
    };
    let create_completed_copy = dto.create_completed_copy.unwrap_or(false);
    (rule, end, reset_mode, trigger, create_completed_copy)
}

#[derive(Serialize)]
struct TaskDTO<'a> {
    id: TaskId,
    title: &'a str,
    notes: &'a str,
    parent: Option<TaskId>,
    children: &'a [TaskId],
    kind: TaskKind,
    status: mlocraft_core::TaskStatus,
    start: Option<NaiveDate>,
    due: Option<NaiveDate>,
    start_time: Option<NaiveTime>,
    due_time: Option<NaiveTime>,
    inherit_dates: bool,
    /// The text style of the formatting rules that match the task.
    #[serde(skip_serializing_if = "TaskTextStyle::is_empty")]
    style: TaskTextStyle,
    contexts: &'a BTreeSet<ContextId>,
    flag: Option<FlagId>,
    starred: bool,
    deleted: bool,
    importance: u8,
    urgency: u8,
    reminder_at: Option<NaiveDateTime>,
    created_at: Option<NaiveDateTime>,
    modified_at: Option<NaiveDateTime>,
    progress: Option<f64>,
    recurrence: Option<RecurrenceDTO>,
    dependencies: Vec<TaskId>,
    dependency_mode: &'static str,
    dependency_delay_days: u32,
    project_mode: &'static str,
    effort_points: Option<u32>,
    goal: GoalKind,
    hide_in_actions: bool,
    text_tags: &'a [String],
    time_required_minutes: Option<u32>,
    review_date: Option<NaiveDate>,
    review_interval_days: Option<u32>,
    action_blockers: Vec<&'static str>,
}
#[derive(Serialize)]
struct ViewDTO<'a> {
    id: u64,
    name: &'a str,
    task_ids: Vec<TaskId>,
    group: Option<&'a str>,
    order: i32,
    only_next_actions: bool,
    filter: &'a ViewFilter,
    /// The view's tasks by group, or empty for a view without grouping.
    groups: Vec<ViewGroupDTO>,
}
#[derive(Serialize)]
struct ViewGroupDTO {
    /// None is the group of the tasks that have no value to group by.
    title: Option<String>,
    task_ids: Vec<TaskId>,
}
#[derive(Serialize)]
struct ContextDTO<'a> {
    id: ContextId,
    name: &'a str,
    place: Option<PlaceDTO>,
}
#[derive(Serialize)]
struct PlaceDTO {
    latitude: f64,
    longitude: f64,
    radius: u32,
}
#[derive(Serialize)]
struct FlagDTO<'a> {
    id: FlagId,
    name: &'a str,
    color: mlocraft_core::FlagColor,
    hidden: bool,
}
#[derive(Serialize)]
struct DashboardDTO<'a> {
    id: DashboardId,
    name: &'a str,
    columns: usize,
    panes: Vec<DashboardPaneDTO<'a>>,
}

#[derive(Serialize)]
struct DashboardPaneDTO<'a> {
    #[serde(flatten)]
    pane: &'a DashboardPane,
    task_ids: Vec<TaskId>,
}

#[derive(Serialize)]
struct Snapshot<'a> {
    tasks: Vec<TaskDTO<'a>>,
    roots: &'a [TaskId],
    inbox: Option<TaskId>,
    inbox_tasks: Vec<TaskId>,
    active_actions: Vec<TaskId>,
    pending_reviews: Vec<TaskId>,
    views: Vec<ViewDTO<'a>>,
    formatting_rules: &'a [FormattingRule],
    automations: Vec<&'a AutomationRule>,
    dashboards: Vec<DashboardDTO<'a>>,
    contexts: Vec<ContextDTO<'a>>,
    flags: Vec<FlagDTO<'a>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TaskEdit {
    title: String,
    notes: String,
    start: Option<NaiveDate>,
    due: Option<NaiveDate>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    start_time: Option<Option<NaiveTime>>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    due_time: Option<Option<NaiveTime>>,
    inherit_dates: Option<bool>,
    contexts: BTreeSet<ContextId>,
    flag: Option<FlagId>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    reminder_at: Option<Option<NaiveDateTime>>,
    #[serde(default)]
    importance: Option<u8>,
    #[serde(default)]
    urgency: Option<u8>,
    #[serde(default)]
    starred: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    effort_points: Option<Option<u32>>,
    #[serde(default)]
    project_mode: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    recurrence: Option<Option<RecurrenceDTO>>,
    #[serde(default)]
    dependencies: Option<Vec<u64>>,
    #[serde(default)]
    dependency_mode: Option<String>,
    #[serde(default)]
    dependency_delay_days: Option<u32>,
    #[serde(default)]
    goal: Option<GoalKind>,
    #[serde(default)]
    hide_in_actions: Option<bool>,
    #[serde(default)]
    text_tags: Option<Vec<String>>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    time_required_minutes: Option<Option<u32>>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    review_date: Option<Option<NaiveDate>>,
    #[serde(default, deserialize_with = "deserialize_nullable_option")]
    review_interval_days: Option<Option<u32>>,
    #[serde(default)]
    kind: Option<TaskKind>,
}

fn deserialize_nullable_option<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ViewEditDTO {
    id: Option<u64>,
    name: String,
    only_next_actions: bool,
    group: Option<String>,
    #[serde(default)]
    order: Option<i32>,
    /// The filter fields to change. The fields it leaves out keep their values.
    #[serde(default)]
    filter: Option<serde_json::Map<String, serde_json::Value>>,
}

impl ViewEditDTO {
    /// Applies the edit to the filter of an existing view, or to the default one.
    fn apply_to(&self, mut filter: ViewFilter) -> Result<ViewFilter, String> {
        filter.only_next_actions = self.only_next_actions;
        let Some(changes) = &self.filter else {
            return Ok(filter);
        };
        let mut value = serde_json::to_value(&filter).map_err(|e| e.to_string())?;
        let fields = value.as_object_mut().ok_or("invalid view filter")?;
        for (key, change) in changes {
            match fields.get_mut(key) {
                Some(field) => *field = change.clone(),
                None => return Err(format!("unknown view filter field: {key}")),
            }
        }
        serde_json::from_value(value).map_err(|e| e.to_string())
    }
}

#[derive(Serialize)]
struct CapturePreview {
    title: String,
    kind: TaskKind,
    contexts: Vec<String>,
    start: Option<NaiveDate>,
    due: Option<NaiveDate>,
    starred: bool,
    importance: u8,
    urgency: u8,
    reminder_at: Option<NaiveDateTime>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaptureCommand {
    raw: String,
    title: String,
    parent: Option<TaskId>,
    start: Option<NaiveDate>,
    due: Option<NaiveDate>,
    starred: bool,
    reminder_at: Option<NaiveDateTime>,
}

fn capture_preview(
    ws: &Workspace,
    raw: &str,
    now: Option<NaiveDateTime>,
) -> Result<CapturePreview, String> {
    let parsed = ws
        .parse_inline_task_tokens_detailed(raw, now)
        .map_err(|e| e.to_string())?;
    if parsed.title.trim().is_empty() {
        return Err("task title is empty".into());
    }
    Ok(CapturePreview {
        title: parsed.title,
        kind: parsed.kind.unwrap_or(TaskKind::Task),
        contexts: parsed.context_names,
        start: parsed.start_date,
        due: parsed.due_date,
        starred: parsed.starred,
        importance: parsed.importance,
        urgency: parsed.urgency,
        reminder_at: parsed.reminder_at,
    })
}

#[derive(Serialize)]
struct FileSummary {
    version: u32,
    tasks: usize,
    projects: usize,
    folders: usize,
    views: usize,
}

fn summarize(ws: &Workspace) -> FileSummary {
    FileSummary {
        version: FILE_VERSION,
        tasks: ws
            .tasks
            .values()
            .filter(|task| task.kind == TaskKind::Task)
            .count(),
        projects: ws
            .tasks
            .values()
            .filter(|task| task.kind == TaskKind::Project)
            .count(),
        folders: ws
            .tasks
            .values()
            .filter(|task| task.kind == TaskKind::Folder)
            .count(),
        views: ws.views.len(),
    }
}

fn output(value: &str) -> *mut c_char {
    CString::new(value.replace('\0', " ")).unwrap().into_raw()
}
unsafe fn input(value: *const c_char) -> Result<String, String> {
    if value.is_null() {
        return Err("missing string".into());
    }
    CStr::from_ptr(value)
        .to_str()
        .map(str::to_owned)
        .map_err(|e| e.to_string())
}
unsafe fn error(out: *mut *mut c_char, message: &str) {
    if !out.is_null() {
        *out = output(message);
    }
}

/// Runs the body of an exported function and turns a Rust panic into that
/// function's failure value, with the message in `out_error`.
///
/// A panic must not unwind into Swift: crossing the C ABI it aborts the whole
/// app. Workspace edits are applied to a copy (see `commit`), so a panic
/// leaves the open workspace unchanged.
fn guard<T>(on_panic: T, out_error: *mut *mut c_char, body: impl FnOnce() -> T) -> T {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) {
        Ok(value) => value,
        Err(payload) => {
            let message = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_owned());
            // SAFETY: every exported function documents `out_error` as
            // writable or null.
            unsafe { error(out_error, &format!("internal error: {message}")) };
            on_panic
        }
    }
}
fn date(year: i32, month: u32, day: u32) -> Result<NaiveDate, String> {
    NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| "invalid calendar date".into())
}

mod ffi_workspace;
pub use ffi_workspace::*;
mod ffi_tasks;
pub use ffi_tasks::*;
mod ffi_views;
pub use ffi_views::*;
mod ffi_sync;
pub use ffi_sync::*;

#[cfg(test)]
mod tests;
