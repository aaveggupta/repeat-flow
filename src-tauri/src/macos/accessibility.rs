use crate::error::AppResult;
use crate::models::event::EventTarget;

#[cfg(target_os = "macos")]
#[allow(dead_code)]
pub fn get_focused_element(pid: i32) -> AppResult<Option<EventTarget>> {
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;
    use std::ffi::c_void;
    use std::ptr;

    type AXUIElementRef = *mut c_void;
    type AXError = i32;
    const K_AX_ERROR_SUCCESS: AXError = 0;

    extern "C" {
        fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: *const c_void,
            value: *mut *mut c_void,
        ) -> AXError;
    }

    let app_element = unsafe { AXUIElementCreateApplication(pid) };
    if app_element.is_null() {
        return Ok(None);
    }

    let focused_attr = CFString::new("AXFocusedUIElement");
    let mut focused_element: *mut c_void = ptr::null_mut();

    let result = unsafe {
        AXUIElementCopyAttributeValue(
            app_element,
            focused_attr.as_concrete_TypeRef() as *const c_void,
            &mut focused_element,
        )
    };

    if result != K_AX_ERROR_SUCCESS || focused_element.is_null() {
        unsafe { core_foundation::base::CFRelease(app_element as *const c_void) };
        return Ok(None);
    }

    let target = extract_element_info(focused_element);

    unsafe {
        core_foundation::base::CFRelease(focused_element as *const c_void);
        core_foundation::base::CFRelease(app_element as *const c_void);
    }

    Ok(Some(target))
}

#[cfg(not(target_os = "macos"))]
pub fn get_focused_element(_pid: i32) -> AppResult<Option<EventTarget>> {
    Ok(None)
}

#[cfg(target_os = "macos")]
pub fn get_element_at_position(x: f64, y: f64) -> AppResult<Option<EventTarget>> {
    use std::ffi::c_void;
    use std::ptr;

    type AXUIElementRef = *mut c_void;
    type AXError = i32;
    const K_AX_ERROR_SUCCESS: AXError = 0;

    extern "C" {
        fn AXUIElementCreateSystemWide() -> AXUIElementRef;
        fn AXUIElementCopyElementAtPosition(
            application: AXUIElementRef,
            x: f32,
            y: f32,
            element: *mut AXUIElementRef,
        ) -> AXError;
    }

    let system_wide = unsafe { AXUIElementCreateSystemWide() };
    let mut element: AXUIElementRef = ptr::null_mut();

    let result = unsafe {
        AXUIElementCopyElementAtPosition(system_wide, x as f32, y as f32, &mut element)
    };

    unsafe { core_foundation::base::CFRelease(system_wide as *const c_void) };

    if result != K_AX_ERROR_SUCCESS || element.is_null() {
        return Ok(None);
    }

    let target = extract_element_info(element);
    unsafe { core_foundation::base::CFRelease(element as *const c_void) };

    Ok(Some(target))
}

#[cfg(not(target_os = "macos"))]
pub fn get_element_at_position(_x: f64, _y: f64) -> AppResult<Option<EventTarget>> {
    Ok(None)
}

#[cfg(target_os = "macos")]
fn extract_element_info(element: *mut std::ffi::c_void) -> EventTarget {
    let role = get_ax_attribute(element, "AXRole");
    let title = get_ax_attribute(element, "AXTitle");
    let label = get_ax_attribute(element, "AXDescription");
    let identifier = get_ax_attribute(element, "AXIdentifier");

    let mut hierarchy = Vec::new();
    if let Some(ref r) = role {
        hierarchy.push(r.clone());
    }

    EventTarget {
        role,
        title,
        label,
        identifier,
        hierarchy,
    }
}

#[cfg(target_os = "macos")]
fn get_ax_attribute(element: *mut std::ffi::c_void, attribute: &str) -> Option<String> {
    use core_foundation::base::TCFType;
    use core_foundation::string::CFString;
    use std::ffi::c_void;
    use std::ptr;

    type AXUIElementRef = *mut c_void;
    type AXError = i32;
    const K_AX_ERROR_SUCCESS: AXError = 0;

    extern "C" {
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: *const c_void,
            value: *mut *mut c_void,
        ) -> AXError;
    }

    let attr = CFString::new(attribute);
    let mut value: *mut c_void = ptr::null_mut();

    let result = unsafe {
        AXUIElementCopyAttributeValue(
            element,
            attr.as_concrete_TypeRef() as *const c_void,
            &mut value,
        )
    };

    if result != K_AX_ERROR_SUCCESS || value.is_null() {
        return None;
    }

    unsafe {
        extern "C" {
            fn CFGetTypeID(cf: *const c_void) -> usize;
        }
        if CFGetTypeID(value as *const _) != CFString::type_id() {
            // Not a CFString — release the object we own (create rule) and return None.
            core_foundation::base::CFRelease(value as *const c_void);
            return None;
        }
        let cf_str: CFString = CFString::wrap_under_create_rule(value as *const _);
        Some(cf_str.to_string())
    }
}
