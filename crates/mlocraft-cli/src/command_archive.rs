use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let mut ws = load_workspace(&file_path)?;
    let before = ws.clone();

    let mut archive_file = file_path.with_file_name("workspace_archive.json");
    let mut days: i64 = 30;
    let mut branch_id: Option<TaskId> = None;

    let mut idx = 0;
    while idx < sub_args.len() {
        match sub_args[idx].as_str() {
            "--archive-file" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --archive-file"));
                }
                archive_file = PathBuf::from(&sub_args[idx + 1]);
                idx += 2;
            }
            "--days" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --days"));
                }
                days = sub_args[idx + 1]
                    .parse()
                    .map_err(|_| CliError::usage("Invalid number for --days"))?;
                idx += 2;
            }
            "--branch" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --branch"));
                }
                let bnum: u64 = sub_args[idx + 1]
                    .parse()
                    .map_err(|_| CliError::usage("Invalid branch task ID"))?;
                branch_id = Some(TaskId(bnum));
                idx += 2;
            }
            other => {
                return Err(CliError::usage(format!("Unknown option: {other}")));
            }
        }
    }

    let cutoff = Local::now().date_naive() - chrono::Duration::days(days);
    let scope = match branch_id {
        Some(bid) => ArchiveScope::Branch(bid),
        None => ArchiveScope::EntireOutline,
    };
    let opts = ArchiveOptions {
        scope,
        completed_before: Some(cutoff),
        require_all_subtasks_completed: true,
        include_do_not_archive: false,
        remove_from_workspace: true,
        purge_permanently: false,
    };

    let report = ws
        .archive(Some(&archive_file), &opts)
        .map_err(|e| CliError::domain(format!("Archive operation failed: {e}")))?;

    save_workspace(&mut ws, &before, &file_path)?;

    if json_output {
        let resp = serde_json::json!({
            "status": "ok",
            "archived_task_count": report.archived_task_count,
            "archived_roots_count": report.archived_roots.len(),
            "archive_file": archive_file.display().to_string(),
        });
        Ok(serde_json::to_string_pretty(&resp).unwrap())
    } else {
        Ok(format!(
            "Archived {} tasks to {}",
            report.archived_task_count,
            archive_file.display()
        ))
    }
}
