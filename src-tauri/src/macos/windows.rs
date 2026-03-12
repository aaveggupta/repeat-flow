use crate::error::AppResult;
use crate::models::window::{AppWindow, RunningApp, WindowBounds};

#[cfg(target_os = "macos")]
extern "C" {
    fn CFGetTypeID(cf: *const std::ffi::c_void) -> usize;
    fn CFDictionaryGetTypeID() -> usize;
}

#[cfg(target_os = "macos")]
pub fn list_running_apps() -> AppResult<Vec<RunningApp>> {
    use core_foundation::array::CFArray;
    use core_foundation::base::TCFType;
    use core_foundation::dictionary::CFDictionary;
    use core_graphics::window::{
        kCGNullWindowID, kCGWindowListOptionOnScreenOnly, CGWindowListCopyWindowInfo,
    };

    let window_list_info = unsafe {
        CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID)
    };

    if window_list_info.is_null() {
        return Ok(Vec::new());
    }

    let windows: CFArray = unsafe { CFArray::wrap_under_get_rule(window_list_info) };
    let mut apps_map: std::collections::HashMap<i32, RunningApp> = std::collections::HashMap::new();

    for i in 0..windows.len() {
        let dict: CFDictionary = unsafe {
            let Some(ptr) = windows.get(i) else {
                continue;
            };
            let raw = *ptr as *const std::ffi::c_void;
            if CFGetTypeID(raw) != CFDictionaryGetTypeID() {
                continue;
            }
            CFDictionary::wrap_under_get_rule(raw as *const _)
        };

        let owner_name = get_string_value(&dict, "kCGWindowOwnerName").unwrap_or_default();
        let window_name = get_string_value(&dict, "kCGWindowName").unwrap_or_default();
        let owner_pid = get_i32_value(&dict, "kCGWindowOwnerPID").unwrap_or(0);
        let window_id = get_u32_value(&dict, "kCGWindowNumber").unwrap_or(0);
        let is_on_screen = get_bool_value(&dict, "kCGWindowIsOnscreen").unwrap_or(false);
        let layer = get_i32_value(&dict, "kCGWindowLayer").unwrap_or(0);

        // Skip system UI elements and windows without names
        if layer != 0 || owner_name.is_empty() {
            continue;
        }

        let bounds = get_window_bounds(&dict);

        let app_window = AppWindow {
            window_id,
            app_name: owner_name.clone(),
            window_title: window_name,
            app_pid: owner_pid,
            bounds,
            is_on_screen,
        };

        apps_map
            .entry(owner_pid)
            .or_insert_with(|| RunningApp {
                name: owner_name,
                bundle_id: None,
                pid: owner_pid,
                windows: Vec::new(),
            })
            .windows
            .push(app_window);
    }

    let mut apps: Vec<RunningApp> = apps_map.into_values().collect();
    apps.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(apps)
}

#[cfg(not(target_os = "macos"))]
pub fn list_running_apps() -> AppResult<Vec<RunningApp>> {
    Ok(Vec::new())
}

#[cfg(target_os = "macos")]
fn get_string_value(dict: &core_foundation::dictionary::CFDictionary, key: &str) -> Option<String> {
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;

    let cf_key = CFString::new(key);
    dict.find(cf_key.as_concrete_TypeRef() as *const _)
        .and_then(|val| unsafe {
            let raw = *val as *const std::ffi::c_void;
            if CFGetTypeID(raw) != CFString::type_id() {
                return None;
            }
            let cf_str: CFString = CFString::wrap_under_get_rule(raw as *const _);
            Some(cf_str.to_string())
        })
}

#[cfg(target_os = "macos")]
fn get_i32_value(dict: &core_foundation::dictionary::CFDictionary, key: &str) -> Option<i32> {
    use core_foundation::base::TCFType;
    use core_foundation::number::CFNumber;
    use core_foundation::string::CFString;

    let cf_key = CFString::new(key);
    dict.find(cf_key.as_concrete_TypeRef() as *const _)
        .and_then(|val| unsafe {
            let raw = *val as *const std::ffi::c_void;
            if CFGetTypeID(raw) != CFNumber::type_id() {
                return None;
            }
            let cf_num: CFNumber = CFNumber::wrap_under_get_rule(raw as *const _);
            cf_num.to_i32()
        })
}

#[cfg(target_os = "macos")]
fn get_u32_value(dict: &core_foundation::dictionary::CFDictionary, key: &str) -> Option<u32> {
    get_i32_value(dict, key).map(|v| v as u32)
}

#[cfg(target_os = "macos")]
fn get_bool_value(dict: &core_foundation::dictionary::CFDictionary, key: &str) -> Option<bool> {
    get_i32_value(dict, key).map(|v| v != 0)
}

#[cfg(target_os = "macos")]
fn get_window_bounds(dict: &core_foundation::dictionary::CFDictionary) -> WindowBounds {
    use core_foundation::base::TCFType;
    use core_foundation::dictionary::CFDictionary;
    use core_foundation::string::CFString;

    let bounds_key = CFString::new("kCGWindowBounds");
    if let Some(bounds_val) = dict.find(bounds_key.as_concrete_TypeRef() as *const _) {
        let bounds_dict: CFDictionary = unsafe {
            let raw = *bounds_val as *const std::ffi::c_void;
            if CFGetTypeID(raw) != CFDictionaryGetTypeID() {
                return WindowBounds {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 0.0,
                };
            }
            CFDictionary::wrap_under_get_rule(raw as *const _)
        };

        let x = get_f64_from_dict(&bounds_dict, "X").unwrap_or(0.0);
        let y = get_f64_from_dict(&bounds_dict, "Y").unwrap_or(0.0);
        let width = get_f64_from_dict(&bounds_dict, "Width").unwrap_or(0.0);
        let height = get_f64_from_dict(&bounds_dict, "Height").unwrap_or(0.0);

        WindowBounds { x, y, width, height }
    } else {
        WindowBounds {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }
    }
}

#[cfg(target_os = "macos")]
fn get_f64_from_dict(
    dict: &core_foundation::dictionary::CFDictionary,
    key: &str,
) -> Option<f64> {
    use core_foundation::base::TCFType;
    use core_foundation::number::CFNumber;
    use core_foundation::string::CFString;

    let cf_key = CFString::new(key);
    dict.find(cf_key.as_concrete_TypeRef() as *const _)
        .and_then(|val| unsafe {
            let raw = *val as *const std::ffi::c_void;
            if CFGetTypeID(raw) != CFNumber::type_id() {
                return None;
            }
            let cf_num: CFNumber = CFNumber::wrap_under_get_rule(raw as *const _);
            cf_num.to_f64()
        })
}
