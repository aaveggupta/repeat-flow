use rusqlite::Connection;

use crate::error::AppResult;

const MIGRATIONS: &[&str] = &[
    // Migration 1: Initial schema
    "CREATE TABLE IF NOT EXISTS capture_sessions (
        id TEXT PRIMARY KEY,
        started_at TEXT NOT NULL,
        ended_at TEXT,
        watched_apps TEXT NOT NULL,
        event_count INTEGER NOT NULL DEFAULT 0,
        status TEXT NOT NULL DEFAULT 'active'
    );

    CREATE TABLE IF NOT EXISTS captured_events (
        id TEXT PRIMARY KEY,
        session_id TEXT NOT NULL,
        timestamp TEXT NOT NULL,
        event_type TEXT NOT NULL,
        target_json TEXT,
        value TEXT,
        window_title TEXT NOT NULL,
        app_name TEXT NOT NULL,
        coordinates_x REAL,
        coordinates_y REAL,
        FOREIGN KEY (session_id) REFERENCES capture_sessions(id)
    );

    CREATE INDEX IF NOT EXISTS idx_events_session ON captured_events(session_id);
    CREATE INDEX IF NOT EXISTS idx_events_timestamp ON captured_events(timestamp);

    CREATE TABLE IF NOT EXISTS automations (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        description TEXT,
        steps_json TEXT NOT NULL,
        variables_json TEXT NOT NULL DEFAULT '[]',
        target_apps TEXT NOT NULL,
        created_at TEXT NOT NULL,
        updated_at TEXT NOT NULL,
        run_count INTEGER NOT NULL DEFAULT 0,
        last_run_at TEXT
    );

    CREATE TABLE IF NOT EXISTS run_records (
        id TEXT PRIMARY KEY,
        automation_id TEXT NOT NULL,
        automation_name TEXT NOT NULL,
        started_at TEXT NOT NULL,
        completed_at TEXT,
        status TEXT NOT NULL DEFAULT 'running',
        failed_step INTEGER,
        error_message TEXT,
        variables_used TEXT NOT NULL DEFAULT '{}',
        FOREIGN KEY (automation_id) REFERENCES automations(id)
    );

    CREATE INDEX IF NOT EXISTS idx_runs_automation ON run_records(automation_id);
    CREATE INDEX IF NOT EXISTS idx_runs_started ON run_records(started_at);

    CREATE TABLE IF NOT EXISTS schema_version (
        version INTEGER PRIMARY KEY
    );

    INSERT OR IGNORE INTO schema_version (version) VALUES (1);",
];

pub fn run_migrations(conn: &Connection) -> AppResult<()> {
    let current_version = get_current_version(conn)?;

    for (i, migration) in MIGRATIONS.iter().enumerate() {
        let version = (i + 1) as i64;
        if version > current_version {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(migration)?;
            tx.execute(
                "UPDATE schema_version SET version = ?1",
                rusqlite::params![version],
            )?;
            tx.commit()?;
            log::info!("Applied migration {}", version);
        }
    }

    Ok(())
}

fn get_current_version(conn: &Connection) -> AppResult<i64> {
    // Ensure the table exists so we never have to match on error strings.
    // This is a no-op after the first migration has run.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER PRIMARY KEY)",
    )?;

    // COALESCE handles the empty-table case (fresh install) in SQL.
    Ok(conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_version",
        [],
        |row| row.get(0),
    )?)
}
