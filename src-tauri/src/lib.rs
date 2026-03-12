#![allow(unexpected_cfgs)]

mod capture;
mod commands;
mod detection;
mod error;
mod macos;
mod models;
mod replay;
mod storage;

use std::sync::Arc;

use capture::manager::CaptureManager;
use replay::executor::ReplayExecutor;
use storage::db::Database;

/// Show a native macOS alert dialog for fatal errors that occur before
/// the Tauri webview is available.  Falls back to stderr on other platforms
/// or if the dialog itself fails.
fn fatal_exit(message: &str) -> ! {
    log::error!("{}", message);
    eprintln!("Fatal: {}", message);

    #[cfg(target_os = "macos")]
    {
        // osascript is available on every macOS install and avoids pulling
        // in additional ObjC interop just for a one-shot dialog.
        let escaped = message.replace('\\', "\\\\").replace('"', "\\\"");
        let _ = std::process::Command::new("osascript")
            .args([
                "-e",
                &format!(
                    "display dialog \"{}\" with title \"RepeatFlow\" \
                     buttons {{\"OK\"}} default button 1 with icon stop",
                    escaped,
                ),
            ])
            .output();
    }

    std::process::exit(1);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    let db = match Database::new() {
        Ok(db) => Arc::new(db),
        Err(e) => {
            fatal_exit(&format!("Failed to initialize database: {}", e));
        }
    };
    let capture_manager = Arc::new(CaptureManager::new(db.clone()));
    let replay_executor = Arc::new(ReplayExecutor::new(db.clone()));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(db)
        .manage(capture_manager)
        .manage(replay_executor)
        .invoke_handler(tauri::generate_handler![
            // System
            commands::system::check_permissions,
            commands::system::request_accessibility_permission,
            commands::system::request_screen_recording_permission,
            commands::system::request_input_monitoring_permission,
            // Windows
            commands::window::list_running_apps,
            // Capture
            commands::capture::start_capture,
            commands::capture::stop_capture,
            commands::capture::get_capture_status,
            commands::capture::get_recent_events,
            commands::capture::is_capturing,
            commands::capture::analyze_session,
            // Automation
            commands::automation::create_automation,
            commands::automation::update_automation,
            commands::automation::get_automation,
            commands::automation::list_automations,
            commands::automation::delete_automation,
            commands::automation::list_run_history,
            commands::automation::get_automation_runs,
            // Replay
            commands::replay::start_replay,
            commands::replay::approve_replay_step,
            commands::replay::cancel_replay,
            commands::replay::get_replay_state,
            commands::replay::is_replaying,
        ])
        .build(tauri::generate_context!());

    match app {
        Ok(app) => app.run(|_, _| {}),
        Err(e) => {
            fatal_exit(&format!("Failed to build application: {}", e));
        }
    }
}
