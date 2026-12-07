//! CLI changes must be recorded as sync operations (technical debt M2), so
//! that other devices receive them.

use mlocraft_core::{TaskId, Uuid, Workspace};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_dir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-cli-sync-ops-{}-{}",
        std::process::id(),
        Uuid::new_v4()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn cli(file: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mlocraft-cli"))
        .arg("--file")
        .arg(file)
        .args(args)
        .output()
        .expect("failed to run mlocraft-cli");
    assert!(
        output.status.success(),
        "mlocraft-cli {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn add(file: &Path, title: &str) -> u64 {
    let out = cli(file, &["--json", "add", title]);
    serde_json::from_str::<serde_json::Value>(&out).unwrap()["id"]
        .as_u64()
        .unwrap()
}

fn pending_ids(file: &Path) -> Vec<Uuid> {
    Workspace::load_json(file)
        .unwrap()
        .pending_operations()
        .iter()
        .map(|op| op.op_id)
        .collect()
}

/// Task state keyed by UUID, which is stable across devices.
fn tasks_by_uuid(ws: &Workspace) -> BTreeMap<Uuid, String> {
    ws.tasks
        .values()
        .map(|t| {
            let state = format!(
                "{} | {:?} | deleted: {:?} | parent: {:?}",
                t.title,
                t.status,
                t.deleted_at.is_some(),
                t.parent.map(|p| ws.tasks[&p].uuid)
            );
            (t.uuid, state)
        })
        .collect()
}

#[test]
fn cli_changes_are_queued_and_replay_on_another_device() {
    let dir = temp_dir();
    let file = dir.join("workspace.json");
    let initial = Workspace::new();
    initial.save_json(&file).unwrap();

    let report = add(&file, "Write report");
    let after_first = pending_ids(&file);
    assert!(!after_first.is_empty(), "add must queue operations");

    let bills = add(&file, "Pay bills");
    let old_note = add(&file, "Old note");
    let after_adds = pending_ids(&file);
    assert!(
        after_first.iter().all(|id| after_adds.contains(id)),
        "earlier queued operations must be kept"
    );

    // `complete` records operations about that task only.
    let bills_uuid = Workspace::load_json(&file).unwrap().tasks[&TaskId(bills)].uuid;
    cli(&file, &["complete", &bills.to_string()]);
    let ws = Workspace::load_json(&file).unwrap();
    let new_ops: Vec<_> = ws
        .pending_operations()
        .iter()
        .filter(|op| !after_adds.contains(&op.op_id))
        .collect();
    assert!(!new_ops.is_empty(), "complete must queue an operation");
    for op in new_ops {
        let command = serde_json::to_string(&op.command).unwrap();
        assert!(
            command.contains(&bills_uuid.to_string()),
            "unexpected operation for `complete`: {command}"
        );
    }

    cli(&file, &["reopen", &bills.to_string()]);
    cli(
        &file,
        &["complete", &report.to_string(), "--date", "2026-01-05"],
    );
    cli(&file, &["delete", &old_note.to_string()]);
    let archive = dir.join("archive.json");
    cli(
        &file,
        &[
            "archive",
            "--days",
            "30",
            "--archive-file",
            archive.to_str().unwrap(),
        ],
    );

    // Read-only commands leave the queue alone.
    let before_reads = pending_ids(&file);
    cli(&file, &["list", "--view", "all"]);
    cli(&file, &["find", "bills"]);
    cli(&file, &["info"]);
    cli(&file, &["export", "--format", "markdown"]);
    assert_eq!(pending_ids(&file), before_reads);

    // Another device that starts from the same workspace and replays the
    // queued operations ends up with the same tasks.
    let source = Workspace::load_json(&file).unwrap();
    let mut peer = initial;
    peer.set_device_id(Uuid::new_v4());
    for op in source.pending_operations() {
        peer.apply_remote_operation(op).unwrap();
    }
    peer.validate().unwrap();
    assert_eq!(tasks_by_uuid(&peer), tasks_by_uuid(&source));
    assert!(
        !source.tasks.values().any(|t| t.title == "Write report"),
        "the completed task should have been archived"
    );

    std::fs::remove_dir_all(&dir).ok();
}
