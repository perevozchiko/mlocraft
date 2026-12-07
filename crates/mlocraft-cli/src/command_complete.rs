use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    if sub_args.is_empty() {
        return Err(CliError::usage(
            "Usage: mlocraft-cli complete <task_id> [--date <YYYY-MM-DD>]",
        ));
    }
    let num: u64 = sub_args[0]
        .parse()
        .map_err(|_| CliError::usage("Invalid task ID"))?;
    let task_id = TaskId(num);
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let mut ws = load_workspace(&file_path)?;
    let before = ws.clone();

    let mut comp_date = Local::now().date_naive();
    if sub_args.len() >= 3 && sub_args[1] == "--date" {
        comp_date = NaiveDate::parse_from_str(&sub_args[2], "%Y-%m-%d")
            .map_err(|_| CliError::usage("Invalid date format. Use YYYY-MM-DD."))?;
    }

    ws.set_status_at(task_id, TaskStatus::Completed, comp_date)
        .map_err(|e| CliError::domain(format!("Failed to complete task #{}: {e}", task_id.0)))?;

    save_workspace(&mut ws, &before, &file_path)?;

    if json_output {
        let resp = serde_json::json!({
            "status": "ok",
            "id": task_id.0,
            "completed": comp_date.to_string(),
        });
        Ok(serde_json::to_string_pretty(&resp).unwrap())
    } else {
        Ok(format!(
            "Marked task #{} as Completed on {}",
            task_id.0, comp_date
        ))
    }
}
