//! Fast Gallery & Image Viewer (PNG, JPG, WEBP, GIF, BMP): decode, rotate, resize, filmstrip discovery.

use std::path::{Path, PathBuf};

const SUPPORTED_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp"];

pub fn is_supported_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|ext| SUPPORTED_EXTS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn list_sibling_images(file_path: &Path) -> Vec<PathBuf> {
    let Some(dir) = file_path.parent() else {
        return Vec::new();
    };
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_supported_image(p))
        .collect();
    items.sort();
    items
}

pub fn rotate_and_save(src: &Path, dst: &Path, degrees: u16) -> Result<(), String> {
    let img = image::open(src).map_err(|e| e.to_string())?;
    let rotated = match degrees % 360 {
        90 => img.rotate90(),
        180 => img.rotate180(),
        270 => img.rotate270(),
        _ => img,
    };
    rotated.save(dst).map_err(|e| e.to_string())
}
