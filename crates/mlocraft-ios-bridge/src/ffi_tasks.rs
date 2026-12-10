use super::*;

pub(super) unsafe fn apply(
    handle: *mut Handle,
    out_error: *mut *mut c_char,
    change: impl FnOnce(&mut Workspace) -> Result<(), String>,
) -> bool {
    let result = handle
        .as_mut()
        .ok_or_else(|| "missing workspace handle".to_owned())
        .and_then(|h| commit(h, change));
    match result {
        Ok(()) => true,
        Err(message) => {
            error(out_error, &message);
            false
        }
    }
}

/// # Safety
/// Handle is exclusively accessed; strings are valid C strings; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_create(
    handle: *mut Handle,
    parent: u64,
    kind: u32,
    title: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let mut out_id = 0;
        mlocraft_create_task(handle, parent, kind, title, 0, &mut out_id, out_error)
    })
}

/// # Safety
/// Handle is exclusively accessed; strings are valid C strings; error pointer is writable or null.
/// `parent == 0` creates at the root; `parent == u64::MAX` creates inside the Inbox.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_create_task(
    handle: *mut Handle,
    parent: u64,
    kind: u32,
    title: *const c_char,
    after_id: u64,
    out_id: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        if out_id.is_null() {
            error(out_error, "missing output ID pointer");
            return false;
        }
        let title = match input(title) {
            Ok(v) => v,
            Err(e) => {
                error(out_error, &e);
                return false;
            }
        };
        let kind = match kind {
            0 => TaskKind::Task,
            1 => TaskKind::Project,
            2 => TaskKind::Folder,
            _ => {
                error(out_error, "invalid task kind");
                return false;
            }
        };
        let mut created_id = None;
        let saved = apply(handle, out_error, |ws| {
            let parent = if parent == u64::MAX {
                Some(ws.ensure_inbox())
            } else if parent == 0 {
                None
            } else {
                Some(TaskId(parent))
            };
            if parent.is_none() && kind == TaskKind::Task {
                ws.ensure_inbox();
            }
            if after_id > 0 && Some(TaskId(after_id)) != parent {
                let anchor = ws
                    .tasks
                    .get(&TaskId(after_id))
                    .ok_or_else(|| format!("task {} not found", after_id))?;
                if anchor.parent != parent || anchor.deleted_at.is_some() {
                    return Err("insertion anchor must be an active sibling".into());
                }
            }
            let new_id = ws
                .create_task(parent, kind, title)
                .map_err(|e| e.to_string())?;
            if after_id > 0 && Some(TaskId(after_id)) != parent {
                ws.reorder_or_reparent_tasks(&[new_id], TaskId(after_id), DropPosition::After)
                    .map_err(|e| e.to_string())?;
            }
            created_id = Some(new_id);
            Ok(())
        });
        if saved {
            *out_id = created_id.expect("created task id").0;
        }
        saved
    })
}

/// # Safety
/// The handle is accessed serially; `raw` is a UTF-8 C string; caller frees the result.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_capture_preview(
    handle: *const Handle,
    raw: *const c_char,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let raw = input(raw)?;
            if raw.trim().is_empty() {
                return Err("task title is empty".into());
            }
            let preview = capture_preview(&handle.workspace, &raw, None)?;
            serde_json::to_string(&preview).map_err(|e| e.to_string())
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
/// The handle is accessed serially; `raw` is a UTF-8 C string; caller frees the result.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_capture_preview_at(
    handle: *const Handle,
    raw: *const c_char,
    year: i32,
    month: u32,
    day: u32,
    hour: u32,
    minute: u32,
    second: u32,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let raw = input(raw)?;
            if raw.trim().is_empty() {
                return Err("task title is empty".into());
            }
            let date = date(year, month, day)?;
            let time = chrono::NaiveTime::from_hms_opt(hour, minute, second)
                .ok_or_else(|| "invalid time components".to_owned())?;
            let now = NaiveDateTime::new(date, time);
            let preview = capture_preview(&handle.workspace, &raw, Some(now))?;
            serde_json::to_string(&preview).map_err(|e| e.to_string())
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
/// The handle is accessed serially; `json` is a UTF-8 C string; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_capture_create(
    handle: *mut Handle,
    json: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let command: CaptureCommand = match input(json)
            .and_then(|value| serde_json::from_str(&value).map_err(|e| e.to_string()))
        {
            Ok(command) => command,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            let (parsed_title, kind, contexts, _, _, _, importance, urgency) = ws
                .parse_inline_task_tokens(&command.raw)
                .map_err(|e| e.to_string())?;
            let title = command.title.trim();
            if title.is_empty() || parsed_title.trim().is_empty() {
                return Err("task title is empty".into());
            }
            let kind = kind.unwrap_or(TaskKind::Task);
            let parent = match command.parent {
                Some(id) => Some(id),
                None if kind == TaskKind::Task => Some(ws.ensure_inbox()),
                None => None,
            };
            let id = ws
                .create_task(parent, kind, title)
                .map_err(|e| e.to_string())?;
            ws.set_task_contexts(id, contexts)
                .map_err(|e| e.to_string())?;
            ws.set_dates(
                id,
                TaskDates {
                    start: command.start,
                    due: command.due,
                    completed: None,
                    ..Default::default()
                },
            )
            .map_err(|e| e.to_string())?;
            ws.set_starred(id, command.starred)
                .map_err(|e| e.to_string())?;
            ws.set_scoring(id, importance, urgency, None)
                .map_err(|e| e.to_string())?;
            ws.set_reminder(id, command.reminder_at)
                .map_err(|e| e.to_string())?;
            Ok(())
        })
    })
}
/// # Safety
/// Same handle and string requirements as `mlocraft_create`.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_edit(
    handle: *mut Handle,
    id: u64,
    title: *const c_char,
    notes: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let values = (|| Ok::<_, String>((input(title)?, input(notes)?)))();
        let (title, notes) = match values {
            Ok(v) => v,
            Err(e) => {
                error(out_error, &e);
                return false;
            }
        };
        apply(handle, out_error, |ws| {
            ws.set_title(TaskId(id), title).map_err(|e| e.to_string())?;
            ws.set_notes(TaskId(id), notes).map_err(|e| e.to_string())
        })
    })
}

/// # Safety
/// The handle is exclusively accessed; strings are valid C strings; error pointer is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_edit_details(
    handle: *mut Handle,
    id: u64,
    title: *const c_char,
    notes: *const c_char,
    has_due: bool,
    year: i32,
    month: u32,
    day: u32,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let values = (|| Ok::<_, String>((input(title)?, input(notes)?)))();
        let (title, notes) = match values {
            Ok(values) => values,
            Err(message) => {
                error(out_error, &message);
                return false;
            }
        };
        let due = if has_due {
            match date(year, month, day) {
                Ok(value) => Some(value),
                Err(message) => {
                    error(out_error, &message);
                    return false;
                }
            }
        } else {
            None
        };
        apply(handle, out_error, |ws| {
            ws.set_title(TaskId(id), title).map_err(|e| e.to_string())?;
            ws.set_notes(TaskId(id), notes).map_err(|e| e.to_string())?;
            let mut dates = ws
                .tasks
                .get(&TaskId(id))
                .ok_or("task does not exist")?
                .dates;
            dates.inherit &= dates.due == due;
            dates.due = due;
            ws.set_dates(TaskId(id), dates).map_err(|e| e.to_string())
        })
    })
}
