use super::*;

const ADD_USAGE: &str = "\
Usage: mlocraft-cli add <ENTRY...> [OPTIONS]

Adds a task. ENTRY is the title and may use inline syntax
(@context, due:YYYY-MM-DD, start:YYYY-MM-DD, today, tomorrow, !star, ...).

Options:
    --parent <id>                   Parent task ID
    --kind <task|project|folder>    Task kind
    --notes <text>                  Notes
    --context <name>                Context
    --flag <name>                   Flag
    --due <YYYY-MM-DD>              Due date
    --start <YYYY-MM-DD>            Start date
    --star                          Mark as starred
    --effort <n>                    Effort points
    --help                          Print this help

Put `--` before a title that itself starts with \"--\".";

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    if sub_args.is_empty() {
        return Err(CliError::usage(ADD_USAGE));
    }
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let mut ws = if file_path.exists() {
        load_workspace(&file_path)?
    } else {
        Workspace::new()
    };
    let before = ws.clone();

    let mut title_parts = Vec::new();
    let mut parent_id: Option<TaskId> = None;
    let mut notes: Option<String> = None;
    let mut explicit_kind: Option<TaskKind> = None;
    let mut explicit_context: Option<String> = None;
    let mut explicit_flag: Option<String> = None;
    let mut explicit_due: Option<NaiveDate> = None;
    let mut explicit_start: Option<NaiveDate> = None;
    let mut explicit_star: bool = false;
    let mut explicit_effort: Option<u32> = None;

    let mut idx = 0;
    while idx < sub_args.len() {
        match sub_args[idx].as_str() {
            "--parent" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --parent"));
                }
                let pnum: u64 = sub_args[idx + 1]
                    .parse()
                    .map_err(|_| CliError::usage("Invalid parent task ID number"))?;
                parent_id = Some(TaskId(pnum));
                idx += 2;
            }
            "--notes" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --notes"));
                }
                notes = Some(sub_args[idx + 1].clone());
                idx += 2;
            }
            "--kind" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --kind"));
                }
                explicit_kind = match sub_args[idx + 1].to_lowercase().as_str() {
                    "task" => Some(TaskKind::Task),
                    "project" => Some(TaskKind::Project),
                    "folder" => Some(TaskKind::Folder),
                    other => {
                        return Err(CliError::usage(format!(
                            "Unknown kind: '{other}'. Choose task, project, or folder."
                        )));
                    }
                };
                idx += 2;
            }
            "--context" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --context"));
                }
                explicit_context = Some(sub_args[idx + 1].clone());
                idx += 2;
            }
            "--flag" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --flag"));
                }
                explicit_flag = Some(sub_args[idx + 1].clone());
                idx += 2;
            }
            "--due" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --due"));
                }
                let d = NaiveDate::parse_from_str(&sub_args[idx + 1], "%Y-%m-%d")
                    .map_err(|_| CliError::usage("Invalid due date format. Use YYYY-MM-DD."))?;
                explicit_due = Some(d);
                idx += 2;
            }
            "--start" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --start"));
                }
                let d = NaiveDate::parse_from_str(&sub_args[idx + 1], "%Y-%m-%d")
                    .map_err(|_| CliError::usage("Invalid start date format. Use YYYY-MM-DD."))?;
                explicit_start = Some(d);
                idx += 2;
            }
            "--star" => {
                explicit_star = true;
                idx += 1;
            }
            "--effort" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --effort"));
                }
                explicit_effort = sub_args[idx + 1].parse().ok();
                idx += 2;
            }
            "--help" => return Ok(ADD_USAGE.to_owned()),
            "--" => {
                title_parts.extend(sub_args[idx + 1..].iter().map(String::as_str));
                break;
            }
            option if option.starts_with("--") => {
                return Err(CliError::usage(format!(
                    "Unknown add option: {option}\n\n{ADD_USAGE}"
                )));
            }
            token => {
                title_parts.push(token);
                idx += 1;
            }
        }
    }

    let raw_entry = title_parts.join(" ");
    if raw_entry.trim().is_empty() {
        return Err(CliError::usage("Task title cannot be empty."));
    }

    let (
        parsed_title,
        kind_hint,
        mut all_contexts,
        parsed_start,
        parsed_due,
        parsed_star,
        parsed_imp,
        parsed_urg,
    ) = ws
        .parse_inline_task_tokens(&raw_entry)
        .map_err(|e| CliError::domain(format!("Inline parsing error: {e}")))?;

    let kind = explicit_kind.or(kind_hint).unwrap_or(TaskKind::Task);
    let target_parent = parent_id.or_else(|| {
        // If no parent specified and adding a leaf task, place in <Inbox>
        if kind == TaskKind::Task {
            Some(ws.ensure_inbox())
        } else {
            None
        }
    });

    let task_id = ws
        .create_task(target_parent, kind, &parsed_title)
        .map_err(|e| CliError::domain(format!("Failed to create task: {e}")))?;

    if let Some(n) = notes {
        let _ = ws.set_notes(task_id, n);
    }

    if let Some(cname) = explicit_context {
        let cid = match ws
            .contexts
            .values()
            .find(|c| c.name.eq_ignore_ascii_case(&cname))
        {
            Some(c) => c.id,
            None => ws
                .create_context(&cname)
                .map_err(|e| CliError::domain(format!("Failed to create context: {e}")))?,
        };
        all_contexts.insert(cid);
    }
    if !all_contexts.is_empty() {
        let _ = ws.set_task_contexts(task_id, all_contexts);
    }

    if let Some(flg_name) = explicit_flag {
        let fid = match ws
            .flags
            .values()
            .find(|f| f.name.eq_ignore_ascii_case(&flg_name))
        {
            Some(f) => f.id,
            None => ws
                .create_flag(&flg_name, FlagColor::Red)
                .map_err(|e| CliError::domain(format!("Failed to create flag: {e}")))?,
        };
        let _ = ws.set_task_flag(task_id, Some(fid));
    }

    let final_start = explicit_start.or(parsed_start);
    let final_due = explicit_due.or(parsed_due);
    if final_start.is_some() || final_due.is_some() {
        let _ = ws.set_dates(
            task_id,
            TaskDates {
                start: final_start,
                due: final_due,
                completed: None,
                ..Default::default()
            },
        );
    }

    if explicit_star || parsed_star {
        let _ = ws.set_starred(task_id, true);
    }

    let imp = parsed_imp;
    let urg = parsed_urg;
    if imp > 0 || urg > 0 || explicit_effort.is_some() {
        let _ = ws.set_scoring(task_id, imp, urg, explicit_effort);
    }

    save_workspace(&mut ws, &before, &file_path)?;

    if json_output {
        let resp = serde_json::json!({
            "status": "ok",
            "id": task_id.0,
            "title": parsed_title,
            "kind": format!("{:?}", kind),
            "parent_id": target_parent.map(|p| p.0),
            "due": final_due.map(|d| d.to_string()),
            "start": final_start.map(|d| d.to_string()),
            "file": file_path.display().to_string(),
        });
        Ok(serde_json::to_string_pretty(&resp).unwrap())
    } else {
        Ok(format!(
            "Created task #{} '{}' in {}",
            task_id.0,
            parsed_title,
            file_path.display()
        ))
    }
}
