//! Tauri command handlers organized by domain.
//!
//! Each submodule contains related commands and their helper functions.
//! Import specific commands via their submodule (e.g., `commands::preferences::greet`).

pub mod folders;
pub mod notifications;
pub mod preferences;
pub mod prompts;
pub mod quick_pane;
pub mod recovery;
