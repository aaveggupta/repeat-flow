use std::sync::{Arc, Mutex};

use crate::error::{AppError, AppResult};
use crate::macos::events::EventListener;
use crate::models::event::{CaptureSession, CapturedEvent, SessionStatus};
use crate::storage::db::Database;

pub struct CaptureManager {
    listener: Arc<EventListener>,
    current_session: Arc<Mutex<Option<CaptureSession>>>,
    recent_events: Arc<Mutex<Vec<CapturedEvent>>>,
    db: Arc<Database>,
}

impl CaptureManager {
    pub fn new(db: Arc<Database>) -> Self {
        Self {
            listener: Arc::new(EventListener::new()),
            current_session: Arc::new(Mutex::new(None)),
            recent_events: Arc::new(Mutex::new(Vec::new())),
            db,
        }
    }

    pub fn start_session(&self, watched_apps: Vec<String>) -> AppResult<CaptureSession> {
        if self.listener.is_running() {
            return Err(AppError::Capture("A capture session is already running".into()));
        }

        let session = CaptureSession::new(watched_apps.clone());
        self.db.save_session(&session)?;

        {
            let mut current = self.current_session.lock().map_err(|e| {
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            *current = Some(session.clone());
        }

        {
            let mut events = self.recent_events.lock().map_err(|e| {
                AppError::Internal(format!("Lock error: {}", e))
            })?;
            events.clear();
        }

        let db = self.db.clone();
        let recent_events = self.recent_events.clone();
        let current_session = self.current_session.clone();

        self.listener.start(
            session.id.clone(),
            watched_apps,
            move |event| {
                if let Err(e) = db.save_event(&event) {
                    log::error!("Failed to save event: {}", e);
                }

                if let Ok(mut events) = recent_events.lock() {
                    events.push(event);
                    // Keep last 500 events in memory for real-time UI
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
            },
        )?;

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
            self.db.update_session(&session)?;
            log::info!(
                "Capture session stopped: {} ({} events)",
                session.id,
                session.event_count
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
        Ok(current.clone())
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
