use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::error::AppResult;
use crate::models::event::{CapturedEvent, Coordinates, EventType};

pub struct EventListener {
    is_running: Arc<AtomicBool>,
}

impl EventListener {
    pub fn new() -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);
    }

    #[cfg(target_os = "macos")]
    pub fn start<F>(
        &self,
        session_id: String,
        watched_apps: Vec<String>,
        callback: F,
    ) -> AppResult<()>
    where
        F: Fn(CapturedEvent) + Send + 'static,
    {
        use core_graphics::event::{
            CGEvent, CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions,
            CGEventTapPlacement, CGEventType, EventField,
        };
        use std::sync::mpsc;

        self.is_running.store(true, Ordering::SeqCst);
        let is_running = self.is_running.clone();

        std::thread::spawn(move || {
            let (tx, rx) = mpsc::channel::<CapturedEvent>();

            // Process events in a separate thread
            let session_id_clone = session_id.clone();
            let is_running_clone = is_running.clone();
            std::thread::spawn(move || {
                while is_running_clone.load(Ordering::SeqCst) {
                    match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                        Ok(event) => callback(event),
                        Err(mpsc::RecvTimeoutError::Timeout) => continue,
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
                let _ = session_id_clone;
            });

            // CGEventTap runs on current thread's run loop
            let event_types = vec![
                CGEventType::LeftMouseDown,
                CGEventType::RightMouseDown,
                CGEventType::KeyDown,
                CGEventType::ScrollWheel,
            ];

            let tx_clone = tx.clone();
            let watched_apps_clone = watched_apps.clone();
            let session_id_tap = session_id.clone();

            let tap = CGEventTap::new(
                CGEventTapLocation::HID,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::ListenOnly,
                event_types,
                move |_proxy, event_type, event: &CGEvent| {
                    if !is_running.load(Ordering::SeqCst) {
                        return None;
                    }

                    let location = event.location();

                    // Get the frontmost app name via accessibility
                    let (app_name, window_title) =
                        get_frontmost_app_info().unwrap_or(("Unknown".into(), "Unknown".into()));

                    // Filter by watched apps
                    if !watched_apps_clone.is_empty()
                        && !watched_apps_clone
                            .iter()
                            .any(|a| a.eq_ignore_ascii_case(&app_name))
                    {
                        return None;
                    }

                    let event_type_mapped = match event_type {
                        CGEventType::LeftMouseDown => EventType::MouseClick,
                        CGEventType::RightMouseDown => EventType::MouseRightClick,
                        CGEventType::KeyDown => {
                            let flags = event.get_flags();
                            if flags.contains(CGEventFlags::CGEventFlagCommand)
                                || flags.contains(CGEventFlags::CGEventFlagControl)
                                || flags.contains(CGEventFlags::CGEventFlagAlternate)
                            {
                                EventType::KeyCombo
                            } else {
                                EventType::KeyPress
                            }
                        }
                        CGEventType::ScrollWheel => EventType::Scroll,
                        _ => return None,
                    };

                    let mut captured = CapturedEvent::new(
                        &session_id_tap,
                        event_type_mapped.clone(),
                        window_title,
                        app_name,
                    );
                    captured.coordinates = Some(Coordinates {
                        x: location.x,
                        y: location.y,
                    });

                    // Extract key value for key events
                    if event_type_mapped == EventType::KeyPress
                        || event_type_mapped == EventType::KeyCombo
                    {
                        let keycode = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE);
                        captured.value = Some(format!("keycode:{}", keycode));
                    }

                    // Get accessibility info for the element at click position
                    if event_type_mapped == EventType::MouseClick
                        || event_type_mapped == EventType::MouseRightClick
                    {
                        if let Ok(Some(target)) =
                            crate::macos::accessibility::get_element_at_position(
                                location.x,
                                location.y,
                            )
                        {
                            captured.target = Some(target);
                        }
                    }

                    let _ = tx_clone.send(captured);
                    None // Don't modify the event
                },
            );

            if let Ok(tap) = tap {
                let loop_source = tap.mach_port.create_runloop_source(0).expect("runloop source");
                unsafe {
                    let run_loop = core_foundation::runloop::CFRunLoop::get_current();
                    run_loop.add_source(
                        &loop_source,
                        core_foundation::runloop::kCFRunLoopCommonModes,
                    );
                    tap.enable();
                    core_foundation::runloop::CFRunLoop::run_current();
                }
            } else {
                log::error!("Failed to create CGEventTap — accessibility permission required");
            }
        });

        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    pub fn start<F>(
        &self,
        _session_id: String,
        _watched_apps: Vec<String>,
        _callback: F,
    ) -> AppResult<()>
    where
        F: Fn(CapturedEvent) + Send + 'static,
    {
        Err(crate::error::AppError::Capture(
            "Event capture is only supported on macOS".into(),
        ))
    }
}

#[cfg(target_os = "macos")]
fn get_frontmost_app_info() -> Option<(String, String)> {
    use objc::runtime::{Class, Object};
    use objc::{msg_send, sel, sel_impl};

    unsafe {
        let workspace_class = Class::get("NSWorkspace")?;
        let workspace: *mut Object = msg_send![workspace_class, sharedWorkspace];
        let frontmost_app: *mut Object = msg_send![workspace, frontmostApplication];
        if frontmost_app.is_null() {
            return None;
        }

        let name: *mut Object = msg_send![frontmost_app, localizedName];
        let app_name = if !name.is_null() {
            let utf8: *const std::ffi::c_char = msg_send![name, UTF8String];
            if !utf8.is_null() {
                std::ffi::CStr::from_ptr(utf8)
                    .to_string_lossy()
                    .into_owned()
            } else {
                "Unknown".to_string()
            }
        } else {
            "Unknown".to_string()
        };

        // For window title, we'd need accessibility API, simplified here
        Some((app_name, String::new()))
    }
}
