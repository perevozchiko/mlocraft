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

/// # Safety
/// `handle` is exclusively accessed; `operations_json` is a valid C string; `out_error` is writable or null.
#[no_mangle]
pub unsafe extern "C" fn mlocraft_apply_remote_operations(
    handle: *mut Handle,
    operations_json: *const c_char,
    server_cursor: u64,
    out_error: *mut *mut c_char,
) -> bool {
    guard(false, out_error, || {
        let result = (|| {
            let handle = handle.as_mut().ok_or("missing workspace handle")?;
            let json_str = input(operations_json)?;
            let ops: Vec<OperationRecord> =
                serde_json::from_str(&json_str).map_err(|e| e.to_string())?;
            let mut candidate = handle.workspace.clone();
            for op in &ops {
                candidate
                    .apply_remote_operation(op)
                    .map_err(|e| e.to_string())?;
            }
            if server_cursor > candidate.server_cursor() {
                candidate.set_server_cursor(server_cursor);
            }
            candidate.validate().map_err(|e| e.to_string())?;
            candidate
                .save_json(&handle.path)
                .map_err(|e| e.to_string())?;
            handle.workspace = candidate;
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
            let mut new_ws: Workspace =
                serde_json::from_str(&json_str).map_err(|e| e.to_string())?;

            let local_device_id = handle.workspace.device_id();
            let local_pending = handle.workspace.pending_operations().to_vec();

            // Preserve local device_id and set server_cursor
            new_ws.set_device_id(local_device_id);
            new_ws.set_server_cursor(server_cursor);

            // Re-apply any local pending operations that haven't been applied in the snapshot
            for op in &local_pending {
                if !new_ws.is_operation_applied(&op.op_id) {
                    new_ws
                        .apply_remote_operation(op)
                        .map_err(|e| e.to_string())?;
                }
            }
            new_ws.sync_state.pending_operations = local_pending;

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
