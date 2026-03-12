use crate::models::window::PermissionStatus;

#[cfg(target_os = "macos")]
use core_graphics::access::ScreenCaptureAccess;

pub fn check_permissions() -> PermissionStatus {
    PermissionStatus {
        accessibility: check_accessibility(),
        screen_recording: check_screen_recording(),
        input_monitoring: check_input_monitoring(),
    }
}

#[cfg(target_os = "macos")]
fn check_accessibility() -> bool {
    use std::ffi::c_void;
    extern "C" {
        fn AXIsProcessTrusted() -> bool;
    }
    let _ = std::ptr::null::<c_void>();
    unsafe { AXIsProcessTrusted() }
}

#[cfg(not(target_os = "macos"))]
fn check_accessibility() -> bool {
    false
}

#[cfg(target_os = "macos")]
fn check_screen_recording() -> bool {
    ScreenCaptureAccess::default().preflight()
}

#[cfg(not(target_os = "macos"))]
fn check_screen_recording() -> bool {
    false
}

#[cfg(target_os = "macos")]
fn check_input_monitoring() -> bool {
    extern "C" {
        fn CGPreflightListenEventAccess() -> bool;
    }
    unsafe { CGPreflightListenEventAccess() }
}

#[cfg(not(target_os = "macos"))]
fn check_input_monitoring() -> bool {
    false
}

#[cfg(target_os = "macos")]
pub fn request_accessibility() {
    use std::ffi::c_void;

    extern "C" {
        fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    }

    use core_foundation::base::TCFType;
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::string::CFString;

    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let value = CFBoolean::true_value();

    let keys = vec![key.as_CFType()];
    let values = vec![value.as_CFType()];
    let cf_options = CFDictionary::from_CFType_pairs(&keys.iter().zip(values.iter()).map(|(k, v)| (k.clone(), v.clone())).collect::<Vec<_>>());

    unsafe {
        AXIsProcessTrustedWithOptions(cf_options.as_concrete_TypeRef() as *const c_void);
    }
}

#[cfg(not(target_os = "macos"))]
pub fn request_accessibility() {}

pub fn request_screen_recording() {
    #[cfg(target_os = "macos")]
    {
        ScreenCaptureAccess::default().request();
    }
}

pub fn request_input_monitoring() {
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn CGRequestListenEventAccess() -> bool;
        }
        // This triggers the system prompt on first call.  On subsequent
        // calls it returns the cached result; if denied, open Settings
        // so the user can toggle the switch manually.
        let granted = unsafe { CGRequestListenEventAccess() };
        if !granted {
            let _ = std::process::Command::new("open")
                .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")
                .spawn();
        }
    }
}
