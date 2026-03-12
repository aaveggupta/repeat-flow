use std::sync::Arc;
use tauri::State;

use crate::capture::manager::CaptureManager;
use crate::detection::analyzer::{DetectionResult, PatternAnalyzer};
use crate::error::AppResult;
use crate::models::event::{CaptureSession, CapturedEvent};
use crate::storage::db::Database;

#[tauri::command]
pub fn start_capture(
    watched_apps: Vec<String>,
    capture_manager: State<'_, Arc<CaptureManager>>,
) -> AppResult<CaptureSession> {
    capture_manager.start_session(watched_apps)
}

#[tauri::command]
pub fn stop_capture(
    capture_manager: State<'_, Arc<CaptureManager>>,
) -> AppResult<Option<CaptureSession>> {
    capture_manager.stop_session()
}

#[tauri::command]
pub fn get_capture_status(
    capture_manager: State<'_, Arc<CaptureManager>>,
) -> AppResult<Option<CaptureSession>> {
    capture_manager.get_current_session()
}

#[tauri::command]
pub fn get_recent_events(
    limit: Option<usize>,
    capture_manager: State<'_, Arc<CaptureManager>>,
) -> AppResult<Vec<CapturedEvent>> {
    capture_manager.get_recent_events(limit.unwrap_or(50))
}

#[tauri::command]
pub fn is_capturing(
    capture_manager: State<'_, Arc<CaptureManager>>,
) -> bool {
    capture_manager.is_capturing()
}

#[tauri::command]
pub fn analyze_session(
    session_id: String,
    db: State<'_, Arc<Database>>,
) -> AppResult<DetectionResult> {
    let analyzer = PatternAnalyzer::new(db.inner().clone());
    analyzer.analyze_session(&session_id)
}
