use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    if sub_args.is_empty() {
        return Err(CliError::usage("Usage: mlocraft-cli reopen <task_id>"));
    }
    let num: u64 = sub_args[0]
        .parse()
        .map_err(|_| CliError::usage("Invalid task ID"))?;
    let task_id = TaskId(num);
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let mut ws = load_workspace(&file_path)?;
    let before = ws.clone();

    ws.set_status(task_id, TaskStatus::Active)
        .map_err(|e| CliError::domain(format!("Failed to reopen task #{}: {e}", task_id.0)))?;

    save_workspace(&mut ws, &before, &file_path)?;

    if json_output {
        let resp = serde_json::json!({
            "status": "ok",
            "id": task_id.0,
            "status": "Active",
        });
        Ok(serde_json::to_string_pretty(&resp).unwrap())
    } else {
        Ok(format!("Reopened task #{} as Active", task_id.0))
    }
}
