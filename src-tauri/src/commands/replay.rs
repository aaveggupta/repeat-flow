use std::collections::HashMap;
use std::sync::Arc;
use tauri::State;

use crate::error::AppResult;
use crate::replay::executor::{ReplayExecutor, ReplayState};
use crate::storage::db::Database;

#[tauri::command]
pub fn start_replay(
    automation_id: String,
    variables: HashMap<String, String>,
    db: State<'_, Arc<Database>>,
    executor: State<'_, Arc<ReplayExecutor>>,
) -> AppResult<ReplayState> {
    let automation = db.get_automation(&automation_id)?;
    executor.start_replay(&automation, variables)
}

#[tauri::command]
pub fn approve_replay_step(
    executor: State<'_, Arc<ReplayExecutor>>,
) -> AppResult<()> {
    executor.approve_step()
}

#[tauri::command]
pub fn cancel_replay(
    executor: State<'_, Arc<ReplayExecutor>>,
) -> AppResult<()> {
    executor.cancel_replay()
}

#[tauri::command]
pub fn get_replay_state(
    executor: State<'_, Arc<ReplayExecutor>>,
) -> AppResult<Option<ReplayState>> {
    executor.get_state()
}

#[tauri::command]
pub fn is_replaying(
    executor: State<'_, Arc<ReplayExecutor>>,
) -> bool {
    executor.is_running()
}
