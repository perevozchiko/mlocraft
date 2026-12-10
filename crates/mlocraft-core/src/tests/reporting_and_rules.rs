use super::*;

#[test]
fn test_automation_triggers_events_conditions_mutations_and_project_completion() {
    let mut ws = Workspace::new();
    let today = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();

    let flag_done = ws.create_flag("Done Flag", FlagColor::Green).unwrap();
    let ctx_important = ws.create_context("Important").unwrap();

    // 1. Add Rule: When project is completed, set flag_done, star, and show notification
    let proj_rule_id = ws
        .add_automation_rule(
            "Project Done Rule",
            AutomationEvent::ProjectCompleted,
            AutomationCondition {
                is_project: Some(true),
                ..Default::default()
            },
            vec![
                AutomationAction::ShowNotification {
                    message: "Celebration: Project '{title}' is 100% complete!".to_string(),
                },
                AutomationAction::PlaySound {
                    sound_name: "Fanfare".to_string(),
                },
                AutomationAction::SetFlag {
                    flag: Some(flag_done),
                },
                AutomationAction::SetStarred { starred: true },
            ],
        )
        .unwrap();

    // 2. Add Rule: When a task with title containing 'urgent' is created, add ctx_important
    let _ = ws
        .add_automation_rule(
            "Urgent Auto-Tag",
            AutomationEvent::TaskCreated,
            AutomationCondition {
                title_contains: Some("urgent".to_string()),
                ..Default::default()
            },
            vec![AutomationAction::AddContext {
                context: ctx_important,
            }],
        )
        .unwrap();

    // 3. Test TaskCreated trigger
    let urgent_task = ws
        .create_task(None, TaskKind::Task, "Fix urgent security bug")
        .unwrap();
    assert!(ws
        .tasks
        .get(&urgent_task)
        .unwrap()
        .contexts
        .contains(&ctx_important));

    let normal_task = ws
        .create_task(None, TaskKind::Task, "Refactor logging")
        .unwrap();
    assert!(!ws
        .tasks
        .get(&normal_task)
        .unwrap()
        .contexts
        .contains(&ctx_important));

    // 4. Test ProjectCompleted trigger via last subtask completion
    let proj = ws
        .create_task(None, TaskKind::Project, "Mega Redesign")
        .unwrap();
    let child1 = ws
        .create_task(Some(proj), TaskKind::Task, "Design Mockups")
        .unwrap();
    let child2 = ws
        .create_task(Some(proj), TaskKind::Task, "Implement CSS")
        .unwrap();

    // Complete child 1
    let actions1 = ws.complete_task_with_actions(child1, today).unwrap();
    // Project should not be completed yet
    assert!(actions1.iter().all(|a| a.rule_id != proj_rule_id));
    assert_eq!(ws.tasks.get(&proj).unwrap().flag, None);

    // Complete child 2 (last remaining child)
    let actions2 = ws.complete_task_with_actions(child2, today).unwrap();
    // Now ProjectCompleted should have fired!
    let proj_action = actions2.iter().find(|a| a.rule_id == proj_rule_id);
    assert!(proj_action.is_some());
    let executed = proj_action.unwrap();
    assert_eq!(executed.task_title, "Mega Redesign");
    if let AutomationAction::ShowNotification { ref message } = executed.action {
        assert!(message.contains("Mega Redesign"));
    } else {
        panic!("Expected ShowNotification action");
    }

    // Check workspace state mutations on project
    let proj_task = ws.tasks.get(&proj).unwrap();
    assert_eq!(proj_task.flag, Some(flag_done));
    assert!(proj_task.starred);

    // 5. Test rule update and remove
    let mut rule = ws.automation_rule(proj_rule_id).unwrap().clone();
    rule.enabled = false;
    ws.update_automation_rule(rule).unwrap();
    assert!(!ws.automation_rule(proj_rule_id).unwrap().enabled);

    ws.remove_automation_rule(proj_rule_id).unwrap();
    assert!(ws.automation_rule(proj_rule_id).is_err());
}

#[test]
fn test_old_json_without_dashboards_and_automations_round_trips() {
    // Minimal JSON from older Mlocraft version without dashboards or automations
    let old_json = r#"{
            "format": "mlocraft-v1",
            "version": 1,
            "workspace": {
                "tasks": {},
                "roots": [],
                "contexts": {},
                "views": {},
                "flags": {},
                "next_task_id": 1,
                "next_context_id": 1,
                "next_view_id": 1,
                "next_flag_id": 1,
                "inbox": null
            }
        }"#;

    let parsed: WorkspaceFile = serde_json::from_str(old_json).unwrap();
    assert!(parsed.workspace.dashboards.is_empty());
    assert!(parsed.workspace.automations.is_empty());
    assert_eq!(parsed.workspace.next_dashboard_id, 1);
    assert_eq!(parsed.workspace.next_automation_id, 1);

    // Round-trip serialization
    let reserialized = serde_json::to_string_pretty(&parsed).unwrap();
    let parsed2: WorkspaceFile = serde_json::from_str(&reserialized).unwrap();
    assert!(parsed2.workspace.dashboards.is_empty());
}

#[test]
fn test_formatting_rules_crud_reorder_and_styling() {
    let mut ws = Workspace::new();
    let today = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();

    // 1. Verify seeded defaults
    ws.seed_defaults();
    assert_eq!(ws.formatting_rules().len(), 4);
    assert_eq!(ws.formatting_rules()[0].name, "Overdue Tasks");
    assert_eq!(ws.formatting_rules()[1].name, "Due Today");
    assert_eq!(ws.formatting_rules()[2].name, "Starred Tasks");
    assert_eq!(ws.formatting_rules()[3].name, "Completed Tasks");

    // 2. Add custom rule
    let rule_id = ws
        .add_formatting_rule(
            "Critical VIP",
            FormattingCondition {
                min_importance: Some(80),
                title_contains: Some("VIP".into()),
                ..Default::default()
            },
            TaskTextStyle {
                bold: true,
                italic: true,
                strikethrough: false,
                color_rgb: Some([168, 85, 247]), // Purple
            },
        )
        .unwrap();
    assert_eq!(ws.formatting_rules().len(), 5);

    // 3. Move rule to top
    let len = ws.formatting_rules().len();
    for _ in 0..len {
        ws.move_formatting_rule(rule_id, true).unwrap();
    }
    assert_eq!(ws.formatting_rules()[0].id, rule_id);

    // 4. Test evaluate task style
    // Overdue task
    let overdue_task = ws
        .create_task(None, TaskKind::Task, "Overdue bill")
        .unwrap();
    ws.set_dates(
        overdue_task,
        TaskDates {
            start: None,
            due: Some(NaiveDate::from_ymd_opt(2026, 10, 15).unwrap()),
            completed: None,
            ..Default::default()
        },
    )
    .unwrap();

    let overdue_style = ws.evaluate_task_style(overdue_task, today);
    assert!(overdue_style.bold);
    assert_eq!(overdue_style.color_rgb, Some([239, 68, 68])); // Red

    // Task with VIP and Overdue
    let vip_task = ws
        .create_task(None, TaskKind::Task, "VIP Client Review")
        .unwrap();
    ws.set_dates(
        vip_task,
        TaskDates {
            start: None,
            due: Some(NaiveDate::from_ymd_opt(2026, 10, 15).unwrap()),
            completed: None,
            ..Default::default()
        },
    )
    .unwrap();
    ws.set_scoring(vip_task, 90, 50, None).unwrap();

    let vip_style = ws.evaluate_task_style(vip_task, today);
    // Critical VIP is at top: sets purple color and italic and bold
    assert_eq!(vip_style.color_rgb, Some([168, 85, 247]));
    assert!(vip_style.bold);
    assert!(vip_style.italic);

    // Completed task gets strikethrough and slate color
    let completed_task = ws
        .create_task(None, TaskKind::Task, "Finished task")
        .unwrap();
    ws.set_status_at(completed_task, TaskStatus::Completed, today)
        .unwrap();
    let completed_style = ws.evaluate_task_style(completed_task, today);
    assert!(completed_style.strikethrough);
    assert_eq!(completed_style.color_rgb, Some([148, 163, 184]));

    // 5. Update and remove rule
    let mut r = ws.formatting_rule(rule_id).unwrap().clone();
    r.name = "Updated VIP Rule".into();
    r.enabled = false;
    ws.update_formatting_rule(r).unwrap();
    assert!(!ws.formatting_rule(rule_id).unwrap().enabled);

    // Disabled rule no longer affects style
    let vip_style_disabled = ws.evaluate_task_style(vip_task, today);
    // Now Overdue rule (red, bold) should apply instead of VIP rule
    assert_eq!(vip_style_disabled.color_rgb, Some([239, 68, 68]));
    assert!(!vip_style_disabled.italic);

    // Remove rule
    ws.remove_formatting_rule(rule_id).unwrap();
    assert_eq!(ws.formatting_rules().len(), 4);
}

#[test]
fn test_old_json_without_formatting_rules_round_trips() {
    let old_json = r#"{
            "format": "mlocraft-v1",
            "version": 1,
            "workspace": {
                "tasks": {},
                "roots": [],
                "contexts": {},
                "views": {},
                "flags": {},
                "dashboards": {},
                "automations": {},
                "next_task_id": 1,
                "next_context_id": 1,
                "next_view_id": 1,
                "next_flag_id": 1,
                "next_dashboard_id": 1,
                "next_automation_id": 1,
                "inbox": null
            }
        }"#;

    let parsed: WorkspaceFile = serde_json::from_str(old_json).unwrap();
    assert!(parsed.workspace.formatting_rules.is_empty());
    assert_eq!(parsed.workspace.next_formatting_rule_id, 1);

    let reserialized = serde_json::to_string_pretty(&parsed).unwrap();
    let parsed2: WorkspaceFile = serde_json::from_str(&reserialized).unwrap();
    assert!(parsed2.workspace.formatting_rules.is_empty());
    assert_eq!(parsed2.workspace.next_formatting_rule_id, 1);
}

#[test]
fn test_batch_operations_lifecycle_and_mutations() {
    let mut ws = Workspace::new();
    let today = NaiveDate::from_ymd_opt(2026, 10, 20).unwrap();

    let t1 = ws.create_task(None, TaskKind::Task, "Task 1").unwrap();
    let t2 = ws.create_task(None, TaskKind::Task, "Task 2").unwrap();
    let t3 = ws.create_task(None, TaskKind::Task, "Task 3").unwrap();
    let list = vec![t1, t2, t3];

    // 1. Batch flag assignment
    let flag_red = ws.create_flag("Urgent", FlagColor::Red).unwrap();
    ws.batch_set_flag(&list, Some(flag_red)).unwrap();
    for &id in &list {
        assert_eq!(ws.tasks.get(&id).unwrap().flag, Some(flag_red));
    }

    // 2. Batch contexts
    let ctx = ws.create_context("Work").unwrap();
    ws.batch_add_context(&list, ctx).unwrap();
    for &id in &list {
        assert!(ws.tasks.get(&id).unwrap().contexts.contains(&ctx));
    }
    ws.batch_remove_context(&[t1, t2], ctx).unwrap();
    assert!(!ws.tasks.get(&t1).unwrap().contexts.contains(&ctx));
    assert!(!ws.tasks.get(&t2).unwrap().contexts.contains(&ctx));
    assert!(ws.tasks.get(&t3).unwrap().contexts.contains(&ctx));

    // 3. Batch starred
    ws.batch_set_starred(&list, true).unwrap();
    for &id in &list {
        assert!(ws.tasks.get(&id).unwrap().starred);
    }

    // 4. Batch scoring
    ws.batch_set_scoring(&list, Some(85), Some(75), Some(Some(60)))
        .unwrap();
    for &id in &list {
        let task = ws.tasks.get(&id).unwrap();
        assert_eq!(task.importance, 85);
        assert_eq!(task.urgency, 75);
        assert_eq!(task.effort_points, Some(60));
    }

    // 5. Batch dates and shift
    ws.batch_set_due_date(&list, Some(today)).unwrap();
    for &id in &list {
        assert_eq!(ws.tasks.get(&id).unwrap().dates.due, Some(today));
    }
    ws.batch_shift_due_dates(&list, 7).unwrap();
    let expected_due = today + chrono::Duration::days(7);
    for &id in &list {
        assert_eq!(ws.tasks.get(&id).unwrap().dates.due, Some(expected_due));
    }

    // 6. Batch move to project
    let proj = ws
        .create_task(None, TaskKind::Project, "Big Project")
        .unwrap();
    ws.batch_move_to_parent(&[t1, t2], Some(proj)).unwrap();
    assert_eq!(ws.tasks.get(&t1).unwrap().parent, Some(proj));
    assert_eq!(ws.tasks.get(&t2).unwrap().parent, Some(proj));
    assert_eq!(ws.tasks.get(&t3).unwrap().parent, None);

    // 7. Batch duplicate
    let dupes = ws.batch_duplicate(&[t1, t3]).unwrap();
    assert_eq!(dupes.len(), 2);
    assert_eq!(ws.tasks.get(&dupes[0]).unwrap().title, "Task 1 (copy)");
    assert_eq!(ws.tasks.get(&dupes[1]).unwrap().title, "Task 3 (copy)");

    // 8. Batch complete and reopen
    let _ = ws.batch_complete(&[t1, t2, t3], today).unwrap();
    assert_eq!(ws.tasks.get(&t1).unwrap().status, TaskStatus::Completed);
    assert_eq!(ws.tasks.get(&t2).unwrap().status, TaskStatus::Completed);
    assert_eq!(ws.tasks.get(&t3).unwrap().status, TaskStatus::Completed);

    ws.batch_reopen(&[t1, t2]).unwrap();
    assert_eq!(ws.tasks.get(&t1).unwrap().status, TaskStatus::Active);
    assert_eq!(ws.tasks.get(&t2).unwrap().status, TaskStatus::Active);
    assert_eq!(ws.tasks.get(&t3).unwrap().status, TaskStatus::Completed);

    // 9. Batch trash
    ws.batch_trash(&[t3], today).unwrap();
    assert!(ws.tasks.get(&t3).unwrap().deleted_at.is_some());
}

#[test]
fn test_inline_tokens_relative_dates_and_reminders() {
    let ws = Workspace::new();
    let base_dt = NaiveDate::from_ymd_opt(2026, 10, 21)
        .unwrap()
        .and_hms_opt(11, 24, 0)
        .unwrap();
    let base_date = base_dt.date();

    // 1. "Call Bob tomorrow 3:10 pm"
    let p1 = ws
        .parse_inline_task_tokens_detailed("Call Bob tomorrow 3:10 pm", Some(base_dt))
        .unwrap();
    assert_eq!(p1.title, "Call Bob");
    assert_eq!(p1.due_date, Some(base_date + Duration::days(1)));
    assert_eq!(
        p1.reminder_at,
        Some(
            (base_date + Duration::days(1))
                .and_hms_opt(15, 10, 0)
                .unwrap()
        )
    );

    // 2. "Ask Marry remind in 3 days 3pm"
    let p2 = ws
        .parse_inline_task_tokens_detailed("Ask Marry remind in 3 days 3pm", Some(base_dt))
        .unwrap();
    assert_eq!(p2.title, "Ask Marry");
    assert_eq!(p2.due_date, Some(base_date + Duration::days(3)));
    assert_eq!(
        p2.reminder_at,
        Some(
            (base_date + Duration::days(3))
                .and_hms_opt(15, 0, 0)
                .unwrap()
        )
    );

    // 3. "Call John rmd in 10 min context @calls"
    let p3 = ws
        .parse_inline_task_tokens_detailed("Call John rmd in 10 min context @calls", Some(base_dt))
        .unwrap();
    assert_eq!(p3.title, "Call John");
    assert_eq!(p3.context_names, vec!["calls"]);
    assert_eq!(p3.reminder_at, Some(base_dt + Duration::minutes(10)));

    // 4. "Call Linda remind Friday 2pm"
    // 2026-10-21 is Wednesday. Next Friday is 2026-10-23.
    let p4 = ws
        .parse_inline_task_tokens_detailed("Call Linda remind Friday 2pm", Some(base_dt))
        .unwrap();
    assert_eq!(p4.title, "Call Linda");
    assert_eq!(
        p4.due_date,
        Some(NaiveDate::from_ymd_opt(2026, 10, 23).unwrap())
    );
    assert_eq!(
        p4.reminder_at,
        Some(
            NaiveDate::from_ymd_opt(2026, 10, 23)
                .unwrap()
                .and_hms_opt(14, 0, 0)
                .unwrap()
        )
    );

    // 5. "Ask Michael in 2 d remind in 3 h -i5 -star"
    let p5 = ws
        .parse_inline_task_tokens_detailed(
            "Ask Michael in 2 d remind in 3 h -i5 -star",
            Some(base_dt),
        )
        .unwrap();
    assert_eq!(p5.title, "Ask Michael");
    assert_eq!(p5.due_date, Some(base_date + Duration::days(2)));
    assert_eq!(p5.reminder_at, Some(base_dt + Duration::hours(3)));
    assert_eq!(p5.importance, 100);
    assert!(p5.starred);

    // 6. "\"Call Bob tomorrow and remind about the meeting\" in 1 d remind"
    let p6 = ws
        .parse_inline_task_tokens_detailed(
            "\"Call Bob tomorrow and remind about the meeting\" in 1 d remind",
            Some(base_dt),
        )
        .unwrap();
    assert_eq!(p6.title, "Call Bob tomorrow and remind about the meeting");
    assert_eq!(p6.due_date, Some(base_date + Duration::days(1)));
    assert_eq!(
        p6.reminder_at,
        Some(
            (base_date + Duration::days(1))
                .and_hms_opt(9, 0, 0)
                .unwrap()
        )
    );

    // 7. Russian: "Купить молоко напомнить через 30 мин @покупки"
    let p7 = ws
        .parse_inline_task_tokens_detailed(
            "Купить молоко напомнить через 30 мин @покупки",
            Some(base_dt),
        )
        .unwrap();
    assert_eq!(p7.title, "Купить молоко");
    assert_eq!(p7.context_names, vec!["покупки"]);
    assert_eq!(p7.reminder_at, Some(base_dt + Duration::minutes(30)));

    // 8. Error on unfinished quote
    assert!(ws
        .parse_inline_task_tokens_detailed("\"Unfinished", Some(base_dt))
        .is_err());

    // 9. Error on empty task title
    assert!(ws
        .parse_inline_task_tokens_detailed("-star -p", Some(base_dt))
        .is_err());
}

#[test]
fn test_v1_to_v2_migration_deterministic() {
    let mut base_ws = Workspace::new();
    let p1 = base_ws
        .create_task(None, TaskKind::Project, "Migrated Task 1")
        .unwrap();
    let _t2 = base_ws
        .create_task(Some(p1), TaskKind::Task, "Migrated Task 2")
        .unwrap();
    let c1 = base_ws.create_context("Work").unwrap();
    base_ws.set_task_contexts(p1, BTreeSet::from([c1])).unwrap();
    let f1 = base_ws.create_flag("Red", FlagColor::Red).unwrap();
    base_ws.set_task_flag(p1, Some(f1)).unwrap();
    base_ws
        .create_saved_view("All Work", ViewFilter::default())
        .unwrap();
    base_ws
        .add_dashboard("Main Dashboard", 2, Vec::new())
        .unwrap();
    base_ws
        .add_automation_rule(
            "On Complete",
            AutomationEvent::TaskCompleted,
            AutomationCondition::default(),
            Vec::new(),
        )
        .unwrap();
    base_ws
        .add_formatting_rule(
            "Overdue",
            FormattingCondition {
                due: Some(FormattingDueCondition::Overdue),
                ..Default::default()
            },
            TaskTextStyle::default(),
        )
        .unwrap();

    fn strip_v2_fields(val: &mut serde_json::Value) {
        match val {
            serde_json::Value::Object(map) => {
                map.remove("uuid");
                map.remove("workspace_id");
                map.remove("sync_state");
                for v in map.values_mut() {
                    strip_v2_fields(v);
                }
            }
            serde_json::Value::Array(arr) => {
                for v in arr {
                    strip_v2_fields(v);
                }
            }
            _ => {}
        }
    }

    let mut v1_val = serde_json::to_value(&base_ws).unwrap();
    strip_v2_fields(&mut v1_val);
    let v1_file = serde_json::json!({
        "format": FILE_FORMAT,
        "version": 1,
        "workspace": v1_val
    });
    let v1_json = serde_json::to_string_pretty(&v1_file).unwrap();

    let ws1 = Workspace::migrate_v1_to_v2(&v1_json).unwrap();
    let ws2 = Workspace::migrate_v1_to_v2(&v1_json).unwrap();

    assert_eq!(ws1.workspace_id, ws2.workspace_id);
    assert!(!ws1.workspace_id.is_nil());

    // Check task deterministic UUIDs
    let t1_uuid = ws1.task_by_uuid(ws1.tasks[&TaskId(1)].uuid).unwrap().uuid;
    assert_eq!(t1_uuid, ws2.tasks[&TaskId(1)].uuid);
    assert_eq!(t1_uuid, Uuid::new_v5(&ws1.workspace_id, b"task:1"));

    let t2_uuid = ws1.task_by_uuid(ws1.tasks[&TaskId(2)].uuid).unwrap().uuid;
    assert_eq!(t2_uuid, ws2.tasks[&TaskId(2)].uuid);
    assert_eq!(t2_uuid, Uuid::new_v5(&ws1.workspace_id, b"task:2"));

    // Check context, flag, view, dashboard, automation deterministic UUIDs
    assert_eq!(
        ws1.contexts[&ContextId(1)].uuid,
        ws2.contexts[&ContextId(1)].uuid
    );
    assert_eq!(ws1.flags[&FlagId(1)].uuid, ws2.flags[&FlagId(1)].uuid);
    assert_eq!(ws1.views[&ViewId(1)].uuid, ws2.views[&ViewId(1)].uuid);
    assert_eq!(
        ws1.dashboards[&DashboardId(1)].uuid,
        ws2.dashboards[&DashboardId(1)].uuid
    );
    assert_eq!(
        ws1.automations[&AutomationRuleId(1)].uuid,
        ws2.automations[&AutomationRuleId(1)].uuid
    );
    assert_eq!(ws1.formatting_rules[0].uuid, ws2.formatting_rules[0].uuid);

    ws1.validate().unwrap();
    ws2.validate().unwrap();

    // Test migrate_v1_file preserves .v1.bak and produces v2 workspace
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join(format!("test_v1_migrate_{}.json", Uuid::new_v4()));
    let bak_path = PathBuf::from(format!("{}.v1.bak", file_path.display()));

    std::fs::write(&file_path, &v1_json).unwrap();
    let migrated_file_ws = Workspace::migrate_v1_file(&file_path).unwrap();
    assert_eq!(migrated_file_ws.workspace_id, ws1.workspace_id);

    assert!(bak_path.exists());
    let bak_bytes = std::fs::read(&bak_path).unwrap();
    assert_eq!(bak_bytes, v1_json.as_bytes());

    let raw_migrated: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&file_path).unwrap()).unwrap();
    assert_eq!(raw_migrated["version"], FILE_VERSION_V2);

    // Cleanup
    let _ = std::fs::remove_file(&file_path);
    let _ = std::fs::remove_file(&bak_path);
}

#[test]
fn test_uuid_lookups() {
    let mut ws = Workspace::new();
    let task_uuid = Uuid::new_v4();
    let task_id = ws
        .create_task_with_uuid(task_uuid, None, TaskKind::Task, "Look up me")
        .unwrap();

    assert_eq!(ws.task_id_by_uuid(task_uuid), Some(task_id));
    assert_eq!(ws.task_by_uuid(task_uuid).unwrap().id, task_id);
    assert_eq!(ws.task_by_uuid(task_uuid).unwrap().title, "Look up me");

    let ctx_uuid = Uuid::new_v4();
    let ctx_id = ws
        .create_context_with_uuid(ctx_uuid, "Context Look Up")
        .unwrap();
    assert_eq!(ws.context_id_by_uuid(ctx_uuid), Some(ctx_id));
    assert_eq!(
        ws.context_by_uuid(ctx_uuid).unwrap().name,
        "Context Look Up"
    );

    let flag_uuid = Uuid::new_v4();
    let flag_id = ws
        .create_flag_with_uuid(flag_uuid, "Yellow Flag", FlagColor::Yellow)
        .unwrap();
    assert_eq!(ws.flag_id_by_uuid(flag_uuid), Some(flag_id));
    assert_eq!(ws.flag_by_uuid(flag_uuid).unwrap().name, "Yellow Flag");

    let view_uuid = Uuid::new_v4();
    let view_id = ws
        .create_saved_view_with_uuid(view_uuid, "My View", ViewFilter::default())
        .unwrap();
    assert_eq!(ws.view_id_by_uuid(view_uuid), Some(view_id));
    assert_eq!(ws.view_by_uuid(view_uuid).unwrap().name, "My View");

    let dash_uuid = Uuid::new_v4();
    let dash_id = ws
        .add_dashboard_with_uuid(dash_uuid, "My Dashboard", 2, Vec::new())
        .unwrap();
    assert_eq!(ws.dashboard_id_by_uuid(dash_uuid), Some(dash_id));
    assert_eq!(
        ws.dashboard_by_uuid(dash_uuid).unwrap().name,
        "My Dashboard"
    );

    let auto_uuid = Uuid::new_v4();
    let auto_id = ws
        .add_automation_rule_with_uuid(
            auto_uuid,
            "My Auto",
            AutomationEvent::TaskCompleted,
            AutomationCondition::default(),
            Vec::new(),
        )
        .unwrap();
    assert_eq!(ws.automation_id_by_uuid(auto_uuid), Some(auto_id));
    assert_eq!(ws.automation_by_uuid(auto_uuid).unwrap().name, "My Auto");

    // Non-existent UUIDs return None
    let missing = Uuid::new_v4();
    assert_eq!(ws.task_id_by_uuid(missing), None);
    assert_eq!(ws.task_by_uuid(missing), None);
    assert_eq!(ws.context_id_by_uuid(missing), None);
    assert_eq!(ws.flag_id_by_uuid(missing), None);
    assert_eq!(ws.view_id_by_uuid(missing), None);
    assert_eq!(ws.dashboard_id_by_uuid(missing), None);
    assert_eq!(ws.automation_id_by_uuid(missing), None);
}
