use std::sync::{Arc, Mutex};

use crate::error::{AppError, AppResult};
use crate::macos::events::EventListener;
use crate::models::event::{CaptureSession, CapturedEvent, SessionStatus};
use crate::storage::db::Database;

pub struct CaptureManager {
    listener: Arc<EventListener>,
    /// Serializes start_session calls to avoid concurrent pre-start state
    /// mutation before the listener's atomic running flag is claimed.
    start_lock: Mutex<()>,
    current_session: Arc<Mutex<Option<CaptureSession>>>,
    recent_events: Arc<Mutex<Vec<CapturedEvent>>>,
    db: Arc<Database>,
}

impl CaptureManager {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            listener: Arc::new(EventListener::new()),
            start_lock: Mutex::new(()),
            current_session: Arc::new(Mutex::new(None)),
            recent_events: Arc::new(Mutex::new(Vec::new())),
            db,
        }
    }

    pub fn start_session(&self, watched_apps: Vec<String>) -> AppResult<CaptureSession> {
        // Ensure only one caller can execute startup mutation at a time.
        let _start_guard = self.start_lock.lock().map_err(|e| {
            AppError::Internal(format!("Lock error: {}", e))
        })?;

        // Early guard: reject before mutating any state.  The listener's
        // internal compare_exchange is the authoritative atomic gate, but
        // checking here first avoids clearing recent_events / writing a
        // DB row / overwriting current_session when a session is already
        // running.
        if self.listener.is_running() {
            return Err(AppError::Capture("A capture session is already running".into()));
        }

        let session = CaptureSession::new(watched_apps.clone());

        {
            let mut events = self.recent_events.lock().map_err(|e| {
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            events.clear();
        }

        // Save the session row FIRST so that the FK constraint on
        // captured_events.session_id is satisfied the moment events
        // start arriving.  The listener's atomic compare_exchange is
        // still the authoritative double-start guard.
        self.db.save_session(&session)?;

        // Install current_session BEFORE starting the listener so the
        // callback can increment event_count from the very first event.
        // Save the previous value so rollback can restore it rather than
        // blindly setting None (which would corrupt an active session if
        // a concurrent start slipped past the early guard).
        let prev_session = {
            let mut current = self.current_session.lock().map_err(|e| {
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            let prev = current.take();
            *current = Some(session.clone());
            prev
        };

        let db = self.db.clone();
        let recent_events = self.recent_events.clone();
        let current_session = self.current_session.clone();

        // Start the listener — atomic gate via compare_exchange.
        // If this fails, roll back the session row and current_session.
        if let Err(e) = self.listener.start(
            session.id.clone(),
            watched_apps,
            move |event| {
                let persisted = match db.save_event(&event) {
                    Ok(()) => true,
                    Err(e) => {
                        log::error!("Failed to save event: {}", e);
                        false
                    }
                };

                // Only count events that were actually persisted so
                // session metadata stays consistent with DB rows.
                if persisted {
                    // Keep recent in-memory feed aligned with persisted rows.
                    if let Ok(mut events) = recent_events.lock() {
                        events.push(event);
                        if events.len() > 500 {
                            let drain_end = events.len() - 500;
                            events.drain(0..drain_end);
                        }
                    }

                    if let Ok(mut session) = current_session.lock() {
                        if let Some(ref mut s) = *session {
                            s.event_count += 1;
                        }
                    }
                }
            },
        ) {
            // Rollback: restore previous current_session and mark the
            // new DB row as cancelled.
            if let Ok(mut current) = self.current_session.lock() {
                *current = prev_session;
            }
            let mut cancelled = session.clone();
            cancelled.status = SessionStatus::Cancelled;
            cancelled.ended_at = Some(chrono::Utc::now());
            if let Err(rollback_err) = self.db.update_session(&cancelled) {
                log::error!("Failed to rollback session {}: {}", session.id, rollback_err);
            }
            return Err(e);
        }

        log::info!("Capture session started: {}", session.id);
        Ok(session)
    }

    pub fn stop_session(&self) -> AppResult<Option<CaptureSession>> {
        self.listener.stop();

        let session = {
            let mut current = self.current_session.lock().map_err(|e| {
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            current.take()
        };

        if let Some(mut session) = session {
            session.status = SessionStatus::Completed;
            session.ended_at = Some(chrono::Utc::now());
            session.dropped_events = self.listener.dropped_count();
            self.db.update_session(&session)?;
            log::info!(
                "Capture session stopped: {} ({} events, {} dropped)",
                session.id,
                session.event_count,
                session.dropped_events
            );
            Ok(Some(session))
        } else {
            Ok(None)
        }
    }

    pub fn get_current_session(&self) -> AppResult<Option<CaptureSession>> {
        let current = self.current_session.lock().map_err(|e| {
            AppError::Internal(format!("Lock error: {}", e))
        })?;
        Ok(current.as_ref().map(|s| {
            let mut session = s.clone();
            session.dropped_events = self.listener.dropped_count();
            session
        }))
    }

    pub fn get_recent_events(&self, limit: usize) -> AppResult<Vec<CapturedEvent>> {
        let events = self.recent_events.lock().map_err(|e| {
            AppError::Internal(format!("Lock error: {}", e))
        })?;
        let start = events.len().saturating_sub(limit);
        Ok(events[start..].to_vec())
    }

    pub fn is_capturing(&self) -> bool {
        self.listener.is_running()
    }
}
