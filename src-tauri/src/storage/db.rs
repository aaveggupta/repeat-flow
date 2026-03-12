use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::error::{AppError, AppResult};
use crate::storage::migrations;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new() -> AppResult<Self> {
        let db_path = Self::db_path()?;

        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&db_path)?;

        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA foreign_keys=ON;",
        )?;

        migrations::run_migrations(&conn)?;

        log::info!("Database initialized at {:?}", db_path);

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn with_conn<F, T>(&self, f: F) -> AppResult<T>
    where
        F: FnOnce(&Connection) -> AppResult<T>,
    {
        let conn = self.conn.lock().map_err(|e| {
            AppError::Internal(format!("Failed to acquire database lock: {}", e))
        })?;
        f(&conn)
    }

    #[cfg(test)]
    pub fn new_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             PRAGMA foreign_keys=ON;",
        )?;
        migrations::run_migrations(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn db_path() -> AppResult<PathBuf> {
        let data_dir = dirs::data_local_dir()
            .ok_or_else(|| AppError::Internal("Cannot find local data directory".into()))?;
        Ok(data_dir.join("com.repeatflow.app").join("repeatflow.db"))
    }
}
