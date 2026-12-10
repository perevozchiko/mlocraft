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
