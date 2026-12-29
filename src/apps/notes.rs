//! Rich Sticky Notes auto-saved dynamically to `%APPDATA%\WRM\notes.json`.

use std::fs;
use serde::{Deserialize, Serialize};
use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StickyNote {
    pub id: String,
    pub title: String,
    pub body_markdown: String,
    pub color_hex: String,
    pub updated_at: String,
}

pub fn load_notes() -> Vec<StickyNote> {
    fs::read_to_string(config::notes_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_notes(notes: &[StickyNote]) {
    if let Ok(json) = serde_json::to_string_pretty(notes) {
        let _ = fs::write(config::notes_path(), json);
    }
}
