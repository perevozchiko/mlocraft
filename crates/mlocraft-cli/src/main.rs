mod command_add;
mod command_archive;
mod command_complete;
mod command_delete;
mod command_export;
mod command_find;
mod command_info;
mod command_list;
mod command_reopen;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use chrono::{Local, NaiveDate};
use mlocraft_core::{
    ActionQueryMode, ArchiveOptions, ArchiveScope, FlagColor, ReportFormat, ReportOptions,
    ReportScope, TaskDates, TaskId, TaskKind, TaskStatus, Workspace, FILE_VERSION,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq)]
pub enum CliExit {
    Success = 0,
    DomainError = 1,
    IoError = 2,
    UsageError = 3,
}

impl CliExit {
    pub fn as_code(&self) -> u8 {
        match self {
            CliExit::Success => 0,
            CliExit::DomainError => 1,
            CliExit::IoError => 2,
            CliExit::UsageError => 3,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonErrorResponse {
    status: &'static str,
    exit_code: u8,
    message: String,
}

#[derive(Debug)]
pub struct CliError {
    pub exit: CliExit,
    pub message: String,
}

impl CliError {
    pub fn usage(msg: impl Into<String>) -> Self {
        Self {
            exit: CliExit::UsageError,
            message: msg.into(),
        }
    }

    pub fn io(msg: impl Into<String>) -> Self {
        Self {
            exit: CliExit::IoError,
            message: msg.into(),
        }
    }

    pub fn domain(msg: impl Into<String>) -> Self {
        Self {
            exit: CliExit::DomainError,
            message: msg.into(),
        }
    }
}

pub fn default_workspace_path() -> PathBuf {
    if let Ok(val) = std::env::var("MLOCRAFT_WORKSPACE") {
        if !val.trim().is_empty() {
            return PathBuf::from(val.trim());
        }
    }
    let local = PathBuf::from("workspace.json");
    if local.exists() {
        return local;
    }
    if let Some(user_dirs) = dirs_fallback() {
        return user_dirs.join("workspace.json");
    }
    local
}

fn dirs_fallback() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            let p = PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("mlocraft");
            return Some(p);
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return Some(PathBuf::from(appdata).join("mlocraft"));
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                PathBuf::from(home)
                    .join(".local")
                    .join("share")
                    .join("mlocraft"),
            );
        }
    }
    None
}

pub fn load_workspace(path: &Path) -> Result<Workspace, CliError> {
    if !path.exists() {
        return Err(CliError::io(format!(
            "Workspace file not found: {}",
            path.display()
        )));
    }
    Workspace::load_json(path).map_err(|e| {
        CliError::io(format!(
            "Failed to read workspace at {}: {e}",
            path.display()
        ))
    })
}

/// Saves a changed workspace. Like the desktop and iOS clients, it first
/// records sync operations for the difference from `before` (the workspace as
/// loaded), so changes made with the CLI reach other devices.
pub fn save_workspace(ws: &mut Workspace, before: &Workspace, path: &Path) -> Result<(), CliError> {
    ws.record_diff_operations(before);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    ws.save_json(path).map_err(|e| {
        CliError::io(format!(
            "Failed to save workspace at {}: {e}",
            path.display()
        ))
    })
}

#[derive(Debug, Serialize)]
pub struct WorkspaceInfo {
    pub file_path: String,
    pub schema_version: u32,
    pub total_tasks: usize,
    pub active_tasks: usize,
    pub completed_tasks: usize,
    pub canceled_tasks: usize,
    pub trashed_tasks: usize,
    pub contexts_count: usize,
    pub flags_count: usize,
    pub saved_views_count: usize,
    pub inbox_tasks_count: usize,
}

#[derive(Debug, Serialize)]
pub struct TaskSummaryItem {
    pub id: u64,
    pub status: String,
    pub kind: String,
    pub title: String,
    pub contexts: Vec<String>,
    pub flag: Option<String>,
    pub due: Option<String>,
    pub effort: Option<u32>,
}

pub fn execute_cli(args: &[String]) -> Result<String, CliError> {
    if args.is_empty() {
        return Ok(help_text());
    }

    let mut json_output = false;
    let mut file_override: Option<PathBuf> = None;
    let mut clean_args = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => {
                json_output = true;
                i += 1;
            }
            "--file" | "-f" => {
                if i + 1 >= args.len() {
                    return Err(CliError::usage("Missing argument for --file"));
                }
                file_override = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            other => {
                clean_args.push(other.to_string());
                i += 1;
            }
        }
    }

    if clean_args.is_empty() {
        return Ok(help_text());
    }

    let subcmd = clean_args[0].as_str();
    let sub_args = &clean_args[1..];

    match subcmd {
        "help" | "--help" | "-h" => Ok(help_text()),
        "version" | "--version" | "-v" => {
            if json_output {
                Ok(serde_json::to_string_pretty(&serde_json::json!({
                    "name": "mlocraft-cli",
                    "version": env!("CARGO_PKG_VERSION")
                }))
                .unwrap())
            } else {
                Ok(format!("mlocraft-cli {}", env!("CARGO_PKG_VERSION")))
            }
        }
        "info" => command_info::run(sub_args, file_override, json_output),
        "list" => command_list::run(sub_args, file_override, json_output),
        "find" => command_find::run(sub_args, file_override, json_output),
        "add" => command_add::run(sub_args, file_override, json_output),
        "complete" => command_complete::run(sub_args, file_override, json_output),
        "reopen" => command_reopen::run(sub_args, file_override, json_output),
        "delete" => command_delete::run(sub_args, file_override, json_output),
        "export" => command_export::run(sub_args, file_override, json_output),
        "archive" => command_archive::run(sub_args, file_override, json_output),
        unknown => Err(CliError::usage(format!(
            "Unknown command: '{unknown}'. Run 'mlocraft-cli --help' for available commands."
        ))),
    }
}

pub fn help_text() -> String {
    r#"MLoCraft Command-Line Interface (CLI)
Cross-platform task manager command line utility.

USAGE:
    mlocraft-cli [OPTIONS] <COMMAND> [ARGS...]

GLOBAL OPTIONS:
    -f, --file <PATH>    Path to workspace JSON file (defaults to ./workspace.json or OS data dir)
    --json               Output result as machine-readable JSON (with stable exit codes)
    -h, --help           Print help information
    -v, --version        Print version information

COMMANDS:
    info                 Display workspace metadata, statistics, and counters
    list                 Query and display tasks with filters
                         [--view <active|available|next|completed|all|inbox|starred|due-soon|trash>]
                         [--context <name>] [--flag <name>] [--search <text>] [--limit <n>]
    find <QUERY>         Find and display detailed properties of a task by ID or title keyword
    add <ENTRY...>       Quickly add a task with inline parsing or explicit flags
                         [--parent <id>] [--kind <task|project|folder>] [--notes <text>]
                         [--context <name>] [--flag <name>] [--due <YYYY-MM-DD>]
                         [--start <YYYY-MM-DD>] [--star] [--effort <n>] [--help]
    complete <ID>        Mark a task as completed (advancing recurrence if recurring)
                         [--date <YYYY-MM-DD>]
    reopen <ID>          Reopen a completed or canceled task as active
    delete <ID>          Move a task to trash (or --permanent to permanently delete)
    export               Export tasks in open formats (HTML, Markdown, Plain Text, CSV, JSON)
                         [--format <html|markdown|text|csv|json>] [--output <path>]
                         [--branch <id>] [--title <title>] [--hide-private] [--no-notes]
    archive              Archive completed tasks older than N days into separate archive file
                         [--days <n>] [--archive-file <path>] [--branch <id>]
    help                 Print this help guide

EXIT CODES:
    0: Success
    1: Domain / Runtime error (e.g. task not found, constraint violation)
    2: I/O or File format error
    3: Command line usage / syntax error
"#
    .to_string()
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let is_json = raw_args.iter().any(|a| a == "--json");

    match execute_cli(&raw_args) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::from(CliExit::Success.as_code())
        }
        Err(err) => {
            if is_json {
                let resp = JsonErrorResponse {
                    status: "error",
                    exit_code: err.exit.as_code(),
                    message: err.message,
                };
                eprintln!("{}", serde_json::to_string_pretty(&resp).unwrap());
            } else {
                eprintln!("Error: {}", err.message);
            }
            ExitCode::from(err.exit.as_code())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_help_and_version() {
        let help = execute_cli(&["--help".to_string()]).unwrap();
        assert!(help.contains("MLoCraft Command-Line Interface"));
        assert!(help.contains("EXIT CODES:"));

        let version = execute_cli(&["--version".to_string()]).unwrap();
        assert!(version.contains("mlocraft-cli"));

        let version_json = execute_cli(&["--version".to_string(), "--json".to_string()]).unwrap();
        assert!(version_json.contains("\"mlocraft-cli\""));
    }

    #[test]
    fn test_cli_add_rejects_unknown_options_without_writing() {
        let dir = std::env::temp_dir().join(format!(
            "mlocraft-cli-add-options-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("workspace.json");
        let add = |args: &[&str]| {
            let mut full = vec![
                "--file".to_string(),
                file_path.to_str().unwrap().to_string(),
                "add".to_string(),
            ];
            full.extend(args.iter().map(|a| a.to_string()));
            execute_cli(&full)
        };

        // `add --help` prints usage instead of creating a task named "--help".
        let help = add(&["--help"]).unwrap();
        assert!(help.contains("Usage: mlocraft-cli add"));
        assert!(!file_path.exists());

        // A mistyped option is a usage error, not part of the title.
        let err = add(&["Buy milk", "--dew", "2026-12-24"]).unwrap_err();
        assert_eq!(err.exit.as_code(), 3);
        assert!(err.message.contains("Unknown add option: --dew"));
        assert!(!file_path.exists());

        // `--` ends option parsing so a title may start with "--".
        add(&["--star", "--", "--verbose flag cleanup"]).unwrap();
        let ws = load_workspace(&file_path).unwrap();
        let task = ws
            .tasks
            .values()
            .find(|t| t.title == "--verbose flag cleanup")
            .expect("task created from the title after --");
        assert!(task.starred);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_cli_add_find_list_complete_delete_lifecycle() {
        let dir = std::env::temp_dir().join(format!(
            "mlocraft-cli-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("workspace.json");
        let file_arg = file_path.to_str().unwrap().to_string();

        // 1. Add task with inline tokens
        let add_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "add".to_string(),
            "Finish Quarterly Audit @Finances due:2026-11-15 !star".to_string(),
        ])
        .unwrap();
        assert!(add_out.contains("Created task #"));

        // 2. Info command
        let info_out =
            execute_cli(&["--file".to_string(), file_arg.clone(), "info".to_string()]).unwrap();
        assert!(info_out.contains("Total Tasks: 2")); // <Inbox> + task

        // 3. Find command by keyword
        let find_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "find".to_string(),
            "Audit".to_string(),
        ])
        .unwrap();
        assert!(find_out.contains("Finish Quarterly Audit"));
        assert!(find_out.contains("@Finances"));
        assert!(find_out.contains("Due: 2026-11-15"));

        // 4. List command
        let list_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "list".to_string(),
            "--view".to_string(),
            "active".to_string(),
        ])
        .unwrap();
        assert!(list_out.contains("Finish Quarterly Audit"));

        // 5. Complete task
        let ws = load_workspace(&file_path).unwrap();
        let task_id = ws
            .tasks
            .values()
            .find(|t| t.title.contains("Audit"))
            .unwrap()
            .id;
        let comp_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "complete".to_string(),
            task_id.0.to_string(),
        ])
        .unwrap();
        assert!(comp_out.contains("Completed"));

        let ws_reloaded = load_workspace(&file_path).unwrap();
        assert_eq!(
            ws_reloaded.tasks[&task_id].status,
            mlocraft_core::TaskStatus::Completed
        );

        // 6. Export report
        let export_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "export".to_string(),
            "--format".to_string(),
            "markdown".to_string(),
        ])
        .unwrap();
        assert!(export_out.contains("- [x]"));
        assert!(export_out.contains("Finish Quarterly Audit"));

        // 7. Delete task
        let del_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "delete".to_string(),
            task_id.0.to_string(),
        ])
        .unwrap();
        assert!(del_out.contains("Moved task"));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_cli_error_codes() {
        let err_usage = execute_cli(&["unknown_cmd".to_string()]).unwrap_err();
        assert_eq!(err_usage.exit, CliExit::UsageError);

        let err_io = execute_cli(&[
            "--file".to_string(),
            "/nonexistent/directory/ws.json".to_string(),
            "info".to_string(),
        ])
        .unwrap_err();
        assert_eq!(err_io.exit, CliExit::IoError);
    }

    #[test]
    fn test_cli_json_mode_and_export_and_archive() {
        let dir = std::env::temp_dir().join(format!(
            "mlocraft-cli-json-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file_path = dir.join("workspace.json");
        let file_arg = file_path.to_str().unwrap().to_string();

        // 1. Add in JSON mode
        let add_json = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "--json".to_string(),
            "add".to_string(),
            "Backend Server API @Dev due:2026-11-20".to_string(),
        ])
        .unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&add_json).unwrap();
        assert_eq!(parsed["status"], "ok");
        assert_eq!(parsed["title"], "Backend Server API");
        let id_val = parsed["id"].as_u64().unwrap();

        // 2. Info in JSON mode
        let info_json = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "--json".to_string(),
            "info".to_string(),
        ])
        .unwrap();
        let parsed_info: serde_json::Value = serde_json::from_str(&info_json).unwrap();
        assert_eq!(parsed_info["schema_version"], FILE_VERSION);
        assert_eq!(parsed_info["total_tasks"], 2);

        // 3. Find in JSON mode
        let find_json = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "--json".to_string(),
            "find".to_string(),
            id_val.to_string(),
        ])
        .unwrap();
        let parsed_find: serde_json::Value = serde_json::from_str(&find_json).unwrap();
        assert_eq!(parsed_find["id"], id_val);
        assert_eq!(parsed_find["title"], "Backend Server API");

        // 4. Complete in JSON mode
        let comp_json = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "--json".to_string(),
            "complete".to_string(),
            id_val.to_string(),
        ])
        .unwrap();
        let parsed_comp: serde_json::Value = serde_json::from_str(&comp_json).unwrap();
        assert_eq!(parsed_comp["status"], "ok");

        // 5. HTML Export to file
        let report_file = dir.join("report.html");
        let export_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "export".to_string(),
            "--format".to_string(),
            "html".to_string(),
            "--output".to_string(),
            report_file.to_str().unwrap().to_string(),
        ])
        .unwrap();
        assert!(export_out.contains("Report exported successfully"));
        assert!(report_file.exists());
        let html_content = std::fs::read_to_string(&report_file).unwrap();
        assert!(html_content.contains("<!DOCTYPE html>"));
        assert!(html_content.contains("Backend Server API"));

        // 6. Archive command
        let archive_file = dir.join("archive.json");
        let arch_out = execute_cli(&[
            "--file".to_string(),
            file_arg.clone(),
            "archive".to_string(),
            "--days".to_string(),
            "-1".to_string(),
            "--archive-file".to_string(),
            archive_file.to_str().unwrap().to_string(),
        ])
        .unwrap();
        assert!(arch_out.contains("Archived"));
        assert!(archive_file.exists());

        let _ = std::fs::remove_dir_all(dir);
    }
}
