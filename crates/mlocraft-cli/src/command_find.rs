use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    if sub_args.is_empty() {
        return Err(CliError::usage(
            "Usage: mlocraft-cli find <task_id_or_keyword>",
        ));
    }
    let query = &sub_args[0];
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let ws = load_workspace(&file_path)?;

    let target_task = if let Ok(num) = query.parse::<u64>() {
        ws.tasks.get(&TaskId(num))
    } else {
        let q_lower = query.to_lowercase();
        ws.tasks
            .values()
            .find(|t| t.title.to_lowercase().contains(&q_lower))
    };

    let task = match target_task {
        Some(t) => t,
        None => {
            return Err(CliError::domain(format!(
                "Task not found for query: '{query}'"
            )));
        }
    };

    let ctx_names: Vec<String> = task
        .contexts
        .iter()
        .filter_map(|cid| ws.contexts.get(cid).map(|c| c.name.clone()))
        .collect();
    let flag_name = task
        .flag
        .and_then(|fid| ws.flags.get(&fid).map(|f| f.name.clone()));

    if json_output {
        let val = serde_json::json!({
            "id": task.id.0,
            "title": task.title,
            "kind": format!("{:?}", task.kind),
            "status": format!("{:?}", task.status),
            "parent_id": task.parent.map(|p| p.0),
            "children_ids": task.children.iter().map(|c| c.0).collect::<Vec<_>>(),
            "contexts": ctx_names,
            "flag": flag_name,
            "notes": task.notes,
            "dates": {
                "start": task.dates.start.map(|d| d.to_string()),
                "due": task.dates.due.map(|d| d.to_string()),
                "completed": task.dates.completed.map(|d| d.to_string()),
            },
            "importance": task.importance,
            "urgency": task.urgency,
            "effort_points": task.effort_points,
            "starred": task.starred,
            "deleted": task.deleted_at.map(|d| d.to_string()),
        });
        Ok(serde_json::to_string_pretty(&val).unwrap())
    } else {
        let mut out = String::new();
        out.push_str(&format!("Task #{}\n", task.id.0));
        out.push_str(&format!("Title: {}\n", task.title));
        out.push_str(&format!("Kind: {:?}\n", task.kind));
        out.push_str(&format!("Status: {:?}\n", task.status));
        if let Some(p) = task.parent {
            out.push_str(&format!("Parent ID: {}\n", p.0));
        }
        if !task.children.is_empty() {
            let children_str = task
                .children
                .iter()
                .map(|c| c.0.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("Children IDs: {children_str}\n"));
        }
        if !ctx_names.is_empty() {
            let ctx_formatted = ctx_names
                .iter()
                .map(|c| format!("@{c}"))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("Contexts: {}\n", ctx_formatted));
        }
        if let Some(ref flg) = flag_name {
            out.push_str(&format!("Flag: {flg}\n"));
        }
        if let Some(start) = task.dates.start {
            out.push_str(&format!("Start: {start}\n"));
        }
        if let Some(due) = task.dates.due {
            out.push_str(&format!("Due: {due}\n"));
        }
        if let Some(done) = task.dates.completed {
            out.push_str(&format!("Completed: {done}\n"));
        }
        if let Some(eff) = task.effort_points {
            out.push_str(&format!("Effort: {eff}\n"));
        }
        if task.starred {
            out.push_str("Starred: Yes\n");
        }
        if !task.notes.trim().is_empty() {
            out.push_str(&format!("\nNotes:\n{}\n", task.notes));
        }
        Ok(out)
    }
}
