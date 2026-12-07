use super::*;

pub(super) fn apply_theme(ctx: &egui::Context, theme: AppTheme) {
    let visuals = match theme {
        AppTheme::Light => {
            let mut v = egui::Visuals::light();
            v.panel_fill = egui::Color32::from_rgb(246, 248, 250);
            v.window_fill = egui::Color32::from_rgb(255, 255, 255);
            v.faint_bg_color = egui::Color32::from_rgb(249, 250, 251);
            v.extreme_bg_color = egui::Color32::from_rgb(255, 255, 255);
            v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(246, 248, 250);
            v.widgets.noninteractive.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(30, 41, 59));
            v.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(226, 232, 240));

            v.widgets.inactive.bg_fill = egui::Color32::from_rgb(255, 255, 255);
            v.widgets.inactive.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(51, 65, 85));
            v.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(218, 224, 233));
            v.widgets.inactive.corner_radius = egui::CornerRadius::same(4);

            v.widgets.hovered.bg_fill = egui::Color32::from_rgb(238, 242, 246);
            v.widgets.hovered.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(15, 23, 42));
            v.widgets.hovered.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(148, 163, 184));
            v.widgets.hovered.corner_radius = egui::CornerRadius::same(4);

            v.widgets.active.bg_fill = egui::Color32::from_rgb(222, 240, 203);
            v.widgets.active.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(15, 23, 42));
            v.widgets.active.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(104, 159, 56));
            v.widgets.active.corner_radius = egui::CornerRadius::same(4);

            v.selection.bg_fill = egui::Color32::from_rgb(222, 240, 203);
            v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(104, 159, 56));
            v
        }
        AppTheme::Dark => {
            let mut v = egui::Visuals::dark();
            v.panel_fill = egui::Color32::from_rgb(43, 43, 43);
            v.window_fill = egui::Color32::from_rgb(39, 39, 39);
            v.faint_bg_color = egui::Color32::from_rgb(45, 45, 45);
            v.extreme_bg_color = egui::Color32::from_rgb(30, 30, 30);
            v.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(43, 43, 43);
            v.widgets.noninteractive.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(241, 245, 249));
            v.widgets.noninteractive.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(74, 74, 74));

            v.widgets.inactive.bg_fill = egui::Color32::from_rgb(54, 54, 54);
            v.widgets.inactive.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(226, 232, 240));
            v.widgets.inactive.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(80, 80, 80));
            v.widgets.inactive.corner_radius = egui::CornerRadius::same(4);

            v.widgets.hovered.bg_fill = egui::Color32::from_rgb(68, 68, 68);
            v.widgets.hovered.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 255, 255));
            v.widgets.hovered.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(104, 104, 104));
            v.widgets.hovered.corner_radius = egui::CornerRadius::same(4);

            v.widgets.active.bg_fill = egui::Color32::from_rgb(38, 62, 36);
            v.widgets.active.fg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(255, 255, 255));
            v.widgets.active.bg_stroke =
                egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(132, 204, 22));
            v.widgets.active.corner_radius = egui::CornerRadius::same(4);

            v.selection.bg_fill = egui::Color32::from_rgb(38, 62, 36);
            v.selection.stroke = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(132, 204, 22));
            v
        }
    };
    ctx.set_visuals(visuals);
}

pub(super) fn data_file_path() -> PathBuf {
    if let Some(override_path) = std::env::var_os("MLOCRAFT_DATA_FILE") {
        return PathBuf::from(override_path);
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(app_data) = std::env::var_os("APPDATA") {
            return PathBuf::from(app_data)
                .join("MLoCraft")
                .join("workspace.json");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join("Library/Application Support/MLoCraft/workspace.json");
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(data_home) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(data_home).join("mlocraft/workspace.json");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".local/share/mlocraft/workspace.json");
        }
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("mlocraft-workspace.json")
}

pub(super) fn backup_file_path(path: &std::path::Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".bak");
    PathBuf::from(name)
}

pub(super) fn profile_file_path(path: &std::path::Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".profile.json");
    PathBuf::from(name)
}

pub(super) fn profile_tabs(
    profile: &DesktopProfile,
    workspace: &Workspace,
) -> (Vec<TabState>, usize) {
    let mut tabs = if profile.tabs.is_empty() {
        let first_view = profile
            .selected_saved_view
            .map(ViewId)
            .filter(|id| workspace.views.contains_key(id))
            .map_or(View::Outline, View::Saved);
        let second_view = if first_view == View::Actions {
            View::Outline
        } else {
            View::Actions
        };
        let mut first = TabState::new(first_view);
        first.title = "Outline (planning)".into();
        if first_view == View::Outline {
            expand_root_branches(&mut first, workspace);
        }
        vec![first, TabState::new(second_view)]
    } else {
        profile.tabs.clone()
    };
    for tab in &mut tabs {
        tab.validate(workspace);
    }
    let active_tab = profile.active_tab.min(tabs.len() - 1);
    (tabs, active_tab)
}

pub(super) fn load_profile(
    path: &std::path::Path,
    workspace: &Workspace,
) -> (Vec<TabState>, usize, AppTheme, bool) {
    let profile = std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok());
    if let Some(profile) = profile {
        let (tabs, active_tab) = profile_tabs(&profile, workspace);
        (tabs, active_tab, profile.theme, profile.show_inspector)
    } else {
        let mut outline = TabState::new(View::Outline);
        expand_root_branches(&mut outline, workspace);
        (
            vec![outline, TabState::new(View::Actions)],
            0,
            AppTheme::Dark,
            true,
        )
    }
}

pub(super) fn load_column_prefs(path: &std::path::Path) -> ColumnPrefs {
    std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
        .map_or_else(ColumnPrefs::default, |profile| profile.columns)
}

pub(super) fn load_appearance_prefs(path: &std::path::Path) -> AppearancePrefs {
    std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
        .map_or_else(AppearancePrefs::default, |profile| profile.appearance)
}

pub(super) fn load_views_prefs(path: &std::path::Path) -> ViewsPrefs {
    std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
        .map_or_else(ViewsPrefs::default, |profile| profile.views_prefs)
}

pub(super) fn load_views_pane_pref(path: &std::path::Path) -> bool {
    std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
        .is_none_or(|profile| profile.show_views_pane)
}

pub(super) fn load_recent_files(path: &std::path::Path) -> Vec<PathBuf> {
    std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
        .map_or_else(Vec::new, |profile| profile.recent_files)
}

pub(super) fn load_bookmarks(
    path: &std::path::Path,
    workspace: &Workspace,
) -> [Option<TaskId>; 10] {
    let mut bookmarks: [Option<TaskId>; 10] = Default::default();
    if let Some(profile) = std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
    {
        for (i, opt) in profile.bookmarks.into_iter().enumerate().take(10) {
            if let Some(id) = opt {
                if let Some(task) = workspace.tasks.get(&id) {
                    if task.deleted_at.is_none() {
                        bookmarks[i] = Some(id);
                    }
                }
            }
        }
    }
    bookmarks
}

pub(super) fn load_reminder_prefs(path: &std::path::Path) -> (bool, bool) {
    std::fs::read(profile_file_path(path))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<DesktopProfile>(&bytes).ok())
        .map_or((true, false), |p| {
            (p.show_reminder_alerts, p.auto_open_reminders)
        })
}

pub(super) fn push_unique_recent(list: &mut Vec<PathBuf>, path: PathBuf) {
    list.retain(|existing| existing != &path);
    list.insert(0, path);
    list.truncate(10);
}

pub(super) fn expand_root_branches(tab: &mut TabState, workspace: &Workspace) {
    for id in &workspace.roots {
        if workspace.tasks.get(id).is_some_and(|task| {
            task.deleted_at.is_none()
                && !visible_children(workspace, &task.children, false).is_empty()
        }) {
            tab.expanded.insert(*id);
        }
    }
}

pub(super) fn visible_children(
    workspace: &Workspace,
    children: &[TaskId],
    include_trashed: bool,
) -> Vec<TaskId> {
    children
        .iter()
        .copied()
        .filter(|id| {
            workspace
                .tasks
                .get(id)
                .is_some_and(|task| include_trashed || task.deleted_at.is_none())
        })
        .collect()
}

pub(super) fn due_soon_ids(workspace: &Workspace, today: NaiveDate) -> Vec<TaskId> {
    let end = today + ChronoDuration::days(7);
    let mut ids: Vec<_> = workspace
        .tasks
        .values()
        .filter(|task| {
            task.kind == TaskKind::Task
                && task.status == TaskStatus::Active
                && task.deleted_at.is_none()
                && task.dates.due.is_some_and(|due| due >= today && due <= end)
        })
        .map(|task| task.id)
        .collect();
    ids.sort_by_key(|id| workspace.tasks[id].dates.due);
    ids
}

pub(super) fn completed_recently_ids(workspace: &Workspace, today: NaiveDate) -> Vec<TaskId> {
    let start = today - ChronoDuration::days(7);
    let mut ids: Vec<_> = workspace
        .tasks
        .values()
        .filter(|task| {
            task.status == TaskStatus::Completed
                && task.deleted_at.is_none()
                && task
                    .dates
                    .completed
                    .is_some_and(|date| date >= start && date <= today)
        })
        .map(|task| task.id)
        .collect();
    ids.sort_by_key(|id| std::cmp::Reverse(workspace.tasks[id].dates.completed));
    ids
}

pub(super) fn grouped_action_ids(
    workspace: &Workspace,
    today: NaiveDate,
    by_context: bool,
) -> BTreeMap<String, Vec<TaskId>> {
    let mut groups: BTreeMap<String, Vec<TaskId>> = BTreeMap::new();
    for id in workspace.query_actions(ActionQueryMode::Active, today) {
        let task = &workspace.tasks[&id];
        let names = if by_context {
            let mut names: Vec<_> = task
                .contexts
                .iter()
                .filter_map(|id| {
                    workspace
                        .contexts
                        .get(id)
                        .map(|context| context.name.clone())
                })
                .collect();
            if names.is_empty() {
                names.push("(No Context)".into());
            }
            names
        } else {
            vec![nearest_project_name(workspace, id)]
        };
        for name in names {
            groups.entry(name).or_default().push(id);
        }
    }
    groups
}

pub(super) fn nearest_project_name(workspace: &Workspace, id: TaskId) -> String {
    let mut current = Some(id);
    while let Some(task_id) = current {
        let Some(task) = workspace.tasks.get(&task_id) else {
            break;
        };
        if task.kind == TaskKind::Project {
            return task.title.clone();
        }
        current = task.parent;
    }
    "(No Project)".to_owned()
}

pub(super) fn expand_filtered_tree_ancestors(
    expanded: &mut BTreeSet<TaskId>,
    tree: &FilteredTree,
    workspace: &Workspace,
) {
    for &id in &tree.direct_matches {
        let mut curr = workspace.tasks.get(&id).and_then(|t| t.parent);
        while let Some(parent_id) = curr {
            expanded.insert(parent_id);
            curr = workspace.tasks.get(&parent_id).and_then(|t| t.parent);
        }
    }
}

pub(super) fn filtered_tree_ids(
    workspace: &Workspace,
    roots: &[TaskId],
    mut matches: impl FnMut(TaskId) -> bool,
) -> Vec<TaskId> {
    fn visit(
        workspace: &Workspace,
        id: TaskId,
        matches: &mut impl FnMut(TaskId) -> bool,
        result: &mut Vec<TaskId>,
    ) {
        let Some(task) = workspace.tasks.get(&id) else {
            return;
        };
        if task.deleted_at.is_some() {
            return;
        }
        if matches(id) {
            result.push(id);
        }
        for child in &task.children {
            visit(workspace, *child, matches, result);
        }
    }

    let mut result = Vec::new();
    for root in roots {
        visit(workspace, *root, &mut matches, &mut result);
    }
    result
}

pub(super) fn action_filter_ids(
    workspace: &Workspace,
    show_actions: &str,
    only_next: bool,
    today: NaiveDate,
    include_closed_contexts: bool,
) -> Option<BTreeSet<TaskId>> {
    let mode = if only_next {
        Some(ActionQueryMode::Next)
    } else {
        match show_actions {
            "Active" => Some(ActionQueryMode::Active),
            "Available" => Some(ActionQueryMode::Available),
            "Next Actions" => Some(ActionQueryMode::Next),
            "Completed" => Some(ActionQueryMode::Completed),
            _ => None,
        }
    };
    mode.map(|mode| {
        workspace
            .query_actions_ext(mode, today, include_closed_contexts)
            .into_iter()
            .collect()
    })
}

pub(super) fn view_group_label(group: ViewGroup) -> &'static str {
    match group {
        ViewGroup::None => "(none)",
        ViewGroup::Context => "Context",
        ViewGroup::Project => "Project",
        ViewGroup::Folder => "Folder",
        ViewGroup::Flag => "Flag",
        ViewGroup::Goal => "Goal",
        ViewGroup::ProjectStatus => "Project Status",
    }
}

pub(super) fn view_group_from_label(label: &str) -> ViewGroup {
    match label {
        "Context" => ViewGroup::Context,
        "Project" => ViewGroup::Project,
        "Folder" => ViewGroup::Folder,
        "Flag" => ViewGroup::Flag,
        "Goal" => ViewGroup::Goal,
        "Project Status" => ViewGroup::ProjectStatus,
        _ => ViewGroup::None,
    }
}

pub(super) fn view_sort_label(sort: ViewSort) -> &'static str {
    match sort {
        ViewSort::Default => "Default order",
        ViewSort::DueDate => "Due Date",
        ViewSort::StartDate => "Start Date",
        ViewSort::Priority => "Priority",
        ViewSort::Importance => "Importance",
        ViewSort::Urgency => "Urgency",
        ViewSort::Caption => "Caption (A-Z)",
        ViewSort::Starred => "Starred",
        ViewSort::ReviewDate => "Review Date",
        ViewSort::Created => "Created Date",
        ViewSort::Modified => "Modified Date",
    }
}

pub(super) fn view_sort_from_label(label: &str) -> ViewSort {
    match label {
        "Due Date" => ViewSort::DueDate,
        "Start Date" => ViewSort::StartDate,
        "Priority" | "Computed-Score" => ViewSort::Priority,
        "Importance" => ViewSort::Importance,
        "Urgency" => ViewSort::Urgency,
        "Caption (A-Z)" => ViewSort::Caption,
        "Starred" => ViewSort::Starred,
        "Review Date" => ViewSort::ReviewDate,
        "Created Date" => ViewSort::Created,
        "Modified Date" => ViewSort::Modified,
        _ => ViewSort::Default,
    }
}

pub(super) fn parse_optional_date(value: &str) -> Result<Option<NaiveDate>, ()> {
    let value = value.trim();
    if value.is_empty() {
        Ok(None)
    } else {
        NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| ())
    }
}

pub(super) fn parse_optional_datetime(value: &str) -> Result<Option<chrono::NaiveDateTime>, ()> {
    let value = value.trim();
    if value.is_empty() {
        Ok(None)
    } else {
        chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M")
            .map(Some)
            .map_err(|_| ())
    }
}

pub(super) fn status_label(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Active => "active",
        TaskStatus::Completed => "completed",
        TaskStatus::Canceled => "canceled",
    }
}

pub(super) fn kind_is_actionable(kind: TaskKind) -> bool {
    kind == TaskKind::Task
}

pub(super) fn relative_age(now: chrono::NaiveDateTime, then: chrono::NaiveDateTime) -> String {
    let minutes = (now - then).num_minutes();
    let plural = |n: i64, unit: &str| format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" });
    match minutes {
        i64::MIN..=0 => "just now".to_owned(),
        1..=59 => plural(minutes, "minute"),
        60..=1439 => plural(minutes / 60, "hour"),
        _ => plural(minutes / 1440, "day"),
    }
}

pub(super) fn flag_color_rgb(color: FlagColor) -> egui::Color32 {
    match color {
        FlagColor::Red => egui::Color32::from_rgb(239, 68, 68),
        FlagColor::Green => egui::Color32::from_rgb(34, 197, 94),
        FlagColor::Blue => egui::Color32::from_rgb(59, 130, 246),
        FlagColor::Yellow => egui::Color32::from_rgb(234, 179, 8),
        FlagColor::Orange => egui::Color32::from_rgb(249, 115, 22),
        FlagColor::Pink => egui::Color32::from_rgb(236, 72, 153),
        FlagColor::Purple => egui::Color32::from_rgb(168, 85, 247),
    }
}

pub(super) fn paint_flag_icon(painter: &egui::Painter, rect: egui::Rect, color: egui::Color32) {
    let pole_top = egui::pos2(rect.left() + 2.0, rect.top() + 2.0);
    let pole_bottom = egui::pos2(rect.left() + 2.0, rect.bottom() - 2.0);
    painter.line_segment([pole_top, pole_bottom], egui::Stroke::new(1.5_f32, color));
    let banner = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 3.0, rect.top() + 2.0),
        egui::pos2(rect.right() - 1.0, rect.center().y + 1.0),
    );
    painter.rect_filled(banner, egui::CornerRadius::same(1), color);
}

pub(super) fn paint_filled_folder_icon(
    painter: &egui::Painter,
    rect: egui::Rect,
    color: egui::Color32,
) {
    let tab = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 1.0, rect.top() + 1.5),
        egui::pos2(rect.left() + 6.5, rect.top() + 4.5),
    );
    let body = egui::Rect::from_min_max(
        egui::pos2(rect.left() + 1.0, rect.top() + 3.5),
        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.5),
    );
    painter.rect_filled(tab, egui::CornerRadius::same(1), color);
    painter.rect_filled(body, egui::CornerRadius::same(1), color);
}

pub(super) fn render_markdown_notes(ui: &mut egui::Ui, notes: &str) -> Option<TaskId> {
    let mut clicked_task = None;
    for line in notes.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            ui.add_space(4.0);
        } else if let Some(h) = trimmed.strip_prefix("###### ") {
            ui.label(egui::RichText::new(h).strong().size(11.5));
        } else if let Some(h) = trimmed.strip_prefix("##### ") {
            ui.label(egui::RichText::new(h).strong().size(12.0));
        } else if let Some(h) = trimmed.strip_prefix("#### ") {
            ui.label(egui::RichText::new(h).strong().size(13.0));
        } else if let Some(h) = trimmed.strip_prefix("### ") {
            ui.label(egui::RichText::new(h).strong().size(14.0));
        } else if let Some(h) = trimmed.strip_prefix("## ") {
            ui.label(egui::RichText::new(h).strong().size(15.5));
        } else if let Some(h) = trimmed.strip_prefix("# ") {
            ui.label(egui::RichText::new(h).strong().size(17.0));
        } else if let Some(q) = trimmed.strip_prefix("> ") {
            ui.horizontal(|ui| {
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(
                        egui::pos2(ui.cursor().left(), ui.cursor().top()),
                        egui::vec2(3.0, 16.0),
                    ),
                    egui::CornerRadius::ZERO,
                    ui.visuals().weak_text_color(),
                );
                ui.add_space(8.0);
                if let Some(target) = render_inline_markdown(ui, q) {
                    clicked_task = Some(target);
                }
            });
        } else if let Some(bullet) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            ui.horizontal_wrapped(|ui| {
                ui.label("•");
                if let Some(target) = render_inline_markdown(ui, bullet) {
                    clicked_task = Some(target);
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                if let Some(target) = render_inline_markdown(ui, trimmed) {
                    clicked_task = Some(target);
                }
            });
        }
    }
    clicked_task
}

pub(super) fn parse_task_id_from_url(url: &str) -> Option<TaskId> {
    let patterns = ["mlocraft://task/", "mlocraft:task:", "task://", "task:"];
    for pat in patterns {
        if let Some(suffix) = url.strip_prefix(pat) {
            let digits_end = suffix
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(suffix.len());
            if digits_end > 0 {
                if let Ok(num) = suffix[..digits_end].parse::<u64>() {
                    return Some(TaskId(num));
                }
            }
        }
    }
    None
}

pub(super) fn render_inline_markdown(ui: &mut egui::Ui, mut text: &str) -> Option<TaskId> {
    let mut clicked_task = None;

    while !text.is_empty() {
        // Look for markdown image ![alt](url)
        if let Some(start_bang) = text.find("![") {
            let start_bracket = start_bang + 1;
            if let Some(mid) = text[start_bracket..].find("](") {
                let end_alt = start_bracket + mid;
                let url_start = end_alt + 2;
                if let Some(end_paren) = text[url_start..].find(')') {
                    let end_url = url_start + end_paren;
                    let before = &text[..start_bang];
                    if !before.is_empty() {
                        render_styled_text(ui, before);
                    }
                    let alt = &text[start_bracket + 1..end_alt];
                    let url = &text[url_start..end_url];
                    ui.label(egui::RichText::new(format!("🖼 {alt}")).weak().underline())
                        .on_hover_text(format!("Image: {url}"));
                    text = &text[end_url + 1..];
                    continue;
                }
            }
        }

        // Look for markdown link [label](url)
        if let Some(start_bracket) = text.find('[') {
            if let Some(mid) = text[start_bracket..].find("](") {
                let end_label = start_bracket + mid;
                let url_start = end_label + 2;
                if let Some(end_paren) = text[url_start..].find(')') {
                    let end_url = url_start + end_paren;

                    // Render text before '['
                    let before = &text[..start_bracket];
                    if !before.is_empty() {
                        render_styled_text(ui, before);
                    }

                    let label = &text[start_bracket + 1..end_label];
                    let url = &text[url_start..end_url];

                    if let Some(task_id) = parse_task_id_from_url(url) {
                        let resp = ui.link(egui::RichText::new(label).underline());
                        if resp.clicked() {
                            clicked_task = Some(task_id);
                        }
                        resp.on_hover_text(format!("Jump to task #{}", task_id.0));
                    } else if url.starts_with("http://")
                        || url.starts_with("https://")
                        || url.starts_with("file://")
                    {
                        ui.hyperlink_to(label, url);
                    } else {
                        let resp = ui.link(egui::RichText::new(label).underline());
                        if resp.clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        }
                    }

                    text = &text[end_url + 1..];
                    continue;
                }
            }
        }

        // Look for bare task or web links
        let bare_patterns = [
            "https://",
            "http://",
            "file://",
            "mlocraft://task/",
            "task:",
        ];
        let mut best_bare: Option<(usize, &str)> = None;
        for pat in bare_patterns {
            if let Some(pos) = text.find(pat) {
                match best_bare {
                    None => best_bare = Some((pos, pat)),
                    Some((best_pos, _)) if pos < best_pos => best_bare = Some((pos, pat)),
                    _ => {}
                }
            }
        }

        if let Some((pos, _)) = best_bare {
            let before = &text[..pos];
            if !before.is_empty() {
                render_styled_text(ui, before);
            }
            let link_start = pos;
            let link_end = text[link_start..]
                .find(|c: char| c.is_whitespace() || c == ')' || c == '>')
                .map_or(text.len(), |p| link_start + p);
            let url = &text[link_start..link_end];

            if let Some(task_id) = parse_task_id_from_url(url) {
                let resp = ui.link(egui::RichText::new(url).underline());
                if resp.clicked() {
                    clicked_task = Some(task_id);
                }
                resp.on_hover_text(format!("Jump to task #{}", task_id.0));
            } else {
                ui.hyperlink(url);
            }

            text = &text[link_end..];
            continue;
        }

        // No more links: render remainder with styles
        render_styled_text(ui, text);
        break;
    }

    clicked_task
}

pub(super) fn render_styled_text(ui: &mut egui::Ui, text: &str) {
    let mut rest = text;
    while !rest.is_empty() {
        // Find earliest delimiter among `<u>`, `==`, '`', `**`, `*`
        let mut earliest: Option<(usize, &str)> = None;
        for delim in ["<u>", "==", "`", "**", "*"] {
            if let Some(pos) = rest.find(delim) {
                match earliest {
                    None => earliest = Some((pos, delim)),
                    Some((best_pos, _)) if pos < best_pos => earliest = Some((pos, delim)),
                    _ => {}
                }
            }
        }

        match earliest {
            None => {
                ui.label(rest);
                break;
            }
            Some((pos, delim)) => {
                let before = &rest[..pos];
                if !before.is_empty() {
                    ui.label(before);
                }
                let after_delim = &rest[pos + delim.len()..];
                let closing_delim = match delim {
                    "<u>" => "</u>",
                    other => other,
                };
                if let Some(close_pos) = after_delim.find(closing_delim) {
                    let content = &after_delim[..close_pos];
                    match delim {
                        "**" => {
                            ui.label(egui::RichText::new(content).strong());
                        }
                        "*" => {
                            ui.label(egui::RichText::new(content).italics());
                        }
                        "<u>" => {
                            ui.label(egui::RichText::new(content).underline());
                        }
                        "==" => {
                            let hl_bg = egui::Color32::from_rgb(118, 198, 110).gamma_multiply(0.35);
                            ui.label(egui::RichText::new(content).background_color(hl_bg));
                        }
                        "`" => {
                            let code_bg = ui.visuals().widgets.noninteractive.bg_fill;
                            ui.label(
                                egui::RichText::new(content)
                                    .monospace()
                                    .background_color(code_bg),
                            );
                        }
                        _ => {
                            ui.label(content);
                        }
                    }
                    rest = &after_delim[close_pos + closing_delim.len()..];
                } else {
                    ui.label(delim);
                    rest = after_delim;
                }
            }
        }
    }
}
