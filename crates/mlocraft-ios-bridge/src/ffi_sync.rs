use super::*;

#[derive(Serialize)]
struct SyncInfoDTO {
    workspace_id: Uuid,
    device_id: Uuid,
    server_cursor: u64,
    lamport_clock: u64,
    pending_operations_count: usize,
}

/// # Safety
/// `handle` is live; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_sync_info(
    handle: *const Handle,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            let ws = &handle.workspace;
            let info = SyncInfoDTO {
                workspace_id: ws.workspace_id(),
                device_id: ws.device_id(),
                server_cursor: ws.server_cursor(),
                lamport_clock: ws.lamport_clock(),
                pending_operations_count: ws.pending_operations().len(),
            };
            serde_json::to_string(&info).map_err(|e| e.to_string())
        })();
        match result {
            Ok(json) => output(&json),
            Err(err) => {
                error(out_error, &err);
                std::ptr::null_mut()
            }
        }
    })
}

/// # Safety
/// `handle` is live; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_pending_operations(
    handle: *const Handle,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            serde_json::to_string(handle.workspace.pending_operations()).map_err(|e| e.to_string())
        })();
        match result {
            Ok(json) => output(&json),
            Err(err) => {
                error(out_error, &err);
                std::ptr::null_mut()
            }
        }
    })
}

/// # Safety
/// `handle` is exclusively accessed; `op_ids_json` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_acknowledge_operations(
    handle: *mut Handle,
    op_ids_json: *const c_char,
    server_cursor: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_mut().ok_or("missing workspace handle")?;
            let json_str = input(op_ids_json)?;
            let op_ids: Vec<Uuid> = serde_json::from_str(&json_str).map_err(|e| e.to_string())?;
            let mut candidate = handle.workspace.clone();
            candidate.acknowledge_operations_up_to(&op_ids, server_cursor);
            candidate
                .save_json(&handle.path)
                .map_err(|e| e.to_string())?;
            handle.workspace = candidate;
            Ok::<(), String>(())
        })();
        match result {
            Ok(()) => true,
            Err(err) => {
                error(out_error, &err);
                false
            }
        }
    })
}

/// Applies a page of pulled operations and advances the cursor. An operation
/// that cannot be applied here is skipped, so the page is not pulled again and
/// again; the number skipped is written to `out_skipped`. Pass `pull_complete`
/// for the last page, the one whose cursor is the server's latest: the
/// workspace then forgets the IDs of operations no pull can return again.
///
/// # Safety
/// `handle` is exclusively accessed; `operations_json` is a valid C string;
/// `out_skipped` and `out_error` are writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_apply_remote_operations(
    handle: *mut Handle,
    operations_json: *const c_char,
    server_cursor: u64,
    pull_complete: bool,
    out_skipped: *mut u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_mut().ok_or("missing workspace handle")?;
            let json_str = input(operations_json)?;
            let ops: Vec<OperationRecord> =
                serde_json::from_str(&json_str).map_err(|e| e.to_string())?;
            let mut candidate = handle.workspace.clone();
            let skipped = candidate.apply_remote_operations(&ops);
            if server_cursor > candidate.server_cursor() {
                candidate.set_server_cursor(server_cursor);
            }
            if pull_complete {
                candidate.forget_pulled_operation_ids();
            }
            candidate.validate().map_err(|e| e.to_string())?;
            candidate
                .save_json(&handle.path)
                .map_err(|e| e.to_string())?;
            handle.workspace = candidate;
            handle.history = UndoHistory::default();
            Ok::<u64, String>(skipped.len() as u64)
        })();
        match result {
            Ok(skipped) => {
                if let Some(out) = out_skipped.as_mut() {
                    *out = skipped;
                }
                true
            }
            Err(err) => {
                error(out_error, &err);
                false
            }
        }
    })
}

/// # Safety
/// `handle` is live; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_export_snapshot(
    handle: *const Handle,
    out_error: *mut *mut c_char,
) -> *mut c_char {
    guard(std::ptr::null_mut(), out_error, || {
        let result = (|| {
            let handle = handle.as_ref().ok_or("missing workspace handle")?;
            serde_json::to_string(&handle.workspace).map_err(|e| e.to_string())
        })();
        match result {
            Ok(json) => output(&json),
            Err(err) => {
                error(out_error, &err);
                std::ptr::null_mut()
            }
        }
    })
}

/// # Safety
/// `handle` is exclusively accessed; `snapshot_json` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_replace_snapshot(
    handle: *mut Handle,
    snapshot_json: *const c_char,
    server_cursor: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_mut().ok_or("missing workspace handle")?;
            let json_str = input(snapshot_json)?;
            let snapshot: Workspace = serde_json::from_str(&json_str).map_err(|e| e.to_string())?;
            // Keeps this device's ID and re-applies its queued operations.
            let new_ws = handle
                .workspace
                .rebased_onto_snapshot(snapshot, server_cursor);

            new_ws.validate().map_err(|e| e.to_string())?;
            new_ws.save_json(&handle.path).map_err(|e| e.to_string())?;
            handle.workspace = new_ws;
            handle.history = UndoHistory::default();
            Ok::<(), String>(())
        })();
        match result {
            Ok(()) => true,
            Err(err) => {
                error(out_error, &err);
                false
            }
        }
    })
}

/// # Safety
/// `handle` is exclusively accessed; `device_id` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_set_device_id(
    handle: *mut Handle,
    device_id: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_mut().ok_or("missing workspace handle")?;
            let id_str = input(device_id)?;
            let uuid = Uuid::parse_str(&id_str).map_err(|e| e.to_string())?;
            handle.workspace.set_device_id(uuid);
            handle
                .workspace
                .save_json(&handle.path)
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })();
        match result {
            Ok(()) => true,
            Err(err) => {
                error(out_error, &err);
                false
            }
        }
    })
}

/// # Safety
/// `handle` is exclusively accessed; `workspace_id` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_set_workspace_id(
    handle: *mut Handle,
    workspace_id: *const c_char,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_mut().ok_or("missing workspace handle")?;
            let id_str = input(workspace_id)?;
            let uuid = Uuid::parse_str(&id_str).map_err(|e| e.to_string())?;
            handle.workspace.set_workspace_id(uuid);
            handle
                .workspace
                .save_json(&handle.path)
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })();
        match result {
            Ok(()) => true,
            Err(err) => {
                error(out_error, &err);
                false
            }
        }
    })
}
