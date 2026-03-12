use crate::macos::permissions;
use crate::models::window::PermissionStatus;

#[tauri::command]
pub fn check_permissions() -> PermissionStatus {
    permissions::check_permissions()
}

#[tauri::command]
pub fn request_accessibility_permission() {
    permissions::request_accessibility();
}

#[tauri::command]
pub fn request_screen_recording_permission() {
    permissions::request_screen_recording();
}

#[tauri::command]
pub fn request_input_monitoring_permission() {
    permissions::request_input_monitoring();
}
