//! Sketch & Screenshot Annotator undo/redo command stack and export helpers.

use std::path::Path;

#[derive(Debug, Clone)]
pub enum DrawTool {
    Brush,
    Arrow,
    Rect,
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Stroke {
    pub tool: DrawTool,
    pub color_rgba: [u8; 4],
    pub width: f32,
    pub points: Vec<(f32, f32)>,
}

#[derive(Debug, Default)]
pub struct CanvasHistory {
    undo_stack: Vec<Stroke>,
    redo_stack: Vec<Stroke>,
}

impl CanvasHistory {
    pub fn push(&mut self, stroke: Stroke) {
        self.undo_stack.push(stroke);
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> Option<Stroke> {
        let s = self.undo_stack.pop()?;
        self.redo_stack.push(s.clone());
        Some(s)
    }

    pub fn redo(&mut self) -> Option<Stroke> {
        let s = self.redo_stack.pop()?;
        self.undo_stack.push(s.clone());
        Some(s)
    }

    pub fn strokes(&self) -> &[Stroke] {
        &self.undo_stack
    }
}

pub fn export_rgba(width: u32, height: u32, rgba: Vec<u8>, out_path: &Path) -> Result<(), String> {
    let img = image::RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| "Invalid canvas dimensions".to_string())?;
    img.save(out_path).map_err(|e| e.to_string())
}
