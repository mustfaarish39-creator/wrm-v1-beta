//! Control Center state and notification toast ring buffer.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToastNotification {
    pub title: String,
    pub body: String,
    pub timestamp: String,
}

#[derive(Debug, Default)]
pub struct ControlCenterState {
    pub wifi_on: bool,
    pub bluetooth_on: bool,
    pub night_light_on: bool,
    pub volume: f32,
    pub brightness: f32,
    pub notifications: Vec<ToastNotification>,
}

impl ControlCenterState {
    pub fn push_notification(&mut self, title: impl Into<String>, body: impl Into<String>) {
        self.notifications.insert(
            0,
            ToastNotification {
                title: title.into(),
                body: body.into(),
                timestamp: chrono::Local::now().format("%H:%M").to_string(),
            },
        );
        self.notifications.truncate(20);
    }
}
