use super::*;

#[test]
fn guard_turns_a_panic_into_the_failure_value_and_an_error_message() {
    let mut out_error: *mut c_char = std::ptr::null_mut();
    let result = guard(false, &mut out_error, || -> bool {
        panic!("index out of range")
    });
    assert!(!result);
    assert!(!out_error.is_null());
    let message = unsafe { CString::from_raw(out_error) }
        .into_string()
        .unwrap();
    assert_eq!(message, "internal error: index out of range");

    let pointer = guard(std::ptr::null_mut::<c_char>(), std::ptr::null_mut(), || {
        panic!("{} tasks", 3)
    });
    assert!(pointer.is_null(), "a null error pointer is allowed");

    assert!(guard(false, std::ptr::null_mut(), || true));
}

/// A panic that unwinds into Swift aborts the app, so every exported
/// function must run its body inside `guard`.
#[test]
fn every_exported_function_runs_inside_guard() {
    let sources = [
        include_str!("../ffi_sync.rs"),
        include_str!("../ffi_tasks.rs"),
        include_str!("../ffi_views.rs"),
        include_str!("../ffi_workspace.rs"),
    ];
    let mut exported = 0;
    for source in sources {
        for (start, _) in source.match_indices("extern \"C\" fn ") {
            exported += 1;
            let rest = &source[start..];
            let name = rest["extern \"C\" fn ".len()..].split('(').next().unwrap();
            let body = rest[rest.find('{').unwrap() + 1..].trim_start();
            assert!(
                body.starts_with("guard("),
                "{name} does not run its body inside guard()"
            );
        }
    }
    assert_eq!(exported, 45);
}
