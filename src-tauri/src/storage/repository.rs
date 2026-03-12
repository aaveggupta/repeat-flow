use rusqlite::params;

use crate::error::{AppError, AppResult};
use crate::models::automation::{Automation, RunRecord};
use crate::models::event::{CaptureSession, CapturedEvent};

use super::db::Database;

/// Parse an RFC 3339 timestamp from a DB column, returning a typed rusqlite error on failure.
fn parse_timestamp(s: &str, col: usize) -> Result<chrono::DateTime<chrono::Utc>, rusqlite::Error> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .map_err(|e| {
            rusqlite::Error::FromSqlConversionFailure(
                col,
                rusqlite::types::Type::Text,
                Box::new(e),
            )
        })
}

/// Deserialize JSON from a DB column, returning a typed rusqlite error on failure.
fn parse_json<T: serde::de::DeserializeOwned>(
    s: &str,
    col: usize,
) -> Result<T, rusqlite::Error> {
    serde_json::from_str(s).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(
            col,
            rusqlite::types::Type::Text,
            Box::new(e),
        )
    })
}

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
            let target_json = event
                .target
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?;

            conn.execute(
                "INSERT INTO captured_events (id, session_id, timestamp, event_type, target_json, value, window_title, app_name, coordinates_x, coordinates_y)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    event.id,
                    event.session_id,
                    event.timestamp.to_rfc3339(),
                    serde_json::to_string(&event.event_type)?,
                    target_json,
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
                    timestamp: parse_timestamp(&timestamp_str, 2)?,
                    event_type: parse_json(&event_type_str, 3)?,
                    target: target_json.map(|t| parse_json(&t, 4)).transpose()?,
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
                "UPDATE automations SET name = ?1, description = ?2, steps_json = ?3, variables_json = ?4, target_apps = ?5, updated_at = ?6
                 WHERE id = ?7",
                params![
                    automation.name,
                    automation.description,
                    serde_json::to_string(&automation.steps)?,
                    serde_json::to_string(&automation.variables)?,
                    serde_json::to_string(&automation.target_apps)?,
                    automation.updated_at.to_rfc3339(),
                    automation.id,
                ],
            )?;
            Ok(())
        })
    }

    pub fn record_automation_run(&self, automation_id: &str) -> AppResult<()> {
        self.with_conn(|conn| {
            let now = chrono::Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE automations SET run_count = run_count + 1, last_run_at = ?1, updated_at = ?1
                 WHERE id = ?2",
                params![now, automation_id],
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
                        steps: parse_json(&steps_json, 3)?,
                        variables: parse_json(&variables_json, 4)?,
                        target_apps: parse_json(&target_apps_json, 5)?,
                        created_at: parse_timestamp(&created_str, 6)?,
                        updated_at: parse_timestamp(&updated_str, 7)?,
                        run_count: row.get(8)?,
                        last_run_at: last_run_str.map(|s| parse_timestamp(&s, 9)).transpose()?,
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
                    steps: parse_json(&steps_json, 3)?,
                    variables: parse_json(&variables_json, 4)?,
                    target_apps: parse_json(&target_apps_json, 5)?,
                    created_at: parse_timestamp(&created_str, 6)?,
                    updated_at: parse_timestamp(&updated_str, 7)?,
                    run_count: row.get(8)?,
                    last_run_at: last_run_str.map(|s| parse_timestamp(&s, 9)).transpose()?,
                })
            })?.collect::<Result<Vec<_>, _>>()?;

            Ok(automations)
        })
    }

    pub fn delete_automation(&self, id: &str) -> AppResult<()> {
        self.with_conn(|conn| {
            let tx = conn.unchecked_transaction()?;
            tx.execute("DELETE FROM run_records WHERE automation_id = ?1", params![id])?;
            let rows = tx.execute("DELETE FROM automations WHERE id = ?1", params![id])?;
            if rows == 0 {
                return Err(AppError::NotFound(format!("Automation {} not found", id)));
            }
            tx.commit()?;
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
                    started_at: parse_timestamp(&started_str, 3)?,
                    completed_at: completed_str.map(|s| parse_timestamp(&s, 4)).transpose()?,
                    status: parse_json(&status_str, 5)?,
                    failed_step: row.get(6)?,
                    error_message: row.get(7)?,
                    variables_used: parse_json(&variables_str, 8)?,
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
                    started_at: parse_timestamp(&started_str, 3)?,
                    completed_at: completed_str.map(|s| parse_timestamp(&s, 4)).transpose()?,
                    status: parse_json(&status_str, 5)?,
                    failed_step: row.get(6)?,
                    error_message: row.get(7)?,
                    variables_used: parse_json(&variables_str, 8)?,
                })
            })?.collect::<Result<Vec<_>, _>>()?;

            Ok(runs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::automation::{Automation, RunRecord, RunStatus};
    use crate::models::event::{
        CaptureSession, CapturedEvent, Coordinates, EventTarget, EventType, SessionStatus,
    };
    use crate::models::step::{StepAction, WorkflowStep};

    fn test_db() -> Database {
        Database::new_in_memory().expect("in-memory DB")
    }

    fn sample_session() -> CaptureSession {
        CaptureSession::new(vec!["Safari".into(), "Finder".into()])
    }

    fn sample_event(session_id: &str) -> CapturedEvent {
        let mut event = CapturedEvent::new(
            session_id,
            EventType::MouseClick,
            "Main Window".into(),
            "Safari".into(),
        );
        event.coordinates = Some(Coordinates { x: 100.0, y: 200.0 });
        event.value = Some("test-value".into());
        event.target = Some(EventTarget {
            role: Some("AXButton".into()),
            title: Some("OK".into()),
            label: None,
            identifier: Some("btn-ok".into()),
            hierarchy: vec!["AXButton".into()],
        });
        event
    }

    fn sample_automation() -> Automation {
        Automation::new(
            "Test Automation".into(),
            vec![WorkflowStep {
                index: 0,
                action: StepAction::Click { x: 10.0, y: 20.0 },
                description: "Click button".into(),
                target_app: "Safari".into(),
                target_element: None,
                is_critical: true,
                is_variable: false,
                variable_name: None,
            }],
            vec!["Safari".into()],
        )
    }

    // === Session round-trip ===

    #[test]
    fn session_save_and_update() {
        let db = test_db();
        let mut session = sample_session();
        db.save_session(&session).unwrap();

        session.status = SessionStatus::Completed;
        session.event_count = 42;
        session.ended_at = Some(chrono::Utc::now());
        db.update_session(&session).unwrap();
    }

    // === Event round-trip ===

    #[test]
    fn event_save_and_read_roundtrip() {
        let db = test_db();
        let session = sample_session();
        db.save_session(&session).unwrap();

        let event = sample_event(&session.id);
        db.save_event(&event).unwrap();

        let events = db.get_session_events(&session.id).unwrap();
        assert_eq!(events.len(), 1);
        let loaded = &events[0];
        assert_eq!(loaded.id, event.id);
        assert_eq!(loaded.event_type, EventType::MouseClick);
        assert_eq!(loaded.app_name, "Safari");
        assert_eq!(loaded.window_title, "Main Window");
        assert_eq!(loaded.value.as_deref(), Some("test-value"));
        assert!(loaded.coordinates.is_some());
        let coords = loaded.coordinates.as_ref().unwrap();
        assert!((coords.x - 100.0).abs() < f64::EPSILON);
        assert!((coords.y - 200.0).abs() < f64::EPSILON);

        let target = loaded.target.as_ref().unwrap();
        assert_eq!(target.role.as_deref(), Some("AXButton"));
        assert_eq!(target.title.as_deref(), Some("OK"));
        assert_eq!(target.identifier.as_deref(), Some("btn-ok"));
    }

    #[test]
    fn event_without_optional_fields_roundtrips() {
        let db = test_db();
        let session = sample_session();
        db.save_session(&session).unwrap();

        let event = CapturedEvent::new(
            &session.id,
            EventType::Scroll,
            "Window".into(),
            "Finder".into(),
        );
        db.save_event(&event).unwrap();

        let events = db.get_session_events(&session.id).unwrap();
        assert_eq!(events.len(), 1);
        assert!(events[0].target.is_none());
        assert!(events[0].coordinates.is_none());
        assert!(events[0].value.is_none());
    }

    // === Automation round-trip ===

    #[test]
    fn automation_save_and_get_roundtrip() {
        let db = test_db();
        let automation = sample_automation();
        db.save_automation(&automation).unwrap();

        let loaded = db.get_automation(&automation.id).unwrap();
        assert_eq!(loaded.name, "Test Automation");
        assert_eq!(loaded.steps.len(), 1);
        assert_eq!(loaded.steps[0].action, StepAction::Click { x: 10.0, y: 20.0 });
        assert_eq!(loaded.target_apps, vec!["Safari"]);
        assert_eq!(loaded.run_count, 0);
        assert!(loaded.last_run_at.is_none());
    }

    #[test]
    fn automation_list_returns_all() {
        let db = test_db();
        let a1 = sample_automation();
        let a2 = Automation::new("Second".into(), vec![], vec![]);
        db.save_automation(&a1).unwrap();
        db.save_automation(&a2).unwrap();

        let list = db.list_automations().unwrap();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn get_automation_not_found() {
        let db = test_db();
        let result = db.get_automation("nonexistent");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn delete_automation_removes_it() {
        let db = test_db();
        let automation = sample_automation();
        db.save_automation(&automation).unwrap();
        db.delete_automation(&automation.id).unwrap();

        let result = db.get_automation(&automation.id);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn delete_automation_not_found() {
        let db = test_db();
        let result = db.delete_automation("nonexistent");
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    // === record_automation_run ===

    #[test]
    fn record_automation_run_increments_count() {
        let db = test_db();
        let automation = sample_automation();
        db.save_automation(&automation).unwrap();

        db.record_automation_run(&automation.id).unwrap();
        let loaded = db.get_automation(&automation.id).unwrap();
        assert_eq!(loaded.run_count, 1);
        assert!(loaded.last_run_at.is_some());

        db.record_automation_run(&automation.id).unwrap();
        let loaded = db.get_automation(&automation.id).unwrap();
        assert_eq!(loaded.run_count, 2);
    }

    // === Run record round-trip ===

    #[test]
    fn run_record_save_and_list_roundtrip() {
        let db = test_db();
        let automation = sample_automation();
        db.save_automation(&automation).unwrap();

        let mut run = RunRecord::new(&automation.id, &automation.name);
        run.complete();
        db.save_run(&run).unwrap();

        let runs = db.list_runs(10).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].status, RunStatus::Success);
        assert!(runs[0].completed_at.is_some());
    }

    #[test]
    fn run_record_cancel_persists_correctly() {
        let db = test_db();
        let automation = sample_automation();
        db.save_automation(&automation).unwrap();

        let mut run = RunRecord::new(&automation.id, &automation.name);
        db.save_run(&run).unwrap();

        run.cancel(2);
        db.update_run(&run).unwrap();

        let runs = db.get_automation_runs(&automation.id).unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].status, RunStatus::Cancelled);
        assert_eq!(runs[0].failed_step, Some(2));
        assert!(runs[0].error_message.is_none());
    }

    // === Decode error propagation ===

    #[test]
    fn malformed_event_type_raises_error() {
        let db = test_db();
        let session = sample_session();
        db.save_session(&session).unwrap();

        // Insert a row with invalid event_type JSON directly
        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO captured_events (id, session_id, timestamp, event_type, window_title, app_name)
                 VALUES ('e1', ?1, '2024-01-01T00:00:00Z', 'NOT_VALID_JSON', 'w', 'a')",
                rusqlite::params![session.id],
            )?;
            Ok(())
        })
        .unwrap();

        let result = db.get_session_events(&session.id);
        assert!(result.is_err(), "malformed event_type should propagate error");
    }

    #[test]
    fn malformed_timestamp_raises_error() {
        let db = test_db();
        let session = sample_session();
        db.save_session(&session).unwrap();

        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO captured_events (id, session_id, timestamp, event_type, window_title, app_name)
                 VALUES ('e2', ?1, 'not-a-date', '\"mouseClick\"', 'w', 'a')",
                rusqlite::params![session.id],
            )?;
            Ok(())
        })
        .unwrap();

        let result = db.get_session_events(&session.id);
        assert!(result.is_err(), "malformed timestamp should propagate error");
    }

    #[test]
    fn malformed_automation_steps_raises_error() {
        let db = test_db();

        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO automations (id, name, steps_json, variables_json, target_apps, created_at, updated_at)
                 VALUES ('a1', 'bad', '{INVALID}', '[]', '[]', '2024-01-01T00:00:00Z', '2024-01-01T00:00:00Z')",
                [],
            )?;
            Ok(())
        })
        .unwrap();

        let result = db.get_automation("a1");
        assert!(result.is_err(), "malformed steps_json should propagate error");
    }

    #[test]
    fn malformed_run_status_raises_error() {
        let db = test_db();
        let automation = sample_automation();
        db.save_automation(&automation).unwrap();

        db.with_conn(|conn| {
            conn.execute(
                "INSERT INTO run_records (id, automation_id, automation_name, started_at, status, variables_used)
                 VALUES ('r1', ?1, 'test', '2024-01-01T00:00:00Z', 'BOGUS_STATUS', '{}')",
                rusqlite::params![automation.id],
            )?;
            Ok(())
        })
        .unwrap();

        let result = db.list_runs(10);
        assert!(result.is_err(), "malformed run status should propagate error");
    }
}
