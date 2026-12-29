//! Interactive Screen Clipper (PrintScreen / Win + Shift + S):
//! region selection rectangle, live pixel dimensions, clipboard copy, PNG/JPG save.

use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct ClipRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl ClipRegion {
    pub fn dimensions_label(&self) -> String {
        format!("{} × {} px", self.width, self.height)
    }
}

pub fn save_rgba_image(width: u32, height: u32, rgba: Vec<u8>, out_path: &Path) -> Result<(), String> {
    let img = image::RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| "Invalid RGBA buffer dimensions".to_string())?;
    img.save(out_path).map_err(|e| format!("Failed to save capture: {e}"))
}
