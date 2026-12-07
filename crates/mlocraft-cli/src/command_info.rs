use super::*;

pub(super) fn run(
    _sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let ws = load_workspace(&file_path)?;
    let total = ws.tasks.len();
    let active = ws
        .tasks
        .values()
        .filter(|t| t.status == TaskStatus::Active && t.deleted_at.is_none())
        .count();
    let completed = ws
        .tasks
        .values()
        .filter(|t| t.status == TaskStatus::Completed && t.deleted_at.is_none())
        .count();
    let canceled = ws
        .tasks
        .values()
        .filter(|t| t.status == TaskStatus::Canceled && t.deleted_at.is_none())
        .count();
    let trashed = ws.tasks.values().filter(|t| t.deleted_at.is_some()).count();
    let inbox_count = ws.inbox_tasks().len();

    let info = WorkspaceInfo {
        file_path: file_path.display().to_string(),
        schema_version: FILE_VERSION,
        total_tasks: total,
        active_tasks: active,
        completed_tasks: completed,
        canceled_tasks: canceled,
        trashed_tasks: trashed,
        contexts_count: ws.contexts.len(),
        flags_count: ws.flags.len(),
        saved_views_count: ws.views.len(),
        inbox_tasks_count: inbox_count,
    };

    if json_output {
        Ok(serde_json::to_string_pretty(&info).unwrap())
    } else {
        Ok(format!(
            "MLoCraft Workspace Info\n\
                     File: {}\n\
                     Schema Version: {}\n\
                     Total Tasks: {}\n\
                     Active: {}\n\
                     Completed: {}\n\
                     Canceled: {}\n\
                     Trash: {}\n\
                     Inbox Tasks: {}\n\
                     Contexts: {}\n\
                     Flags: {}\n\
                     Saved Views: {}",
            info.file_path,
            info.schema_version,
            info.total_tasks,
            info.active_tasks,
            info.completed_tasks,
            info.canceled_tasks,
            info.trashed_tasks,
            info.inbox_tasks_count,
            info.contexts_count,
            info.flags_count,
            info.saved_views_count
        ))
    }
}
