//! Clipboard History (Win + V): ring buffer storing up to 50 items capped at 15 MB total.

use std::fs;
use serde::{Deserialize, Serialize};
use crate::config;

pub const MAX_CLIPS: usize = 50;
pub const MAX_TOTAL_BYTES: usize = 15 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipEntry {
    pub preview: String,
    pub payload: String,
    pub kind: String,
    pub size_bytes: usize,
    pub timestamp: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ClipboardRing {
    pub items: Vec<ClipEntry>,
}

impl ClipboardRing {
    pub fn load() -> Self {
        fs::read_to_string(config::clipboard_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(config::clipboard_path(), json);
        }
    }

    pub fn push_text(&mut self, text: String) {
        if text.trim().is_empty() {
            return;
        }
        let preview: String = text.chars().take(120).collect();
        let size_bytes = text.len();
        self.items.retain(|i| i.payload != text);
        self.items.insert(
            0,
            ClipEntry {
                preview,
                payload: text,
                kind: "text".to_string(),
                size_bytes,
                timestamp: chrono::Local::now().format("%H:%M").to_string(),
            },
        );
        self.enforce_caps();
        self.save();
    }

    pub fn enforce_caps(&mut self) {
        self.items.truncate(MAX_CLIPS);
        let mut total: usize = self.items.iter().map(|i| i.size_bytes).sum();
        while total > MAX_TOTAL_BYTES && !self.items.is_empty() {
            if let Some(removed) = self.items.pop() {
                total = total.saturating_sub(removed.size_bytes);
            }
        }
    }

    pub fn search(&self, query: &str) -> Vec<&ClipEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.items.iter().collect();
        }
        self.items.iter().filter(|i| i.payload.to_lowercase().contains(&q)).collect()
    }
}
