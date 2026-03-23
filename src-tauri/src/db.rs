//! Database initialization and connection management.
//!
//! Provides a SQLite database for prompt storage, initialized in the
//! OS-appropriate app data directory. Uses versioned migrations.

use rusqlite::Connection;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// Thread-safe database connection wrapper managed as Tauri state.
pub struct DbConnection(pub Mutex<Connection>);

/// Initialize the SQLite database in the app data directory.
/// Creates the directory and runs migrations if needed.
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

    conn.execute_batch("PRAGMA journal_mode=WAL;")
        .map_err(|e| format!("Failed to set WAL mode: {e}"))?;

    conn.execute_batch("PRAGMA foreign_keys=ON;")
        .map_err(|e| format!("Failed to enable foreign keys: {e}"))?;

    run_migrations(&conn)?;

    log::info!("Database initialized successfully");
    Ok(DbConnection(Mutex::new(conn)))
}

const LATEST_VERSION: i32 = 1;

fn run_migrations(conn: &Connection) -> Result<(), String> {
    conn.execute_batch("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);")
        .map_err(|e| format!("Failed to create schema_version table: {e}"))?;

    let current: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(version), -1) FROM schema_version",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to read schema version: {e}"))?;

    log::info!("Database at version {current}, latest is {LATEST_VERSION}");

    if current < 0 {
        migrate_v0(conn)?;
    }
    if current < 1 {
        migrate_v1(conn)?;
    }

    Ok(())
}

/// v0: Baseline schema — prompts and labels tables.
fn migrate_v0(conn: &Connection) -> Result<(), String> {
    log::info!("Running migration v0: baseline schema");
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

        INSERT INTO schema_version (version) VALUES (0);
        ",
    )
    .map_err(|e| format!("Migration v0 failed: {e}"))?;
    Ok(())
}

/// v1: Add folders table, folder_id and deleted_at columns to prompts.
fn migrate_v1(conn: &Connection) -> Result<(), String> {
    log::info!("Running migration v1: folders + soft delete");
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS folders (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
            updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
        );

        ALTER TABLE prompts ADD COLUMN folder_id INTEGER REFERENCES folders(id);
        ALTER TABLE prompts ADD COLUMN deleted_at TEXT;

        CREATE INDEX IF NOT EXISTS idx_prompts_folder_id ON prompts(folder_id);
        CREATE INDEX IF NOT EXISTS idx_prompts_deleted_at ON prompts(deleted_at);

        UPDATE schema_version SET version = 1;
        ",
    )
    .map_err(|e| format!("Migration v1 failed: {e}"))?;
    Ok(())
}
