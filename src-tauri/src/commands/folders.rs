//! Folder CRUD commands.

use rusqlite::params;
use tauri::State;

use crate::db::DbConnection;
use crate::types::{CreateFolder, Folder, UpdateFolder};

/// List all folders with prompt counts (excluding deleted prompts).
#[tauri::command]
#[specta::specta]
pub fn list_folders(db: State<'_, DbConnection>) -> Result<Vec<Folder>, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT f.id, f.name, f.sort_order, f.created_at, f.updated_at,
                    COALESCE(pc.cnt, 0) as prompt_count
             FROM folders f
             LEFT JOIN (
                 SELECT folder_id, COUNT(*) as cnt
                 FROM prompts
                 WHERE deleted_at IS NULL
                 GROUP BY folder_id
             ) pc ON f.id = pc.folder_id
             ORDER BY f.sort_order, f.name",
        )
        .map_err(|e| format!("Failed to prepare folders query: {e}"))?;

    let folders = stmt
        .query_map([], |row| {
            Ok(Folder {
                id: row.get(0)?,
                name: row.get(1)?,
                sort_order: row.get(2)?,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
                prompt_count: row.get(5)?,
            })
        })
        .map_err(|e| format!("Failed to query folders: {e}"))?
        .collect::<Result<Vec<Folder>, _>>()
        .map_err(|e| format!("Failed to read folders: {e}"))?;

    Ok(folders)
}

/// Create a new folder.
#[tauri::command]
#[specta::specta]
pub fn create_folder(db: State<'_, DbConnection>, input: CreateFolder) -> Result<Folder, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Folder name cannot be empty".to_string());
    }

    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    let max_order: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM folders",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to get max sort order: {e}"))?;

    conn.execute(
        "INSERT INTO folders (name, sort_order) VALUES (?1, ?2)",
        params![name, max_order + 1],
    )
    .map_err(|e| format!("Failed to create folder: {e}"))?;

    let folder_id = conn.last_insert_rowid() as i32;
    log::info!("Created folder {folder_id}: {name}");

    Ok(Folder {
        id: folder_id,
        name: name.to_string(),
        sort_order: max_order + 1,
        prompt_count: 0,
        created_at: String::new(), // will be set by DB default
        updated_at: String::new(),
    })
}

/// Update a folder's name.
#[tauri::command]
#[specta::specta]
pub fn update_folder(db: State<'_, DbConnection>, input: UpdateFolder) -> Result<Folder, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    if let Some(ref name) = input.name {
        let name = name.trim();
        if name.is_empty() {
            return Err("Folder name cannot be empty".to_string());
        }
        conn.execute(
            "UPDATE folders SET name = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?2",
            params![name, input.id],
        )
        .map_err(|e| format!("Failed to update folder: {e}"))?;
    }

    log::info!("Updated folder {}", input.id);

    // Re-fetch with prompt count
    let mut stmt = conn
        .prepare(
            "SELECT f.id, f.name, f.sort_order, f.created_at, f.updated_at,
                    COALESCE((SELECT COUNT(*) FROM prompts WHERE folder_id = f.id AND deleted_at IS NULL), 0)
             FROM folders f WHERE f.id = ?1",
        )
        .map_err(|e| format!("Failed to prepare query: {e}"))?;

    stmt.query_row(params![input.id], |row| {
        Ok(Folder {
            id: row.get(0)?,
            name: row.get(1)?,
            sort_order: row.get(2)?,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
            prompt_count: row.get(5)?,
        })
    })
    .map_err(|_| format!("Folder not found: {}", input.id))
}

/// Delete a folder. Prompts in this folder are moved to "no folder" (not deleted).
#[tauri::command]
#[specta::specta]
pub fn delete_folder(db: State<'_, DbConnection>, id: i32) -> Result<(), String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    // Move prompts out of the folder first
    conn.execute(
        "UPDATE prompts SET folder_id = NULL WHERE folder_id = ?1",
        params![id],
    )
    .map_err(|e| format!("Failed to unassign prompts: {e}"))?;

    let rows = conn
        .execute("DELETE FROM folders WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to delete folder: {e}"))?;

    if rows == 0 {
        return Err(format!("Folder not found: {id}"));
    }

    log::info!("Deleted folder {id}");
    Ok(())
}
