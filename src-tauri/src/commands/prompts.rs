//! Prompt CRUD commands.

use rusqlite::params;
use tauri::State;

use crate::db::DbConnection;
use crate::types::{CreatePrompt, Prompt, UpdatePrompt};

const PROMPT_COLS: &str =
    "id, title, content, model_type, folder_id, deleted_at, created_at, updated_at";

/// Raw row data from the prompts table.
type PromptRow = (
    i32,
    String,
    String,
    Option<String>,
    Option<i32>,
    Option<String>,
    String,
    String,
);

fn row_to_prompt_tuple(row: &rusqlite::Row) -> rusqlite::Result<PromptRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
    ))
}

fn tuple_to_prompt(t: PromptRow, labels: Vec<String>) -> Prompt {
    Prompt {
        id: t.0,
        title: t.1,
        content: t.2,
        model_type: t.3,
        folder_id: t.4,
        labels,
        deleted_at: t.5,
        created_at: t.6,
        updated_at: t.7,
    }
}

fn get_labels_for_prompt(
    conn: &rusqlite::Connection,
    prompt_id: i32,
) -> Result<Vec<String>, String> {
    let mut stmt = conn
        .prepare("SELECT label FROM prompt_labels WHERE prompt_id = ?1 ORDER BY label")
        .map_err(|e| format!("Failed to prepare labels query: {e}"))?;
    let labels = stmt
        .query_map(params![prompt_id], |row| row.get(0))
        .map_err(|e| format!("Failed to query labels: {e}"))?
        .collect::<Result<Vec<String>, _>>()
        .map_err(|e| format!("Failed to read labels: {e}"))?;
    Ok(labels)
}

fn get_prompt_from_conn(conn: &rusqlite::Connection, id: i32) -> Result<Prompt, String> {
    let sql = format!("SELECT {PROMPT_COLS} FROM prompts WHERE id = ?1");
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare query: {e}"))?;
    let t = stmt
        .query_row(params![id], row_to_prompt_tuple)
        .map_err(|_| format!("Prompt not found: {id}"))?;
    let labels = get_labels_for_prompt(conn, id)?;
    Ok(tuple_to_prompt(t, labels))
}

/// List prompts with optional filtering by labels, folder, and deleted status.
#[tauri::command]
#[specta::specta]
pub fn list_prompts(
    db: State<'_, DbConnection>,
    label_filter: Option<Vec<String>>,
    folder_id: Option<i32>,
    show_deleted: Option<bool>,
) -> Result<Vec<Prompt>, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    // Build WHERE clause
    let mut conditions: Vec<String> = Vec::new();
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();
    let mut param_idx = 1;

    if show_deleted.unwrap_or(false) {
        conditions.push("deleted_at IS NOT NULL".to_string());
    } else {
        conditions.push("deleted_at IS NULL".to_string());
    }

    if let Some(fid) = folder_id {
        conditions.push(format!("folder_id = ?{param_idx}"));
        param_values.push(Box::new(fid));
        param_idx += 1;
    }

    // Label filter: get matching prompt IDs first
    let label_ids: Option<Vec<i32>> = if let Some(labels) = &label_filter {
        if !labels.is_empty() {
            let placeholders: Vec<String> = labels
                .iter()
                .enumerate()
                .map(|(i, _)| format!("?{}", i + 1))
                .collect();
            let sql = format!(
                "SELECT prompt_id FROM prompt_labels WHERE label IN ({}) GROUP BY prompt_id HAVING COUNT(DISTINCT label) = ?{}",
                placeholders.join(", "),
                labels.len() + 1
            );
            let mut stmt = conn
                .prepare(&sql)
                .map_err(|e| format!("Failed to prepare label filter: {e}"))?;
            let mut lp: Vec<Box<dyn rusqlite::types::ToSql>> = labels
                .iter()
                .map(|l| Box::new(l.clone()) as Box<dyn rusqlite::types::ToSql>)
                .collect();
            lp.push(Box::new(labels.len() as i32));
            let refs: Vec<&dyn rusqlite::types::ToSql> = lp.iter().map(|p| p.as_ref()).collect();
            let ids: Vec<i32> = stmt
                .query_map(refs.as_slice(), |row| row.get(0))
                .map_err(|e| format!("Failed to query label filter: {e}"))?
                .collect::<Result<Vec<i32>, _>>()
                .map_err(|e| format!("Failed to read label filter: {e}"))?;
            Some(ids)
        } else {
            None
        }
    } else {
        None
    };

    if let Some(ref ids) = label_ids {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let id_placeholders: Vec<String> = ids
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let idx = param_idx + i;
                format!("?{idx}")
            })
            .collect();
        conditions.push(format!("id IN ({})", id_placeholders.join(", ")));
        for id in ids {
            param_values.push(Box::new(*id));
        }
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let sql = format!("SELECT {PROMPT_COLS} FROM prompts {where_clause} ORDER BY updated_at DESC");
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Failed to prepare query: {e}"))?;
    let refs: Vec<&dyn rusqlite::types::ToSql> = param_values.iter().map(|p| p.as_ref()).collect();

    let rows: Vec<PromptRow> = stmt
        .query_map(refs.as_slice(), row_to_prompt_tuple)
        .map_err(|e| format!("Failed to query prompts: {e}"))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to read prompts: {e}"))?;

    let mut prompts = Vec::with_capacity(rows.len());
    for t in rows {
        let labels = get_labels_for_prompt(&conn, t.0)?;
        prompts.push(tuple_to_prompt(t, labels));
    }

    log::debug!("Listed {} prompts", prompts.len());
    Ok(prompts)
}

/// Get a single prompt by ID.
#[tauri::command]
#[specta::specta]
pub fn get_prompt(db: State<'_, DbConnection>, id: i32) -> Result<Prompt, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    get_prompt_from_conn(&conn, id)
}

/// Create a new prompt.
#[tauri::command]
#[specta::specta]
pub fn create_prompt(db: State<'_, DbConnection>, input: CreatePrompt) -> Result<Prompt, String> {
    if input.title.trim().is_empty() {
        return Err("Title cannot be empty".to_string());
    }
    if input.content.trim().is_empty() {
        return Err("Content cannot be empty".to_string());
    }

    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    conn.execute(
        "INSERT INTO prompts (title, content, model_type, folder_id) VALUES (?1, ?2, ?3, ?4)",
        params![
            input.title.trim(),
            input.content.trim(),
            input.model_type,
            input.folder_id
        ],
    )
    .map_err(|e| format!("Failed to insert prompt: {e}"))?;

    let prompt_id = conn.last_insert_rowid() as i32;

    for label in &input.labels {
        let label = label.trim();
        if !label.is_empty() {
            conn.execute(
                "INSERT OR IGNORE INTO prompt_labels (prompt_id, label) VALUES (?1, ?2)",
                params![prompt_id, label],
            )
            .map_err(|e| format!("Failed to insert label: {e}"))?;
        }
    }

    log::info!("Created prompt {prompt_id}: {}", input.title);
    get_prompt_from_conn(&conn, prompt_id)
}

/// Update an existing prompt.
#[tauri::command]
#[specta::specta]
pub fn update_prompt(db: State<'_, DbConnection>, input: UpdatePrompt) -> Result<Prompt, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM prompts WHERE id = ?1)",
            params![input.id],
            |row| row.get(0),
        )
        .map_err(|e| format!("Failed to check prompt existence: {e}"))?;
    if !exists {
        return Err(format!("Prompt not found: {}", input.id));
    }

    if let Some(ref title) = input.title {
        if title.trim().is_empty() {
            return Err("Title cannot be empty".to_string());
        }
        conn.execute(
            "UPDATE prompts SET title = ?1 WHERE id = ?2",
            params![title.trim(), input.id],
        )
        .map_err(|e| format!("Failed to update title: {e}"))?;
    }
    if let Some(ref content) = input.content {
        if content.trim().is_empty() {
            return Err("Content cannot be empty".to_string());
        }
        conn.execute(
            "UPDATE prompts SET content = ?1 WHERE id = ?2",
            params![content.trim(), input.id],
        )
        .map_err(|e| format!("Failed to update content: {e}"))?;
    }
    if let Some(ref model_type) = input.model_type {
        conn.execute(
            "UPDATE prompts SET model_type = ?1 WHERE id = ?2",
            params![model_type, input.id],
        )
        .map_err(|e| format!("Failed to update model type: {e}"))?;
    }

    conn.execute(
        "UPDATE prompts SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?1",
        params![input.id],
    )
    .map_err(|e| format!("Failed to update timestamp: {e}"))?;

    if let Some(ref labels) = input.labels {
        conn.execute(
            "DELETE FROM prompt_labels WHERE prompt_id = ?1",
            params![input.id],
        )
        .map_err(|e| format!("Failed to clear labels: {e}"))?;
        for label in labels {
            let label = label.trim();
            if !label.is_empty() {
                conn.execute(
                    "INSERT OR IGNORE INTO prompt_labels (prompt_id, label) VALUES (?1, ?2)",
                    params![input.id, label],
                )
                .map_err(|e| format!("Failed to insert label: {e}"))?;
            }
        }
    }

    log::info!("Updated prompt {}", input.id);
    get_prompt_from_conn(&conn, input.id)
}

/// Soft-delete a prompt (move to trash).
#[tauri::command]
#[specta::specta]
pub fn delete_prompt(db: State<'_, DbConnection>, id: i32) -> Result<(), String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    let rows = conn
        .execute(
            "UPDATE prompts SET deleted_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?1 AND deleted_at IS NULL",
            params![id],
        )
        .map_err(|e| format!("Failed to delete prompt: {e}"))?;
    if rows == 0 {
        return Err(format!("Prompt not found or already deleted: {id}"));
    }
    log::info!("Soft-deleted prompt {id}");
    Ok(())
}

/// Restore a soft-deleted prompt.
#[tauri::command]
#[specta::specta]
pub fn restore_prompt(db: State<'_, DbConnection>, id: i32) -> Result<Prompt, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    let rows = conn
        .execute(
            "UPDATE prompts SET deleted_at = NULL WHERE id = ?1 AND deleted_at IS NOT NULL",
            params![id],
        )
        .map_err(|e| format!("Failed to restore prompt: {e}"))?;
    if rows == 0 {
        return Err(format!("Prompt not found or not deleted: {id}"));
    }
    log::info!("Restored prompt {id}");
    get_prompt_from_conn(&conn, id)
}

/// Permanently delete a prompt (must already be in trash).
#[tauri::command]
#[specta::specta]
pub fn permanently_delete_prompt(db: State<'_, DbConnection>, id: i32) -> Result<(), String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    let rows = conn
        .execute(
            "DELETE FROM prompts WHERE id = ?1 AND deleted_at IS NOT NULL",
            params![id],
        )
        .map_err(|e| format!("Failed to permanently delete prompt: {e}"))?;
    if rows == 0 {
        return Err(format!("Prompt not found in trash: {id}"));
    }
    log::info!("Permanently deleted prompt {id}");
    Ok(())
}

/// Empty the trash (permanently delete all soft-deleted prompts).
#[tauri::command]
#[specta::specta]
pub fn empty_trash(db: State<'_, DbConnection>) -> Result<i32, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    let rows = conn
        .execute("DELETE FROM prompts WHERE deleted_at IS NOT NULL", [])
        .map_err(|e| format!("Failed to empty trash: {e}"))?;
    log::info!("Emptied trash: {rows} prompts permanently deleted");
    Ok(rows as i32)
}

/// Move a prompt to a folder (or remove from folder with folder_id = null).
#[tauri::command]
#[specta::specta]
pub fn move_prompt_to_folder(
    db: State<'_, DbConnection>,
    prompt_id: i32,
    folder_id: Option<i32>,
) -> Result<Prompt, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    let rows = conn
        .execute(
            "UPDATE prompts SET folder_id = ?1, updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?2 AND deleted_at IS NULL",
            params![folder_id, prompt_id],
        )
        .map_err(|e| format!("Failed to move prompt: {e}"))?;
    if rows == 0 {
        return Err(format!("Prompt not found: {prompt_id}"));
    }
    log::info!("Moved prompt {prompt_id} to folder {folder_id:?}");
    get_prompt_from_conn(&conn, prompt_id)
}

/// List all distinct labels across all non-deleted prompts.
#[tauri::command]
#[specta::specta]
pub fn list_labels(db: State<'_, DbConnection>) -> Result<Vec<String>, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT DISTINCT pl.label FROM prompt_labels pl
             JOIN prompts p ON pl.prompt_id = p.id
             WHERE p.deleted_at IS NULL
             ORDER BY pl.label",
        )
        .map_err(|e| format!("Failed to prepare labels query: {e}"))?;
    let labels = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| format!("Failed to query labels: {e}"))?
        .collect::<Result<Vec<String>, _>>()
        .map_err(|e| format!("Failed to read labels: {e}"))?;
    Ok(labels)
}
