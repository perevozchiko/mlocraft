use super::*;

/// # Safety
/// `path` is a valid C string and `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_open(
    path: *const c_char,
    out_error: *mut *mut c_char,
) -> *mut Handle {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let path = PathBuf::from(input(path)?);
            let workspace = Workspace::load_or_default(&path).map_err(|e| e.to_string())?;
            Ok::<_, String>(Handle {
                path,
                workspace,
                history: UndoHistory::default(),
            })
        })();
        match result {
            Ok(handle) => Box::into_raw(Box::new(handle)),
            Err(message) => {
                error(out_error, &message);
                std::ptr::null_mut()
            }
        }
    })
}
/// # Safety
/// `handle` is null or an owned pointer returned by `mlocraft_open` exactly once.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_close(handle: *mut Handle) {
    guard((), std::ptr::null_mut(), || {
        if !handle.is_null() {
            drop(Box::from_raw(handle));
        }
    })
}
/// # Safety
/// `value` is null or a string returned by this library exactly once.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_string_free(value: *mut c_char) {
    guard((), std::ptr::null_mut(), || {
        if !value.is_null() {
            drop(CString::from_raw(value));
        }
    })
}
/// # Safety
/// `handle` is live and accessed serially; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_snapshot(
    handle: *const Handle,
    year: i32,
    month: u32,
    day: u32,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let today = date(year, month, day)?;
            let ws = &handle.workspace;
            let tasks = ws
                .tasks
                .values()
                .map(|task| {
                    let progress = if task.kind == TaskKind::Project {
                        ws.project_progress(task.id)
                            .ok()
                            .and_then(|p| p.percentage())
                    } else {
                        None
                    };
                    let dep_mode = match task.dependency_rule.mode {
                        DependencyMode::All => "all",
                        DependencyMode::Any => "any",
                    };
                    let proj_mode = match task.project_mode {
                        ProjectMode::Sequential => "sequential",
                        ProjectMode::Parallel => "parallel",
                    };
                    Ok(TaskDTO {
                        id: task.id,
                        title: &task.title,
                        notes: &task.notes,
                        parent: task.parent,
                        children: &task.children,
                        kind: task.kind,
                        status: task.status,
                        start: task.dates.start,
                        due: task.dates.due,
                        start_time: task.dates.start_time,
                        due_time: task.dates.due_time,
                        inherit_dates: task.dates.inherit,
                        style: ws.evaluate_task_style(task.id, today),
                        contexts: &task.contexts,
                        flag: task.flag,
                        starred: task.starred,
                        deleted: task.deleted_at.is_some(),
                        importance: task.importance,
                        urgency: task.urgency,
                        reminder_at: task.reminder_at,
                        created_at: task.created_at,
                        modified_at: task.modified_at,
                        progress,
                        recurrence: task.recurrence.as_ref().map(recurrence_to_dto),
                        dependencies: task.dependencies.iter().copied().collect(),
                        dependency_mode: dep_mode,
                        dependency_delay_days: task.dependency_rule.delay_days,
                        project_mode: proj_mode,
                        effort_points: task.effort_points,
                        goal: task.goal,
                        hide_in_actions: task.hide_in_actions,
                        text_tags: &task.text_tags,
                        time_required_minutes: task.time_required_minutes,
                        review_date: task.review_date,
                        review_interval_days: task.review_interval_days,
                        action_blockers: ws
                            .action_blockers(task.id, today)
                            .map_err(|e| e.to_string())?
                            .iter()
                            .map(|blocker| match blocker {
                                ActionBlocker::Project => "project",
                                ActionBlocker::Folder => "folder",
                                ActionBlocker::Deleted { .. } => "deleted",
                                ActionBlocker::HiddenInActions => "hidden",
                                ActionBlocker::HiddenAncestorInActions { .. } => "hidden_ancestor",
                                ActionBlocker::InactiveTask { .. } => "inactive",
                                ActionBlocker::InactiveAncestor { .. } => "inactive_ancestor",
                                ActionBlocker::StartDate { .. } => "start_date",
                                ActionBlocker::WaitingForDependencies { .. } => "dependencies",
                                ActionBlocker::MissingCompletionDate { .. } => "missing_completion",
                                ActionBlocker::DependencyDelay { .. } => "dependency_delay",
                                ActionBlocker::DependencyDelayOutOfRange { .. } => {
                                    "delay_out_of_range"
                                }
                                ActionBlocker::SequentialSibling { .. } => "sequential",
                                ActionBlocker::ClosedContexts { .. } => "closed_contexts",
                            })
                            .collect(),
                    })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let views: Result<Vec<_>, String> = ws
                .views
                .values()
                .map(|view| {
                    let task_ids = ws
                        .query_saved_view(view.id, today)
                        .map_err(|e| e.to_string())?;
                    let groups = if view.filter.group_by == ViewGroup::None {
                        Vec::new()
                    } else {
                        ws.group_tasks(&task_ids, view.filter.group_by)
                            .into_iter()
                            .map(|(title, task_ids)| ViewGroupDTO { title, task_ids })
                            .collect()
                    };
                    Ok(ViewDTO {
                        id: view.id.0,
                        name: &view.name,
                        task_ids,
                        groups,
                        filter: &view.filter,
                        group: view.group.as_deref(),
                        order: view.order,
                        only_next_actions: view.filter.only_next_actions,
                    })
                })
                .collect();
            serde_json::to_string(&Snapshot {
                tasks,
                roots: &ws.roots,
                inbox: ws.inbox_id(),
                inbox_tasks: ws.inbox_tasks(),
                active_actions: ws.query_actions(ActionQueryMode::Active, today),
                pending_reviews: ws.pending_reviews(today),
                views: views?,
                formatting_rules: ws.formatting_rules(),
                automations: ws.automations.values().collect(),
                dashboards: ws
                    .dashboards
                    .values()
                    .map(|dashboard| DashboardDTO {
                        id: dashboard.id,
                        name: &dashboard.name,
                        columns: dashboard.columns,
                        panes: dashboard
                            .panes
                            .iter()
                            .map(|pane| DashboardPaneDTO {
                                pane,
                                task_ids: ws.query_dashboard_target(&pane.target, today),
                            })
                            .collect(),
                    })
                    .collect(),
                contexts: ws
                    .contexts
                    .values()
                    .map(|context| ContextDTO {
                        id: context.id,
                        name: &context.name,
                        place: context.place.map(|place| PlaceDTO {
                            latitude: place.latitude(),
                            longitude: place.longitude(),
                            radius: place.radius_m(),
                        }),
                    })
                    .collect(),
                flags: ws
                    .flags
                    .values()
                    .map(|flag| FlagDTO {
                        id: flag.id,
                        name: &flag.name,
                        color: flag.color,
                        hidden: flag.hide_in_selector,
                    })
                    .collect(),
            })
            .map_err(|e| e.to_string())
        })();
        match result {
            Ok(json) => output(&json),
            Err(message) => {
                error(out_error, &message);
                std::ptr::null_mut()
            }
        }
    })
}

/// # Safety
/// `path` is a valid C string and `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_preview_file(
    path: *const c_char,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let path = input(path)?;
            let workspace = Workspace::load_json(path).map_err(|e| e.to_string())?;
            serde_json::to_string(&summarize(&workspace)).map_err(|e| e.to_string())
        })();
        match result {
            Ok(json) => output(&json),
            Err(message) => {
                error(out_error, &message);
                std::ptr::null_mut()
            }
        }
    })
}

/// # Safety
/// `handle` is exclusively accessed; `source` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_import_file(
    handle: *mut Handle,
    source: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let source = match input(source) {
            Ok(path) => path,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        let result = handle
            .as_mut()
            .ok_or_else(|| "missing workspace handle".to_owned())
            .and_then(|handle| {
                let imported = Workspace::load_json(source).map_err(|e| e.to_string())?;
                if let Err(error) = imported.save_json(&handle.path) {
                    if let Ok(on_disk) = Workspace::load_json(&handle.path) {
                        handle.workspace = on_disk;
                    }
                    return Err(error.to_string());
                }
                handle.workspace = imported;
                Ok(())
            });
        match result {
            Ok(()) => true,
            Err(message) => {
                error(out_error, &message);
                false
            }
        }
    })
}

/// # Safety
/// `handle` is live and accessed serially; `destination` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_export_file(
    handle: *const Handle,
    destination: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let destination = PathBuf::from(input(destination)?);
            if destination.exists() {
                return Err("export destination already exists".into());
            }
            handle
                .workspace
                .save_json(destination)
                .map_err(|e| e.to_string())
        })();
        match result {
            Ok(()) => true,
            Err(message) => {
                error(out_error, &message);
                false
            }
        }
    })
}

/// # Safety
/// `path` is a valid C string and `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_restore_backup(
    path: *const c_char,
    out_error: *mut *mut c_char,
) -> *mut Handle {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let path = PathBuf::from(input(path)?);
            let workspace = Workspace::restore_from_backup(&path).map_err(|e| e.to_string())?;
            Ok::<_, String>(Handle {
                path,
                workspace,
                history: UndoHistory::default(),
            })
        })();
        match result {
            Ok(handle) => Box::into_raw(Box::new(handle)),
            Err(message) => {
                error(out_error, &message);
                std::ptr::null_mut()
            }
        }
    })
}

pub(super) fn commit(
    handle: &mut Handle,
    change: impl FnOnce(&mut Workspace) -> Result<(), String>,
) -> Result<(), String> {
    let mut candidate = handle.workspace.clone();
    change(&mut candidate)?;
    candidate.record_diff_operations(&handle.workspace);
    candidate.validate().map_err(|e| e.to_string())?;
    if let Err(error) = candidate.save_json(&handle.path) {
        // A directory sync error can happen after the new snapshot was installed.
        // Reload whichever validated snapshot is now primary before accepting another edit.
        if let Ok(on_disk) = Workspace::load_json(&handle.path) {
            handle.workspace = on_disk;
        }
        return Err(error.to_string());
    }
    handle.history.record(handle.workspace.clone());
    handle.workspace = candidate;
    Ok(())
}

pub(super) fn travel_history(handle: &mut Handle, redo: bool) -> Result<(), String> {
    let current = handle.workspace.clone();
    let mut next_history = handle.history.clone();
    let Some(mut candidate) = (if redo {
        next_history.redo(current.clone())
    } else {
        next_history.undo(current.clone())
    }) else {
        return Err(if redo {
            "nothing to redo"
        } else {
            "nothing to undo"
        }
        .into());
    };
    candidate.sync_state = current.sync_state.clone();
    candidate.preserve_inbox_from(&current);
    candidate.record_diff_operations(&current);
    candidate.validate().map_err(|e| e.to_string())?;
    candidate
        .save_json(&handle.path)
        .map_err(|e| e.to_string())?;
    handle.workspace = candidate;
    handle.history = next_history;
    Ok(())
}

/// # Safety
/// `handle` is exclusively accessed; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_undo(handle: *mut Handle, out_error: *mut *mut c_char) -> bool {
    guard(false, out_error, || {
        match handle
            .as_mut()
            .ok_or_else(|| "missing workspace handle".to_owned())
            .and_then(|h| travel_history(h, false))
        {
            Ok(()) => true,
            Err(message) => {
                error(out_error, &message);
                false
            }
        }
    })
}

/// # Safety
/// `handle` is exclusively accessed; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_redo(handle: *mut Handle, out_error: *mut *mut c_char) -> bool {
    guard(false, out_error, || {
        match handle
            .as_mut()
            .ok_or_else(|| "missing workspace handle".to_owned())
            .and_then(|h| travel_history(h, true))
        {
            Ok(()) => true,
            Err(message) => {
                error(out_error, &message);
                false
            }
        }
    })
}

/// # Safety
/// `handle` is a valid pointer or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_can_undo(handle: *const Handle) -> bool {
    guard(false, std::ptr::null_mut(), || {
        handle.as_ref().is_some_and(|h| h.history.can_undo())
    })
}

/// # Safety
/// `handle` is a valid pointer or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_can_redo(handle: *const Handle) -> bool {
    guard(false, std::ptr::null_mut(), || {
        handle.as_ref().is_some_and(|h| h.history.can_redo())
    })
}
