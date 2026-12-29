//! Tabbed File Manager backend: favorites, directory listing, search, copy/move/rename/delete/zip/unzip.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size_bytes: u64,
}

pub fn favorite_dirs() -> Vec<(&'static str, PathBuf)> {
    let mut favs = Vec::new();
    if let Some(h) = dirs::home_dir() { favs.push(("Home", h)); }
    if let Some(d) = dirs::desktop_dir() { favs.push(("Desktop", d)); }
    if let Some(dl) = dirs::download_dir() { favs.push(("Downloads", dl)); }
    if let Some(doc) = dirs::document_dir() { favs.push(("Documents", doc)); }
    if let Some(pic) = dirs::picture_dir() { favs.push(("Pictures", pic)); }
    favs
}

pub fn list_directory(dir: &Path) -> io::Result<Vec<FileEntry>> {
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        let meta = item.metadata()?;
        entries.push(FileEntry {
            name: item.file_name().to_string_lossy().to_string(),
            is_dir: meta.is_dir(),
            size_bytes: meta.len(),
            path,
        });
    }
    entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    Ok(entries)
}

pub fn search_folder(dir: &Path, query: &str, max_results: usize) -> Vec<FileEntry> {
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    for entry in WalkDir::new(dir).max_depth(5).into_iter().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.to_lowercase().contains(&q) {
            let meta = entry.metadata().ok();
            out.push(FileEntry {
                name,
                path: entry.path().to_path_buf(),
                is_dir: entry.file_type().is_dir(),
                size_bytes: meta.map(|m| m.len()).unwrap_or(0),
            });
            if out.len() >= max_results {
                break;
            }
        }
    }
    out
}

pub fn zip_directory(src_dir: &Path, out_zip: &Path) -> Result<(), String> {
    let file = File::create(out_zip).map_err(|e| e.to_string())?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for entry in WalkDir::new(src_dir).into_iter().flatten() {
        let path = entry.path();
        let rel = path.strip_prefix(src_dir).map_err(|e| e.to_string())?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if path.is_file() {
            zip.start_file(rel_str, options).map_err(|e| e.to_string())?;
            let mut f = File::open(path).map_err(|e| e.to_string())?;
            io::copy(&mut f, &mut zip).map_err(|e| e.to_string())?;
        } else {
            zip.add_directory(format!("{rel_str}/"), options).map_err(|e| e.to_string())?;
        }
    }
    zip.finish().map_err(|e| e.to_string())?;
    Ok(())
}
