use super::*;

#[test]
fn invalid_new_snapshot_never_changes_saved_file() {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "mlocraft-core-invalid-{}-{stamp}.json",
        std::process::id()
    ));
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Valid")
        .unwrap();
    workspace.save_json(&path).unwrap();
    let saved = fs::read(&path).unwrap();
    workspace.tasks.get_mut(&id).unwrap().title.clear();
    assert!(matches!(
        workspace.save_json(&path),
        Err(CoreError::CorruptData(_))
    ));
    assert_eq!(fs::read(&path).unwrap(), saved);
    assert!(!backup_path(&path).exists());
    fs::remove_file(&path).unwrap();
}

#[test]
fn daily_and_weekly_rules_preserve_calendar_alignment_when_completed_late() {
    let mut workspace = Workspace::new();
    let daily = workspace
        .create_task(None, TaskKind::Task, "Daily")
        .unwrap();
    workspace
        .set_dates(
            daily,
            TaskDates {
                due: Some(date(2026, 1, 1)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(daily, Some(RecurrenceRule::Daily { every: 2 }))
        .unwrap();
    workspace.complete_task_at(daily, date(2026, 1, 5)).unwrap();
    assert_eq!(workspace.tasks[&daily].dates.due, Some(date(2026, 1, 7)));
    assert_eq!(workspace.tasks[&daily].status, TaskStatus::Active);
    assert_eq!(
        workspace.tasks[&daily].occurrences[0].scheduled_for,
        Some(date(2026, 1, 1))
    );

    let weekly = workspace
        .create_task(None, TaskKind::Task, "Weekly")
        .unwrap();
    workspace
        .set_dates(
            weekly,
            TaskDates {
                due: Some(date(2026, 1, 5)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(
            weekly,
            Some(RecurrenceRule::Weekly {
                every: 1,
                days: WeekdaySet::default(),
            }),
        )
        .unwrap();
    workspace
        .complete_task_at(weekly, date(2026, 1, 7))
        .unwrap();
    assert_eq!(workspace.tasks[&weekly].dates.due, Some(date(2026, 1, 12)));
    workspace.validate().unwrap();
}

#[test]
fn weekly_days_repeat_on_each_selected_day_of_every_nth_week() {
    use chrono::Weekday::{Fri, Mon, Sun, Wed};
    let mut workspace = Workspace::new();
    let id = workspace.create_task(None, TaskKind::Task, "Gym").unwrap();
    workspace
        .set_dates(
            id,
            TaskDates {
                start: Some(date(2026, 1, 6)),
                due: Some(date(2026, 1, 7)), // Wednesday
                ..Default::default()
            },
        )
        .unwrap();
    let rule = RecurrenceRule::Weekly {
        every: 2,
        days: WeekdaySet::from_iter([Mon, Wed, Fri]),
    };
    workspace.set_recurrence(id, Some(rule)).unwrap();
    for (completed, next) in [
        (date(2026, 1, 5), date(2026, 1, 9)), // early: still moves past this occurrence
        (date(2026, 1, 9), date(2026, 1, 19)), // the week in between is left out
        (date(2026, 1, 20), date(2026, 1, 21)), // late, within the same week
        (date(2026, 1, 26), date(2026, 2, 2)), // late, in a week that is left out
    ] {
        workspace.complete_task_at(id, completed).unwrap();
        let task = &workspace.tasks[&id];
        assert_eq!(task.dates.due, Some(next));
        assert_eq!(task.dates.start, Some(next.pred_opt().unwrap()));
        workspace.validate().unwrap();
    }

    // Sunday ends the week.
    let rule = RecurrenceRule::Weekly {
        every: 1,
        days: WeekdaySet::from_iter([Sun]),
    };
    workspace.set_recurrence(id, Some(rule)).unwrap();
    workspace.complete_task_at(id, date(2026, 2, 8)).unwrap();
    assert_eq!(workspace.tasks[&id].dates.due, Some(date(2026, 2, 15)));
    workspace.validate().unwrap();

    // The days are stored as ISO numbers, and a version without them reads the rule.
    let mut json = serde_json::to_value(rule).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"weekly": {"every": 1, "days": [7]}})
    );
    json["weekly"]["days"] = serde_json::json!([8]);
    assert!(serde_json::from_value::<RecurrenceRule>(json).is_err());
    let plain = RecurrenceRule::Weekly {
        every: 1,
        days: WeekdaySet::default(),
    };
    assert_eq!(
        serde_json::to_value(plain).unwrap(),
        serde_json::json!({"weekly": {"every": 1}})
    );
}

#[test]
fn monthly_31st_clamps_or_skips_without_losing_anchor() {
    let mut workspace = Workspace::new();
    let clamped = workspace
        .create_task(None, TaskKind::Task, "Clamped")
        .unwrap();
    workspace
        .set_dates(
            clamped,
            TaskDates {
                due: Some(date(2025, 1, 31)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(
            clamped,
            Some(RecurrenceRule::Monthly {
                every: 1,
                policy: InvalidDatePolicy::ClampToLastDay,
            }),
        )
        .unwrap();
    workspace
        .complete_task_at(clamped, date(2025, 1, 31))
        .unwrap();
    assert_eq!(workspace.tasks[&clamped].dates.due, Some(date(2025, 2, 28)));
    workspace
        .complete_task_at(clamped, date(2025, 2, 28))
        .unwrap();
    assert_eq!(workspace.tasks[&clamped].dates.due, Some(date(2025, 3, 31)));

    let skipped = workspace
        .create_task(None, TaskKind::Task, "Skipped month")
        .unwrap();
    workspace
        .set_dates(
            skipped,
            TaskDates {
                due: Some(date(2025, 1, 31)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(
            skipped,
            Some(RecurrenceRule::Monthly {
                every: 1,
                policy: InvalidDatePolicy::SkipInvalidDates,
            }),
        )
        .unwrap();
    workspace
        .complete_task_at(skipped, date(2025, 1, 31))
        .unwrap();
    assert_eq!(workspace.tasks[&skipped].dates.due, Some(date(2025, 3, 31)));
}

#[test]
fn leap_day_policy_is_explicit_and_reaches_next_leap_year() {
    let mut workspace = Workspace::new();
    let clamped = workspace
        .create_task(None, TaskKind::Task, "Leap clamp")
        .unwrap();
    workspace
        .set_dates(
            clamped,
            TaskDates {
                due: Some(date(2024, 2, 29)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(
            clamped,
            Some(RecurrenceRule::Yearly {
                every: 1,
                policy: InvalidDatePolicy::ClampToLastDay,
            }),
        )
        .unwrap();
    workspace
        .complete_task_at(clamped, date(2024, 2, 29))
        .unwrap();
    assert_eq!(workspace.tasks[&clamped].dates.due, Some(date(2025, 2, 28)));
    workspace
        .complete_task_at(clamped, date(2027, 3, 1))
        .unwrap();
    assert_eq!(workspace.tasks[&clamped].dates.due, Some(date(2028, 2, 29)));

    let skipped = workspace
        .create_task(None, TaskKind::Task, "Leap skip")
        .unwrap();
    workspace
        .set_dates(
            skipped,
            TaskDates {
                due: Some(date(2024, 2, 29)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(
            skipped,
            Some(RecurrenceRule::Yearly {
                every: 1,
                policy: InvalidDatePolicy::SkipInvalidDates,
            }),
        )
        .unwrap();
    workspace
        .skip_occurrence_at(skipped, date(2024, 2, 29))
        .unwrap();
    assert_eq!(workspace.tasks[&skipped].dates.due, Some(date(2028, 2, 29)));
    assert_eq!(
        workspace.tasks[&skipped].occurrences[0].resolution,
        OccurrenceResolution::Skipped
    );
}

#[test]
fn after_completion_and_skip_use_resolution_date() {
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Repeat after three days")
        .unwrap();
    workspace
        .set_recurrence(id, Some(RecurrenceRule::AfterCompletionDays { days: 3 }))
        .unwrap();
    workspace.complete_task_at(id, date(2026, 4, 10)).unwrap();
    assert_eq!(workspace.tasks[&id].dates.due, Some(date(2026, 4, 13)));
    workspace.skip_occurrence_at(id, date(2026, 4, 14)).unwrap();
    assert_eq!(workspace.tasks[&id].dates.due, Some(date(2026, 4, 17)));
    assert_eq!(workspace.tasks[&id].occurrences.len(), 2);
    assert_eq!(workspace.tasks[&id].occurrences[1].number, 2);
    assert_eq!(
        workspace.tasks[&id].occurrences[1].scheduled_for,
        Some(date(2026, 4, 13))
    );
    workspace.validate().unwrap();
}

#[test]
fn old_json_without_recurrence_fields_remains_readable() {
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Old task")
        .unwrap();
    let mut value = serde_json::to_value(WorkspaceFile {
        format: FILE_FORMAT.into(),
        version: FILE_VERSION,
        workspace,
    })
    .unwrap();
    let task = value["workspace"]["tasks"][id.0.to_string()]
        .as_object_mut()
        .unwrap();
    task.remove("recurrence");
    task.remove("occurrences");
    task.remove("dependency_rule");
    task.remove("importance");
    task.remove("urgency");
    task.remove("effort_points");
    let decoded = Workspace::decode_json(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(decoded.tasks[&id].recurrence, None);
    assert!(decoded.tasks[&id].occurrences.is_empty());
    assert_eq!(
        decoded.tasks[&id].dependency_rule,
        DependencyRule::default()
    );
    assert_eq!(decoded.tasks[&id].importance, 0);
    assert_eq!(decoded.tasks[&id].urgency, 0);
    assert_eq!(decoded.tasks[&id].effort_points, None);
}

#[test]
fn recurrence_history_survives_json_round_trip() {
    let mut workspace = Workspace::new();
    let id = workspace
        .create_task(None, TaskKind::Task, "Cycle")
        .unwrap();
    workspace
        .set_dates(
            id,
            TaskDates {
                due: Some(date(2026, 1, 1)),
                ..Default::default()
            },
        )
        .unwrap();
    workspace
        .set_recurrence(id, Some(RecurrenceRule::Daily { every: 1 }))
        .unwrap();
    workspace.complete_task_at(id, date(2026, 1, 1)).unwrap();
    let bytes = serde_json::to_vec(&WorkspaceFile {
        format: FILE_FORMAT.into(),
        version: FILE_VERSION,
        workspace,
    })
    .unwrap();
    let loaded = Workspace::decode_json(&bytes).unwrap();
    assert_eq!(
        loaded.tasks[&id].occurrences[0].resolution,
        OccurrenceResolution::Completed
    );
    assert_eq!(loaded.tasks[&id].dates.due, Some(date(2026, 1, 2)));
}

#[test]
fn all_dependencies_wait_for_last_completion_and_delay() {
    let mut workspace = Workspace::new();
    let first = workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(None, TaskKind::Task, "Second")
        .unwrap();
    let action = workspace
        .create_task(None, TaskKind::Task, "Action")
        .unwrap();
    workspace.add_dependency(action, first).unwrap();
    workspace.add_dependency(action, second).unwrap();
    workspace
        .set_dependency_rule(
            action,
            DependencyRule {
                mode: DependencyMode::All,
                delay_days: 2,
            },
        )
        .unwrap();
    workspace.complete_task_at(first, date(2026, 1, 1)).unwrap();
    assert_eq!(
        workspace.action_blockers(action, date(2026, 1, 4)).unwrap(),
        vec![ActionBlocker::WaitingForDependencies {
            task: action,
            mode: DependencyMode::All,
            pending: vec![second],
        }]
    );
    workspace
        .complete_task_at(second, date(2026, 1, 3))
        .unwrap();
    assert_eq!(
        workspace.action_blockers(action, date(2026, 1, 4)).unwrap(),
        vec![ActionBlocker::DependencyDelay {
            task: action,
            ready_on: date(2026, 1, 5)
        }]
    );
    assert!(!workspace.next_actions(date(2026, 1, 4)).contains(&action));
    assert!(workspace
        .action_blockers(action, date(2026, 1, 5))
        .unwrap()
        .is_empty());
    assert!(workspace.next_actions(date(2026, 1, 5)).contains(&action));
}

#[test]
fn any_dependency_uses_earliest_dated_completion() {
    let mut workspace = Workspace::new();
    let first = workspace
        .create_task(None, TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(None, TaskKind::Task, "Second")
        .unwrap();
    let action = workspace
        .create_task(None, TaskKind::Task, "Action")
        .unwrap();
    workspace.add_dependency(action, first).unwrap();
    workspace.add_dependency(action, second).unwrap();
    workspace
        .set_dependency_rule(
            action,
            DependencyRule {
                mode: DependencyMode::Any,
                delay_days: 2,
            },
        )
        .unwrap();
    assert_eq!(
        workspace.action_blockers(action, date(2026, 1, 1)).unwrap(),
        vec![ActionBlocker::WaitingForDependencies {
            task: action,
            mode: DependencyMode::Any,
            pending: vec![first, second],
        }]
    );
    workspace.complete_task_at(first, date(2026, 1, 1)).unwrap();
    assert_eq!(
        workspace.action_blockers(action, date(2026, 1, 2)).unwrap(),
        vec![ActionBlocker::DependencyDelay {
            task: action,
            ready_on: date(2026, 1, 3)
        }]
    );
    assert!(workspace
        .action_blockers(action, date(2026, 1, 3))
        .unwrap()
        .is_empty());
    workspace
        .complete_task_at(second, date(2026, 1, 10))
        .unwrap();
    assert!(workspace
        .action_blockers(action, date(2026, 1, 3))
        .unwrap()
        .is_empty());
}

#[test]
fn missing_completion_date_is_explained_when_delay_needs_it() {
    let mut workspace = Workspace::new();
    let prerequisite = workspace
        .create_task(None, TaskKind::Task, "Old completed item")
        .unwrap();
    let action = workspace
        .create_task(None, TaskKind::Task, "Action")
        .unwrap();
    workspace.add_dependency(action, prerequisite).unwrap();
    workspace
        .set_dependency_rule(
            action,
            DependencyRule {
                mode: DependencyMode::All,
                delay_days: 3,
            },
        )
        .unwrap();
    workspace
        .set_status(prerequisite, TaskStatus::Completed)
        .unwrap();
    assert_eq!(
        workspace.action_blockers(action, date(2026, 1, 4)).unwrap(),
        vec![ActionBlocker::MissingCompletionDate {
            task: action,
            prerequisites: vec![prerequisite]
        }]
    );
    assert!(!workspace.next_actions(date(2026, 1, 4)).contains(&action));
}

#[test]
fn sequential_sibling_start_date_and_inactive_ancestor_are_explained() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    workspace
        .set_project_mode(project, ProjectMode::Sequential)
        .unwrap();
    let first = workspace
        .create_task(Some(project), TaskKind::Task, "First")
        .unwrap();
    let second = workspace
        .create_task(Some(project), TaskKind::Task, "Second")
        .unwrap();
    workspace
        .set_dates(
            second,
            TaskDates {
                start: Some(date(2026, 2, 1)),
                ..Default::default()
            },
        )
        .unwrap();
    let blockers = workspace.action_blockers(second, date(2026, 1, 1)).unwrap();
    assert!(blockers.contains(&ActionBlocker::SequentialSibling {
        project,
        preceding: first
    }));
    assert!(blockers.contains(&ActionBlocker::StartDate {
        task: second,
        starts_on: date(2026, 2, 1)
    }));
    workspace.set_status(project, TaskStatus::Canceled).unwrap();
    let blockers = workspace.action_blockers(second, date(2026, 1, 1)).unwrap();
    assert!(blockers.contains(&ActionBlocker::InactiveAncestor {
        ancestor: project,
        status: TaskStatus::Canceled,
    }));
    assert!(!workspace.next_actions(date(2026, 1, 1)).contains(&second));
}

#[test]
fn ranking_reflects_ancestor_importance_and_near_due_date() {
    let mut workspace = Workspace::new();
    let standalone = workspace
        .create_task(None, TaskKind::Task, "Standalone")
        .unwrap();
    let project = workspace
        .create_task(None, TaskKind::Project, "Important project")
        .unwrap();
    let child = workspace
        .create_task(Some(project), TaskKind::Task, "Project action")
        .unwrap();
    workspace.set_scoring(standalone, 20, 0, None).unwrap();
    workspace.set_scoring(project, 100, 0, None).unwrap();
    assert_eq!(
        workspace.next_actions(date(2026, 1, 1)),
        vec![standalone, child]
    );
    let ranked = workspace.ranked_actions(date(2026, 1, 1));
    assert_eq!(
        ranked.iter().map(|action| action.id).collect::<Vec<_>>(),
        vec![child, standalone]
    );
    assert_eq!(ranked[0].breakdown.ancestors, 100);

    workspace
        .set_dates(
            standalone,
            TaskDates {
                due: Some(date(2026, 1, 1)),
                ..Default::default()
            },
        )
        .unwrap();
    let ranked = workspace.ranked_actions(date(2026, 1, 1));
    assert_eq!(ranked[0].id, standalone);
    assert_eq!(ranked[0].breakdown.due_date, 80);
    assert_eq!(ranked[0].score, 140);
}

#[test]
fn ranking_effort_penalty_and_limits_are_explicit() {
    let mut workspace = Workspace::new();
    let easy = workspace.create_task(None, TaskKind::Task, "Easy").unwrap();
    let hard = workspace.create_task(None, TaskKind::Task, "Hard").unwrap();
    workspace.set_scoring(easy, 30, 30, Some(0)).unwrap();
    workspace.set_scoring(hard, 30, 30, Some(500)).unwrap();
    let ranked = workspace.ranked_actions(date(2026, 1, 1));
    assert_eq!(ranked[0].id, easy);
    assert_eq!(ranked[1].breakdown.effort_penalty, 50);
    assert!(matches!(
        workspace.set_scoring(easy, 101, 0, None),
        Err(CoreError::InvalidScoring)
    ));
    assert!(matches!(
        workspace.set_scoring(easy, 0, 0, Some(MAX_EFFORT_POINTS + 1)),
        Err(CoreError::InvalidScoring)
    ));
}

#[test]
fn project_progress_distinguishes_unspecified_and_zero_effort() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Project")
        .unwrap();
    let unspecified = workspace
        .create_task(Some(project), TaskKind::Task, "Unspecified")
        .unwrap();
    let zero = workspace
        .create_task(Some(project), TaskKind::Task, "Zero effort")
        .unwrap();
    let nested = workspace
        .create_task(Some(project), TaskKind::Project, "Nested")
        .unwrap();
    let heavy = workspace
        .create_task(Some(nested), TaskKind::Task, "Heavy")
        .unwrap();
    let canceled = workspace
        .create_task(Some(project), TaskKind::Task, "Canceled")
        .unwrap();
    workspace.set_scoring(zero, 0, 0, Some(0)).unwrap();
    workspace.set_scoring(heavy, 0, 0, Some(9)).unwrap();
    workspace.set_scoring(canceled, 0, 0, Some(50)).unwrap();
    workspace
        .set_status(canceled, TaskStatus::Canceled)
        .unwrap();
    workspace
        .complete_task_at(unspecified, date(2026, 1, 1))
        .unwrap();
    workspace.complete_task_at(zero, date(2026, 1, 1)).unwrap();
    let progress = workspace.project_progress(project).unwrap();
    assert_eq!((progress.completed_weight, progress.total_weight), (1, 10));
    assert_eq!((progress.completed_tasks, progress.total_tasks), (2, 3));
    assert_eq!(progress.percentage(), Some(10.0));
    workspace.complete_task_at(heavy, date(2026, 1, 2)).unwrap();
    assert_eq!(
        workspace.project_progress(project).unwrap().percentage(),
        Some(100.0)
    );
    assert!(matches!(
        workspace.project_progress(heavy),
        Err(CoreError::NotProject)
    ));
}

#[test]
fn all_zero_effort_progress_is_undefined() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Zero project")
        .unwrap();
    let task = workspace
        .create_task(Some(project), TaskKind::Task, "No effort")
        .unwrap();
    workspace.set_scoring(task, 0, 0, Some(0)).unwrap();
    let progress = workspace.project_progress(project).unwrap();
    assert_eq!(progress.total_weight, 0);
    assert_eq!(progress.total_tasks, 1);
    assert_eq!(progress.percentage(), None);
}

#[test]
fn folders_and_hidden_actions_are_excluded_from_next_actions_and_explainable() {
    let mut workspace = Workspace::new();
    let folder = workspace
        .create_task(None, TaskKind::Folder, "Area Folder")
        .unwrap();
    let regular = workspace
        .create_task(Some(folder), TaskKind::Task, "Inside folder")
        .unwrap();
    let hidden = workspace
        .create_task(Some(folder), TaskKind::Task, "Hidden task")
        .unwrap();
    workspace.set_hide_in_actions(hidden, true).unwrap();

    let folder_blockers = workspace.action_blockers(folder, date(2026, 1, 1)).unwrap();
    assert!(folder_blockers.contains(&ActionBlocker::Folder));

    let hidden_blockers = workspace.action_blockers(hidden, date(2026, 1, 1)).unwrap();
    assert!(hidden_blockers.contains(&ActionBlocker::HiddenInActions));

    let actions = workspace.next_actions(date(2026, 1, 1));
    assert_eq!(actions, vec![regular]);

    // Hide ancestor folder and test descendant suppression
    workspace.set_hide_in_actions(folder, true).unwrap();
    let regular_blockers = workspace
        .action_blockers(regular, date(2026, 1, 1))
        .unwrap();
    assert!(regular_blockers.contains(&ActionBlocker::HiddenAncestorInActions { ancestor: folder }));
    assert!(workspace.next_actions(date(2026, 1, 1)).is_empty());
}

#[test]
fn action_query_modes_active_available_next_completed_all() {
    let mut workspace = Workspace::new();
    let project = workspace
        .create_task(None, TaskKind::Project, "Sequential Project")
        .unwrap();
    workspace
        .set_project_mode(project, ProjectMode::Sequential)
        .unwrap();

    let step1 = workspace
        .create_task(Some(project), TaskKind::Task, "Step 1")
        .unwrap();
    let step2 = workspace
        .create_task(Some(project), TaskKind::Task, "Step 2")
        .unwrap();

    let root_task = workspace
        .create_task(None, TaskKind::Task, "Standalone")
        .unwrap();

    let future_task = workspace
        .create_task(None, TaskKind::Task, "Future")
        .unwrap();
    workspace
        .set_dates(
            future_task,
            TaskDates {
                start: Some(date(2026, 2, 1)),
                ..Default::default()
            },
        )
        .unwrap();

    let today = date(2026, 1, 1);

    // Active: step1 and root_task (step2 blocked by sequential order, future blocked by start date)
    let active = workspace.query_actions(ActionQueryMode::Active, today);
    assert_eq!(active, vec![step1, root_task]);

    // Available: includes step2 (relaxed sequential order), but NOT future_task
    let available = workspace.query_actions(ActionQueryMode::Available, today);
    assert_eq!(available, vec![step1, step2, root_task]);

    // Next: first active leaf per root (one for project: step1, one for standalone: root_task)
    let next = workspace.query_actions(ActionQueryMode::Next, today);
    assert_eq!(next, vec![step1, root_task]);

    // Complete step 1
    workspace.complete_task_at(step1, today).unwrap();
    let completed = workspace.query_actions(ActionQueryMode::Completed, today);
    assert_eq!(completed, vec![step1]);

    // All: all plain tasks regardless of status
    let all = workspace.query_actions(ActionQueryMode::All, today);
    assert_eq!(all, vec![step1, step2, root_task, future_task]);
}
