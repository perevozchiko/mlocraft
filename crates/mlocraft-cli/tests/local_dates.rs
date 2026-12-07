//! Dates such as "today", "tomorrow" and "overdue" must follow the user's
//! local calendar day, not the UTC one.
//!
//! The CLI binary is run with two extreme time zones, UTC+14 and UTC-12. At
//! any moment the local date in at least one of them differs from the UTC
//! date, so code that falls back to UTC fails here regardless of the time of
//! day the test runs.
//!
//! `TZ` is honoured by the local-time lookup on Unix only.
#![cfg(unix)]

use chrono::{Duration, NaiveDate, Utc};
use std::path::{Path, PathBuf};
use std::process::Command;

/// POSIX `TZ` value and its offset from UTC in hours.
const ZONES: [(&str, i64); 2] = [("Etc/GMT-14", 14), ("Etc/GMT+12", -12)];

fn local_today(offset_hours: i64) -> NaiveDate {
    (Utc::now() + Duration::hours(offset_hours)).date_naive()
}

fn temp_workspace(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mlocraft-cli-local-dates-{tag}-{}-{}",
        std::process::id(),
        Utc::now().timestamp_nanos_opt().unwrap()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("workspace.json")
}

fn run_cli(tz: &str, file: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_mlocraft-cli"))
        .env("TZ", tz)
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

#[test]
fn inline_tomorrow_uses_the_local_date() {
    for (tz, offset) in ZONES {
        let file = temp_workspace("tomorrow");
        let stdout = run_cli(tz, &file, &["--json", "add", "Call the bank tomorrow"]);
        let created: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        let expected = (local_today(offset) + Duration::days(1)).to_string();
        assert_eq!(
            created["due"].as_str(),
            Some(expected.as_str()),
            "TZ={tz}: 'tomorrow' should be the day after the local date"
        );
        std::fs::remove_dir_all(file.parent().unwrap()).ok();
    }
}

#[test]
fn report_overdue_marker_uses_the_local_date() {
    for (tz, offset) in ZONES {
        let today = local_today(offset);
        let yesterday = today - Duration::days(1);
        let file = temp_workspace("overdue");
        run_cli(tz, &file, &["add", "Pay rent", "--due", &today.to_string()]);
        run_cli(
            tz,
            &file,
            &["add", "Renew insurance", "--due", &yesterday.to_string()],
        );

        let report = run_cli(tz, &file, &["export", "--format", "markdown"]);
        assert!(
            report.contains(&format!("Pay rent (Due: {today})")),
            "TZ={tz}: a task due on the local date must not be overdue:\n{report}"
        );
        assert!(
            report.contains(&format!("Renew insurance (Due: {yesterday} OVERDUE)")),
            "TZ={tz}: a task due before the local date must be overdue:\n{report}"
        );
        std::fs::remove_dir_all(file.parent().unwrap()).ok();
    }
}
