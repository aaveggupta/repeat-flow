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
        if self.is_running.load(Ordering::SeqCst) {
            return Err(AppError::Replay("A replay is already running".into()));
        }

        let mut run = RunRecord::new(&automation.id, &automation.name);
        run.variables_used = serde_json::to_value(&variables)?;
        self.db.save_run(&run)?;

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
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            *s = Some(state.clone());
        }

        self.is_running.store(true, Ordering::SeqCst);

        let steps = automation.steps.clone();
        let db = self.db.clone();
        let is_running = self.is_running.clone();
        let replay_state = self.state.clone();
        let approval = self.approval_granted.clone();
        let run_id = run.id.clone();

        std::thread::spawn(move || {
            let mut current_run = run;

            for (i, step) in steps.iter().enumerate() {
                if !is_running.load(Ordering::SeqCst) {
                    current_run.fail(i, "Replay cancelled".into());
                    let _ = db.update_run(&current_run);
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
                            current_run.fail(i, "Replay cancelled".into());
                            let _ = db.update_run(&current_run);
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

                // Execute the step
                if let Err(e) = execute_step(step, &variables) {
                    log::error!("Step {} failed: {}", i, e);
                    current_run.fail(i, e.to_string());
                    let _ = db.update_run(&current_run);

                    if let Ok(mut s) = replay_state.lock() {
                        if let Some(ref mut state) = *s {
                            state.status = ReplayStatus::Failed;
                        }
                    }

                    is_running.store(false, Ordering::SeqCst);
                    return;
                }

                // Small delay between steps for stability
                std::thread::sleep(std::time::Duration::from_millis(200));
            }

            // Completed successfully
            current_run.complete();
            let _ = db.update_run(&current_run);

            if let Ok(mut s) = replay_state.lock() {
                if let Some(ref mut state) = *s {
                    state.status = ReplayStatus::Completed;
                    state.current_step = steps.len();
                }
            }

            is_running.store(false, Ordering::SeqCst);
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

fn execute_step(step: &WorkflowStep, variables: &HashMap<String, String>) -> AppResult<()> {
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
            simulate_typing(&actual_text)?;
        }
        StepAction::KeyCombo { keys } => {
            simulate_key_combo(keys)?;
        }
        StepAction::FocusWindow { window_title } => {
            log::info!("Focus window: {}", window_title);
            // Window focusing via AppleScript
        }
        StepAction::Scroll { dx, dy } => {
            log::info!("Scroll: dx={}, dy={}", dx, dy);
        }
        StepAction::Wait { milliseconds } => {
            std::thread::sleep(std::time::Duration::from_millis(*milliseconds));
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
fn simulate_typing(text: &str) -> AppResult<()> {
    use core_graphics::event::CGEvent;
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|_| AppError::Replay("Failed to create event source".into()))?;

    for ch in text.chars() {
        let event = CGEvent::new_keyboard_event(source.clone(), 0, true)
            .map_err(|_| AppError::Replay("Failed to create keyboard event".into()))?;

        let buf = [ch as u16];
        event.set_string_from_utf16_unchecked(&buf);
        event.post(core_graphics::event::CGEventTapLocation::HID);

        std::thread::sleep(std::time::Duration::from_millis(20));
    }

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn simulate_typing(_text: &str) -> AppResult<()> {
    Err(AppError::Replay("Typing simulation not supported on this platform".into()))
}

fn simulate_key_combo(_keys: &[String]) -> AppResult<()> {
    log::info!("Key combo simulation: {:?}", _keys);
    Ok(())
}
