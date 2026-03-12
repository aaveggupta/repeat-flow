use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::error::{AppError, AppResult};
use crate::models::event::{CapturedEvent, Coordinates, EventType};

/// A raw `CFRunLoopRef` pointer that we need to send across threads
/// so `stop()` can call `CFRunLoopStop` from outside the tap thread.
struct SendableCFRunLoop(*const std::ffi::c_void);
// SAFETY: CFRunLoopStop is documented as thread-safe.
unsafe impl Send for SendableCFRunLoop {}

pub struct EventListener {
    is_running: Arc<AtomicBool>,
    /// Number of events dropped because the channel was full.
    dropped_count: Arc<AtomicUsize>,
    /// The CFRunLoopRef belonging to the tap thread, set during start().
    run_loop_ref: Mutex<Option<SendableCFRunLoop>>,
    /// Handle for the thread running the CGEventTap / CFRunLoop.
    tap_thread: Mutex<Option<JoinHandle<()>>>,
    /// Handle for the thread consuming captured events and invoking the callback.
    consumer_thread: Mutex<Option<JoinHandle<()>>>,
}

impl EventListener {
    pub fn new() -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            dropped_count: Arc::new(AtomicUsize::new(0)),
            run_loop_ref: Mutex::new(None),
            tap_thread: Mutex::new(None),
            consumer_thread: Mutex::new(None),
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    /// Number of events dropped since the current session started.
    pub fn dropped_count(&self) -> usize {
        self.dropped_count.load(Ordering::Relaxed)
    }

    /// Stop the listener, terminate the run loop, and join both threads.
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);

        // Tell the CFRunLoop to exit so the tap thread unblocks.
        #[cfg(target_os = "macos")]
        if let Ok(mut guard) = self.run_loop_ref.lock() {
            if let Some(rl) = guard.take() {
                extern "C" {
                    fn CFRunLoopStop(rl: *const std::ffi::c_void);
                }
                unsafe {
                    CFRunLoopStop(rl.0);
                }
            }
        }

        // Join the tap thread (should return quickly now that the run loop is stopped).
        if let Ok(mut guard) = self.tap_thread.lock() {
            if let Some(handle) = guard.take() {
                let _ = handle.join();
            }
        }

        // Join the consumer thread (will exit once is_running is false and the
        // event channel disconnects after the tap thread drops its sender).
        if let Ok(mut guard) = self.consumer_thread.lock() {
            if let Some(handle) = guard.take() {
                let _ = handle.join();
            }
        }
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

        // Atomically claim the running slot — prevents double-start race
        // even when initialization hasn't completed yet.
        if self.is_running.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return Err(AppError::Capture("A capture session is already running".into()));
        }

        // Ready channel: the tap thread sends back the CFRunLoopRef on success.
        let (ready_tx, ready_rx) =
            mpsc::sync_channel::<Result<SendableCFRunLoop, String>>(1);

        // Event channel: tap callback → consumer thread.
        // Bounded to apply backpressure — if the consumer (DB writes)
        // can't keep up, the tap callback will block briefly rather
        // than letting memory grow unbounded.
        let (event_tx, event_rx) = mpsc::sync_channel::<CapturedEvent>(1024);

        // Reset the drop counter for the new session.
        self.dropped_count.store(0, Ordering::SeqCst);

        let is_running = self.is_running.clone();
        let dropped_count = self.dropped_count.clone();

        // --- Consumer thread ---------------------------------------------------
        let is_running_consumer = is_running.clone();
        let consumer_handle = match std::thread::Builder::new()
            .name("rf-event-consumer".into())
            .spawn(move || {
                // Use loop instead of while-is_running to avoid exiting before
                // is_running is set true (it's set after tap init succeeds).
                loop {
                    match event_rx.recv_timeout(std::time::Duration::from_millis(100)) {
                        Ok(event) => callback(event),
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            // Only exit on timeout if explicitly stopped.
                            if !is_running_consumer.load(Ordering::SeqCst) {
                                break;
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    }
                }
            }) {
            Ok(handle) => handle,
            Err(e) => {
                self.is_running.store(false, Ordering::SeqCst);
                return Err(AppError::Capture(format!("Failed to spawn consumer thread: {}", e)));
            }
        };

        // --- Tap thread --------------------------------------------------------
        let is_running_tap = is_running.clone();
        let tap_handle = match std::thread::Builder::new()
            .name("rf-event-tap".into())
            .spawn(move || {
                let event_types = vec![
                    CGEventType::LeftMouseDown,
                    CGEventType::RightMouseDown,
                    CGEventType::KeyDown,
                    CGEventType::ScrollWheel,
                ];

                let tx = event_tx;
                let watched = watched_apps;
                let sid = session_id;
                let running = is_running_tap;

                let tap = CGEventTap::new(
                    CGEventTapLocation::HID,
                    CGEventTapPlacement::HeadInsertEventTap,
                    CGEventTapOptions::ListenOnly,
                    event_types,
                    move |_proxy, event_type, event: &CGEvent| {
                        if !running.load(Ordering::SeqCst) {
                            return None;
                        }

                        let location = event.location();

                        let (app_name, window_title) = get_frontmost_app_info()
                            .unwrap_or(("Unknown".into(), "Unknown".into()));

                        if !watched.is_empty()
                            && !watched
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
                            &sid,
                            event_type_mapped.clone(),
                            window_title,
                            app_name,
                        );
                        captured.coordinates = Some(Coordinates {
                            x: location.x,
                            y: location.y,
                        });

                        if event_type_mapped == EventType::KeyPress {
                            // Get the actual typed character via the OS input
                            // method — respects current keyboard layout.
                            // UniCharCount is `unsigned long` = usize on macOS.
                            let mut buf = [0u16; 4];
                            let mut actual_len: usize = 0;
                            unsafe {
                                use foreign_types_shared::ForeignType;
                                extern "C" {
                                    fn CGEventKeyboardGetUnicodeString(
                                        event: *mut std::ffi::c_void,
                                        max_length: usize,
                                        actual_length: *mut usize,
                                        unicode_string: *mut u16,
                                    );
                                }
                                let event_ref =
                                    event.as_ptr() as *mut std::ffi::c_void;
                                CGEventKeyboardGetUnicodeString(
                                    event_ref,
                                    buf.len(),
                                    &mut actual_len,
                                    buf.as_mut_ptr(),
                                );
                            }
                            if actual_len > 0 {
                                let text = String::from_utf16_lossy(
                                    &buf[..actual_len.min(buf.len())],
                                );
                                captured.value = Some(text);
                            } else {
                                // Fallback to raw keycode for non-printable keys.
                                let keycode = event.get_integer_value_field(
                                    EventField::KEYBOARD_EVENT_KEYCODE,
                                );
                                captured.value = Some(format!("keycode:{}", keycode));
                            }
                        }

                        if event_type_mapped == EventType::KeyCombo {
                            let keycode = event
                                .get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE);
                            let flags = event.get_flags();
                            let mut parts: Vec<String> = Vec::new();
                            if flags.contains(CGEventFlags::CGEventFlagCommand) {
                                parts.push("Cmd".into());
                            }
                            if flags.contains(CGEventFlags::CGEventFlagControl) {
                                parts.push("Ctrl".into());
                            }
                            if flags.contains(CGEventFlags::CGEventFlagAlternate) {
                                parts.push("Alt".into());
                            }
                            if flags.contains(CGEventFlags::CGEventFlagShift) {
                                parts.push("Shift".into());
                            }
                            parts.push(format!("keycode:{}", keycode));
                            captured.value = Some(parts.join("+"));
                        }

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

                        // Use try_send to avoid blocking the event tap
                        // callback if the consumer is backed up.  Dropped
                        // events under pressure are preferable to stalling
                        // the system event pipeline.
                        if tx.try_send(captured).is_err() {
                            let prev = dropped_count.fetch_add(1, Ordering::Relaxed);
                            // Log on first drop and then every 100th to
                            // avoid flooding logs under sustained pressure.
                            if prev == 0 || (prev + 1).is_multiple_of(100) {
                                log::warn!(
                                    "Event channel full — {} event(s) dropped so far",
                                    prev + 1
                                );
                            }
                        }
                        None
                    },
                );

                match tap {
                    Ok(tap) => {
                        let loop_source = match tap.mach_port.create_runloop_source(0) {
                            Ok(source) => source,
                            Err(_) => {
                                let _ = ready_tx.send(Err(
                                    "Failed to create CFRunLoop source from event tap mach port".into(),
                                ));
                                return;
                            }
                        };

                        unsafe {
                            let run_loop =
                                core_foundation::runloop::CFRunLoop::get_current();

                            run_loop.add_source(
                                &loop_source,
                                core_foundation::runloop::kCFRunLoopCommonModes,
                            );
                            tap.enable();

                            // Send the raw CFRunLoopRef back so stop() can call
                            // CFRunLoopStop from another thread.
                            use core_foundation::base::TCFType;
                            let rl_ref = run_loop.as_concrete_TypeRef();
                            let _ = ready_tx
                                .send(Ok(SendableCFRunLoop(rl_ref as *const _)));

                            // Block until CFRunLoopStop is called by stop().
                            core_foundation::runloop::CFRunLoop::run_current();
                        }
                    }
                    Err(_) => {
                        let _ = ready_tx.send(Err(
                            "Failed to create CGEventTap. Grant Accessibility \
                             permission in System Settings > Privacy & Security > \
                             Accessibility, then restart the app."
                                .into(),
                        ));
                    }
                }
            }) {
            Ok(handle) => handle,
            Err(e) => {
                self.is_running.store(false, Ordering::SeqCst);
                // Consumer thread will exit on next timeout since is_running is now false.
                let _ = consumer_handle.join();
                return Err(AppError::Capture(format!("Failed to spawn tap thread: {}", e)));
            }
        };

        // --- Wait for the tap thread to report success or failure ---------------
        match ready_rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(Ok(run_loop)) => {
                // is_running is already true (set above via compare_exchange).
                // Stash handles so stop() can clean up.  Lock all three
                // before assigning so a poisoned lock doesn't leave
                // partial state.
                let rl_guard = self.run_loop_ref.lock();
                let tap_guard = self.tap_thread.lock();
                let con_guard = self.consumer_thread.lock();
                match (rl_guard, tap_guard, con_guard) {
                    (Ok(mut rl), Ok(mut tap), Ok(mut con)) => {
                        *rl = Some(run_loop);
                        *tap = Some(tap_handle);
                        *con = Some(consumer_handle);
                        Ok(())
                    }
                    _ => {
                        // Poisoned mutex — release the flag; dropping
                        // the handles will cause threads to exit.
                        self.is_running.store(false, Ordering::SeqCst);
                        Err(AppError::Internal(
                            "Poisoned mutex in EventListener".into(),
                        ))
                    }
                }
            }
            Ok(Err(msg)) => {
                // Initialization failed — release the running flag.
                self.is_running.store(false, Ordering::SeqCst);
                let _ = tap_handle.join();
                let _ = consumer_handle.join();
                Err(AppError::Capture(msg))
            }
            Err(_) => {
                self.is_running.store(false, Ordering::SeqCst);
                let _ = tap_handle.join();
                let _ = consumer_handle.join();
                Err(AppError::Capture(
                    "Timed out waiting for event tap to initialize".into(),
                ))
            }
        }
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

        Some((app_name, String::new()))
    }
}
