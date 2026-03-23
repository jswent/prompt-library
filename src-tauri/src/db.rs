//! Database initialization and connection management.
//!
//! Provides a SQLite database for prompt storage, initialized in the
//! OS-appropriate app data directory.

use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// Thread-safe database connection wrapper managed as Tauri state.
pub struct DbConnection(pub Mutex<Connection>);

/// Initialize the SQLite database in the app data directory.
/// Creates the directory and tables if they don't exist.
pub fn init_database(app: &AppHandle) -> Result<DbConnection, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {e}"))?;

    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {e}"))?;

    let db_path = app_data_dir.join("prompts.db");
    log::info!("Opening database at {db_path:?}");

    let conn = Connection::open(&db_path).map_err(|e| format!("Failed to open database: {e}"))?;

    // Enable WAL mode for better concurrent read performance
    conn.execute_batch("PRAGMA journal_mode=WAL;")
        .map_err(|e| format!("Failed to set WAL mode: {e}"))?;

    // Enable foreign keys
    conn.execute_batch("PRAGMA foreign_keys=ON;")
        .map_err(|e| format!("Failed to enable foreign keys: {e}"))?;

    run_migrations(&conn)?;

    log::info!("Database initialized successfully");
    Ok(DbConnection(Mutex::new(conn)))
}

/// Run database migrations.
fn run_migrations(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS prompts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            model_type TEXT,
            created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
            updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        );

        CREATE TABLE IF NOT EXISTS prompt_labels (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            prompt_id INTEGER NOT NULL,
            label TEXT NOT NULL,
            FOREIGN KEY (prompt_id) REFERENCES prompts(id) ON DELETE CASCADE,
            UNIQUE(prompt_id, label)
        );

        CREATE INDEX IF NOT EXISTS idx_prompt_labels_prompt_id ON prompt_labels(prompt_id);
        CREATE INDEX IF NOT EXISTS idx_prompt_labels_label ON prompt_labels(label);
        ",
    )
    .map_err(|e| format!("Failed to run migrations: {e}"))?;

    Ok(())
}
