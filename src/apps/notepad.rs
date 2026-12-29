//! Tabbed Code & Text Editor backend (JSON, Markdown, Rust, Python, TXT) with auto-session save.

use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use crate::config;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorTab {
    pub title: String,
    pub file_path: Option<PathBuf>,
    pub language: String,
    pub content: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct EditorSession {
    pub tabs: Vec<EditorTab>,
    pub active_index: usize,
}

impl EditorSession {
    pub fn load() -> Self {
        fs::read_to_string(config::editor_session_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(config::editor_session_path(), json);
        }
    }
}

pub fn detect_language(path: &PathBuf) -> &'static str {
    match path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase().as_str() {
        "rs" => "Rust",
        "py" => "Python",
        "json" => "JSON",
        "md" | "markdown" => "Markdown",
        _ => "TXT",
    }
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}
