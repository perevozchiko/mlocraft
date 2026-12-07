use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    if sub_args.is_empty() {
        return Err(CliError::usage(
            "Usage: mlocraft-cli delete <task_id> [--permanent]",
        ));
    }
    let num: u64 = sub_args[0]
        .parse()
        .map_err(|_| CliError::usage("Invalid task ID"))?;
    let task_id = TaskId(num);
    let permanent = sub_args.contains(&"--permanent".to_string());
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let mut ws = load_workspace(&file_path)?;
    let before = ws.clone();

    if permanent {
        ws.remove_task(task_id)
            .map_err(|e| CliError::domain(format!("Failed to permanently remove task: {e}")))?;
    } else {
        let today = Local::now().date_naive();
        ws.trash_task(task_id, today)
            .map_err(|e| CliError::domain(format!("Failed to move task to trash: {e}")))?;
    }

    save_workspace(&mut ws, &before, &file_path)?;

    if json_output {
        let resp = serde_json::json!({
            "status": "ok",
            "id": task_id.0,
            "permanent": permanent,
        });
        Ok(serde_json::to_string_pretty(&resp).unwrap())
    } else if permanent {
        Ok(format!("Permanently removed task #{}", task_id.0))
    } else {
        Ok(format!("Moved task #{} to trash", task_id.0))
    }
}
