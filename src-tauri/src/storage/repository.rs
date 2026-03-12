use rusqlite::params;

use crate::error::{AppError, AppResult};
use crate::models::automation::{Automation, RunRecord, RunStatus};
use crate::models::event::{CaptureSession, CapturedEvent};

use super::db::Database;

impl Database {
    // === Capture Sessions ===

    pub fn save_session(&self, session: &CaptureSession) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO capture_sessions (id, started_at, ended_at, watched_apps, event_count, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    session.id,
                    session.started_at.to_rfc3339(),
                    session.ended_at.map(|t| t.to_rfc3339()),
                    serde_json::to_string(&session.watched_apps)?,
                    session.event_count,
                    serde_json::to_string(&session.status)?,
                ],
            )?;
            Ok(())
        })
    }

    pub fn update_session(&self, session: &CaptureSession) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE capture_sessions SET ended_at = ?1, event_count = ?2, status = ?3 WHERE id = ?4",
                params![
                    session.ended_at.map(|t| t.to_rfc3339()),
                    session.event_count,
                    serde_json::to_string(&session.status)?,
                    session.id,
                ],
            )?;
            Ok(())
        })
    }

    pub fn save_event(&self, event: &CapturedEvent) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO captured_events (id, session_id, timestamp, event_type, target_json, value, window_title, app_name, coordinates_x, coordinates_y)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    event.id,
                    event.session_id,
                    event.timestamp.to_rfc3339(),
                    serde_json::to_string(&event.event_type)?,
                    event.target.as_ref().map(|t| serde_json::to_string(t).unwrap_or_default()),
                    event.value,
                    event.window_title,
                    event.app_name,
                    event.coordinates.as_ref().map(|c| c.x),
                    event.coordinates.as_ref().map(|c| c.y),
                ],
            )?;
            Ok(())
        })
    }

    pub fn get_session_events(&self, session_id: &str) -> AppResult<Vec<CapturedEvent>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, session_id, timestamp, event_type, target_json, value, window_title, app_name, coordinates_x, coordinates_y
                 FROM captured_events WHERE session_id = ?1 ORDER BY timestamp"
            )?;

            let events = stmt.query_map(params![session_id], |row| {
                let event_type_str: String = row.get(3)?;
                let target_json: Option<String> = row.get(4)?;
                let coord_x: Option<f64> = row.get(8)?;
                let coord_y: Option<f64> = row.get(9)?;
                let timestamp_str: String = row.get(2)?;

                Ok(CapturedEvent {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    timestamp: chrono::DateTime::parse_from_rfc3339(&timestamp_str)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                    event_type: serde_json::from_str(&event_type_str).unwrap_or(crate::models::event::EventType::MouseClick),
                    target: target_json.and_then(|t| serde_json::from_str(&t).ok()),
                    value: row.get(5)?,
                    window_title: row.get(6)?,
                    app_name: row.get(7)?,
                    coordinates: coord_x.zip(coord_y).map(|(x, y)| crate::models::event::Coordinates { x, y }),
                })
            })?.collect::<Result<Vec<_>, _>>()?;

            Ok(events)
        })
    }

    // === Automations ===

    pub fn save_automation(&self, automation: &Automation) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO automations (id, name, description, steps_json, variables_json, target_apps, created_at, updated_at, run_count, last_run_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    automation.id,
                    automation.name,
                    automation.description,
                    serde_json::to_string(&automation.steps)?,
                    serde_json::to_string(&automation.variables)?,
                    serde_json::to_string(&automation.target_apps)?,
                    automation.created_at.to_rfc3339(),
                    automation.updated_at.to_rfc3339(),
                    automation.run_count,
                    automation.last_run_at.map(|t| t.to_rfc3339()),
                ],
            )?;
            Ok(())
        })
    }

    pub fn update_automation(&self, automation: &Automation) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE automations SET name = ?1, description = ?2, steps_json = ?3, variables_json = ?4, target_apps = ?5, updated_at = ?6, run_count = ?7, last_run_at = ?8
                 WHERE id = ?9",
                params![
                    automation.name,
                    automation.description,
                    serde_json::to_string(&automation.steps)?,
                    serde_json::to_string(&automation.variables)?,
                    serde_json::to_string(&automation.target_apps)?,
                    automation.updated_at.to_rfc3339(),
                    automation.run_count,
                    automation.last_run_at.map(|t| t.to_rfc3339()),
                    automation.id,
                ],
            )?;
            Ok(())
        })
    }

    pub fn get_automation(&self, id: &str) -> AppResult<Automation> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, name, description, steps_json, variables_json, target_apps, created_at, updated_at, run_count, last_run_at
                 FROM automations WHERE id = ?1",
                params![id],
                |row| {
                    let steps_json: String = row.get(3)?;
                    let variables_json: String = row.get(4)?;
                    let target_apps_json: String = row.get(5)?;
                    let created_str: String = row.get(6)?;
                    let updated_str: String = row.get(7)?;
                    let last_run_str: Option<String> = row.get(9)?;

                    Ok(Automation {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        description: row.get(2)?,
                        steps: serde_json::from_str(&steps_json).unwrap_or_default(),
                        variables: serde_json::from_str(&variables_json).unwrap_or_default(),
                        target_apps: serde_json::from_str(&target_apps_json).unwrap_or_default(),
                        created_at: chrono::DateTime::parse_from_rfc3339(&created_str)
                            .unwrap_or_default()
                            .with_timezone(&chrono::Utc),
                        updated_at: chrono::DateTime::parse_from_rfc3339(&updated_str)
                            .unwrap_or_default()
                            .with_timezone(&chrono::Utc),
                        run_count: row.get(8)?,
                        last_run_at: last_run_str.and_then(|s| {
                            chrono::DateTime::parse_from_rfc3339(&s)
                                .ok()
                                .map(|d| d.with_timezone(&chrono::Utc))
                        }),
                    })
                },
            ).map_err(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!("Automation {} not found", id)),
                other => AppError::Database(other),
            })
        })
    }

    pub fn list_automations(&self) -> AppResult<Vec<Automation>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, description, steps_json, variables_json, target_apps, created_at, updated_at, run_count, last_run_at
                 FROM automations ORDER BY updated_at DESC"
            )?;

            let automations = stmt.query_map([], |row| {
                let steps_json: String = row.get(3)?;
                let variables_json: String = row.get(4)?;
                let target_apps_json: String = row.get(5)?;
                let created_str: String = row.get(6)?;
                let updated_str: String = row.get(7)?;
                let last_run_str: Option<String> = row.get(9)?;

                Ok(Automation {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    steps: serde_json::from_str(&steps_json).unwrap_or_default(),
                    variables: serde_json::from_str(&variables_json).unwrap_or_default(),
                    target_apps: serde_json::from_str(&target_apps_json).unwrap_or_default(),
                    created_at: chrono::DateTime::parse_from_rfc3339(&created_str)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                    updated_at: chrono::DateTime::parse_from_rfc3339(&updated_str)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                    run_count: row.get(8)?,
                    last_run_at: last_run_str.and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&chrono::Utc))
                    }),
                })
            })?.collect::<Result<Vec<_>, _>>()?;

            Ok(automations)
        })
    }

    pub fn delete_automation(&self, id: &str) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM run_records WHERE automation_id = ?1", params![id])?;
            let rows = conn.execute("DELETE FROM automations WHERE id = ?1", params![id])?;
            if rows == 0 {
                return Err(AppError::NotFound(format!("Automation {} not found", id)));
            }
            Ok(())
        })
    }

    // === Run Records ===

    pub fn save_run(&self, run: &RunRecord) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO run_records (id, automation_id, automation_name, started_at, completed_at, status, failed_step, error_message, variables_used)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    run.id,
                    run.automation_id,
                    run.automation_name,
                    run.started_at.to_rfc3339(),
                    run.completed_at.map(|t| t.to_rfc3339()),
                    serde_json::to_string(&run.status)?,
                    run.failed_step,
                    run.error_message,
                    run.variables_used.to_string(),
                ],
            )?;
            Ok(())
        })
    }

    pub fn update_run(&self, run: &RunRecord) -> AppResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE run_records SET completed_at = ?1, status = ?2, failed_step = ?3, error_message = ?4
                 WHERE id = ?5",
                params![
                    run.completed_at.map(|t| t.to_rfc3339()),
                    serde_json::to_string(&run.status)?,
                    run.failed_step,
                    run.error_message,
                    run.id,
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_runs(&self, limit: usize) -> AppResult<Vec<RunRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, automation_id, automation_name, started_at, completed_at, status, failed_step, error_message, variables_used
                 FROM run_records ORDER BY started_at DESC LIMIT ?1"
            )?;

            let runs = stmt.query_map(params![limit], |row| {
                let started_str: String = row.get(3)?;
                let completed_str: Option<String> = row.get(4)?;
                let status_str: String = row.get(5)?;
                let variables_str: String = row.get(8)?;

                Ok(RunRecord {
                    id: row.get(0)?,
                    automation_id: row.get(1)?,
                    automation_name: row.get(2)?,
                    started_at: chrono::DateTime::parse_from_rfc3339(&started_str)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                    completed_at: completed_str.and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&chrono::Utc))
                    }),
                    status: serde_json::from_str(&status_str).unwrap_or(RunStatus::Failed),
                    failed_step: row.get(6)?,
                    error_message: row.get(7)?,
                    variables_used: serde_json::from_str(&variables_str).unwrap_or_default(),
                })
            })?.collect::<Result<Vec<_>, _>>()?;

            Ok(runs)
        })
    }

    pub fn get_automation_runs(&self, automation_id: &str) -> AppResult<Vec<RunRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, automation_id, automation_name, started_at, completed_at, status, failed_step, error_message, variables_used
                 FROM run_records WHERE automation_id = ?1 ORDER BY started_at DESC"
            )?;

            let runs = stmt.query_map(params![automation_id], |row| {
                let started_str: String = row.get(3)?;
                let completed_str: Option<String> = row.get(4)?;
                let status_str: String = row.get(5)?;
                let variables_str: String = row.get(8)?;

                Ok(RunRecord {
                    id: row.get(0)?,
                    automation_id: row.get(1)?,
                    automation_name: row.get(2)?,
                    started_at: chrono::DateTime::parse_from_rfc3339(&started_str)
                        .unwrap_or_default()
                        .with_timezone(&chrono::Utc),
                    completed_at: completed_str.and_then(|s| {
                        chrono::DateTime::parse_from_rfc3339(&s)
                            .ok()
                            .map(|d| d.with_timezone(&chrono::Utc))
                    }),
                    status: serde_json::from_str(&status_str).unwrap_or(RunStatus::Failed),
                    failed_step: row.get(6)?,
                    error_message: row.get(7)?,
                    variables_used: serde_json::from_str(&variables_str).unwrap_or_default(),
                })
            })?.collect::<Result<Vec<_>, _>>()?;

            Ok(runs)
        })
    }
}
