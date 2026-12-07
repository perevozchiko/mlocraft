use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let ws = load_workspace(&file_path)?;
    let today = Local::now().date_naive();

    let mut view_mode = "active";
    let mut filter_context: Option<String> = None;
    let mut filter_flag: Option<String> = None;
    let mut filter_search: Option<String> = None;
    let mut limit: Option<usize> = None;

    let mut idx = 0;
    while idx < sub_args.len() {
        match sub_args[idx].as_str() {
            "--view" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --view"));
                }
                view_mode = &sub_args[idx + 1];
                idx += 2;
            }
            "--context" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --context"));
                }
                filter_context = Some(sub_args[idx + 1].clone());
                idx += 2;
            }
            "--flag" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --flag"));
                }
                filter_flag = Some(sub_args[idx + 1].clone());
                idx += 2;
            }
            "--search" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --search"));
                }
                filter_search = Some(sub_args[idx + 1].clone());
                idx += 2;
            }
            "--limit" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --limit"));
                }
                limit = sub_args[idx + 1].parse().ok();
                idx += 2;
            }
            other => {
                return Err(CliError::usage(format!("Unknown option: {other}")));
            }
        }
    }

    let task_ids: Vec<TaskId> = match view_mode.to_lowercase().as_str() {
        "active" => ws.ranked_actions(today).into_iter().map(|a| a.id).collect(),
        "available" => ws.query_actions(ActionQueryMode::Available, today),
        "next" => ws.query_actions(ActionQueryMode::Next, today),
        "completed" => ws.query_actions(ActionQueryMode::Completed, today),
        "all" => ws.query_actions(ActionQueryMode::All, today),
        "inbox" => ws.inbox_tasks(),
        "starred" => ws.starred_tasks(),
        "due-soon" => {
            let mut res = Vec::new();
            for t in ws.tasks.values() {
                if t.deleted_at.is_none() && t.status == TaskStatus::Active {
                    if let Some(due) = t.dates.due {
                        if due <= today + chrono::Duration::days(7) {
                            res.push(t.id);
                        }
                    }
                }
            }
            res
        }
        "trash" => ws.trashed_roots(),
        other => {
            return Err(CliError::usage(format!(
                        "Unknown view mode: '{other}'. Choose from: active, available, next, completed, all, inbox, starred, due-soon, trash"
                    )));
        }
    };

    let mut matched_items = Vec::new();
    for id in task_ids {
        if let Some(task) = ws.tasks.get(&id) {
            if let Some(ref ctx_name) = filter_context {
                let has_ctx = task.contexts.iter().any(|cid| {
                    ws.contexts
                        .get(cid)
                        .is_some_and(|c| c.name.eq_ignore_ascii_case(ctx_name))
                });
                if !has_ctx {
                    continue;
                }
            }
            if let Some(ref flg_name) = filter_flag {
                let has_flg = task.flag.is_some_and(|fid| {
                    ws.flags
                        .get(&fid)
                        .is_some_and(|f| f.name.eq_ignore_ascii_case(flg_name))
                });
                if !has_flg {
                    continue;
                }
            }
            if let Some(ref q) = filter_search {
                let q_lower = q.to_lowercase();
                if !task.title.to_lowercase().contains(&q_lower)
                    && !task.notes.to_lowercase().contains(&q_lower)
                {
                    continue;
                }
            }

            let ctx_names: Vec<String> = task
                .contexts
                .iter()
                .filter_map(|cid| ws.contexts.get(cid).map(|c| c.name.clone()))
                .collect();
            let flag_name = task
                .flag
                .and_then(|fid| ws.flags.get(&fid).map(|f| f.name.clone()));
            let status_str = match task.status {
                TaskStatus::Active => "Active",
                TaskStatus::Completed => "Completed",
                TaskStatus::Canceled => "Canceled",
            };
            let kind_str = match task.kind {
                TaskKind::Task => "Task",
                TaskKind::Project => "Project",
                TaskKind::Folder => "Folder",
            };

            matched_items.push(TaskSummaryItem {
                id: task.id.0,
                status: status_str.to_string(),
                kind: kind_str.to_string(),
                title: task.title.clone(),
                contexts: ctx_names,
                flag: flag_name,
                due: task.dates.due.map(|d| d.to_string()),
                effort: task.effort_points,
            });
        }
    }

    if let Some(lim) = limit {
        matched_items.truncate(lim);
    }

    if json_output {
        Ok(serde_json::to_string_pretty(&matched_items).unwrap())
    } else if matched_items.is_empty() {
        Ok("No tasks match the specified criteria.".to_string())
    } else {
        let mut out = String::new();
        out.push_str(&format!(
            "{:<6} {:<10} {:<8} {:<32} {:<15} {:<12}\n",
            "ID", "STATUS", "KIND", "TITLE", "CONTEXTS", "DUE"
        ));
        out.push_str(&"-".repeat(88));
        out.push('\n');
        for item in matched_items {
            let ctxs = if item.contexts.is_empty() {
                "-".to_string()
            } else {
                item.contexts
                    .iter()
                    .map(|c| format!("@{c}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let due_str = item.due.unwrap_or_else(|| "-".to_string());
            let title_trunc = if item.title.chars().count() > 30 {
                let t: String = item.title.chars().take(28).collect();
                format!("{t}..")
            } else {
                item.title
            };
            out.push_str(&format!(
                "{:<6} {:<10} {:<8} {:<32} {:<15} {:<12}\n",
                item.id, item.status, item.kind, title_trunc, ctxs, due_str
            ));
        }
        Ok(out)
    }
}
