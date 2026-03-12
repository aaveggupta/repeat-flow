use std::sync::Arc;
use tauri::State;

use crate::error::AppResult;
use crate::models::automation::{Automation, AutomationVariable, RunRecord};
use crate::models::step::WorkflowStep;
use crate::storage::db::Database;

#[tauri::command]
pub fn create_automation(
    name: String,
    description: Option<String>,
    steps: Vec<WorkflowStep>,
    variables: Vec<AutomationVariable>,
    target_apps: Vec<String>,
    db: State<'_, Arc<Database>>,
) -> AppResult<Automation> {
    let mut automation = Automation::new(name, steps, target_apps);
    automation.description = description;
    automation.variables = variables;
    db.save_automation(&automation)?;
    Ok(automation)
}

#[tauri::command]
pub fn update_automation(
    automation: Automation,
    db: State<'_, Arc<Database>>,
) -> AppResult<Automation> {
    db.update_automation(&automation)?;
    Ok(automation)
}

#[tauri::command]
pub fn get_automation(
    id: String,
    db: State<'_, Arc<Database>>,
) -> AppResult<Automation> {
    db.get_automation(&id)
}

#[tauri::command]
pub fn list_automations(
    db: State<'_, Arc<Database>>,
) -> AppResult<Vec<Automation>> {
    db.list_automations()
}

#[tauri::command]
pub fn delete_automation(
    id: String,
    db: State<'_, Arc<Database>>,
) -> AppResult<()> {
    db.delete_automation(&id)
}

#[tauri::command]
pub fn list_run_history(
    limit: Option<usize>,
    db: State<'_, Arc<Database>>,
) -> AppResult<Vec<RunRecord>> {
    db.list_runs(limit.unwrap_or(50))
}

#[tauri::command]
pub fn get_automation_runs(
    automation_id: String,
    db: State<'_, Arc<Database>>,
) -> AppResult<Vec<RunRecord>> {
    db.get_automation_runs(&automation_id)
}
