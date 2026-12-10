mod app_archive_modals;
mod app_auto_formatting;
mod app_automation;
mod app_auxiliary;
mod app_bookmarks_reminders;
mod app_columns;
mod app_dashboard_view;
mod app_date_pickers;
mod app_editor;
mod app_editor_dependencies;
mod app_editor_effort;
mod app_editor_format;
mod app_editor_general;
mod app_editor_project;
mod app_editor_review;
mod app_editor_statistics;
mod app_editor_timing;
mod app_export_view;
mod app_file_modals;
mod app_icons;
mod app_inspector;
mod app_inspector_views;
mod app_manage_modals;
mod app_menu_bar;
mod app_menu_dispatch;
mod app_navigation;
mod app_navigation_filters;
mod app_navigation_ui;
mod app_notes_toolbar;
mod app_options;
mod app_persistence_sync;
mod app_profile;
mod app_report_modal;
mod app_reports_dashboards;
mod app_saved_view_editor;
mod app_selection;
mod app_sidebar;
mod app_state;
mod app_tabs;
mod app_task_actions;
mod app_task_list;
mod app_task_row;
mod app_task_row_data;
mod app_task_rows;
mod app_toolbar;
mod app_triggers;
mod app_util;
mod app_workspace_files;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

mod native_menu;
mod sync;

use app_columns::*;
use app_icons::*;
use app_profile::*;
use app_task_row_data::TaskRowData;
use app_util::*;
use chrono::{
    Datelike, Duration as ChronoDuration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike,
};
use eframe::egui;
use mlocraft_core::{
    format_task_link, format_task_url, ActionBlocker, ActionQueryMode, AnchorDateType,
    ArchiveOptions, ArchiveScope, AutomationAction, AutomationCondition, AutomationEvent,
    AutomationRule, AutomationRuleId, ContextFilterMode, ContextId, CoreError, Dashboard,
    DashboardId, DashboardPane, DashboardViewTarget, DependencyMode, DependencyRule, DropPosition,
    ExecutedAction, FilteredTree, FlagColor, FlagId, FormattingCondition, FormattingDueCondition,
    FormattingRule, FormattingRuleId, GoalKind, InvalidDatePolicy, OccurrenceResolution,
    ProjectMode, RecurrenceEnd, RecurrenceRule, RecurrenceTrigger, ReportFormat, ReportOptions,
    ReportScope, SavedViewExport, SubtaskResetMode, TaskDates, TaskId, TaskKind, TaskStatus,
    TaskTextStyle, TextScope, UndoHistory, Uuid, ViewFilter, ViewGroup, ViewHierarchy, ViewId,
    ViewSort, WeekdaySet, Workspace,
};
use serde::{Deserialize, Serialize};

fn main() -> eframe::Result {
    let path = data_file_path();
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("workspace.json");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1450.0, 850.0])
            .with_min_inner_size([900.0, 550.0])
            .with_title(format!("{file_name} - MLoCraft")),
        ..Default::default()
    };
    eframe::run_native(
        "MLoCraft",
        options,
        Box::new(|_creation_context| Ok(Box::new(DesktopApp::new()))),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum OptionsPage {
    #[default]
    Appearance,
    AutomaticFormatting,
    TriggersAndActions,
    TodoOrdering,
    TodoListFormat,
    WifiSync,
    AutoArchive,
    PasswordProtection,
    ThemesAndFormatting,
    Behaviour,
    AutosaveFiles,
    RapidTaskEntry,
    Backup,
    EmailAccount,
    Hotkeys,
    Language,
    Troubleshooting,
    CurrentDataFileRoot,
    GeneralOptionsRoot,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum ContextModalTab {
    #[default]
    Included,
    Notes,
    Hours,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum QuickOutlineTarget {
    #[default]
    Inbox,
    Selected,
    Root,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FileModalMode {
    New,
    Open,
    SaveAs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecurrenceKind {
    None,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    AfterCompletion,
}

impl RecurrenceKind {
    fn label(self) -> &'static str {
        match self {
            Self::None => "No recurrence",
            Self::Daily => "Daily",
            Self::Weekly => "Weekly",
            Self::Monthly => "Monthly",
            Self::Yearly => "Yearly",
            Self::AfterCompletion => "Days after completion",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum RecurrenceEndMode {
    #[default]
    Infinite,
    Occurrences,
    UntilDate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ArchiveActionMode {
    #[default]
    MoveToArchive,
    CopyToArchive,
    PurgePermanently,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TaskContextAction {
    CopyId,
    DismissReminder,
    SnoozeReminder(ChronoDuration),
    SnoozeReminderTomorrow,
    PrintBranchReport,
    SetDueDate(Option<NaiveDate>),
    SetStartDate(Option<NaiveDate>),
    FocusInspectorTiming,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct DropTarget {
    target_id: TaskId,
    position: DropPosition,
    rect: egui::Rect,
    depth: usize,
}

struct DesktopApp {
    workspace: Workspace,
    persisted_baseline: Workspace,
    sync_server_url: String,
    sync_username: String,
    sync_password_draft: String,
    sync_register: bool,
    sync_token: Option<String>,
    sync_status: String,
    sync_receiver: Option<Receiver<Result<SyncEvent, String>>>,
    sync_last_attempt: Option<Instant>,
    sync_started_clock: Option<u64>,
    file_path: PathBuf,
    save_enabled: bool,
    backup_available: bool,
    notice: Option<String>,
    view: View,
    tabs: Vec<TabState>,
    active_tab: usize,
    theme: AppTheme,
    show_inspector: bool,
    show_views_pane: bool,
    show_workspace_tabs: bool,
    show_toolbar: bool,
    quick_filter_text: String,
    request_quick_filter_focus: bool,
    request_search_focus: bool,
    columns: ColumnPrefs,
    appearance: AppearancePrefs,
    views_prefs: ViewsPrefs,
    show_manage_contexts: bool,
    selected_modal_context: Option<ContextId>,
    context_modal_tab: ContextModalTab,
    modal_context_name_draft: String,
    modal_context_notes_draft: String,
    modal_context_hours_draft: String,
    show_manage_flags: bool,
    selected_modal_flag: Option<FlagId>,
    modal_flag_name_draft: String,
    show_manage_views: bool,
    selected_modal_view_key: String,
    show_export_import_views_modal: bool,
    views_modal_is_import: bool,
    views_json_draft: String,
    views_import_preview: Vec<SavedViewExport>,
    views_modal_error: Option<String>,
    show_setup_workspace: bool,
    workspace_tab_title_draft: String,
    workspace_tab_counter_draft: bool,
    show_options_modal: bool,
    options_selected_page: OptionsPage,
    options_data_file_expanded: bool,
    options_general_expanded: bool,
    options_draft_appearance: AppearancePrefs,
    options_draft_theme: AppTheme,
    options_draft_show_reminder_alerts: bool,
    options_draft_auto_open_reminders: bool,
    options_draft_initialized: bool,
    show_archive_window: bool,
    archive_scope_branch: bool,
    archive_completed_before_draft: String,
    archive_require_all_subtasks: bool,
    archive_include_do_not_archive: bool,
    archive_action_mode: ArchiveActionMode,
    archive_file_path_draft: String,
    archive_error: Option<String>,
    show_restore_archive_window: bool,
    restore_archive_path_draft: String,
    restore_selected_root: Option<TaskId>,
    restore_into_selected: bool,
    restore_error: Option<String>,
    file_modal_mode: Option<FileModalMode>,
    file_modal_dir: PathBuf,
    file_modal_name: String,
    file_modal_overwrite: bool,
    recent_files: Vec<PathBuf>,
    quick_outline_target: QuickOutlineTarget,
    quick_outline_parse_inline: bool,
    inspector_edit_mode: bool,
    selected_view_group: Option<String>,
    editing_task: Option<TaskId>,
    inline_title_draft: String,
    request_inline_focus: bool,
    sidebar_filter_open: bool,
    sidebar_filter_contexts: BTreeSet<ContextId>,
    sidebar_filter_only_next: bool,
    sidebar_filter_show_actions: String,
    sidebar_filter_show_hierarchy: bool,
    sidebar_filter_hierarchy_override: bool,
    sidebar_filter_text_scope: String,
    sidebar_filter_context_op_and: bool,
    sidebar_filter_context_none: bool,
    sidebar_filter_include_closed_contexts: bool,
    sidebar_filter_flags: BTreeSet<FlagId>,
    sidebar_filter_flag_none: bool,
    sidebar_filter_start_from: Option<NaiveDate>,
    sidebar_filter_start_to: Option<NaiveDate>,
    sidebar_filter_hide_undated: bool,
    sidebar_filter_group_by: String,
    sidebar_filter_group_override: bool,
    sidebar_filter_sort_by: String,
    sidebar_filter_secondary_sort_by: String,
    collapsed_table_groups: BTreeSet<String>,
    collapsed_prop_sections: BTreeSet<String>,
    hide_completed: bool,
    focused_root: Option<TaskId>,
    nav_history: Vec<TaskId>,
    nav_history_idx: usize,
    action_mode: ActionQueryMode,
    profile_dirty: bool,
    search_text: String,
    quick_outline_text: String,
    export_text: String,
    show_report_modal: bool,
    report_title: String,
    report_scope_kind: usize,
    report_target_branch: Option<TaskId>,
    report_format: ReportFormat,
    report_include_notes: bool,
    report_include_contexts: bool,
    report_include_flags: bool,
    report_include_dates: bool,
    report_include_status: bool,
    report_include_effort: bool,
    report_include_priority: bool,
    report_hide_private: bool,
    report_show_hierarchy: bool,
    report_preview_text: String,
    report_save_path: String,
    saved_name: String,
    saved_text: String,
    saved_text_scope: TextScope,
    saved_sort_by: ViewSort,
    saved_secondary_sort_by: Option<ViewSort>,
    saved_group_by: ViewGroup,
    saved_group_name: String,
    saved_order: i32,
    saved_hotkey: String,
    saved_due_from: String,
    saved_due_to: String,
    saved_start_from: String,
    saved_start_to: String,
    saved_hide_undated: bool,
    saved_contexts: BTreeSet<ContextId>,
    saved_context_mode: ContextFilterMode,
    saved_context_none: bool,
    saved_include_closed_contexts: bool,
    saved_flags: BTreeSet<FlagId>,
    saved_flag_none: bool,
    saved_action_mode: Option<ActionQueryMode>,
    saved_statuses: Option<BTreeSet<TaskStatus>>,
    saved_goal: Option<GoalKind>,
    saved_starred: Option<bool>,
    saved_include_projects: bool,
    saved_include_folders: bool,
    saved_hierarchy: ViewHierarchy,
    selected: Option<TaskId>,
    expanded: BTreeSet<TaskId>,
    title_draft: String,
    notes_draft: String,
    notes_selection: Option<[usize; 2]>,
    start_draft: String,
    due_draft: String,
    reminder_draft: String,
    new_task_title: String,
    new_context_name: String,
    dependency_search: String,
    dependency_mode: DependencyMode,
    dependency_delay_days: u32,
    move_parent: Option<TaskId>,
    recurrence_kind: RecurrenceKind,
    recurrence_every: u32,
    recurrence_days: WeekdaySet,
    recurrence_policy: InvalidDatePolicy,
    recurrence_end_mode: RecurrenceEndMode,
    recurrence_end_count: u32,
    recurrence_end_date_draft: String,
    recurrence_subtask_reset: SubtaskResetMode,
    recurrence_trigger: RecurrenceTrigger,
    recurrence_create_completed_copy: bool,
    importance_draft: u8,
    urgency_draft: u8,
    effort_draft: String,
    review_date_draft: String,
    review_interval_draft: String,
    template_anchor_type: AnchorDateType,
    template_new_date_draft: String,
    calendar_year: i32,
    calendar_month: u32,
    inherit_parent_dates: bool,
    lead_time_preset: String,
    use_time: bool,
    lock_period: bool,
    start_time_hour: u8,
    start_time_min: u8,
    due_time_hour: u8,
    due_time_min: u8,
    reminder_time_hour: u8,
    reminder_time_min: u8,
    show_recurrence_editor: bool,
    review_every_count: u32,
    review_every_unit: String,
    effort_slider_val: u32,
    project_status_label: String,
    project_min_time: String,
    project_max_time: String,
    effort_min_time: String,
    effort_max_time: String,
    custom_formatting: bool,
    inherit_custom_formatting: bool,
    text_tag_draft: String,
    show_outline_ops: bool,
    dirty: bool,
    last_change: Instant,
    undo_baseline: Workspace,
    undo_history: UndoHistory,
    undo_changed: bool,
    undo_last_record: Option<Instant>,
    bookmarks: [Option<TaskId>; 10],
    show_bookmarks_window: bool,
    show_insert_task_link_modal: bool,
    insert_link_search: String,
    show_reminders_window: bool,
    show_reminder_alerts: bool,
    auto_open_reminders: bool,
    last_notified_reminders: BTreeSet<TaskId>,
    show_new_dashboard_modal: bool,
    new_dashboard_name: String,
    new_dashboard_columns: usize,
    new_dashboard_preset: String,
    show_manage_dashboards_modal: bool,
    show_triggers_modal: bool,
    editing_automation_rule: Option<AutomationRule>,
    notification_toasts: Vec<(String, Instant)>,
    test_automation_feedback: Option<String>,
    show_auto_formatting_modal: bool,
    editing_formatting_rule: Option<FormattingRule>,
    multi_selected: BTreeSet<TaskId>,
    cached_visible_ids: Vec<TaskId>,
    dragging_task: Option<TaskId>,
    drop_target: Option<DropTarget>,
    batch_due_date_draft: String,
    batch_start_date_draft: String,
    batch_importance_draft: u8,
    batch_urgency_draft: u8,
    batch_effort_draft: u32,
    batch_selected_flag: Option<FlagId>,
    batch_selected_context: Option<ContextId>,
    batch_selected_parent: Option<TaskId>,
    #[allow(dead_code)]
    native_menu: native_menu::NativeMenuBar,
    show_in_window_menu: bool,
    task_clipboard: Option<mlocraft_core::CopiedTasks>,
    show_rapid_task_entry: bool,
    rapid_task_title: String,
    rapid_task_parent: Option<TaskId>,
    is_fullscreen: bool,
    show_help_modal: bool,
    show_shortcuts_modal: bool,
    show_sync_log_modal: bool,
    show_about_modal: bool,
    sync_logs: Vec<String>,
}

#[derive(Clone)]
struct EditorSnapshot {
    is_dark: bool,
    sunken_bg: egui::Color32,
    border_col: egui::Color32,
    id: TaskId,
    kind: TaskKind,
    completed: bool,
    hide_in_actions: bool,
    do_not_archive: bool,
    goal: GoalKind,
    is_trashed: bool,
    selected_contexts: BTreeSet<ContextId>,
    dependencies: BTreeSet<TaskId>,
    project_mode: ProjectMode,
    recurrence: Option<mlocraft_core::Recurrence>,
    occurrences: Vec<mlocraft_core::OccurrenceRecord>,
    current_parent: Option<TaskId>,
    siblings: Vec<TaskId>,
    position: Option<usize>,
    current_flag: Option<FlagId>,
    today: NaiveDate,
    now: NaiveDateTime,
    start_date: Option<NaiveDate>,
    due_date: Option<NaiveDate>,
    completed_date: Option<NaiveDate>,
    reminder_at: Option<NaiveDateTime>,
    review_date: Option<NaiveDate>,
    created_at: Option<NaiveDateTime>,
    modified_at: Option<NaiveDateTime>,
    children_ids: Vec<TaskId>,
}

enum SyncEvent {
    Connected(sync::Bootstrap),
    Delta(sync::SyncDelta),
}

fn render_options_frame<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let border_color = if ui.visuals().dark_mode {
        egui::Color32::from_gray(65)
    } else {
        egui::Color32::from_gray(190)
    };
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0_f32, border_color))
        .inner_margin(egui::Margin::symmetric(14, 12))
        .corner_radius(egui::CornerRadius::ZERO)
        .show(ui, add_contents)
        .inner
}

fn render_tree_category_header(
    ui: &mut egui::Ui,
    expanded: &mut bool,
    selected: bool,
    title: &str,
) -> bool {
    let row_h = 22.0;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(200.0), row_h),
        egui::Sense::click(),
    );
    let painter = ui.painter();
    let mid_y = rect.center().y;

    let box_size = 9.0;
    let box_rect = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 9.0, mid_y),
        egui::vec2(box_size, box_size),
    );
    let box_stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_gray(120));
    painter.rect_stroke(
        box_rect,
        egui::CornerRadius::ZERO,
        box_stroke,
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(
        box_rect.shrink(1.0),
        egui::CornerRadius::ZERO,
        ui.visuals().window_fill(),
    );

    painter.line_segment(
        [
            egui::pos2(box_rect.left() + 2.0, mid_y),
            egui::pos2(box_rect.right() - 2.0, mid_y),
        ],
        box_stroke,
    );
    if !*expanded {
        painter.line_segment(
            [
                egui::pos2(box_rect.center().x, box_rect.top() + 2.0),
                egui::pos2(box_rect.center().x, box_rect.bottom() - 2.0),
            ],
            box_stroke,
        );
    }

    let text_x = rect.left() + 20.0;
    let text_color = if selected {
        ui.visuals().strong_text_color()
    } else {
        ui.visuals().text_color()
    };
    painter.text(
        egui::pos2(text_x, mid_y),
        egui::Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(12.5),
        text_color,
    );

    if resp.clicked() {
        *expanded = !*expanded;
        return true;
    }
    false
}

fn render_tree_child_item(ui: &mut egui::Ui, selected: bool, label: &str, is_last: bool) -> bool {
    let row_h = 19.0;
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(200.0), row_h),
        egui::Sense::click(),
    );
    let painter = ui.painter();
    let guide_x = rect.left() + 9.0;
    let text_x = rect.left() + 22.0;
    let mid_y = rect.center().y;
    let line_color = egui::Color32::from_gray(90);

    let bottom_y = if is_last { mid_y } else { rect.bottom() };
    painter.line_segment(
        [
            egui::pos2(guide_x, rect.top()),
            egui::pos2(guide_x, bottom_y),
        ],
        egui::Stroke::new(1.0_f32, line_color),
    );
    painter.line_segment(
        [egui::pos2(guide_x, mid_y), egui::pos2(text_x - 3.0, mid_y)],
        egui::Stroke::new(1.0_f32, line_color),
    );

    let text_color = if selected {
        if ui.visuals().dark_mode {
            egui::Color32::from_rgb(20, 20, 20)
        } else {
            egui::Color32::from_rgb(255, 255, 255)
        }
    } else {
        ui.visuals().text_color()
    };

    let galley = painter.layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(12.0),
        text_color,
    );
    let text_width = galley.size().x;
    let highlight_rect = egui::Rect::from_min_size(
        egui::pos2(text_x - 3.0, rect.top() + 1.0),
        egui::vec2(text_width + 6.0, row_h - 2.0),
    );

    if selected {
        let sel_bg = if ui.visuals().dark_mode {
            egui::Color32::from_rgb(240, 240, 240)
        } else {
            egui::Color32::from_rgb(0, 120, 215)
        };
        painter.rect_filled(highlight_rect, egui::CornerRadius::same(1), sel_bg);
    } else if resp.hovered() {
        painter.rect_filled(
            highlight_rect,
            egui::CornerRadius::same(1),
            ui.visuals().widgets.hovered.bg_fill.gamma_multiply(0.3),
        );
    }

    painter.galley(
        egui::pos2(text_x, mid_y - galley.size().y * 0.5),
        galley,
        egui::Color32::TRANSPARENT,
    );

    resp.clicked()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotesFormatAction {
    Bold,
    Italic,
    Highlight,
    Heading(usize),
    Normal,
    BulletList,
    Quote,
    CodeBlock,
}

pub fn apply_notes_format(
    text: &str,
    selection: Option<[usize; 2]>,
    action: NotesFormatAction,
) -> (String, [usize; 2]) {
    let chars: Vec<char> = text.chars().collect();
    let total_len = chars.len();
    let sel = match selection {
        Some([s, e]) => [s.min(total_len), e.min(total_len)],
        None => [total_len, total_len],
    };
    let start = sel[0].min(sel[1]);
    let end = sel[0].max(sel[1]);

    match action {
        NotesFormatAction::Bold => {
            if start < end {
                let sel_str: String = chars[start..end].iter().collect();
                if sel_str.starts_with("**")
                    && sel_str.ends_with("**")
                    && sel_str.chars().count() >= 4
                {
                    let unwrapped = &sel_str[2..sel_str.len() - 2];
                    let mut res: String = chars[..start].iter().collect();
                    res.push_str(unwrapped);
                    res.extend(chars[end..].iter());
                    let new_end = start + unwrapped.chars().count();
                    (res, [start, new_end])
                } else if start >= 2
                    && end + 2 <= total_len
                    && chars[start - 2] == '*'
                    && chars[start - 1] == '*'
                    && chars[end] == '*'
                    && chars[end + 1] == '*'
                {
                    let mut res: String = chars[..start - 2].iter().collect();
                    res.push_str(&sel_str);
                    res.extend(chars[end + 2..].iter());
                    let new_start = start - 2;
                    let new_end = new_start + sel_str.chars().count();
                    (res, [new_start, new_end])
                } else {
                    let mut res: String = chars[..start].iter().collect();
                    res.push_str("**");
                    res.push_str(&sel_str);
                    res.push_str("**");
                    res.extend(chars[end..].iter());
                    let new_end = start + sel_str.chars().count() + 4;
                    (res, [start, new_end])
                }
            } else {
                let mut res: String = chars[..start].iter().collect();
                res.push_str("**bold**");
                res.extend(chars[start..].iter());
                (res, [start + 2, start + 6])
            }
        }
        NotesFormatAction::Italic => {
            if start < end {
                let sel_str: String = chars[start..end].iter().collect();
                if sel_str.starts_with('*')
                    && sel_str.ends_with('*')
                    && !sel_str.starts_with("**")
                    && sel_str.chars().count() >= 2
                {
                    let unwrapped = &sel_str[1..sel_str.len() - 1];
                    let mut res: String = chars[..start].iter().collect();
                    res.push_str(unwrapped);
                    res.extend(chars[end..].iter());
                    let new_end = start + unwrapped.chars().count();
                    (res, [start, new_end])
                } else if start >= 1
                    && end < total_len
                    && chars[start - 1] == '*'
                    && chars[end] == '*'
                    && (start < 2 || chars[start - 2] != '*')
                    && (end + 1 == total_len || chars[end + 1] != '*')
                {
                    let mut res: String = chars[..start - 1].iter().collect();
                    res.push_str(&sel_str);
                    res.extend(chars[end + 1..].iter());
                    let new_start = start - 1;
                    let new_end = new_start + sel_str.chars().count();
                    (res, [new_start, new_end])
                } else {
                    let mut res: String = chars[..start].iter().collect();
                    res.push('*');
                    res.push_str(&sel_str);
                    res.push('*');
                    res.extend(chars[end..].iter());
                    let new_end = start + sel_str.chars().count() + 2;
                    (res, [start, new_end])
                }
            } else {
                let mut res: String = chars[..start].iter().collect();
                res.push_str("*italic*");
                res.extend(chars[start..].iter());
                (res, [start + 1, start + 7])
            }
        }
        NotesFormatAction::Highlight => {
            if start < end {
                let sel_str: String = chars[start..end].iter().collect();
                if sel_str.starts_with("<u>")
                    && sel_str.ends_with("</u>")
                    && sel_str.chars().count() >= 7
                {
                    let unwrapped = &sel_str[3..sel_str.len() - 4];
                    let mut res: String = chars[..start].iter().collect();
                    res.push_str(unwrapped);
                    res.extend(chars[end..].iter());
                    let new_end = start + unwrapped.chars().count();
                    (res, [start, new_end])
                } else if sel_str.starts_with("==")
                    && sel_str.ends_with("==")
                    && sel_str.chars().count() >= 4
                {
                    let unwrapped = &sel_str[2..sel_str.len() - 2];
                    let mut res: String = chars[..start].iter().collect();
                    res.push_str(unwrapped);
                    res.extend(chars[end..].iter());
                    let new_end = start + unwrapped.chars().count();
                    (res, [start, new_end])
                } else {
                    let mut res: String = chars[..start].iter().collect();
                    res.push_str("<u>");
                    res.push_str(&sel_str);
                    res.push_str("</u>");
                    res.extend(chars[end..].iter());
                    let new_end = start + sel_str.chars().count() + 7;
                    (res, [start, new_end])
                }
            } else {
                let mut res: String = chars[..start].iter().collect();
                res.push_str("<u>text</u>");
                res.extend(chars[start..].iter());
                (res, [start + 3, start + 7])
            }
        }
        NotesFormatAction::Heading(level) => {
            let h_level = level.clamp(1, 6);
            let h_prefix = "#".repeat(h_level);
            let line_start = chars[..start]
                .iter()
                .rposition(|&c| c == '\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            let line_end = chars[end..]
                .iter()
                .position(|&c| c == '\n')
                .map(|p| end + p)
                .unwrap_or(total_len);

            let block: String = chars[line_start..line_end].iter().collect();
            let mut new_lines = Vec::new();
            for l in block.split('\n') {
                let trimmed_start = l.trim_start();
                let leading_ws = &l[..l.len() - trimmed_start.len()];
                let stripped = if trimmed_start.starts_with('#') {
                    trimmed_start.trim_start_matches('#').trim_start()
                } else {
                    trimmed_start
                };
                new_lines.push(format!("{leading_ws}{h_prefix} {stripped}"));
            }
            let replaced = new_lines.join("\n");
            let mut res: String = chars[..line_start].iter().collect();
            res.push_str(&replaced);
            res.extend(chars[line_end..].iter());
            let new_end = line_start + replaced.chars().count();
            (res, [line_start, new_end])
        }
        NotesFormatAction::Normal => {
            let line_start = chars[..start]
                .iter()
                .rposition(|&c| c == '\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            let line_end = chars[end..]
                .iter()
                .position(|&c| c == '\n')
                .map(|p| end + p)
                .unwrap_or(total_len);

            let block: String = chars[line_start..line_end].iter().collect();
            let mut new_lines = Vec::new();
            for l in block.split('\n') {
                let trimmed_start = l.trim_start();
                let leading_ws = &l[..l.len() - trimmed_start.len()];
                let mut stripped = trimmed_start;
                if stripped.starts_with('#') {
                    stripped = stripped.trim_start_matches('#').trim_start();
                } else if stripped.starts_with("- ")
                    || stripped.starts_with("* ")
                    || stripped.starts_with("+ ")
                    || stripped.starts_with("> ")
                {
                    stripped = stripped[2..].trim_start();
                }
                new_lines.push(format!("{leading_ws}{stripped}"));
            }
            let replaced = new_lines.join("\n");
            let mut res: String = chars[..line_start].iter().collect();
            res.push_str(&replaced);
            res.extend(chars[line_end..].iter());
            let new_end = line_start + replaced.chars().count();
            (res, [line_start, new_end])
        }
        NotesFormatAction::BulletList => {
            let line_start = chars[..start]
                .iter()
                .rposition(|&c| c == '\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            let line_end = chars[end..]
                .iter()
                .position(|&c| c == '\n')
                .map(|p| end + p)
                .unwrap_or(total_len);

            let block: String = chars[line_start..line_end].iter().collect();
            let mut new_lines = Vec::new();
            for l in block.split('\n') {
                let trimmed_start = l.trim_start();
                let leading_ws = &l[..l.len() - trimmed_start.len()];
                if let Some(rest) = trimmed_start
                    .strip_prefix("- ")
                    .or_else(|| trimmed_start.strip_prefix("* "))
                {
                    new_lines.push(format!("{leading_ws}{rest}"));
                } else {
                    new_lines.push(format!("{leading_ws}- {trimmed_start}"));
                }
            }
            let replaced = new_lines.join("\n");
            let mut res: String = chars[..line_start].iter().collect();
            res.push_str(&replaced);
            res.extend(chars[line_end..].iter());
            let new_end = line_start + replaced.chars().count();
            (res, [line_start, new_end])
        }
        NotesFormatAction::Quote => {
            let line_start = chars[..start]
                .iter()
                .rposition(|&c| c == '\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            let line_end = chars[end..]
                .iter()
                .position(|&c| c == '\n')
                .map(|p| end + p)
                .unwrap_or(total_len);

            let block: String = chars[line_start..line_end].iter().collect();
            let mut new_lines = Vec::new();
            for l in block.split('\n') {
                let trimmed_start = l.trim_start();
                let leading_ws = &l[..l.len() - trimmed_start.len()];
                if let Some(rest) = trimmed_start.strip_prefix("> ") {
                    new_lines.push(format!("{leading_ws}{rest}"));
                } else {
                    new_lines.push(format!("{leading_ws}> {trimmed_start}"));
                }
            }
            let replaced = new_lines.join("\n");
            let mut res: String = chars[..line_start].iter().collect();
            res.push_str(&replaced);
            res.extend(chars[line_end..].iter());
            let new_end = line_start + replaced.chars().count();
            (res, [line_start, new_end])
        }
        NotesFormatAction::CodeBlock => {
            if start < end {
                let sel_str: String = chars[start..end].iter().collect();
                let mut res: String = chars[..start].iter().collect();
                res.push_str("```\n");
                res.push_str(&sel_str);
                res.push_str("\n```");
                res.extend(chars[end..].iter());
                let new_end = start + sel_str.chars().count() + 8;
                (res, [start, new_end])
            } else {
                let mut res: String = chars[..start].iter().collect();
                res.push_str("```\ncode\n```");
                res.extend(chars[start..].iter());
                (res, [start + 4, start + 8])
            }
        }
    }
}

impl eframe::App for DesktopApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.sync_receiver.is_some() {
            self.commit_undo_snapshot();
            self.persist(true);
            self.poll_sync_result();
        }
        #[cfg(target_os = "macos")]
        {
            while let Ok(event) = muda::MenuEvent::receiver().try_recv() {
                self.handle_menu_string_id(event.id.0.as_str(), ctx);
            }
        }

        let filter_before = self.capture_tab_filter();
        apply_theme(ctx, self.theme);
        let (do_redo, do_undo, do_f2, do_f8, do_new, do_open, do_save, do_dashboards) = ctx
            .input_mut(|i| {
                let redo = i.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                    egui::Key::Z,
                ) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y);
                let undo = i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z);
                let f2 = i.consume_key(egui::Modifiers::NONE, egui::Key::F2);
                let f8 = i.consume_key(egui::Modifiers::NONE, egui::Key::F8);
                let new_ws = i.consume_key(egui::Modifiers::COMMAND, egui::Key::N);
                let open_ws = i.consume_key(egui::Modifiers::COMMAND, egui::Key::O);
                let save_ws = i.consume_key(egui::Modifiers::COMMAND, egui::Key::S);
                let dashboards = i.consume_key(
                    egui::Modifiers::COMMAND | egui::Modifiers::ALT,
                    egui::Key::D,
                );
                (redo, undo, f2, f8, new_ws, open_ws, save_ws, dashboards)
            });
        if !ctx.wants_keyboard_input() {
            if do_redo {
                self.redo();
            } else if do_undo {
                self.undo();
            } else if do_f2 && self.save_enabled {
                if let Some(id) = self.selected {
                    if let Some(task) = self.workspace.tasks.get(&id) {
                        if task.deleted_at.is_none() {
                            self.editing_task = Some(id);
                            self.inline_title_draft = task.title.clone();
                            self.request_inline_focus = true;
                        }
                    }
                }
            } else if do_f8 {
                self.open_manage_contexts();
            } else if do_new {
                self.open_file_modal(FileModalMode::New);
            } else if do_open {
                self.open_file_modal(FileModalMode::Open);
            } else if do_save && self.save_enabled {
                self.commit_undo_snapshot();
                self.dirty = true;
                self.persist(true);
                self.persist_profile();
                self.notice = Some(format!("Saved {}.", self.file_path.display()));
            } else if do_dashboards {
                if let View::Dashboard(_) = self.view {
                    self.set_view(View::Outline);
                } else if let Some((first_id, _)) = self.workspace.dashboards.iter().next() {
                    self.set_view(View::Dashboard(*first_id));
                } else {
                    self.show_manage_dashboards_modal = true;
                }
            }
        }

        egui::TopBottomPanel::top("top_panel")
            .show_separator_line(true)
            .show(ctx, |ui| {
                if self.show_in_window_menu {
                    self.menu_bar(ui);
                }
                self.top_bar(ctx, ui);
            });

        egui::TopBottomPanel::bottom("status_bar")
            .show_separator_line(true)
            .show(ctx, |ui| {
                self.status_bar(ui);
            });

        if self.show_views_pane {
            egui::SidePanel::left("navigation")
                .resizable(true)
                .default_width(240.0)
                .width_range(200.0..=380.0)
                .frame(
                    egui::Frame::new()
                        .fill(match self.theme {
                            AppTheme::Light => egui::Color32::from_rgb(232, 234, 235),
                            AppTheme::Dark => egui::Color32::from_rgb(54, 56, 57),
                        })
                        .inner_margin(egui::Margin::ZERO),
                )
                .show(ctx, |ui| self.nav(ui));
        }

        if self.show_inspector {
            egui::SidePanel::right("inspector")
                .resizable(true)
                .default_width(290.0)
                .width_range(250.0..=450.0)
                .frame(
                    egui::Frame::new()
                        .fill(match self.theme {
                            AppTheme::Light => egui::Color32::from_rgb(236, 238, 241),
                            AppTheme::Dark => egui::Color32::from_rgb(46, 48, 50),
                        })
                        .inner_margin(egui::Margin::ZERO),
                )
                .show(ctx, |ui| {
                    if !self.save_enabled {
                        ui.colored_label(
                            egui::Color32::from_rgb(180, 90, 20),
                            "Read-only: restore the backup or save a separate copy first.",
                        );
                    }
                    ui.add_enabled_ui(self.save_enabled, |ui| self.inspector(ui));
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(notice) = self.notice.clone() {
                let notice_bg = match self.theme {
                    AppTheme::Light => egui::Color32::from_rgb(254, 243, 199),
                    AppTheme::Dark => egui::Color32::from_rgb(69, 45, 15),
                };
                egui::Frame::new()
                    .fill(notice_bg)
                    .corner_radius(egui::CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.colored_label(egui::Color32::from_rgb(180, 70, 30), notice);
                        if !self.save_enabled
                            && self.backup_available
                            && ui.button("Restore .bak (replaces primary file)").clicked()
                        {
                            self.restore_backup();
                        }
                    });
                ui.add_space(4.0);
            }
            self.task_list(ui);
        });

        if self.capture_tab_filter() != filter_before {
            self.profile_dirty = true;
        }
        self.render_modals(ctx);
        self.commit_undo_snapshot();
        self.persist(false);
        self.persist_profile();
        if self.sync_token.is_some()
            && self.sync_receiver.is_none()
            && self
                .sync_last_attempt
                .is_none_or(|at| at.elapsed() >= Duration::from_secs(30))
        {
            self.start_sync(ctx);
        }
        if self.dirty && self.save_enabled {
            ctx.request_repaint_after(Duration::from_millis(750));
        } else {
            // Keeps the Missed Reminders badge current without user input.
            ctx.request_repaint_after(Duration::from_secs(30));
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.persist(true);
        self.persist_profile();
    }
}

#[cfg(test)]
mod tests;
