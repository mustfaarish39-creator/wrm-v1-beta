use std::path::PathBuf;
use std::fs;
use serde::{Deserialize, Serialize};

pub const APP_VERSION: &str = "WRM v1 Beta 10";

fn default_false() -> bool {
    false
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockApp {
    pub name: String,
    pub path: String,
    pub badge_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WrmSettings {
    pub dark_mode: bool,
    pub wallpaper_path: Option<String>,
    #[serde(default)]
    pub accent_hex: Option<String>,
    #[serde(default = "default_false")]
    pub auto_hide_dock: bool,
    pub dock_apps: Vec<DockApp>,
    pub clipboard_max_items: usize,
    pub clipboard_max_bytes: usize,
    pub night_light: bool,
    pub wifi_enabled: bool,
    pub bluetooth_enabled: bool,
}

impl Default for WrmSettings {
    fn default() -> Self {
        Self {
            dark_mode: true,
            wallpaper_path: None,
            accent_hex: None,
            auto_hide_dock: false,
            dock_apps: Vec::new(),
            clipboard_max_items: 50,
            clipboard_max_bytes: 15 * 1024 * 1024, // 15 MB cap
            night_light: false,
            wifi_enabled: true,
            bluetooth_enabled: true,
        }
    }
}

/// Resolves the directory containing `WRM.exe` dynamically (zero hardcoded paths).
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Resolves `%APPDATA%\WRM\` (or XDG config fallback on non-Windows dev hosts).
pub fn data_dir() -> PathBuf {
    let base = dirs::config_dir()
        .or_else(dirs::data_dir)
        .unwrap_or_else(exe_dir);
    let dir = base.join("WRM");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn notes_path() -> PathBuf {
    data_dir().join("notes.json")
}

pub fn clipboard_path() -> PathBuf {
    data_dir().join("clipboard.json")
}

pub fn editor_session_path() -> PathBuf {
    data_dir().join("editor_session.json")
}

pub fn load_settings() -> WrmSettings {
    let path = settings_path();
    fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &WrmSettings) {
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(settings_path(), json);
    }
}
