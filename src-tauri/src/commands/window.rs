use crate::error::AppResult;
use crate::macos::windows;
use crate::models::window::RunningApp;

#[tauri::command]
pub fn list_running_apps() -> AppResult<Vec<RunningApp>> {
    windows::list_running_apps()
}
