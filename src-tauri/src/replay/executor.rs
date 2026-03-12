use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

use crate::error::{AppError, AppResult};
use crate::models::automation::{Automation, RunRecord};
use crate::models::step::{StepAction, WorkflowStep};
use crate::storage::db::Database;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplayState {
    pub run_id: String,
    pub automation_id: String,
    pub current_step: usize,
    pub total_steps: usize,
    pub status: ReplayStatus,
    pub paused_for_approval: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ReplayStatus {
    Running,
    Paused,
    WaitingApproval,
    Completed,
    Failed,
    Cancelled,
}

pub struct ReplayExecutor {
    db: Arc<Database>,
    is_running: Arc<AtomicBool>,
    state: Arc<Mutex<Option<ReplayState>>>,
    approval_granted: Arc<AtomicBool>,
}

impl ReplayExecutor {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            is_running: Arc::new(AtomicBool::new(false)),
            state: Arc::new(Mutex::new(None)),
            approval_granted: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start_replay(
        &self,
        automation: &Automation,
        variables: HashMap<String, String>,
    ) -> AppResult<ReplayState> {
        // Atomically claim the running slot to prevent concurrent replays.
        if self.is_running.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_err() {
            return Err(AppError::Replay("A replay is already running".into()));
        }

        let mut run = RunRecord::new(&automation.id, &automation.name);
        run.variables_used = match serde_json::to_value(&variables) {
            Ok(v) => v,
            Err(e) => {
                self.is_running.store(false, Ordering::SeqCst);
                return Err(e.into());
            }
        };
        if let Err(e) = self.db.save_run(&run) {
            self.is_running.store(false, Ordering::SeqCst);
            return Err(e.into());
        }

        let state = ReplayState {
            run_id: run.id.clone(),
            automation_id: automation.id.clone(),
            current_step: 0,
            total_steps: automation.steps.len(),
            status: ReplayStatus::Running,
            paused_for_approval: false,
        };

        {
            let mut s = self.state.lock().map_err(|e| {
                self.is_running.store(false, Ordering::SeqCst);
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            *s = Some(state.clone());
        }

        let steps = automation.steps.clone();
        let automation_id = automation.id.clone();
        let db = self.db.clone();
        let is_running = self.is_running.clone();
        let replay_state = self.state.clone();
        let approval = self.approval_granted.clone();
        let run_id = run.id.clone();

        std::thread::spawn(move || {
            let mut current_run = run;

            for (i, step) in steps.iter().enumerate() {
                if !is_running.load(Ordering::SeqCst) {
                    current_run.cancel(i);
                    if let Err(e) = db.update_run(&current_run) {
                        log::error!("Failed to persist run cancellation: {}", e);
                    }
                    return;
                }

                // Update state
                if let Ok(mut s) = replay_state.lock() {
                    if let Some(ref mut state) = *s {
                        state.current_step = i;
                        state.status = ReplayStatus::Running;
                    }
                }

                // Pause for approval on critical steps
                if step.is_critical {
                    approval.store(false, Ordering::SeqCst);
                    if let Ok(mut s) = replay_state.lock() {
                        if let Some(ref mut state) = *s {
                            state.status = ReplayStatus::WaitingApproval;
                            state.paused_for_approval = true;
                        }
                    }

                    // Wait for approval or cancellation
                    loop {
                        if !is_running.load(Ordering::SeqCst) {
                            current_run.cancel(i);
                            if let Err(e) = db.update_run(&current_run) {
                                log::error!("Failed to persist run cancellation: {}", e);
                            }
                            return;
                        }
                        if approval.load(Ordering::SeqCst) {
                            break;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(100));
                    }

                    if let Ok(mut s) = replay_state.lock() {
                        if let Some(ref mut state) = *s {
                            state.paused_for_approval = false;
                        }
                    }
                }

                // Re-check cancellation right before executing (covers the
                // window between the top-of-loop check / approval wait and
                // the actual side-effecting step).
                if !is_running.load(Ordering::SeqCst) {
                    current_run.cancel(i);
                    if let Err(e) = db.update_run(&current_run) {
                        log::error!("Failed to persist run cancellation: {}", e);
                    }
                    return;
                }

                // Execute the step
                if let Err(e) = execute_step(step, &variables, &is_running) {
                    log::error!("Step {} failed: {}", i, e);
                    current_run.fail(i, e.to_string());
                    if let Err(e) = db.update_run(&current_run) {
                        log::error!("Failed to persist run failure: {}", e);
                    }

                    if let Ok(mut s) = replay_state.lock() {
                        if let Some(ref mut state) = *s {
                            state.status = ReplayStatus::Failed;
                        }
                    }

                    is_running.store(false, Ordering::SeqCst);
                    return;
                }

                // Small delay between steps for stability (interruptible)
                if interruptible_sleep(&is_running, 200) {
                    current_run.cancel(i);
                    if let Err(e) = db.update_run(&current_run) {
                        log::error!("Failed to persist run cancellation: {}", e);
                    }
                    return;
                }
            }

            // Atomically claim the completion transition.  If
            // cancel_replay() already flipped is_running to false,
            // compare_exchange fails and we treat it as cancelled —
            // closing the TOCTOU window between a plain load-check
            // and the completion write.
            if is_running.compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst).is_err() {
                let last = steps.len().saturating_sub(1);
                current_run.cancel(last);
                if let Err(e) = db.update_run(&current_run) {
                    log::error!("Failed to persist run cancellation: {}", e);
                }
                return;
            }

            // Completed successfully — is_running is now false.
            current_run.complete();
            if let Err(e) = db.update_run(&current_run) {
                log::error!("Failed to persist run completion: {}", e);
            }
            if let Err(e) = db.record_automation_run(&automation_id) {
                log::error!("Failed to update automation run metrics: {}", e);
            }

            if let Ok(mut s) = replay_state.lock() {
                if let Some(ref mut state) = *s {
                    state.status = ReplayStatus::Completed;
                    state.current_step = steps.len();
                }
            }

            log::info!("Replay completed: {}", run_id);
        });

        Ok(state)
    }

    pub fn approve_step(&self) -> AppResult<()> {
        self.approval_granted.store(true, Ordering::SeqCst);
        Ok(())
    }

    pub fn cancel_replay(&self) -> AppResult<()> {
        self.is_running.store(false, Ordering::SeqCst);

        if let Ok(mut s) = self.state.lock() {
            if let Some(ref mut state) = *s {
                // Only transition to Cancelled from non-terminal states.
                // Completed / Failed / Cancelled are final and must not
                // be overwritten.
                match state.status {
                    ReplayStatus::Running
                    | ReplayStatus::Paused
                    | ReplayStatus::WaitingApproval => {
                        state.status = ReplayStatus::Cancelled;
                    }
                    _ => {}
                }
                state.paused_for_approval = false;
            }
        }

        Ok(())
    }

    pub fn get_state(&self) -> AppResult<Option<ReplayState>> {
        let state = self.state.lock().map_err(|e| {
            AppError::Internal(format!("Lock error: {}", e))
        })?;
        Ok(state.clone())
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }
}

/// Sleep in small increments, returning `true` if cancelled.
fn interruptible_sleep(is_running: &AtomicBool, total_ms: u64) -> bool {
    let chunk = 50u64;
    let mut remaining = total_ms;
    while remaining > 0 {
        let sleep_ms = remaining.min(chunk);
        std::thread::sleep(std::time::Duration::from_millis(sleep_ms));
        remaining -= sleep_ms;
        if !is_running.load(Ordering::SeqCst) {
            return true;
        }
    }
    false
}

fn execute_step(
    step: &WorkflowStep,
    variables: &HashMap<String, String>,
    is_running: &AtomicBool,
) -> AppResult<()> {
    match &step.action {
        StepAction::Click { x, y } => {
            simulate_click(*x, *y)?;
        }
        StepAction::DoubleClick { x, y } => {
            simulate_click(*x, *y)?;
            std::thread::sleep(std::time::Duration::from_millis(50));
            simulate_click(*x, *y)?;
        }
        StepAction::RightClick { x, y } => {
            simulate_right_click(*x, *y)?;
        }
        StepAction::Type { text } => {
            let actual_text = if step.is_variable {
                step.variable_name
                    .as_ref()
                    .and_then(|name| variables.get(name))
                    .cloned()
                    .unwrap_or_else(|| text.clone())
            } else {
                text.clone()
            };
            simulate_typing(&actual_text, is_running)?;
        }
        StepAction::KeyCombo { keys } => {
            return Err(AppError::Replay(format!(
                "KeyCombo replay is not yet implemented: {:?}", keys
            )));
        }
        StepAction::FocusWindow { window_title } => {
            return Err(AppError::Replay(format!(
                "FocusWindow replay is not yet implemented: {}", window_title
            )));
        }
        StepAction::Scroll { dx, dy } => {
            return Err(AppError::Replay(format!(
                "Scroll replay is not yet implemented: dx={}, dy={}", dx, dy
            )));
        }
        StepAction::Wait { milliseconds } => {
            interruptible_sleep(is_running, *milliseconds);
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn simulate_click(x: f64, y: f64) -> AppResult<()> {
    use core_graphics::event::{CGEvent, CGEventType, CGMouseButton};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    use core_graphics::geometry::CGPoint;

    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|_| AppError::Replay("Failed to create event source".into()))?;

    let point = CGPoint::new(x, y);
    let event = CGEvent::new_mouse_event(
        source.clone(),
        CGEventType::LeftMouseDown,
        point,
        CGMouseButton::Left,
    )
    .map_err(|_| AppError::Replay("Failed to create mouse event".into()))?;

    event.post(core_graphics::event::CGEventTapLocation::HID);

    let event_up = CGEvent::new_mouse_event(
        source,
        CGEventType::LeftMouseUp,
        point,
        CGMouseButton::Left,
    )
    .map_err(|_| AppError::Replay("Failed to create mouse event".into()))?;

    event_up.post(core_graphics::event::CGEventTapLocation::HID);

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn simulate_click(_x: f64, _y: f64) -> AppResult<()> {
    Err(AppError::Replay("Click simulation not supported on this platform".into()))
}

#[cfg(target_os = "macos")]
fn simulate_right_click(x: f64, y: f64) -> AppResult<()> {
    use core_graphics::event::{CGEvent, CGEventType, CGMouseButton};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    use core_graphics::geometry::CGPoint;

    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|_| AppError::Replay("Failed to create event source".into()))?;

    let point = CGPoint::new(x, y);
    let event = CGEvent::new_mouse_event(
        source.clone(),
        CGEventType::RightMouseDown,
        point,
        CGMouseButton::Right,
    )
    .map_err(|_| AppError::Replay("Failed to create mouse event".into()))?;

    event.post(core_graphics::event::CGEventTapLocation::HID);

    let event_up = CGEvent::new_mouse_event(
        source,
        CGEventType::RightMouseUp,
        point,
        CGMouseButton::Right,
    )
    .map_err(|_| AppError::Replay("Failed to create mouse event".into()))?;

    event_up.post(core_graphics::event::CGEventTapLocation::HID);

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn simulate_right_click(_x: f64, _y: f64) -> AppResult<()> {
    Err(AppError::Replay("Right-click simulation not supported on this platform".into()))
}

#[cfg(target_os = "macos")]
fn simulate_typing(text: &str, is_running: &AtomicBool) -> AppResult<()> {
    use core_graphics::event::CGEvent;
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|_| AppError::Replay("Failed to create event source".into()))?;

    for ch in text.chars() {
        // Allow cancellation between characters so long texts are
        // interruptible.
        if !is_running.load(Ordering::SeqCst) {
            return Ok(());
        }

        let event = CGEvent::new_keyboard_event(source.clone(), 0, true)
            .map_err(|_| AppError::Replay("Failed to create keyboard event".into()))?;

        // Encode properly as UTF-16, handling surrogate pairs for non-BMP
        // characters (e.g. emoji) instead of truncating via `as u16`.
        let mut buf = [0u16; 2];
        let encoded = ch.encode_utf16(&mut buf);
        event.set_string_from_utf16_unchecked(encoded);
        event.post(core_graphics::event::CGEventTapLocation::HID);

        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn simulate_typing(_text: &str, _is_running: &AtomicBool) -> AppResult<()> {
    Err(AppError::Replay("Typing simulation not supported on this platform".into()))
}

