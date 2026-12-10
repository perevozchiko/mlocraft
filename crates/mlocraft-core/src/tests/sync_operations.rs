use super::*;

#[test]
fn test_apply_command_and_pending_ops() {
    let mut ws = Workspace::new();
    let dev_id = Uuid::new_v4();
    ws.set_device_id(dev_id);

    assert_eq!(ws.device_id(), dev_id);
    assert_eq!(ws.lamport_clock(), 0);
    assert!(ws.pending_operations().is_empty());

    let t1_uuid = Uuid::new_v4();
    let cmd1 = WorkspaceCommand::CreateTask {
        task_uuid: t1_uuid,
        parent_uuid: None,
        kind: TaskKind::Task,
        title: "First Local Task".into(),
        initial_dates: None,
        contexts: Vec::new(),
        flag_uuid: None,
    };

    let op1 = ws.apply_command(cmd1).unwrap();
    assert_eq!(ws.lamport_clock(), 1);
    assert_eq!(op1.lamport_clock, 1);
    assert_eq!(op1.device_id, dev_id);
    assert_eq!(ws.pending_operations().len(), 1);
    assert_eq!(ws.pending_operations()[0].op_id, op1.op_id);
    assert!(ws.is_operation_applied(&op1.op_id));
    assert!(ws.task_id_by_uuid(t1_uuid).is_some());

    let cmd2 = WorkspaceCommand::SetTaskNotes {
        task_uuid: t1_uuid,
        notes: "Important notes".into(),
    };
    let op2 = ws.apply_command(cmd2).unwrap();
    assert_eq!(ws.lamport_clock(), 2);
    assert_eq!(op2.lamport_clock, 2);
    assert_eq!(ws.pending_operations().len(), 2);
    assert_eq!(ws.task_by_uuid(t1_uuid).unwrap().notes, "Important notes");

    // Acknowledge op1
    ws.acknowledge_operations_up_to(&[op1.op_id], 42);
    assert_eq!(ws.server_cursor(), 42);
    assert_eq!(ws.pending_operations().len(), 1);
    assert_eq!(ws.pending_operations()[0].op_id, op2.op_id);

    // Drain remaining operations
    let drained = ws.drain_pending_operations();
    assert_eq!(drained.len(), 1);
    assert_eq!(drained[0].op_id, op2.op_id);
    assert!(ws.pending_operations().is_empty());
}

#[test]
fn test_apply_remote_operation_idempotency() {
    let mut ws_a = Workspace::new();
    let mut ws_b = Workspace::new();
    let dev_a = Uuid::new_v4();
    let dev_b = Uuid::new_v4();
    ws_a.set_device_id(dev_a);
    ws_b.set_device_id(dev_b);

    let t_uuid = Uuid::new_v4();
    let op = ws_a
        .apply_command(WorkspaceCommand::CreateTask {
            task_uuid: t_uuid,
            parent_uuid: None,
            kind: TaskKind::Task,
            title: "Remote Sync Task".into(),
            initial_dates: None,
            contexts: Vec::new(),
            flag_uuid: None,
        })
        .unwrap();

    assert_eq!(ws_a.lamport_clock(), 1);
    assert_eq!(ws_b.lamport_clock(), 0);

    // Apply on workspace B first time: returns Ok(true)
    let applied_first = ws_b.apply_remote_operation(&op).unwrap();
    assert!(applied_first);
    assert_eq!(ws_b.lamport_clock(), 2); // max(0, 1) + 1
    assert!(ws_b.is_operation_applied(&op.op_id));
    assert!(ws_b.task_id_by_uuid(t_uuid).is_some());
    assert_eq!(ws_b.task_by_uuid(t_uuid).unwrap().title, "Remote Sync Task");
    let initial_tasks_count = ws_b.tasks.len();

    // Apply same operation second time: returns Ok(false) without creating duplicate
    let applied_second = ws_b.apply_remote_operation(&op).unwrap();
    assert!(!applied_second);
    assert_eq!(ws_b.tasks.len(), initial_tasks_count);
    assert_eq!(ws_b.lamport_clock(), 2);
}

#[test]
fn test_invalid_nil_or_duplicate_uuid_rejected() {
    let mut ws = Workspace::new();
    ws.validate().unwrap();

    // Nil workspace UUID
    let mut invalid_ws = ws.clone();
    invalid_ws.workspace_id = Uuid::nil();
    assert!(invalid_ws.validate().is_err());

    // Nil task UUID
    let t1 = ws.create_task(None, TaskKind::Task, "Task 1").unwrap();
    let mut invalid_task = ws.clone();
    invalid_task.tasks.get_mut(&t1).unwrap().uuid = Uuid::nil();
    assert!(invalid_task.validate().is_err());

    // Duplicate task UUID
    let t2 = ws.create_task(None, TaskKind::Task, "Task 2").unwrap();
    let mut dup_task = ws.clone();
    let u1 = dup_task.tasks[&t1].uuid;
    dup_task.tasks.get_mut(&t2).unwrap().uuid = u1;
    assert!(dup_task.validate().is_err());

    // Duplicate context UUID
    let c1 = ws.create_context("Context 1").unwrap();
    let c2 = ws.create_context("Context 2").unwrap();
    let mut dup_ctx = ws.clone();
    let cu1 = dup_ctx.contexts[&c1].uuid;
    dup_ctx.contexts.get_mut(&c2).unwrap().uuid = cu1;
    assert!(dup_ctx.validate().is_err());

    // Duplicate flag UUID
    let f1 = ws.create_flag("Flag 1", FlagColor::Red).unwrap();
    let f2 = ws.create_flag("Flag 2", FlagColor::Green).unwrap();
    let mut dup_flag = ws.clone();
    let fu1 = dup_flag.flags[&f1].uuid;
    dup_flag.flags.get_mut(&f2).unwrap().uuid = fu1;
    assert!(dup_flag.validate().is_err());

    // Duplicate view UUID
    let v1 = ws
        .create_saved_view("View 1", ViewFilter::default())
        .unwrap();
    let v2 = ws
        .create_saved_view("View 2", ViewFilter::default())
        .unwrap();
    let mut dup_view = ws.clone();
    let vu1 = dup_view.views[&v1].uuid;
    dup_view.views.get_mut(&v2).unwrap().uuid = vu1;
    assert!(dup_view.validate().is_err());

    // Duplicate dashboard UUID
    let d1 = ws.add_dashboard("Dash 1", 2, Vec::new()).unwrap();
    let d2 = ws.add_dashboard("Dash 2", 2, Vec::new()).unwrap();
    let mut dup_dash = ws.clone();
    let du1 = dup_dash.dashboards[&d1].uuid;
    dup_dash.dashboards.get_mut(&d2).unwrap().uuid = du1;
    assert!(dup_dash.validate().is_err());

    // Duplicate automation rule UUID
    let a1 = ws
        .add_automation_rule(
            "Auto 1",
            AutomationEvent::TaskCompleted,
            AutomationCondition::default(),
            Vec::new(),
        )
        .unwrap();
    let a2 = ws
        .add_automation_rule(
            "Auto 2",
            AutomationEvent::TaskCompleted,
            AutomationCondition::default(),
            Vec::new(),
        )
        .unwrap();
    let mut dup_auto = ws.clone();
    let au1 = dup_auto.automations[&a1].uuid;
    dup_auto.automations.get_mut(&a2).unwrap().uuid = au1;
    assert!(dup_auto.validate().is_err());

    // Duplicate formatting rule UUID
    let fr1 = ws
        .add_formatting_rule(
            "FR 1",
            FormattingCondition::default(),
            TaskTextStyle {
                bold: false,
                italic: false,
                strikethrough: false,
                color_rgb: None,
            },
        )
        .unwrap();
    let fr2 = ws
        .add_formatting_rule(
            "FR 2",
            FormattingCondition::default(),
            TaskTextStyle {
                bold: false,
                italic: false,
                strikethrough: false,
                color_rgb: None,
            },
        )
        .unwrap();
    let mut dup_fr = ws.clone();
    let fru1 = dup_fr
        .formatting_rules
        .iter()
        .find(|r| r.id == fr1)
        .unwrap()
        .uuid;
    dup_fr
        .formatting_rules
        .iter_mut()
        .find(|r| r.id == fr2)
        .unwrap()
        .uuid = fru1;
    assert!(dup_fr.validate().is_err());
}

#[test]
fn test_record_diff_operations_and_replay_convergence() {
    let mut ws_a = Workspace::new();
    ws_a.ensure_v2_migration();
    let initial_ws = ws_a.clone();

    // 1. Perform mutations on ws_a: create context, flag, project, subtask
    let before_edit1 = ws_a.clone();
    let ctx_id = ws_a.create_context("Work").unwrap();
    let flag_id = ws_a.create_flag("Urgent", FlagColor::Red).unwrap();
    let proj_id = ws_a
        .create_task(None, TaskKind::Project, "Big Project")
        .unwrap();
    let task_id = ws_a
        .create_task(Some(proj_id), TaskKind::Task, "Subtask 1")
        .unwrap();
    ws_a.set_task_contexts(task_id, [ctx_id].into_iter().collect())
        .unwrap();
    ws_a.set_task_flag(task_id, Some(flag_id)).unwrap();

    let ops1 = ws_a.record_diff_operations(&before_edit1);
    assert!(!ops1.is_empty());
    assert_eq!(ws_a.pending_operations().len(), ops1.len());

    // 2. Perform second batch of mutations: edit task, move task, trash task
    let before_edit2 = ws_a.clone();
    ws_a.set_title(task_id, "Subtask 1 Renamed").unwrap();
    ws_a.set_notes(task_id, "Detailed notes added").unwrap();
    ws_a.set_starred(task_id, true).unwrap();
    ws_a.set_scoring(task_id, 80, 0, None).unwrap();
    ws_a.trash_task(proj_id, NaiveDate::from_ymd_opt(2026, 10, 21).unwrap())
        .unwrap();

    let ops2 = ws_a.record_diff_operations(&before_edit2);
    assert!(!ops2.is_empty());
    assert_eq!(ws_a.pending_operations().len(), ops1.len() + ops2.len());

    // 3. Now create a replica ws_b from initial_ws and apply all ops
    let mut ws_b = initial_ws;
    ws_b.set_device_id(Uuid::new_v4());

    for op in ws_a.pending_operations() {
        eprintln!("Applying op: {:?}", op.command);
        let applied = ws_b.apply_remote_operation(op).unwrap();
        assert!(applied);
    }

    // Verify ws_b converged to the state of ws_a
    assert_eq!(ws_b.contexts.len(), ws_a.contexts.len());
    assert_eq!(ws_b.flags.len(), ws_a.flags.len());
    assert_eq!(ws_b.tasks.len(), ws_a.tasks.len());

    let t_a = ws_a.tasks.get(&task_id).unwrap();
    let t_b = ws_b.task_by_uuid(t_a.uuid).unwrap();
    assert_eq!(t_b.title, "Subtask 1 Renamed");
    assert_eq!(t_b.notes, "Detailed notes added");
    assert!(t_b.starred);
    assert_eq!(t_b.importance, 80);

    let p_a = ws_a.tasks.get(&proj_id).unwrap();
    let p_b = ws_b.task_by_uuid(p_a.uuid).unwrap();
    assert_eq!(p_b.title, "Big Project");
    assert_eq!(
        p_b.deleted_at,
        Some(NaiveDate::from_ymd_opt(2026, 10, 21).unwrap())
    );
}

#[test]
fn first_inbox_creation_replays_with_inbox_identity() {
    let initial = Workspace::new();
    let mut source = initial.clone();
    let inbox = source.ensure_inbox();
    source
        .create_task(Some(inbox), TaskKind::Task, "First item")
        .unwrap();
    let operations = source.record_diff_operations(&initial);
    assert!(operations
        .iter()
        .any(|op| matches!(op.command, WorkspaceCommand::EnsureInbox { .. })));

    let mut replica = initial;
    replica.set_device_id(Uuid::new_v4());
    for operation in &operations {
        replica.apply_remote_operation(operation).unwrap();
    }
    let remote_inbox = replica.inbox_id().expect("replica Inbox");
    assert_eq!(replica.tasks[&remote_inbox].uuid, source.tasks[&inbox].uuid);
    assert_eq!(replica.inbox_tasks().len(), 1);
    replica.validate().unwrap();
}

#[test]
fn diff_replay_creates_referenced_entities_before_assignments() {
    let initial = Workspace::new();
    let mut source = initial.clone();
    let first_context = source.create_context("First").unwrap();
    let second_context = source.create_context("Second").unwrap();
    source
        .add_context_inclusion(first_context, second_context)
        .unwrap();
    let dependent = source
        .create_task(None, TaskKind::Task, "Dependent")
        .unwrap();
    let prerequisite = source
        .create_task(None, TaskKind::Task, "Prerequisite")
        .unwrap();
    source.add_dependency(dependent, prerequisite).unwrap();
    let operations = source.record_diff_operations(&initial);

    let mut replica = initial;
    for operation in &operations {
        replica.apply_remote_operation(operation).unwrap();
    }
    let copied_dependent = replica.task_by_uuid(source.tasks[&dependent].uuid).unwrap();
    let copied_prerequisite = replica
        .task_by_uuid(source.tasks[&prerequisite].uuid)
        .unwrap();
    assert!(copied_dependent
        .dependencies
        .contains(&copied_prerequisite.id));
    let copied_context = replica
        .context_by_uuid(source.contexts[&first_context].uuid)
        .unwrap();
    let included = replica
        .context_by_uuid(source.contexts[&second_context].uuid)
        .unwrap();
    assert!(copied_context.includes.contains(&included.id));
    replica.validate().unwrap();
}

#[test]
fn a_saved_view_keeps_its_contexts_flags_and_place_on_another_device() {
    let mut source = Workspace::new();
    // The other device numbers its contexts and flags differently.
    let mut replica = Workspace::new();
    replica.create_context("Local").unwrap();
    replica.create_flag("Local", FlagColor::default()).unwrap();

    let before = source.clone();
    let home = source.create_context("Home").unwrap();
    let red = source.create_flag("Red", FlagColor::default()).unwrap();
    let filter = ViewFilter {
        contexts: [home].into(),
        flag: Some(red),
        flags: [red].into(),
        ..Default::default()
    };
    let view = source
        .create_saved_view_full("Home", filter.clone(), Some("Mine".into()), 3, None)
        .unwrap();
    for operation in source.record_diff_operations(&before) {
        replica.apply_remote_operation(&operation).unwrap();
    }
    let uuid = source.views[&view].uuid;
    let home_there = replica
        .context_id_by_uuid(source.contexts[&home].uuid)
        .unwrap();
    let red_there = replica.flag_id_by_uuid(source.flags[&red].uuid).unwrap();
    assert_ne!((home_there, red_there), (home, red));
    let copy = replica.view_by_uuid(uuid).unwrap();
    assert_eq!(copy.filter.contexts, [home_there].into());
    assert_eq!(copy.filter.flag, Some(red_there));
    assert_eq!(copy.filter.flags, [red_there].into());
    assert_eq!((copy.group.as_deref(), copy.order), (Some("Mine"), 3));

    // Moving the view to another group is an edit as well.
    let before = source.clone();
    source
        .update_saved_view_full(view, "Home", filter, Some("Other".into()), 4, None)
        .unwrap();
    let operations = source.record_diff_operations(&before);
    assert_eq!(operations.len(), 1);
    replica.apply_remote_operation(&operations[0]).unwrap();
    let copy = replica.view_by_uuid(uuid).unwrap();
    assert_eq!((copy.group.as_deref(), copy.order), (Some("Other"), 4));
    assert_eq!(copy.filter.contexts, [home_there].into());
    replica.validate().unwrap();
}

#[test]
fn a_saved_view_from_an_older_version_applies_without_unknown_ids() {
    let mut replica = Workspace::new();
    let uuid = Uuid::new_v4();
    let mut operation = serde_json::to_value(OperationRecord {
        op_id: Uuid::new_v4(),
        device_id: Uuid::new_v4(),
        timestamp: chrono::Utc::now().naive_utc(),
        lamport_clock: 1,
        command: WorkspaceCommand::CreateSavedView {
            view_uuid: uuid,
            name: "Old".into(),
            filter: ViewFilter {
                contexts: [ContextId(40)].into(),
                flag: Some(FlagId(41)),
                flags: [FlagId(41)].into(),
                ..Default::default()
            },
            details: None,
        },
    })
    .unwrap();
    assert!(!operation.to_string().contains("details"));
    let operation: OperationRecord = serde_json::from_value(operation.take()).unwrap();
    replica.apply_remote_operation(&operation).unwrap();
    assert_eq!(
        replica.view_by_uuid(uuid).unwrap().filter,
        ViewFilter::default()
    );
}

#[test]
fn a_failing_pulled_operation_is_skipped_and_the_rest_apply() {
    let mut replica = Workspace::new();
    let local_inbox = replica.ensure_inbox();
    let local_inbox_uuid = replica.tasks[&local_inbox].uuid;

    let remote_device = Uuid::new_v4();
    let op = |lamport_clock, command| OperationRecord {
        op_id: Uuid::new_v4(),
        device_id: remote_device,
        timestamp: chrono::Utc::now().naive_utc(),
        lamport_clock,
        command,
    };
    let before = op(
        1,
        WorkspaceCommand::CreateTask {
            task_uuid: Uuid::new_v4(),
            parent_uuid: None,
            kind: TaskKind::Task,
            title: "Before".into(),
            initial_dates: None,
            contexts: Vec::new(),
            flag_uuid: None,
        },
    );
    // Another Inbox identity: this workspace cannot apply it.
    let failing = op(
        2,
        WorkspaceCommand::EnsureInbox {
            task_uuid: Uuid::new_v4(),
        },
    );
    let after_uuid = Uuid::new_v4();
    let after = op(
        3,
        WorkspaceCommand::CreateTask {
            task_uuid: after_uuid,
            parent_uuid: None,
            kind: TaskKind::Task,
            title: "After".into(),
            initial_dates: None,
            contexts: Vec::new(),
            flag_uuid: None,
        },
    );
    let page = vec![before.clone(), failing.clone(), after.clone()];

    let skipped = replica.apply_remote_operations(&page);
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].op_id, failing.op_id);
    assert!(matches!(skipped[0].error, CoreError::CorruptData(_)));
    assert!(replica.task_id_by_uuid(after_uuid).is_some());
    assert_eq!(
        replica.tasks[&replica.inbox_id().unwrap()].uuid,
        local_inbox_uuid
    );
    for op in &page {
        assert!(replica.is_operation_applied(&op.op_id));
    }
    replica.validate().unwrap();

    // Pulling the same page again changes nothing and reports nothing.
    let tasks = replica.tasks.len();
    assert!(replica.apply_remote_operations(&page).is_empty());
    assert_eq!(replica.tasks.len(), tasks);
}

#[test]
fn pulled_operations_that_all_apply_report_nothing() {
    let mut source = Workspace::new();
    let baseline = source.clone();
    source.create_task(None, TaskKind::Task, "Shared").unwrap();
    let operations = source.record_diff_operations(&baseline);

    let mut replica = baseline;
    replica.set_device_id(Uuid::new_v4());
    assert!(replica.apply_remote_operations(&operations).is_empty());
    assert_eq!(replica.tasks.len(), source.tasks.len());
}

fn create_task_command(title: &str) -> WorkspaceCommand {
    WorkspaceCommand::CreateTask {
        task_uuid: Uuid::new_v4(),
        parent_uuid: None,
        kind: TaskKind::Task,
        title: title.into(),
        initial_dates: None,
        contexts: vec![],
        flag_uuid: None,
    }
}

#[test]
fn a_completed_pull_keeps_only_the_ids_of_queued_operations() {
    let mut ws = Workspace::new();
    let acknowledged = ws.apply_command(create_task_command("Pushed")).unwrap();
    let queued = ws.apply_command(create_task_command("Queued")).unwrap();
    ws.acknowledge_operations_up_to(&[acknowledged.op_id], 1);

    let mut remote = Workspace::new();
    let pulled = remote.apply_command(create_task_command("Remote")).unwrap();
    assert!(ws.apply_remote_operation(&pulled).unwrap());
    // The device's own pushed operation comes back in the same pull.
    assert!(!ws.apply_remote_operation(&acknowledged).unwrap());
    ws.set_server_cursor(3);
    ws.forget_pulled_operation_ids();

    assert_eq!(
        ws.sync_state.applied_operation_ids,
        BTreeSet::from([queued.op_id])
    );
    // A queued operation that the server returns is still not applied twice.
    let tasks = ws.tasks.len();
    assert!(!ws.apply_remote_operation(&queued).unwrap());
    assert_eq!(ws.tasks.len(), tasks);
}

#[test]
fn a_snapshot_keeps_this_devices_identity_and_queued_operations() {
    let mut server = Workspace::new();
    server.ensure_inbox();
    server.apply_command(create_task_command("Remote")).unwrap();
    server.sync_state.pending_operations.clear();

    let mut local = server.clone();
    local.set_device_id(Uuid::new_v4());
    local.sync_state.applied_operation_ids.clear();
    local.sync_state.lamport_clock = 40;
    let queued_uuid = Uuid::new_v4();
    let queued = local
        .apply_command(WorkspaceCommand::CreateTask {
            task_uuid: queued_uuid,
            parent_uuid: None,
            kind: TaskKind::Task,
            title: "Queued here".into(),
            initial_dates: None,
            contexts: vec![],
            flag_uuid: None,
        })
        .unwrap();

    let rebased = local.rebased_onto_snapshot(server.clone(), 9);
    assert_eq!(rebased.device_id(), local.device_id());
    assert_eq!(rebased.server_cursor(), 9);
    assert!(rebased.lamport_clock() > queued.lamport_clock);
    assert_eq!(rebased.pending_operations(), std::slice::from_ref(&queued));
    assert_eq!(
        rebased.task_by_uuid(queued_uuid).unwrap().title,
        "Queued here"
    );
    assert!(rebased.tasks.values().any(|task| task.title == "Remote"));
    assert_eq!(
        rebased.sync_state.applied_operation_ids,
        BTreeSet::from([queued.op_id])
    );
    rebased.validate().unwrap();
}

/// A workspace with entities whose IDs differ from those of `synced_source`.
fn replica_with_other_ids() -> Workspace {
    let mut replica = Workspace::new();
    replica.create_context("Local").unwrap();
    replica.create_flag("Local", FlagColor::default()).unwrap();
    replica
        .create_saved_view("Local", ViewFilter::default())
        .unwrap();
    replica.add_dashboard("Local", 1, Vec::new()).unwrap();
    replica
}

fn send(source: &mut Workspace, before: &Workspace, replica: &mut Workspace) -> usize {
    let operations = source.record_diff_operations(before);
    // As they travel: through JSON.
    let json = serde_json::to_string(&operations).unwrap();
    let operations: Vec<OperationRecord> = serde_json::from_str(&json).unwrap();
    assert!(replica.apply_remote_operations(&operations).is_empty());
    replica.validate().unwrap();
    operations.len()
}

#[test]
fn dashboards_and_rules_reach_another_device_with_its_own_ids() {
    let mut source = Workspace::new();
    let mut replica = replica_with_other_ids();
    let before = source.clone();
    let home = source.create_context("Home").unwrap();
    let red = source.create_flag("Red", FlagColor::default()).unwrap();
    let view = source
        .create_saved_view("View", ViewFilter::default())
        .unwrap();
    let pane = DashboardPane {
        id: 1,
        title: "Pane".into(),
        target: DashboardViewTarget::Saved(view),
        assign_flag_on_drop: Some(red),
        assign_context_on_drop: Some(home),
    };
    let dashboard = source.add_dashboard("Board", 3, vec![pane]).unwrap();
    let rule = source
        .add_automation_rule(
            "Rule",
            AutomationEvent::TaskCompleted,
            AutomationCondition {
                has_context: Some(home),
                has_flag: Some(red),
                ..Default::default()
            },
            vec![
                AutomationAction::SetFlag { flag: Some(red) },
                AutomationAction::SetFlag { flag: None },
                AutomationAction::AddContext { context: home },
                AutomationAction::RemoveContext { context: home },
            ],
        )
        .unwrap();
    source
        .add_formatting_rule(
            "Style",
            FormattingCondition {
                flag: Some(red),
                context: Some(home),
                ..Default::default()
            },
            TaskTextStyle::default(),
        )
        .unwrap();
    send(&mut source, &before, &mut replica);

    let home_there = replica
        .context_id_by_uuid(source.contexts[&home].uuid)
        .unwrap();
    let red_there = replica.flag_id_by_uuid(source.flags[&red].uuid).unwrap();
    let view_there = replica.view_id_by_uuid(source.views[&view].uuid).unwrap();
    assert_ne!((home_there, red_there, view_there), (home, red, view));

    let copy = replica
        .dashboard_by_uuid(source.dashboards[&dashboard].uuid)
        .unwrap();
    assert_ne!(copy.id, dashboard);
    assert_eq!((copy.name.as_str(), copy.columns), ("Board", 3));
    assert_eq!(copy.panes[0].target, DashboardViewTarget::Saved(view_there));
    assert_eq!(copy.panes[0].assign_flag_on_drop, Some(red_there));
    assert_eq!(copy.panes[0].assign_context_on_drop, Some(home_there));

    let rule_uuid = source.automations[&rule].uuid;
    let copy = replica.automation_by_uuid(rule_uuid).unwrap();
    assert!(copy.enabled);
    assert_eq!(copy.condition.has_context, Some(home_there));
    assert_eq!(copy.condition.has_flag, Some(red_there));
    assert_eq!(
        copy.actions,
        vec![
            AutomationAction::SetFlag {
                flag: Some(red_there)
            },
            AutomationAction::SetFlag { flag: None },
            AutomationAction::AddContext {
                context: home_there
            },
            AutomationAction::RemoveContext {
                context: home_there
            },
        ]
    );
    let copy = &replica.formatting_rules[0];
    assert!(copy.enabled);
    assert_eq!(copy.condition.flag, Some(red_there));
    assert_eq!(copy.condition.context, Some(home_there));

    // Edits and deletions follow.
    let before = source.clone();
    source.dashboard_mut(dashboard).unwrap().hotkey = Some("b".into());
    source.automation_rule_mut(rule).unwrap().enabled = false;
    source.formatting_rules[0].style.bold = true;
    assert_eq!(send(&mut source, &before, &mut replica), 3);
    let uuid = source.dashboards[&dashboard].uuid;
    assert_eq!(
        replica.dashboard_by_uuid(uuid).unwrap().hotkey.as_deref(),
        Some("b")
    );
    assert!(!replica.automation_by_uuid(rule_uuid).unwrap().enabled);
    assert!(replica.formatting_rules[0].style.bold);

    let before = source.clone();
    source.remove_dashboard(dashboard).unwrap();
    source.remove_automation_rule(rule).unwrap();
    source.formatting_rules.clear();
    assert_eq!(send(&mut source, &before, &mut replica), 3);
    assert!(replica.dashboard_by_uuid(uuid).is_none());
    assert!(replica.automations.is_empty() && replica.formatting_rules.is_empty());
}

#[test]
fn a_rule_whose_condition_is_unknown_here_does_not_apply_to_other_tasks() {
    let mut source = Workspace::new();
    let mut replica = replica_with_other_ids();
    let home = source.create_context("Home").unwrap();
    let before = source.clone();
    source
        .add_automation_rule(
            "Rule",
            AutomationEvent::TaskCompleted,
            AutomationCondition {
                has_context: Some(home),
                ..Default::default()
            },
            vec![
                AutomationAction::AddContext { context: home },
                AutomationAction::SetStarred { starred: true },
            ],
        )
        .unwrap();
    source
        .add_formatting_rule(
            "Style",
            FormattingCondition {
                context: Some(home),
                ..Default::default()
            },
            TaskTextStyle::default(),
        )
        .unwrap();
    // The replica never heard of the context, though it has one with that ID.
    assert!(replica.contexts.contains_key(&home));
    send(&mut source, &before, &mut replica);
    let copy = replica.automations.values().next().unwrap();
    assert!(!copy.enabled);
    assert_eq!(copy.condition.has_context, None);
    assert_eq!(
        copy.actions,
        vec![AutomationAction::SetStarred { starred: true }]
    );
    assert!(!replica.formatting_rules[0].enabled);
}

#[test]
fn the_order_of_formatting_rules_is_synced() {
    let mut source = Workspace::new();
    let mut replica = Workspace::new();
    let names = |workspace: &Workspace| -> Vec<String> {
        let rules = workspace.formatting_rules.iter();
        rules.map(|rule| rule.name.clone()).collect()
    };
    let add = |workspace: &mut Workspace, name: &str| {
        workspace
            .add_formatting_rule(
                name,
                FormattingCondition::default(),
                TaskTextStyle::default(),
            )
            .unwrap()
    };
    let before = source.clone();
    for name in ["A", "B", "C"] {
        add(&mut source, name);
    }
    assert_eq!(send(&mut source, &before, &mut replica), 3);
    assert_eq!(names(&replica), ["A", "B", "C"]);

    // Removing the first rule and adding one at the end keeps the order of the others.
    let before = source.clone();
    source.formatting_rules.remove(0);
    add(&mut source, "D");
    assert_eq!(send(&mut source, &before, &mut replica), 2);
    assert_eq!(names(&replica), ["B", "C", "D"]);

    add(&mut replica, "Local");
    let before = source.clone();
    source.formatting_rules.reverse();
    assert_eq!(send(&mut source, &before, &mut replica), 1);
    assert_eq!(names(&replica), ["D", "C", "B", "Local"]);
}

#[test]
fn defaults_are_the_same_on_every_device_and_are_not_sent() {
    let mut source = Workspace::new();
    let mut replica = Workspace::new();
    replica.seed_defaults();
    let before = source.clone();
    source.seed_defaults();
    assert_eq!(send(&mut source, &before, &mut replica), 0);
    let uuids = |workspace: &Workspace| -> Vec<Uuid> {
        let dashboards = workspace.dashboards.values().map(|d| d.uuid);
        let automations = workspace.automations.values().map(|a| a.uuid);
        let rules = workspace.formatting_rules.iter().map(|r| r.uuid);
        dashboards.chain(automations).chain(rules).collect()
    };
    assert_eq!(uuids(&source).len(), 9);
    assert_eq!(uuids(&source), uuids(&replica));

    // An edit of one is sent, and so is bringing a deleted one back.
    let before = source.clone();
    let first = *source.dashboards.keys().next().unwrap();
    let removed = source.dashboards.remove(&first).unwrap();
    assert_eq!(send(&mut source, &before, &mut replica), 1);
    assert_eq!(replica.dashboards.len(), 2);
    let before = source.clone();
    source.dashboards.insert(first, removed);
    assert_eq!(send(&mut source, &before, &mut replica), 1);
    assert_eq!(replica.dashboards.len(), 3);
}

/// A server that accepts every operation, in the order of the pushes.
#[derive(Default)]
struct OperationLog(Vec<OperationRecord>);

impl OperationLog {
    fn push(&mut self, device: &mut Workspace) {
        let operations = device.drain_pending_operations();
        self.0.extend(operations);
    }

    fn pull(&self, device: &mut Workspace) {
        let cursor = device.server_cursor() as usize;
        let skipped = device.apply_remote_operations(&self.0[cursor..]);
        assert!(skipped.is_empty());
        device.set_server_cursor(self.0.len() as u64);
        device.forget_pulled_operation_ids();
        device.validate().unwrap();
    }
}

fn edit(device: &mut Workspace, change: impl FnOnce(&mut Workspace)) {
    let before = device.clone();
    change(device);
    device.record_diff_operations(&before);
}

#[test]
fn concurrent_edits_end_the_same_on_every_device() {
    let mut first = Workspace::new();
    let task = first.create_task(None, TaskKind::Task, "Task").unwrap();
    first.ensure_v2_migration();
    let mut second = first.clone();
    second.set_device_id(Uuid::new_v4());
    let mut server = OperationLog::default();

    edit(&mut first, |ws| ws.set_title(task, "First").unwrap());
    edit(&mut second, |ws| {
        ws.set_title(task, "Second").unwrap();
        ws.set_starred(task, true).unwrap();
    });
    server.push(&mut first);
    server.push(&mut second);
    // The second device has edited the task again before the pull.
    edit(&mut second, |ws| ws.set_notes(task, "Later").unwrap());
    edit(&mut first, |ws| ws.set_notes(task, "Earlier").unwrap());
    server.push(&mut first);
    server.pull(&mut second);
    server.pull(&mut first);
    // The last edit the server got stays, and a queued one comes after all of them.
    for device in [&first, &second] {
        assert_eq!(device.tasks[&task].title, "Second");
        assert!(device.tasks[&task].starred);
    }
    assert_eq!(second.tasks[&task].notes, "Later");
    assert_eq!(second.pending_operations().len(), 1);
    server.push(&mut second);
    server.pull(&mut second);
    server.pull(&mut first);
    assert_eq!(first.tasks[&task], second.tasks[&task]);
    assert_eq!(first.tasks[&task].notes, "Later");
}

#[test]
fn pulling_its_own_changes_leaves_a_device_as_it_was() {
    let mut device = Workspace::new();
    let mut server = OperationLog::default();
    edit(&mut device, |ws| {
        let inbox = ws.ensure_inbox();
        let project = ws.create_task(None, TaskKind::Project, "Project").unwrap();
        for title in ["A", "B", "C"] {
            ws.create_task(Some(project), TaskKind::Task, title)
                .unwrap();
        }
        ws.create_task(Some(inbox), TaskKind::Task, "Loose")
            .unwrap();
        ws.create_context("Home").unwrap();
    });
    let project = device.roots[1];
    edit(&mut device, |ws| {
        let last = ws.tasks[&project].children[2];
        ws.move_task(last, Some(project), 0).unwrap();
        ws.set_title(last, "Edited").unwrap();
    });
    server.push(&mut device);
    edit(&mut device, |ws| {
        let first = ws.tasks[&project].children[0];
        ws.remove_task(first).unwrap();
        ws.set_title(project, "Renamed").unwrap();
    });
    let before = device.clone();
    server.pull(&mut device);
    assert_eq!(device.tasks, before.tasks);
    assert_eq!(device.roots, before.roots);
    assert_eq!(device.contexts, before.contexts);
    assert_eq!(device.pending_operations(), before.pending_operations());
}

#[test]
fn tags_time_required_and_hiding_reach_another_device() {
    let mut source = Workspace::new();
    let mut replica = Workspace::new();
    let before = source.clone();
    let set = |ws: &mut Workspace, id, tags: Vec<String>, minutes, hidden| {
        ws.set_text_tags(id, tags).unwrap();
        ws.set_time_required_minutes(id, minutes).unwrap();
        ws.set_hide_in_actions(id, hidden).unwrap();
    };
    let id = source.create_task(None, TaskKind::Task, "Task").unwrap();
    set(&mut source, id, vec!["tag".into()], Some(30), true);
    send(&mut source, &before, &mut replica);
    let uuid = source.tasks[&id].uuid;
    let values = |ws: &Workspace| {
        let task = ws.task_by_uuid(uuid).unwrap();
        (
            task.text_tags.clone(),
            task.time_required_minutes,
            task.hide_in_actions,
        )
    };
    assert_eq!(values(&replica), (vec!["tag".into()], Some(30), true));

    let before = source.clone();
    set(&mut source, id, Vec::new(), None, false);
    assert_eq!(send(&mut source, &before, &mut replica), 3);
    assert_eq!(values(&replica), (Vec::new(), None, false));
}

#[test]
fn the_place_of_a_context_lists_its_actions_and_is_synced() {
    for (latitude, longitude, radius) in [
        (90.1, 0.0, 100),
        (0.0, -180.1, 100),
        (f64::NAN, 0.0, 100),
        (0.0, 0.0, 0),
        (0.0, 0.0, Place::MAX_RADIUS_M + 1),
    ] {
        assert!(Place::new(latitude, longitude, radius).is_err());
    }
    let (latitude, longitude) = (55.751_244, 37.618_423);
    let place = Place::new(latitude, longitude, 200).unwrap();
    assert!(place.contains(latitude, longitude));
    // A thousandth of a degree of latitude is 111 m anywhere, of longitude 63 m here.
    assert!(place.contains(latitude + 0.001, longitude));
    assert!(!place.contains(latitude + 0.002, longitude));
    assert!(place.contains(latitude, longitude + 0.003));
    assert!(!place.contains(latitude, longitude + 0.004));
    // Across the 180th meridian.
    let fiji = Place::new(-17.0, 179.999, 1000).unwrap();
    assert!(fiji.contains(-17.0, -179.999));

    let mut source = Workspace::new();
    let mut replica = replica_with_other_ids();
    let before = source.clone();
    let today = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
    let mall = source.create_context("Mall").unwrap();
    let shop = source.create_context("Shop").unwrap();
    let home = source.create_context("Home").unwrap();
    source.add_context_inclusion(mall, shop).unwrap();
    source.set_context_place(mall, Some(place)).unwrap();
    let mut ids = Vec::new();
    for (title, context) in [("Park", mall), ("Buy", shop), ("Clean", home)] {
        let id = source.create_task(None, TaskKind::Task, title).unwrap();
        source.add_task_context(id, context).unwrap();
        ids.push(id);
    }
    let nearby = |latitude| {
        let mut found = source.nearby_actions(latitude, longitude, today);
        found.sort();
        found
    };
    assert_eq!(nearby(latitude), ids[..2]);
    assert!(nearby(latitude + 1.0).is_empty());

    send(&mut source, &before, &mut replica);
    let uuid = source.contexts[&mall].uuid;
    assert_eq!(replica.context_by_uuid(uuid).unwrap().place, Some(place));
    let before = source.clone();
    source.set_context_place(mall, None).unwrap();
    assert_eq!(send(&mut source, &before, &mut replica), 1);
    assert_eq!(replica.context_by_uuid(uuid).unwrap().place, None);
}
