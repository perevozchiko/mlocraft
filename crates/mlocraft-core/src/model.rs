use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ContextId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ViewId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FlagId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FlagColor {
    #[default]
    Red,
    Green,
    Blue,
    Yellow,
    Orange,
    Pink,
    Purple,
}

impl FlagColor {
    pub fn hex(&self) -> &'static str {
        match self {
            FlagColor::Red => "#ef4444",
            FlagColor::Green => "#22c55e",
            FlagColor::Blue => "#3b82f6",
            FlagColor::Yellow => "#eab308",
            FlagColor::Orange => "#f97316",
            FlagColor::Pink => "#ec4899",
            FlagColor::Purple => "#a855f7",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            FlagColor::Red => "Red",
            FlagColor::Green => "Green",
            FlagColor::Blue => "Blue",
            FlagColor::Yellow => "Yellow",
            FlagColor::Orange => "Orange",
            FlagColor::Pink => "Pink",
            FlagColor::Purple => "Purple",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Task,
    Project,
    Folder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Active,
    Completed,
    Canceled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DependencyMode {
    #[default]
    All,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActionQueryMode {
    #[default]
    Active,
    Available,
    Next,
    Completed,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ContextFilterMode {
    #[default]
    All,
    Any,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TextScope {
    #[default]
    TitleAndNotes,
    Title,
    Notes,
    Contexts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ViewSort {
    #[default]
    Default,
    DueDate,
    StartDate,
    Importance,
    Urgency,
    Priority,
    ReviewDate,
    Caption,
    Starred,
    Created,
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ViewGroup {
    #[default]
    None,
    Context,
    Project,
    Folder,
    Flag,
    Goal,
    ProjectStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ViewHierarchy {
    #[default]
    Flat,
    Tree,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum GoalKind {
    #[default]
    None,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorDateType {
    Start,
    Due,
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DropPosition {
    Before,
    Into,
    After,
}

/// A delay is measured from completion of all prerequisites (`All`: latest
/// completion) or the first completed prerequisite (`Any`: earliest completion).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DependencyRule {
    pub mode: DependencyMode,
    pub delay_days: u32,
}

/// Structured, deterministic reasons why a task is absent from next actions.
/// The caller can localize these values without parsing an error message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionBlocker {
    Project,
    Folder,
    Deleted {
        task: TaskId,
    },
    HiddenInActions,
    HiddenAncestorInActions {
        ancestor: TaskId,
    },
    InactiveTask {
        status: TaskStatus,
    },
    InactiveAncestor {
        ancestor: TaskId,
        status: TaskStatus,
    },
    StartDate {
        task: TaskId,
        starts_on: NaiveDate,
    },
    WaitingForDependencies {
        task: TaskId,
        mode: DependencyMode,
        pending: Vec<TaskId>,
    },
    MissingCompletionDate {
        task: TaskId,
        prerequisites: Vec<TaskId>,
    },
    DependencyDelay {
        task: TaskId,
        ready_on: NaiveDate,
    },
    DependencyDelayOutOfRange {
        task: TaskId,
    },
    SequentialSibling {
        project: TaskId,
        preceding: TaskId,
    },
    ClosedContexts {
        task: TaskId,
        contexts: Vec<ContextId>,
    },
}

/// Integer contributions to the original MloCraft ranking formula.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankBreakdown {
    pub own_importance: i64,
    pub own_urgency: i64,
    pub ancestors: i64,
    pub due_date: i64,
    pub effort_penalty: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RankedAction {
    pub id: TaskId,
    pub score: i64,
    pub breakdown: RankBreakdown,
}

/// Completed effort over total effort in a project's non-canceled leaf tasks.
/// An unspecified effort contributes one unit; explicit zero contributes zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProjectProgress {
    pub completed_weight: u64,
    pub total_weight: u64,
    pub completed_tasks: u64,
    pub total_tasks: u64,
}

impl ProjectProgress {
    /// `None` means there are no non-canceled leaf tasks to measure.
    pub fn percentage(self) -> Option<f64> {
        (self.total_weight != 0)
            .then(|| self.completed_weight as f64 * 100.0 / self.total_weight as f64)
    }
}

/// Represents the result of a hierarchical query, containing directly matched tasks,
/// the ancestor container nodes required to display them in their outline context,
/// and the top-level roots of the resulting tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilteredTree {
    /// All nodes visible in the filtered tree (direct matches and their non-deleted ancestors).
    pub visible_nodes: BTreeSet<TaskId>,
    /// Tasks that directly met all the filter's criteria.
    pub direct_matches: BTreeSet<TaskId>,
    /// The top-level roots of the filtered tree in workspace root order.
    pub roots: Vec<TaskId>,
}

impl FilteredTree {
    /// Returns the visible children of `id` in the filtered tree, preserving child order.
    pub fn visible_children(&self, workspace: &Workspace, id: TaskId) -> Vec<TaskId> {
        let Some(task) = workspace.tasks.get(&id) else {
            return Vec::new();
        };
        task.children
            .iter()
            .copied()
            .filter(|child| self.visible_nodes.contains(child))
            .collect()
    }

    /// Flattens the filtered tree into a depth-first sequence of all visible nodes.
    pub fn to_depth_first_vec(&self, workspace: &Workspace) -> Vec<TaskId> {
        let mut result = Vec::new();
        for root in &self.roots {
            self.collect_dfs(workspace, *root, &mut result);
        }
        result
    }

    fn collect_dfs(&self, workspace: &Workspace, id: TaskId, result: &mut Vec<TaskId>) {
        result.push(id);
        for child in self.visible_children(workspace, id) {
            self.collect_dfs(workspace, child, result);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveScope {
    #[default]
    EntireOutline,
    Branch(TaskId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveOptions {
    #[serde(default)]
    pub scope: ArchiveScope,
    #[serde(default)]
    pub completed_before: Option<NaiveDate>,
    #[serde(default = "default_true")]
    pub require_all_subtasks_completed: bool,
    #[serde(default)]
    pub include_do_not_archive: bool,
    #[serde(default = "default_true")]
    pub remove_from_workspace: bool,
    #[serde(default)]
    pub purge_permanently: bool,
}

impl Default for ArchiveOptions {
    fn default() -> Self {
        Self {
            scope: ArchiveScope::EntireOutline,
            completed_before: None,
            require_all_subtasks_completed: true,
            include_do_not_archive: false,
            remove_from_workspace: true,
            purge_permanently: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ArchiveReport {
    pub archived_task_count: usize,
    pub archived_roots: Vec<TaskId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectMode {
    /// Only the first unfinished child can supply a next action.
    Sequential,
    /// Every eligible child can supply a next action.
    Parallel,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskDates {
    pub start: Option<NaiveDate>,
    pub due: Option<NaiveDate>,
    pub completed: Option<NaiveDate>,
    /// Time of day on the start date. It is shown and sorted by, but the task is
    /// available for the whole day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<NaiveTime>,
    /// Time of day on the due date. It is shown and sorted by, but the task is
    /// overdue from the next day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_time: Option<NaiveTime>,
    /// The start and due dates follow the nearest ancestors that have them. They are
    /// stored like any others, so a version that does not know this reads them too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inherit: bool,
}

/// Specifies how a calendar rule handles a missing day, such as February 29
/// in a non-leap year or the 31st in a shorter month.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InvalidDatePolicy {
    /// Use the final day of that month, but retain the original anchor day for
    /// subsequent occurrences.
    ClampToLastDay,
    /// Omit the invalid month or year and find the next valid occurrence.
    SkipInvalidDates,
}

/// A set of days of the week, stored as ISO numbers from 1 (Monday) to 7 (Sunday).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<u8>", into = "Vec<u8>")]
pub struct WeekdaySet(u8);

impl WeekdaySet {
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }

    pub fn contains(&self, day: Weekday) -> bool {
        self.0 & Self::bit(day) != 0
    }

    /// Adds the day, or removes it if the set has it.
    pub fn toggle(&mut self, day: Weekday) {
        self.0 ^= Self::bit(day);
    }

    fn bit(day: Weekday) -> u8 {
        1 << day.num_days_from_monday()
    }
}

impl FromIterator<Weekday> for WeekdaySet {
    fn from_iter<I: IntoIterator<Item = Weekday>>(days: I) -> Self {
        Self(days.into_iter().fold(0, |set, day| set | Self::bit(day)))
    }
}

impl TryFrom<Vec<u8>> for WeekdaySet {
    type Error = String;

    fn try_from(days: Vec<u8>) -> Result<Self, String> {
        days.into_iter().try_fold(Self(0), |set, day| match day {
            1..=7 => Ok(Self(set.0 | 1 << (day - 1))),
            _ => Err(format!("invalid day of the week: {day}")),
        })
    }
}

impl From<WeekdaySet> for Vec<u8> {
    fn from(set: WeekdaySet) -> Self {
        (1..=7)
            .filter(|day| set.0 & (1 << (day - 1)) != 0)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecurrenceRule {
    Daily {
        every: u32,
    },
    Weekly {
        every: u32,
        /// The days of the week to repeat on. Empty means the day of the due date.
        #[serde(default, skip_serializing_if = "WeekdaySet::is_empty")]
        days: WeekdaySet,
    },
    Monthly {
        every: u32,
        policy: InvalidDatePolicy,
    },
    Yearly {
        every: u32,
        policy: InvalidDatePolicy,
    },
    /// Schedule the next occurrence relative to the completion or skip date.
    AfterCompletionDays {
        days: u32,
    },
}

/// Specifies when recurring should stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RecurrenceEnd {
    /// Recur indefinitely.
    #[default]
    None,
    /// Stop after remaining occurrences reach zero.
    Occurrences(u32),
    /// Stop when the next occurrence date exceeds this date.
    UntilDate(NaiveDate),
}

/// Specifies how subtasks are handled when a recurring parent recurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SubtaskResetMode {
    /// Completed subtasks remain completed on subsequent occurrences.
    #[default]
    None,
    /// Reset all subtasks to uncompleted when the parent recurs.
    ResetAll,
    /// Reset all subtasks to uncompleted only if all subtasks are completed.
    ResetIfAllCompleted,
}

/// Specifies what event triggers recurrence on the recurring task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RecurrenceTrigger {
    /// Only completing the recurring task itself advances the recurrence.
    #[default]
    OnParentCompletion,
    /// Completing any subtask advances the recurrence.
    OnAnySubtaskCompleted,
    /// Completing all subtasks advances the recurrence.
    OnAllSubtasksCompleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recurrence {
    pub rule: RecurrenceRule,
    /// Original scheduled date. Calendar rules keep its day/month across
    /// clamped occurrences; completion-based rules do not use it.
    pub anchor: Option<NaiveDate>,
    /// Calendar slot currently represented by `Task.dates.due`.
    pub ordinal: u64,
    #[serde(default)]
    pub end: RecurrenceEnd,
    #[serde(default)]
    pub subtask_reset_mode: SubtaskResetMode,
    #[serde(default)]
    pub trigger: RecurrenceTrigger,
    #[serde(default)]
    pub create_completed_copy: bool,
}

impl Recurrence {
    pub fn new(rule: RecurrenceRule, anchor: Option<NaiveDate>) -> Self {
        Self {
            rule,
            anchor,
            ordinal: 0,
            end: RecurrenceEnd::None,
            subtask_reset_mode: SubtaskResetMode::None,
            trigger: RecurrenceTrigger::OnParentCompletion,
            create_completed_copy: false,
        }
    }

    pub fn remaining_occurrences(&self) -> Option<u32> {
        match self.end {
            RecurrenceEnd::Occurrences(count) => Some(count),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OccurrenceResolution {
    Completed,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OccurrenceRecord {
    pub number: u64,
    pub title: String,
    pub scheduled_for: Option<NaiveDate>,
    pub resolved_at: NaiveDate,
    pub resolution: OccurrenceResolution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    #[serde(default)]
    pub uuid: Uuid,
    pub title: String,
    pub notes: String,
    pub parent: Option<TaskId>,
    pub children: Vec<TaskId>,
    pub kind: TaskKind,
    pub status: TaskStatus,
    pub dates: TaskDates,
    pub contexts: BTreeSet<ContextId>,
    /// IDs of tasks that must be completed before this task becomes actionable.
    pub dependencies: BTreeSet<TaskId>,
    #[serde(default)]
    pub dependency_rule: DependencyRule,
    pub project_mode: ProjectMode,
    #[serde(default)]
    pub importance: u8,
    #[serde(default)]
    pub urgency: u8,
    #[serde(default)]
    pub effort_points: Option<u32>,
    #[serde(default)]
    pub recurrence: Option<Recurrence>,
    /// Resolved instances; the current active instance remains on the task.
    #[serde(default)]
    pub occurrences: Vec<OccurrenceRecord>,
    #[serde(default)]
    pub hide_in_actions: bool,
    #[serde(default)]
    pub goal: GoalKind,
    #[serde(default)]
    pub review_date: Option<NaiveDate>,
    #[serde(default)]
    pub review_interval_days: Option<u32>,
    #[serde(default)]
    pub deleted_at: Option<NaiveDate>,
    #[serde(default)]
    pub starred: bool,
    /// Set by `Workspace::stamp_modified`; absent in files written by older versions.
    #[serde(default)]
    pub created_at: Option<NaiveDateTime>,
    #[serde(default)]
    pub modified_at: Option<NaiveDateTime>,
    /// Moment when the task should alert the user; see `Workspace::missed_reminders`.
    #[serde(default)]
    pub reminder_at: Option<NaiveDateTime>,
    /// True once the current reminder was dismissed; a new reminder time clears it.
    #[serde(default)]
    pub reminder_dismissed: bool,
    #[serde(default)]
    pub flag: Option<FlagId>,
    #[serde(default)]
    pub do_not_archive: bool,
    #[serde(default)]
    pub text_tags: Vec<String>,
    #[serde(default)]
    pub time_required_minutes: Option<u32>,
}

/// A snapshot of selected task branches, independent of later edits to the source.
#[derive(Debug, Clone)]
pub struct CopiedTasks {
    pub(crate) roots: Vec<TaskId>,
    pub(crate) tasks: Vec<Task>,
}

impl CopiedTasks {
    pub fn root_count(&self) -> usize {
        self.roots.len()
    }

    pub fn root_ids(&self) -> &[TaskId] {
        &self.roots
    }

    /// Plain outline text for pasting into other applications.
    pub fn outline_text(&self) -> String {
        let by_id: BTreeMap<_, _> = self.tasks.iter().map(|task| (task.id, task)).collect();
        let mut lines = Vec::with_capacity(self.tasks.len());
        fn append(
            id: TaskId,
            depth: usize,
            tasks: &BTreeMap<TaskId, &Task>,
            lines: &mut Vec<String>,
        ) {
            let task = tasks[&id];
            lines.push(format!("{}{}", "\t".repeat(depth), task.title));
            for child in &task.children {
                append(*child, depth + 1, tasks, lines);
            }
        }
        for root in &self.roots {
            append(*root, 0, &by_id, &mut lines);
        }
        lines.join("\n")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    pub id: ContextId,
    #[serde(default)]
    pub uuid: Uuid,
    pub name: String,
    #[serde(default)]
    pub includes: BTreeSet<ContextId>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub always_closed: bool,
    #[serde(default)]
    pub schedule_hours: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
}

/// Where the tasks of a context can be done. Coordinates are in millionths of a degree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    latitude_e6: i32,
    longitude_e6: i32,
    radius_m: u32,
}

impl Place {
    pub const MAX_RADIUS_M: u32 = 100_000;

    pub fn new(latitude: f64, longitude: f64, radius_m: u32) -> Result<Self, CoreError> {
        // Not-a-number is in no range.
        if !(-90.0..=90.0).contains(&latitude)
            || !(-180.0..=180.0).contains(&longitude)
            || !(1..=Self::MAX_RADIUS_M).contains(&radius_m)
        {
            return Err(CoreError::InvalidPlace);
        }
        Ok(Self {
            latitude_e6: (latitude * 1e6).round() as i32,
            longitude_e6: (longitude * 1e6).round() as i32,
            radius_m,
        })
    }

    pub fn latitude(&self) -> f64 {
        f64::from(self.latitude_e6) / 1e6
    }

    pub fn longitude(&self) -> f64 {
        f64::from(self.longitude_e6) / 1e6
    }

    pub fn radius_m(&self) -> u32 {
        self.radius_m
    }

    pub fn contains(&self, latitude: f64, longitude: f64) -> bool {
        const EARTH_RADIUS_M: f64 = 6_371_008.8;
        let (from, to) = (self.latitude().to_radians(), latitude.to_radians());
        let half_north = (to - from) / 2.0;
        let half_east = (longitude - self.longitude()).to_radians() / 2.0;
        // The haversine formula.
        let a = half_north.sin().powi(2) + from.cos() * to.cos() * half_east.sin().powi(2);
        2.0 * EARTH_RADIUS_M * a.clamp(0.0, 1.0).sqrt().asin() <= f64::from(self.radius_m)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
    pub id: FlagId,
    #[serde(default)]
    pub uuid: Uuid,
    pub name: String,
    #[serde(default)]
    pub color: FlagColor,
    #[serde(default)]
    pub hide_in_selector: bool,
}
