use super::*;

pub(super) fn run(
    sub_args: &[String],
    file_override: Option<PathBuf>,
    json_output: bool,
) -> Result<String, CliError> {
    let file_path = file_override.unwrap_or_else(default_workspace_path);
    let ws = load_workspace(&file_path)?;

    let mut format = ReportFormat::Html;
    let mut output_path: Option<PathBuf> = None;
    let mut branch_id: Option<TaskId> = None;
    let mut title = "MLoCraft Tasks Report".to_string();
    let mut hide_private = false;
    let mut include_notes = true;
    let mut is_csv = false;
    let mut is_json_dump = false;

    let mut idx = 0;
    while idx < sub_args.len() {
        match sub_args[idx].as_str() {
            "--format" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --format"));
                }
                match sub_args[idx + 1].to_lowercase().as_str() {
                    "html" => format = ReportFormat::Html,
                    "markdown" | "md" => format = ReportFormat::Markdown,
                    "text" | "txt" => format = ReportFormat::Text,
                    "csv" => is_csv = true,
                    "json" => is_json_dump = true,
                    other => {
                        return Err(CliError::usage(format!(
                                    "Unknown export format: '{other}'. Choose html, markdown, text, csv, or json."
                                )));
                    }
                }
                idx += 2;
            }
            "--output" | "-o" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --output"));
                }
                output_path = Some(PathBuf::from(&sub_args[idx + 1]));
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
            "--title" => {
                if idx + 1 >= sub_args.len() {
                    return Err(CliError::usage("Missing value for --title"));
                }
                title = sub_args[idx + 1].clone();
                idx += 2;
            }
            "--hide-private" => {
                hide_private = true;
                idx += 1;
            }
            "--no-notes" => {
                include_notes = false;
                idx += 1;
            }
            other => {
                return Err(CliError::usage(format!("Unknown export option: {other}")));
            }
        }
    }

    let content = if is_csv {
        ws.export_csv()
    } else if is_json_dump {
        serde_json::to_string_pretty(&ws).unwrap_or_default()
    } else {
        let scope = match branch_id {
            Some(bid) => ReportScope::Branch(bid),
            None => ReportScope::FullWorkspace,
        };
        let options = ReportOptions {
            title,
            scope,
            format,
            include_notes,
            include_contexts: true,
            include_flags: true,
            include_dates: true,
            include_status: true,
            include_effort: true,
            include_priority: false,
            hide_private,
            show_hierarchy: true,
        };
        ws.generate_report(&options)
    };

    if let Some(out_p) = output_path {
        std::fs::write(&out_p, &content).map_err(|e| {
            CliError::io(format!(
                "Failed to write output to {}: {e}",
                out_p.display()
            ))
        })?;
        if json_output {
            Ok(serde_json::to_string_pretty(&serde_json::json!({
                "status": "ok",
                "written_to": out_p.display().to_string(),
                "bytes": content.len()
            }))
            .unwrap())
        } else {
            Ok(format!(
                "Report exported successfully to {}",
                out_p.display()
            ))
        }
    } else {
        Ok(content)
    }
}
