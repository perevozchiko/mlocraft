use super::*;

/// # Safety
/// The handle is exclusively accessed; `json` is a valid UTF-8 C string; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_update_task(
    handle: *mut Handle,
    id: u64,
    json: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let edit: TaskEdit = match input(json)
            .and_then(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
        {
            Ok(edit) => edit,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            let id = TaskId(id);
            ws.set_title(id, edit.title).map_err(|e| e.to_string())?;
            ws.set_notes(id, edit.notes).map_err(|e| e.to_string())?;
            let current = ws.tasks.get(&id).ok_or("task does not exist")?.dates;
            let mut dates = current;
            dates.start = edit.start;
            dates.due = edit.due;
            dates.start_time = edit.start_time.unwrap_or(dates.start_time);
            dates.due_time = edit.due_time.unwrap_or(dates.due_time);
            // Dates of its own end the inheritance, unless the edit is about it.
            dates.inherit = match edit.inherit_dates {
                Some(inherit) => inherit,
                None => dates.inherit && dates == current,
            };
            ws.set_dates(id, dates).map_err(|e| e.to_string())?;
            ws.set_task_contexts(id, edit.contexts)
                .map_err(|e| e.to_string())?;
            ws.set_task_flag(id, edit.flag).map_err(|e| e.to_string())?;
            if let Some(goal) = edit.goal {
                ws.set_goal(id, goal).map_err(|e| e.to_string())?;
            }
            if let Some(hide) = edit.hide_in_actions {
                ws.set_hide_in_actions(id, hide)
                    .map_err(|e| e.to_string())?;
            }
            if let Some(reminder) = edit.reminder_at {
                ws.set_reminder(id, reminder).map_err(|e| e.to_string())?;
            }
            if let Some(starred) = edit.starred {
                ws.set_starred(id, starred).map_err(|e| e.to_string())?;
            }
            if let Some(ref eff) = edit.effort_points {
                let task = ws.tasks.get(&id).ok_or("task does not exist")?;
                let imp = edit.importance.unwrap_or(task.importance);
                let urg = edit.urgency.unwrap_or(task.urgency);
                ws.set_scoring(id, imp, urg, *eff)
                    .map_err(|e| e.to_string())?;
            } else if edit.importance.is_some() || edit.urgency.is_some() {
                let task = ws.tasks.get(&id).ok_or("task does not exist")?;
                let imp = edit.importance.unwrap_or(task.importance);
                let urg = edit.urgency.unwrap_or(task.urgency);
                ws.set_scoring(id, imp, urg, task.effort_points)
                    .map_err(|e| e.to_string())?;
            }
            if let Some(ref rec_opt) = edit.recurrence {
                let current = ws.tasks.get(&id).and_then(|task| task.recurrence);
                match rec_opt {
                    // Setting a rule starts its schedule again from the due date, which
                    // moves a monthly rule on the 31st to the 28th. Editors send the rule
                    // with every edit, so leave an unchanged one alone.
                    Some(dto) if current.as_ref().map(recurrence_to_dto).as_ref() == Some(dto) => {}
                    Some(dto) => {
                        let (mut rule, end, reset_mode, trigger, create_completed_copy) =
                            dto_to_recurrence(dto);
                        // The editor does not show the policy.
                        if let Some(
                            RecurrenceRule::Monthly { policy: kept, .. }
                            | RecurrenceRule::Yearly { policy: kept, .. },
                        ) = current.map(|recurrence| recurrence.rule)
                        {
                            if let RecurrenceRule::Monthly { policy, .. }
                            | RecurrenceRule::Yearly { policy, .. } = &mut rule
                            {
                                *policy = kept;
                            }
                        }
                        ws.set_recurrence_options(
                            id,
                            Some(rule),
                            end,
                            reset_mode,
                            trigger,
                            create_completed_copy,
                        )
                        .map_err(|e| e.to_string())?;
                    }
                    None => {
                        ws.set_recurrence_options(
                            id,
                            None,
                            RecurrenceEnd::None,
                            SubtaskResetMode::None,
                            RecurrenceTrigger::OnParentCompletion,
                            false,
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
            // The recurrence that kept the task from inheriting may just have been removed.
            if edit.inherit_dates == Some(true) {
                let mut dates = ws.tasks.get(&id).ok_or("task does not exist")?.dates;
                dates.inherit = true;
                ws.set_dates(id, dates).map_err(|e| e.to_string())?;
            }
            if let Some(ref new_deps) = edit.dependencies {
                let current_deps: Vec<TaskId> = ws
                    .tasks
                    .get(&id)
                    .map(|t| t.dependencies.iter().copied().collect())
                    .unwrap_or_default();
                for dep in current_deps {
                    let _ = ws.remove_dependency(id, dep);
                }
                for &dep_id in new_deps {
                    let dep = TaskId(dep_id);
                    if dep != id && ws.tasks.contains_key(&dep) {
                        let _ = ws.add_dependency(id, dep);
                    }
                }
            }
            if edit.dependency_mode.is_some() || edit.dependency_delay_days.is_some() {
                let current = ws
                    .tasks
                    .get(&id)
                    .map(|t| t.dependency_rule)
                    .unwrap_or_default();
                let mode = match edit.dependency_mode.as_deref() {
                    Some("any") => DependencyMode::Any,
                    Some("all") => DependencyMode::All,
                    _ => current.mode,
                };
                let delay_days = edit.dependency_delay_days.unwrap_or(current.delay_days);
                ws.set_dependency_rule(id, DependencyRule { mode, delay_days })
                    .map_err(|e| e.to_string())?;
            }
            if let Some(tags) = edit.text_tags {
                ws.set_text_tags(id, tags).map_err(|e| e.to_string())?;
            }
            if let Some(minutes) = edit.time_required_minutes {
                ws.set_time_required_minutes(id, minutes)
                    .map_err(|e| e.to_string())?;
            }
            if edit.review_date.is_some() || edit.review_interval_days.is_some() {
                let task = ws.tasks.get(&id).ok_or("task does not exist")?;
                let r_date = edit.review_date.unwrap_or(task.review_date);
                let r_interval = edit
                    .review_interval_days
                    .unwrap_or(task.review_interval_days);
                ws.set_review(id, r_date, r_interval)
                    .map_err(|e| e.to_string())?;
            }
            if let Some(kind) = edit.kind {
                ws.set_task_kind(id, kind).map_err(|e| e.to_string())?;
            }
            // Conversion and project ordering are one edit; use the resulting kind.
            if let Some(ref pm) = edit.project_mode {
                let task = ws.tasks.get(&id).ok_or("task does not exist")?;
                if task.kind == TaskKind::Project {
                    let mode = if pm == "sequential" {
                        ProjectMode::Sequential
                    } else {
                        ProjectMode::Parallel
                    };
                    ws.set_project_mode(id, mode).map_err(|e| e.to_string())?;
                }
            }
            Ok(())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_move_task(
    handle: *mut Handle,
    id: u64,
    parent: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            let parent = (parent != 0).then_some(TaskId(parent));
            ws.move_task_branches(&[TaskId(id)], parent, None)
                .map_err(|e| e.to_string())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed; out_id is writable; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_duplicate_task(
    handle: *mut Handle,
    id: u64,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if out_id.is_null() {
            error(out_error, "missing output ID pointer");
            return false;
        }
        let mut dup_id = None;
        let saved = apply(handle, out_error, |ws| {
            let new_id = ws.duplicate_task(TaskId(id)).map_err(|e| e.to_string())?;
            dup_id = Some(new_id);
            Ok(())
        });
        if saved {
            *out_id = dup_id.expect("duplicated task id").0;
        }
        saved
    })
}

/// Copies a branch and moves all its dates so that the date of the root chosen by
/// `anchor` (0 start, 1 due, 2 review) becomes the given one.
///
/// # Safety
/// The handle is exclusively accessed; out_id is writable; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_clone_from_template(
    handle: *mut Handle,
    id: u64,
    anchor: u32,
    year: i32,
    month: u32,
    day: u32,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if out_id.is_null() {
            error(out_error, "missing output ID pointer");
            return false;
        }
        let mut clone_id = None;
        let saved = apply(handle, out_error, |ws| {
            let anchor = match anchor {
                0 => AnchorDateType::Start,
                1 => AnchorDateType::Due,
                2 => AnchorDateType::Review,
                _ => return Err("invalid anchor date".into()),
            };
            let new_id = ws
                .clone_task_branch_with_anchor(TaskId(id), anchor, date(year, month, day)?)
                .map_err(|e| e.to_string())?;
            clone_id = Some(new_id);
            Ok(())
        });
        if saved {
            *out_id = clone_id.expect("cloned task id").0;
        }
        saved
    })
}

/// # Safety
/// The handle is exclusively accessed; out_id is writable; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_duplicate_task_at(
    handle: *mut Handle,
    id: u64,
    target: u64,
    as_child: bool,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if out_id.is_null() {
            error(out_error, "missing output ID pointer");
            return false;
        }
        let mut duplicated_id = None;
        let saved = apply(handle, out_error, |ws| {
            let new_id = ws.duplicate_task(TaskId(id)).map_err(|e| e.to_string())?;
            ws.reorder_or_reparent_tasks(
                &[new_id],
                TaskId(target),
                if as_child {
                    DropPosition::Into
                } else {
                    DropPosition::After
                },
            )
            .map_err(|e| e.to_string())?;
            duplicated_id = Some(new_id);
            Ok(())
        });
        if saved {
            *out_id = duplicated_id.expect("duplicated task id").0;
        }
        saved
    })
}

/// # Safety
/// The handle is exclusively accessed; ids points to count u64s; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_move_tasks(
    handle: *mut Handle,
    ids: *const u64,
    count: usize,
    parent: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if ids.is_null() || count == 0 {
            return true;
        }
        let task_ids: Vec<TaskId> = std::slice::from_raw_parts(ids, count)
            .iter()
            .copied()
            .map(TaskId)
            .collect();
        apply(handle, out_error, |ws| {
            let parent = (parent != 0).then_some(TaskId(parent));
            ws.move_task_branches(&task_ids, parent, None)
                .map_err(|e| e.to_string())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_reorder_task(
    handle: *mut Handle,
    id: u64,
    target: u64,
    before: bool,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            let position = if before {
                DropPosition::Before
            } else {
                DropPosition::After
            };
            ws.reorder_or_reparent_tasks(&[TaskId(id)], TaskId(target), position)
                .map_err(|e| e.to_string())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed; `name` is a valid UTF-8 C string; output pointers are writable.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_create_context(
    handle: *mut Handle,
    name: *const c_char,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if out_id.is_null() {
            error(out_error, "missing context ID output");
            return false;
        }
        let name = match input(name) {
            Ok(value) => value,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        let mut created = None;
        let saved = apply(handle, out_error, |ws| {
            created = Some(ws.create_context(name).map_err(|e| e.to_string())?);
            Ok(())
        });
        if saved {
            *out_id = created
                .expect("a successful context command returns an ID")
                .0;
        }
        saved
    })
}

/// Sets the place of a context. A radius of 0 m removes it.
///
/// # Safety
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_set_context_place(
    handle: *mut Handle,
    id: u64,
    latitude: f64,
    longitude: f64,
    radius: u32,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            let place = match radius {
                0 => None,
                _ => Some(Place::new(latitude, longitude, radius).map_err(|e| e.to_string())?),
            };
            ws.set_context_place(ContextId(id), place)
                .map_err(|e| e.to_string())
        })
    })
}

/// The IDs of the actions that can be done at a point, as a JSON array.
///
/// # Safety
/// `handle` is live; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_nearby_actions(
    handle: *const Handle,
    latitude: f64,
    longitude: f64,
    year: i32,
    month: u32,
    day: u32,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let today = date(year, month, day)?;
            let ids = handle.workspace.nearby_actions(latitude, longitude, today);
            serde_json::to_string(&ids).map_err(|e| e.to_string())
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
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_add_default_flags(
    handle: *mut Handle,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            ws.ensure_default_flags();
            Ok(())
        })
    })
}
/// # Safety
/// Handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_complete(
    handle: *mut Handle,
    id: u64,
    year: i32,
    month: u32,
    day: u32,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let today = match date(year, month, day) {
            Ok(v) => v,
            Err(e) => {
                error(out_error, &e);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            ws.complete_task_at(TaskId(id), today)
                .map_err(|e| e.to_string())
        })
    })
}
/// Completes a task and gives the automation actions that ran, as a JSON list, so that
/// the app can carry out those that are up to it. The caller frees the list.
///
/// # Safety
/// The handle is exclusively accessed; `out_actions` is writable; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_complete_with_actions(
    handle: *mut Handle,
    id: u64,
    year: i32,
    month: u32,
    day: u32,
    out_actions: *mut *mut c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if out_actions.is_null() {
            error(out_error, "missing actions output");
            return false;
        }
        let today = match date(year, month, day) {
            Ok(v) => v,
            Err(e) => {
                error(out_error, &e);
                return false;
            }
        };
        let mut actions = String::new();
        let saved = apply(handle, out_error, |ws| {
            let executed = ws
                .complete_task_with_actions(TaskId(id), today)
                .map_err(|e| e.to_string())?;
            actions = serde_json::to_string(&executed).map_err(|e| e.to_string())?;
            Ok(())
        });
        if saved {
            *out_actions = output(&actions);
        }
        saved
    })
}
/// # Safety
/// Handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_star(
    handle: *mut Handle,
    id: u64,
    starred: bool,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            ws.set_starred(TaskId(id), starred)
                .map_err(|e| e.to_string())
        })
    })
}
/// # Safety
/// Handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_trash(
    handle: *mut Handle,
    id: u64,
    year: i32,
    month: u32,
    day: u32,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let today = match date(year, month, day) {
            Ok(v) => v,
            Err(e) => {
                error(out_error, &e);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            ws.trash_task(TaskId(id), today).map_err(|e| e.to_string())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed; `ids` points to `count` readable task IDs (or is null
/// when `count` is zero); the error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_trash_many(
    handle: *mut Handle,
    ids: *const u64,
    count: usize,
    year: i32,
    month: u32,
    day: u32,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if ids.is_null() || count == 0 {
            error(out_error, "select at least one task");
            return false;
        }
        let today = match date(year, month, day) {
            Ok(v) => v,
            Err(e) => {
                error(out_error, &e);
                return false;
            }
        };
        let ids: BTreeSet<_> = std::slice::from_raw_parts(ids, count)
            .iter()
            .copied()
            .collect();
        apply(handle, out_error, |ws| {
            for id in ids {
                ws.trash_task(TaskId(id), today)
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed; `json` is a valid UTF-8 C string; output pointers are writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_save_view(
    handle: *mut Handle,
    json: *const c_char,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let edit: ViewEditDTO = match input(json)
            .and_then(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
        {
            Ok(edit) => edit,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        let mut result_id = None;
        let saved = apply(handle, out_error, |ws| {
            if let Some(id) = edit.id {
                let view_id = ViewId(id);
                let existing = ws.views.get(&view_id).ok_or("view does not exist")?.clone();
                let filter = edit.apply_to(existing.filter)?;
                ws.update_saved_view_full(
                    view_id,
                    edit.name,
                    filter,
                    edit.group,
                    edit.order.unwrap_or(existing.order),
                    existing.hotkey,
                )
                .map_err(|e| e.to_string())?;
                result_id = Some(id);
            } else {
                let filter = edit.apply_to(ViewFilter::default())?;
                let view_id = ws
                    .create_saved_view_full(
                        edit.name,
                        filter,
                        edit.group,
                        edit.order.unwrap_or(0),
                        None,
                    )
                    .map_err(|e| e.to_string())?;
                result_id = Some(view_id.0);
            }
            Ok(())
        });
        if saved && !out_id.is_null() {
            if let Some(id) = result_id {
                *out_id = id;
            }
        }
        saved
    })
}

/// # Safety
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_delete_saved_view(
    handle: *mut Handle,
    id: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            ws.remove_saved_view(ViewId(id)).map_err(|e| e.to_string())
        })
    })
}

/// Replaces the formatting rules with a JSON list of them. A rule with the ID 0 is new.
///
/// # Safety
/// The handle is exclusively accessed; `json` is a valid UTF-8 C string; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_set_formatting_rules(
    handle: *mut Handle,
    json: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let rules: Vec<FormattingRule> = match input(json)
            .and_then(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
        {
            Ok(rules) => rules,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            ws.set_formatting_rules(rules).map_err(|e| e.to_string())
        })
    })
}

/// Replaces the automations with a JSON list of them. An automation with the ID 0 is new.
///
/// # Safety
/// The handle is exclusively accessed; `json` is a valid UTF-8 C string; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_set_automations(
    handle: *mut Handle,
    json: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let rules: Vec<AutomationRule> = match input(json)
            .and_then(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
        {
            Ok(rules) => rules,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            ws.set_automation_rules(rules).map_err(|e| e.to_string())
        })
    })
}

/// Saves a dashboard given as JSON. The ID 0 is a new dashboard.
///
/// # Safety
/// The handle is exclusively accessed; `json` is a valid UTF-8 C string; output pointers are writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_save_dashboard(
    handle: *mut Handle,
    json: *const c_char,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let mut dashboard: Dashboard = match input(json)
            .and_then(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
        {
            Ok(dashboard) => dashboard,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        let mut id = dashboard.id;
        let saved = apply(handle, out_error, |ws| {
            if id == DashboardId(0) {
                id = ws
                    .add_dashboard(dashboard.name, dashboard.columns, dashboard.panes)
                    .map_err(|e| e.to_string())?;
                return Ok(());
            }
            // The editor does not show these.
            let current = ws.dashboard(id).map_err(|e| e.to_string())?;
            dashboard.uuid = current.uuid;
            dashboard.hotkey = current.hotkey.clone();
            ws.update_dashboard(dashboard).map_err(|e| e.to_string())
        });
        if saved && !out_id.is_null() {
            *out_id = id.0;
        }
        saved
    })
}

/// # Safety
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_delete_dashboard(
    handle: *mut Handle,
    id: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            ws.remove_dashboard(DashboardId(id))
                .map_err(|e| e.to_string())
        })
    })
}

/// Moves a task to the pane at `pane` of a dashboard, with what the pane does to it.
///
/// # Safety
/// The handle is exclusively accessed and error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_move_task_to_pane(
    handle: *mut Handle,
    task: u64,
    dashboard: u64,
    pane: usize,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        apply(handle, out_error, |ws| {
            let pane = ws
                .dashboard(DashboardId(dashboard))
                .map_err(|e| e.to_string())?
                .panes
                .get(pane)
                .cloned()
                .ok_or("the dashboard has no such pane")?;
            ws.move_task_to_pane(TaskId(task), &pane, None)
                .map_err(|e| e.to_string())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed; `out_count` is writable or null; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_empty_trash(
    handle: *mut Handle,
    out_count: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let mut count = 0;
        let success = apply(handle, out_error, |ws| {
            count = ws.empty_trash() as u64;
            Ok(())
        });
        if success && !out_count.is_null() {
            *out_count = count;
        }
        success
    })
}

/// # Safety
/// The handle is exclusively accessed; `out_count` is writable or null; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_archive_completed(
    handle: *mut Handle,
    out_count: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let mut count = 0;
        let success = apply(handle, out_error, |ws| {
            let options = ArchiveOptions {
                scope: ArchiveScope::EntireOutline,
                completed_before: None,
                require_all_subtasks_completed: false,
                include_do_not_archive: false,
                remove_from_workspace: true,
                purge_permanently: true,
            };
            let report = ws.archive(None, &options).map_err(|e| e.to_string())?;
            count = report.archived_task_count as u64;
            Ok(())
        });
        if success && !out_count.is_null() {
            *out_count = count;
        }
        success
    })
}

/// # Safety
/// The handle is exclusively accessed; `options_json` is a valid C string or null; `out_count` is writable or null; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_archive_with_options(
    handle: *mut Handle,
    options_json: *const c_char,
    out_count: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let options = match archive_options(options_json) {
            Ok(options) => options,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        let mut count = 0;
        let success = apply(handle, out_error, |ws| {
            let report = ws.archive(None, &options).map_err(|e| e.to_string())?;
            count = report.archived_task_count as u64;
            Ok(())
        });
        if success && !out_count.is_null() {
            *out_count = count;
        }
        success
    })
}

unsafe fn archive_options(options_json: *const c_char) -> Result<ArchiveOptions, String> {
    if options_json.is_null() {
        Ok(ArchiveOptions {
            purge_permanently: true,
            ..Default::default()
        })
    } else {
        serde_json::from_str(&input(options_json)?).map_err(|e| e.to_string())
    }
}

/// Returns the exact number of workspace records that the matching archive removes.
/// # Safety
/// The live handle is accessed serially; JSON is a C string or null;
/// output pointers are writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_archive_preview(
    handle: *const Handle,
    options_json: *const c_char,
    out_count: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let options = archive_options(options_json)?;
            let (ids, _) = handle
                .workspace
                .find_archivable_tasks(&options)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>(ids.len() as u64)
        })();
        match result {
            Ok(count) => {
                if !out_count.is_null() {
                    *out_count = count;
                }
                true
            }
            Err(message) => {
                error(out_error, &message);
                false
            }
        }
    })
}
