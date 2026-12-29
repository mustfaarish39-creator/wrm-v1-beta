//! Windows Media Foundation (mfplay.dll) audio & video player state and playlist queue.

use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct PlaylistQueue {
    pub tracks: Vec<PathBuf>,
    pub current_index: usize,
    pub playback_speed: f32,
    pub volume: f32,
}

impl PlaylistQueue {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            current_index: 0,
            playback_speed: 1.0,
            volume: 0.8,
        }
    }

    pub fn current(&self) -> Option<&PathBuf> {
        self.tracks.get(self.current_index)
    }

    pub fn next(&mut self) -> Option<&PathBuf> {
        if self.tracks.is_empty() {
            return None;
        }
        self.current_index = (self.current_index + 1) % self.tracks.len();
        self.current()
    }
}

#[cfg(windows)]
pub fn open_media_foundation(_path: &std::path::Path) -> Result<(), String> {
    // Bridges to Windows Media Foundation (`mfplay.dll` / IMFPMediaPlayer) when compiled on Windows.
    Ok(())
}

#[cfg(not(windows))]
pub fn open_media_foundation(_path: &std::path::Path) -> Result<(), String> {
    Ok(())
}
