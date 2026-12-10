//! Application-independent task model and versioned JSON storage.
//!
//! The model is an original implementation of common task management concepts.
//! All tree and dependency mutations should go through [`Workspace`] methods so
//! that their invariants are preserved.
mod workspace_automations;
mod workspace_commands;
mod workspace_dashboards;
mod workspace_diff;
mod workspace_formatting;
mod workspace_helpers;
mod workspace_inline;
mod workspace_metadata;
mod workspace_outline;
mod workspace_queries;
mod workspace_recurrence;
mod workspace_reports;
mod workspace_storage;
mod workspace_sync;
mod workspace_sync_links;
mod workspace_tasks;
mod workspace_tree;
mod workspace_validation;
mod workspace_views;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::{self, Display, Formatter};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;
pub use uuid::Uuid;

pub const FILE_FORMAT: &str = "mlocraft-workspace";
pub const FILE_VERSION_V1: u32 = 1;
pub const FILE_VERSION_V2: u32 = 2;
pub const FILE_VERSION: u32 = 2;
pub const MLOCRAFT_UUID_NAMESPACE: Uuid = Uuid::from_bytes([
    0x4d, 0x4c, 0x6f, 0x43, 0x72, 0x61, 0x66, 0x74, 0x53, 0x79, 0x6e, 0x63, 0x4e, 0x53, 0x30, 0x31,
]);
pub const MAX_EFFORT_POINTS: u32 = 1_000_000;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn default_true() -> bool {
    true
}

mod model;
pub use model::*;
mod views;
pub use views::*;
mod dashboards;
pub use dashboards::*;
mod automations;
pub use automations::*;
mod formatting;
pub use formatting::*;
mod errors;
pub use errors::*;
mod sync_model;
pub use sync_model::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workspace {
    #[serde(default)]
    pub workspace_id: Uuid,
    pub tasks: BTreeMap<TaskId, Task>,
    pub roots: Vec<TaskId>,
    pub contexts: BTreeMap<ContextId, Context>,
    pub views: BTreeMap<ViewId, SavedView>,
    #[serde(default)]
    pub flags: BTreeMap<FlagId, Flag>,
    #[serde(default)]
    pub dashboards: BTreeMap<DashboardId, Dashboard>,
    #[serde(default)]
    pub automations: BTreeMap<AutomationRuleId, AutomationRule>,
    #[serde(default)]
    pub formatting_rules: Vec<FormattingRule>,
    next_task_id: u64,
    next_context_id: u64,
    next_view_id: u64,
    #[serde(default = "default_next_id")]
    next_flag_id: u64,
    #[serde(default = "default_next_id")]
    next_dashboard_id: u64,
    #[serde(default = "default_next_id")]
    next_automation_id: u64,
    #[serde(default = "default_next_id")]
    next_formatting_rule_id: u64,
    /// Root folder that collects unsorted tasks; created by `ensure_inbox`.
    #[serde(default)]
    inbox: Option<TaskId>,
    #[serde(default)]
    pub sync_state: SyncState,
}

fn default_next_id() -> u64 {
    1
}

#[derive(Serialize, Deserialize)]
struct WorkspaceFile {
    format: String,
    version: u32,
    workspace: Workspace,
}

impl Default for Workspace {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedInlineTask {
    pub title: String,
    pub kind: Option<TaskKind>,
    pub contexts: BTreeSet<ContextId>,
    pub context_names: Vec<String>,
    pub start_date: Option<NaiveDate>,
    pub due_date: Option<NaiveDate>,
    pub starred: bool,
    pub importance: u8,
    pub urgency: u8,
    pub reminder_at: Option<NaiveDateTime>,
    pub hide_in_actions: bool,
}

fn parse_time_component(s: &str) -> Option<NaiveTime> {
    let lower = s.to_ascii_lowercase();
    let trimmed = lower
        .trim()
        .trim_start_matches("at:")
        .trim_start_matches('@')
        .trim_matches(|c: char| c == ',' || c == ';');
    if let Ok(t) = NaiveTime::parse_from_str(trimmed, "%H:%M") {
        return Some(t);
    }
    if let Ok(t) = NaiveTime::parse_from_str(trimmed, "%H:%M:%S") {
        return Some(t);
    }
    if trimmed.ends_with("am") || trimmed.ends_with("pm") {
        let is_pm = trimmed.ends_with("pm");
        let num_part = trimmed.trim_end_matches("am").trim_end_matches("pm").trim();
        if let Some((h_str, m_str)) = num_part.split_once(':') {
            let h: u32 = h_str.parse().ok()?;
            let m: u32 = m_str.parse().ok()?;
            if (1..=12).contains(&h) && m < 60 {
                let hour24 = if is_pm {
                    if h == 12 {
                        12
                    } else {
                        h + 12
                    }
                } else if h == 12 {
                    0
                } else {
                    h
                };
                return NaiveTime::from_hms_opt(hour24, m, 0);
            }
        } else if let Ok(h) = num_part.parse::<u32>() {
            if (1..=12).contains(&h) {
                let hour24 = if is_pm {
                    if h == 12 {
                        12
                    } else {
                        h + 12
                    }
                } else if h == 12 {
                    0
                } else {
                    h
                };
                return NaiveTime::from_hms_opt(hour24, 0, 0);
            }
        }
    }
    None
}

fn parse_time_tokens(tokens: &[(String, bool)], i: usize) -> Option<(NaiveTime, usize)> {
    if i >= tokens.len() || tokens[i].1 {
        return None;
    }
    let t0 = &tokens[i].0;
    // Check if next token is am/pm
    if i + 1 < tokens.len() && !tokens[i + 1].1 {
        let t1 = tokens[i + 1].0.to_ascii_lowercase();
        let t1_clean = t1.trim_matches(|c: char| c == ',' || c == ';');
        if t1_clean == "am" || t1_clean == "pm" {
            let combined = format!("{}{}", t0, t1_clean);
            if let Some(t) = parse_time_component(&combined) {
                return Some((t, 2));
            }
        }
    }
    // Check Russian "в" / "at" prefix: e.g. "в 15:00" or "at 3pm"
    let lower = t0.to_lowercase();
    if (lower == "в" || lower == "at") && i + 1 < tokens.len() && !tokens[i + 1].1 {
        if let Some((t, consumed)) = parse_time_tokens(tokens, i + 1) {
            return Some((t, consumed + 1));
        }
    }
    // Check if single token parses
    if let Some(t) = parse_time_component(t0) {
        return Some((t, 1));
    }
    None
}

fn parse_weekday_token(s: &str) -> Option<chrono::Weekday> {
    let lower = s.to_lowercase();
    let trimmed = lower.trim_matches(|c: char| c == ',' || c == ';');
    match trimmed {
        "monday" | "mon" | "понедельник" | "пн" => Some(chrono::Weekday::Mon),
        "tuesday" | "tue" | "вторник" | "вт" => Some(chrono::Weekday::Tue),
        "wednesday" | "wed" | "среда" | "ср" => Some(chrono::Weekday::Wed),
        "thursday" | "thu" | "четверг" | "чт" => Some(chrono::Weekday::Thu),
        "friday" | "fri" | "пятница" | "пт" => Some(chrono::Weekday::Fri),
        "saturday" | "sat" | "суббота" | "сб" => Some(chrono::Weekday::Sat),
        "sunday" | "sun" | "воскресенье" | "вс" => Some(chrono::Weekday::Sun),
        _ => None,
    }
}

fn next_weekday_date(base: NaiveDate, target: chrono::Weekday) -> NaiveDate {
    let base_wd = base.weekday();
    let diff = (target.num_days_from_monday() + 7 - base_wd.num_days_from_monday()) % 7;
    let days = if diff == 0 { 7 } else { diff };
    base + Duration::days(days as i64)
}

enum DurationSpec {
    Minutes(i64),
    Hours(i64),
    Days(i64),
    Weeks(i64),
}

fn parse_duration_tokens(tokens: &[(String, bool)], i: usize) -> Option<(DurationSpec, usize)> {
    if i >= tokens.len() || tokens[i].1 {
        return None;
    }
    let t0 = tokens[i].0.to_lowercase();
    if t0 != "in" && t0 != "через" {
        return None;
    }
    if i + 1 >= tokens.len() || tokens[i + 1].1 {
        return None;
    }
    let t1 = &tokens[i + 1].0;
    if let Ok(n) = t1.parse::<i64>() {
        if i + 2 < tokens.len() && !tokens[i + 2].1 {
            let unit = tokens[i + 2].0.to_lowercase();
            let unit = unit.trim_matches(|c: char| c == ',' || c == ';');
            if matches!(
                unit,
                "min" | "mins" | "minute" | "minutes" | "m" | "мин" | "минут" | "минуты" | "минуту"
            ) {
                return Some((DurationSpec::Minutes(n), 3));
            }
            if matches!(
                unit,
                "h" | "hr" | "hrs" | "hour" | "hours" | "ч" | "час" | "часа" | "часов"
            ) {
                return Some((DurationSpec::Hours(n), 3));
            }
            if matches!(
                unit,
                "d" | "day" | "days" | "д" | "дн" | "день" | "дня" | "дней"
            ) {
                return Some((DurationSpec::Days(n), 3));
            }
            if matches!(
                unit,
                "w" | "wk" | "week" | "weeks" | "нед" | "неделю" | "недели" | "недель"
            ) {
                return Some((DurationSpec::Weeks(n), 3));
            }
        }
    }
    let lower_t1 = t1.to_lowercase();
    let lower_t1 = lower_t1.trim_matches(|c: char| c == ',' || c == ';');
    if let Some(num_str) = lower_t1
        .strip_suffix("min")
        .or_else(|| lower_t1.strip_suffix("mins"))
        .or_else(|| lower_t1.strip_suffix('m'))
        .or_else(|| lower_t1.strip_suffix("мин"))
    {
        if let Ok(n) = num_str.parse::<i64>() {
            return Some((DurationSpec::Minutes(n), 2));
        }
    }
    if let Some(num_str) = lower_t1
        .strip_suffix('h')
        .or_else(|| lower_t1.strip_suffix("hr"))
        .or_else(|| lower_t1.strip_suffix("hrs"))
        .or_else(|| lower_t1.strip_suffix('ч'))
    {
        if let Ok(n) = num_str.parse::<i64>() {
            return Some((DurationSpec::Hours(n), 2));
        }
    }
    if let Some(num_str) = lower_t1
        .strip_suffix('d')
        .or_else(|| lower_t1.strip_suffix('д'))
        .or_else(|| lower_t1.strip_suffix("дн"))
    {
        if let Ok(n) = num_str.parse::<i64>() {
            return Some((DurationSpec::Days(n), 2));
        }
    }
    if let Some(num_str) = lower_t1
        .strip_suffix('w')
        .or_else(|| lower_t1.strip_suffix("нед"))
    {
        if let Ok(n) = num_str.parse::<i64>() {
            return Some((DurationSpec::Weeks(n), 2));
        }
    }
    None
}

fn is_remind_token(s: &str) -> bool {
    let lower = s.to_lowercase();
    let trimmed = lower.trim_matches(|c: char| c == ':' || c == ',' || c == ';');
    matches!(
        trimmed,
        "remind" | "reminder" | "rmd" | "напомнить" | "напоминание" | "нпм"
    )
}

/// Extracts referenced TaskIds from markdown or plain text.
///
/// Supports links in the formats:
/// - `task:123` or `task://123`
/// - `mlocraft://task/123` or `mlocraft:task:123`
/// - Markdown `[Title](task:123)` or `[Title](mlocraft://task/123)`
/// - Angle bracket `<task:123>` or `<mlocraft://task/123>`
pub fn extract_task_links(text: &str) -> Vec<TaskId> {
    let mut results = Vec::new();
    let mut seen = HashSet::new();

    let patterns = ["mlocraft://task/", "mlocraft:task:", "task://", "task:"];

    let mut start_idx = 0;
    while start_idx < text.len() {
        let mut best_match: Option<(usize, usize)> = None;
        for pat in &patterns {
            if let Some(pos) = text[start_idx..].find(pat) {
                let abs_pos = start_idx + pos;
                match best_match {
                    None => best_match = Some((abs_pos, pat.len())),
                    Some((best_pos, best_len)) => {
                        if abs_pos < best_pos || (abs_pos == best_pos && pat.len() > best_len) {
                            best_match = Some((abs_pos, pat.len()));
                        }
                    }
                }
            }
        }

        let Some((pos, prefix_len)) = best_match else {
            break;
        };

        let digits_start = pos + prefix_len;
        let digits_end = text[digits_start..]
            .find(|c: char| !c.is_ascii_digit())
            .map_or(text.len(), |p| digits_start + p);

        if digits_end > digits_start {
            if let Ok(num) = text[digits_start..digits_end].parse::<u64>() {
                let id = TaskId(num);
                if seen.insert(id) {
                    results.push(id);
                }
            }
        }

        start_idx = digits_end.max(pos + 1);
    }

    results
}

/// Formats a markdown link for a task: `[Title](task:ID)`.
pub fn format_task_link(task: &Task) -> String {
    format!("[{}](task:{})", task.title, task.id.0)
}

/// Formats a URL for a task: `mlocraft://task/ID`.
pub fn format_task_url(task_id: TaskId) -> String {
    format!("mlocraft://task/{}", task_id.0)
}

impl RecurrenceRule {
    fn is_calendar(self) -> bool {
        !matches!(self, Self::AfterCompletionDays { .. })
    }

    fn validate(self) -> Result<(), CoreError> {
        let interval = match self {
            Self::Daily { every }
            | Self::Weekly { every, .. }
            | Self::Monthly { every, .. }
            | Self::Yearly { every, .. } => every,
            Self::AfterCompletionDays { days } => days,
        };
        if interval == 0 {
            Err(CoreError::InvalidRecurrence(
                "interval must be at least one",
            ))
        } else {
            Ok(())
        }
    }
}

impl Recurrence {
    fn candidate(self, ordinal: u64) -> Result<Option<NaiveDate>, CoreError> {
        let anchor = self.anchor.ok_or(CoreError::InvalidRecurrence(
            "calendar recurrence requires an anchor",
        ))?;
        let offset = i128::from(ordinal)
            * i128::from(match self.rule {
                RecurrenceRule::Daily { every }
                | RecurrenceRule::Weekly { every, .. }
                | RecurrenceRule::Monthly { every, .. }
                | RecurrenceRule::Yearly { every, .. } => every,
                RecurrenceRule::AfterCompletionDays { .. } => {
                    return Err(CoreError::InvalidRecurrence(
                        "completion-based recurrence has no calendar candidate",
                    ));
                }
            });
        match self.rule {
            RecurrenceRule::Daily { .. } | RecurrenceRule::Weekly { .. } => {
                let days = if matches!(self.rule, RecurrenceRule::Weekly { .. }) {
                    offset
                        .checked_mul(7)
                        .ok_or(CoreError::RecurrenceExhausted)?
                } else {
                    offset
                };
                let days = i64::try_from(days).map_err(|_| CoreError::RecurrenceExhausted)?;
                Ok(Some(
                    anchor
                        .checked_add_signed(Duration::days(days))
                        .ok_or(CoreError::RecurrenceExhausted)?,
                ))
            }
            RecurrenceRule::Monthly { policy, .. } => {
                let month_index =
                    i128::from(anchor.year()) * 12 + i128::from(anchor.month0()) + offset;
                let year = i32::try_from(month_index.div_euclid(12))
                    .map_err(|_| CoreError::RecurrenceExhausted)?;
                let month = u32::try_from(month_index.rem_euclid(12))
                    .map_err(|_| CoreError::RecurrenceExhausted)?
                    + 1;
                if NaiveDate::from_ymd_opt(year, month, 1).is_none() {
                    return Err(CoreError::RecurrenceExhausted);
                }
                Ok(date_with_policy(year, month, anchor.day(), policy))
            }
            RecurrenceRule::Yearly { policy, .. } => {
                let year = i32::try_from(i128::from(anchor.year()) + offset)
                    .map_err(|_| CoreError::RecurrenceExhausted)?;
                if NaiveDate::from_ymd_opt(year, anchor.month(), 1).is_none() {
                    return Err(CoreError::RecurrenceExhausted);
                }
                Ok(date_with_policy(year, anchor.month(), anchor.day(), policy))
            }
            RecurrenceRule::AfterCompletionDays { .. } => unreachable!(),
        }
    }

    /// The first of `days` after both the current occurrence and `resolved_at`, in
    /// every `every`-th week counted from the week of the current occurrence.
    fn next_weekday(
        self,
        every: u32,
        days: WeekdaySet,
        resolved_at: NaiveDate,
    ) -> Result<NaiveDate, CoreError> {
        let anchor = self.anchor.ok_or(CoreError::InvalidRecurrence(
            "calendar recurrence requires an anchor",
        ))?;
        let add_days = |date: NaiveDate, days: i64| {
            date.checked_add_signed(Duration::days(days))
                .ok_or(CoreError::RecurrenceExhausted)
        };
        let every = i64::from(every.max(1));
        let first_monday = add_days(anchor, -i64::from(anchor.weekday().num_days_from_monday()))?;
        let mut date = add_days(anchor.max(resolved_at), 1)?;
        loop {
            let week = date.signed_duration_since(first_monday).num_days() / 7;
            if week % every != 0 {
                date = add_days(first_monday, (week / every + 1) * every * 7)?;
            } else if days.contains(date.weekday()) {
                return Ok(date);
            } else {
                date = add_days(date, 1)?;
            }
        }
    }

    /// Whether every occurrence becomes the anchor of the next one. Rules with days of
    /// the week do: their dates are not evenly spaced, and versions that do not know
    /// the days then still read a valid weekly rule.
    fn moves_anchor(self) -> bool {
        matches!(self.rule, RecurrenceRule::Weekly { days, .. } if !days.is_empty())
    }

    fn next_after(self, resolved_at: NaiveDate) -> Result<(u64, NaiveDate), CoreError> {
        if let RecurrenceRule::AfterCompletionDays { days } = self.rule {
            let ordinal = self
                .ordinal
                .checked_add(1)
                .ok_or(CoreError::RecurrenceExhausted)?;
            let due = resolved_at
                .checked_add_signed(Duration::days(i64::from(days)))
                .ok_or(CoreError::RecurrenceExhausted)?;
            return Ok((ordinal, due));
        }
        if let RecurrenceRule::Weekly { every, days } = self.rule {
            if !days.is_empty() {
                return Ok((0, self.next_weekday(every, days, resolved_at)?));
            }
        }
        let mut ordinal = self
            .ordinal
            .checked_add(1)
            .ok_or(CoreError::RecurrenceExhausted)?;
        if let Some(anchor) = self.anchor {
            match self.rule {
                RecurrenceRule::Daily { every } | RecurrenceRule::Weekly { every, .. } => {
                    let step = i64::from(every)
                        * if matches!(self.rule, RecurrenceRule::Weekly { .. }) {
                            7
                        } else {
                            1
                        };
                    let elapsed = resolved_at.signed_duration_since(anchor).num_days();
                    if elapsed >= 0 {
                        ordinal = ordinal.max((elapsed / step) as u64 + 1);
                    }
                }
                RecurrenceRule::Monthly { every, .. } => {
                    let months = i64::from(resolved_at.year() - anchor.year()) * 12
                        + i64::from(resolved_at.month0())
                        - i64::from(anchor.month0());
                    if months >= 0 {
                        ordinal = ordinal.max((months / i64::from(every)) as u64);
                    }
                }
                RecurrenceRule::Yearly { every, .. } => {
                    let years = i64::from(resolved_at.year() - anchor.year());
                    if years >= 0 {
                        ordinal = ordinal.max((years / i64::from(every)) as u64);
                    }
                }
                RecurrenceRule::AfterCompletionDays { .. } => unreachable!(),
            }
        }
        loop {
            if let Some(due) = self.candidate(ordinal)? {
                if due > resolved_at {
                    return Ok((ordinal, due));
                }
            }
            ordinal = ordinal
                .checked_add(1)
                .ok_or(CoreError::RecurrenceExhausted)?;
        }
    }
}

fn date_with_policy(
    year: i32,
    month: u32,
    day: u32,
    policy: InvalidDatePolicy,
) -> Option<NaiveDate> {
    if let Some(date) = NaiveDate::from_ymd_opt(year, month, day) {
        return Some(date);
    }
    if policy == InvalidDatePolicy::SkipInvalidDates {
        return None;
    }
    (1..day)
        .rev()
        .find_map(|candidate| NaiveDate::from_ymd_opt(year, month, candidate))
}

fn backup_path(path: &Path) -> PathBuf {
    let mut backup = path.as_os_str().to_os_string();
    backup.push(".bak");
    PathBuf::from(backup)
}

/// Owns a unique temporary file and removes it if it never gets committed.
struct PendingFile {
    path: Option<PathBuf>,
}

impl PendingFile {
    fn write(target: &Path, bytes: &[u8]) -> Result<Self, CoreError> {
        for _ in 0..64 {
            let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            let mut name = target.as_os_str().to_os_string();
            name.push(format!(".tmp.{}.{}", std::process::id(), sequence));
            let path = PathBuf::from(name);
            let file = OpenOptions::new().write(true).create_new(true).open(&path);
            let mut file = match file {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            };
            let pending = Self { path: Some(path) };
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            return Ok(pending);
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "could not reserve a unique temporary file",
        )
        .into())
    }

    fn commit(mut self, target: &Path) -> Result<(), CoreError> {
        fs::rename(
            self.path.as_ref().expect("uncommitted temporary file"),
            target,
        )?;
        self.path = None;
        Ok(())
    }
}

impl Drop for PendingFile {
    fn drop(&mut self) {
        if let Some(path) = &self.path {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(unix)]
fn sync_parent_directory(path: &Path) -> io::Result<()> {
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::File::open(parent)?.sync_all()
}

#[cfg(not(unix))]
fn sync_parent_directory(_path: &Path) -> io::Result<()> {
    // Portable std does not expose a directory handle that can be synced on Windows.
    Ok(())
}

fn nonempty(value: String) -> Result<String, CoreError> {
    let value = value.trim().to_owned();
    if value.is_empty() {
        Err(CoreError::EmptyName)
    } else {
        Ok(value)
    }
}

fn check_scoring(importance: u8, urgency: u8, effort_points: Option<u32>) -> Result<(), CoreError> {
    if importance > 100
        || urgency > 100
        || effort_points.is_some_and(|value| value > MAX_EFFORT_POINTS)
    {
        Err(CoreError::InvalidScoring)
    } else {
        Ok(())
    }
}

/// Bounded snapshot history for undo/redo of workspace edits.
#[derive(Debug, Clone)]
pub struct UndoHistory {
    undo: Vec<Workspace>,
    redo: Vec<Workspace>,
    limit: usize,
}

impl Default for UndoHistory {
    fn default() -> Self {
        Self::new(100)
    }
}

impl UndoHistory {
    pub fn new(limit: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            limit: limit.max(1),
        }
    }

    /// Records the state from before an edit. A new edit invalidates redo.
    pub fn record(&mut self, before: Workspace) {
        self.redo.clear();
        self.undo.push(before);
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Returns the previous state and keeps `current` available for redo.
    pub fn undo(&mut self, current: Workspace) -> Option<Workspace> {
        let previous = self.undo.pop()?;
        self.redo.push(current);
        Some(previous)
    }

    /// Returns the next state and keeps `current` available for undo.
    pub fn redo(&mut self, current: Workspace) -> Option<Workspace> {
        let next = self.redo.pop()?;
        self.undo.push(current);
        Some(next)
    }
}

#[cfg(test)]
mod tests;
