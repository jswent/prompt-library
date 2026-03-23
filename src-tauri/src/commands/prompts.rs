//! Prompt CRUD commands.
//!
//! Provides commands for creating, reading, updating, and deleting prompts
//! stored in the SQLite database.

use rusqlite::params;
use tauri::State;

use crate::db::DbConnection;
use crate::types::{CreatePrompt, Prompt, UpdatePrompt};

/// Helper to fetch labels for a prompt.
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

/// List all prompts, optionally filtered by labels.
#[tauri::command]
#[specta::specta]
pub fn list_prompts(
    db: State<'_, DbConnection>,
    label_filter: Option<Vec<String>>,
) -> Result<Vec<Prompt>, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    let prompt_ids: Vec<i32> = if let Some(labels) = &label_filter {
        if !labels.is_empty() {
            // Find prompts that have ALL specified labels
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
                .map_err(|e| format!("Failed to prepare filter query: {e}"))?;

            let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = labels
                .iter()
                .map(|l| Box::new(l.clone()) as Box<dyn rusqlite::types::ToSql>)
                .collect();
            param_values.push(Box::new(labels.len() as i32));

            let refs: Vec<&dyn rusqlite::types::ToSql> =
                param_values.iter().map(|p| p.as_ref()).collect();

            let ids: Vec<i32> = stmt
                .query_map(refs.as_slice(), |row| row.get(0))
                .map_err(|e| format!("Failed to query filtered prompts: {e}"))?
                .collect::<Result<Vec<i32>, _>>()
                .map_err(|e| format!("Failed to read filtered prompt IDs: {e}"))?;
            ids
        } else {
            let mut stmt = conn
                .prepare("SELECT id FROM prompts ORDER BY updated_at DESC")
                .map_err(|e| format!("Failed to prepare prompts query: {e}"))?;
            let ids: Vec<i32> = stmt
                .query_map([], |row| row.get(0))
                .map_err(|e| format!("Failed to query prompts: {e}"))?
                .collect::<Result<Vec<i32>, _>>()
                .map_err(|e| format!("Failed to read prompt IDs: {e}"))?;
            ids
        }
    } else {
        let mut stmt = conn
            .prepare("SELECT id FROM prompts ORDER BY updated_at DESC")
            .map_err(|e| format!("Failed to prepare prompts query: {e}"))?;
        let ids: Vec<i32> = stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| format!("Failed to query prompts: {e}"))?
            .collect::<Result<Vec<i32>, _>>()
            .map_err(|e| format!("Failed to read prompt IDs: {e}"))?;
        ids
    };

    let mut prompts = Vec::new();
    for id in prompt_ids {
        let mut stmt = conn
            .prepare("SELECT id, title, content, model_type, created_at, updated_at FROM prompts WHERE id = ?1")
            .map_err(|e| format!("Failed to prepare prompt query: {e}"))?;

        let prompt = stmt
            .query_row(params![id], |row| {
                Ok((
                    row.get::<_, i32>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| format!("Failed to read prompt: {e}"))?;

        let labels = get_labels_for_prompt(&conn, prompt.0)?;

        prompts.push(Prompt {
            id: prompt.0,
            title: prompt.1,
            content: prompt.2,
            model_type: prompt.3,
            labels,
            created_at: prompt.4,
            updated_at: prompt.5,
        });
    }

    // Sort by updated_at DESC (in case filtered results aren't ordered)
    prompts.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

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

    let mut stmt = conn
        .prepare("SELECT id, title, content, model_type, created_at, updated_at FROM prompts WHERE id = ?1")
        .map_err(|e| format!("Failed to prepare query: {e}"))?;

    let prompt = stmt
        .query_row(params![id], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })
        .map_err(|_| format!("Prompt not found: {id}"))?;

    let labels = get_labels_for_prompt(&conn, prompt.0)?;

    Ok(Prompt {
        id: prompt.0,
        title: prompt.1,
        content: prompt.2,
        model_type: prompt.3,
        labels,
        created_at: prompt.4,
        updated_at: prompt.5,
    })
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
        "INSERT INTO prompts (title, content, model_type) VALUES (?1, ?2, ?3)",
        params![input.title.trim(), input.content.trim(), input.model_type],
    )
    .map_err(|e| format!("Failed to insert prompt: {e}"))?;

    let prompt_id = conn.last_insert_rowid() as i32;

    // Insert labels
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

    // Verify prompt exists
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

    // Always update timestamp
    conn.execute(
        "UPDATE prompts SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?1",
        params![input.id],
    )
    .map_err(|e| format!("Failed to update timestamp: {e}"))?;

    // Replace labels if provided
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

/// Delete a prompt by ID.
#[tauri::command]
#[specta::specta]
pub fn delete_prompt(db: State<'_, DbConnection>, id: i32) -> Result<(), String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    let rows = conn
        .execute("DELETE FROM prompts WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to delete prompt: {e}"))?;

    if rows == 0 {
        return Err(format!("Prompt not found: {id}"));
    }

    log::info!("Deleted prompt {id}");
    Ok(())
}

/// List all distinct labels across all prompts.
#[tauri::command]
#[specta::specta]
pub fn list_labels(db: State<'_, DbConnection>) -> Result<Vec<String>, String> {
    let conn =
        db.0.lock()
            .map_err(|e| format!("Database lock error: {e}"))?;

    let mut stmt = conn
        .prepare("SELECT DISTINCT label FROM prompt_labels ORDER BY label")
        .map_err(|e| format!("Failed to prepare labels query: {e}"))?;

    let labels = stmt
        .query_map([], |row| row.get(0))
        .map_err(|e| format!("Failed to query labels: {e}"))?
        .collect::<Result<Vec<String>, _>>()
        .map_err(|e| format!("Failed to read labels: {e}"))?;

    Ok(labels)
}

/// Internal helper to fetch a prompt by ID (used after create/update).
fn get_prompt_from_conn(conn: &rusqlite::Connection, id: i32) -> Result<Prompt, String> {
    let mut stmt = conn
        .prepare("SELECT id, title, content, model_type, created_at, updated_at FROM prompts WHERE id = ?1")
        .map_err(|e| format!("Failed to prepare query: {e}"))?;

    let prompt = stmt
        .query_row(params![id], |row| {
            Ok((
                row.get::<_, i32>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })
        .map_err(|_| format!("Prompt not found: {id}"))?;

    let labels = get_labels_for_prompt(conn, id)?;

    Ok(Prompt {
        id: prompt.0,
        title: prompt.1,
        content: prompt.2,
        model_type: prompt.3,
        labels,
        created_at: prompt.4,
        updated_at: prompt.5,
    })
}
