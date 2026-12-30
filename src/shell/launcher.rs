//! Spotlight / Raycast command launcher: fuzzy app search, directory search,
//! inline math evaluator (e.g., `128 * 16`), and quick `:commands`.

use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub title: String,
    pub subtitle: String,
    pub command: String,
    pub kind: String,
}

const BUILTIN_COMMANDS: &[(&str, &str, &str)] = &[
    (":files", "Open WRM Tabbed File Manager", "Command"),
    (":notepad", "Open WRM Code & Text Editor", "Command"),
    (":calc", "Open Scientific Calculator & Timers", "Command"),
    (":timer", "Open Stopwatch & Countdown Timers", "Command"),
    (":notes", "Open Rich Sticky Notes", "Command"),
    (":paint", "Open Sketch & Screenshot Annotator", "Command"),
    (":photo", "Open Gallery & Image Viewer", "Command"),
    (":play", "Open Media Foundation Player", "Command"),
    (":settings", "Open Quick Settings Hub", "Command"),
    (":taskmgr", "Open Task & Resource Manager", "Command"),
    (":lock", "Lock Windows workstation", "Power"),
    (":sleep", "Put computer to sleep", "Power"),
    (":restart", "Restart Windows", "Power"),
    (":shutdown", "Shut down Windows", "Power"),
    (":explorer", "Emergency launch C:\\Windows\\explorer.exe", "Recovery"),
];

pub fn search_items(query: &str) -> Vec<SearchResult> {
    let q = query.trim().to_lowercase();
    let mut results = Vec::new();

    for &(cmd, desc, kind) in BUILTIN_COMMANDS {
        if q.is_empty() || cmd.to_lowercase().contains(&q) || desc.to_lowercase().contains(&q) {
            results.push(SearchResult {
                title: cmd.to_string(),
                subtitle: desc.to_string(),
                command: cmd.to_string(),
                kind: kind.to_string(),
            });
        }
    }

    if !q.is_empty() && !q.starts_with(':') {
        for app in scan_start_menu_apps(&q).into_iter().take(12) {
            results.push(app);
        }
    }

    results
}

pub fn list_start_menu_apps(limit: usize) -> Vec<SearchResult> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(program_data) = std::env::var("PROGRAMDATA") {
        roots.push(PathBuf::from(program_data).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"));
    }

    let mut seen = std::collections::HashSet::new();
    let mut matches = Vec::new();
    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).max_depth(4).into_iter().flatten() {
            let p = entry.path();
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                if ext.eq_ignore_ascii_case("lnk")
                    || ext.eq_ignore_ascii_case("exe")
                    || ext.eq_ignore_ascii_case("url")
                {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        let lower = stem.to_lowercase();
                        if lower.contains("uninstall")
                            || lower.contains("readme")
                            || lower.contains("release notes")
                            || lower.starts_with("help")
                            || !seen.insert(lower)
                        {
                            continue;
                        }
                        matches.push(SearchResult {
                            title: stem.to_string(),
                            subtitle: p.display().to_string(),
                            command: p.display().to_string(),
                            kind: "App".to_string(),
                        });
                    }
                }
            }
        }
    }
    matches.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    matches.truncate(limit);
    matches
}

fn scan_start_menu_apps(query_lower: &str) -> Vec<SearchResult> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(program_data) = std::env::var("PROGRAMDATA") {
        roots.push(PathBuf::from(program_data).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"));
    }

    let mut seen = std::collections::HashSet::new();
    let mut matches = Vec::new();
    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).max_depth(4).into_iter().flatten() {
            let p = entry.path();
            if let Some(ext) = p.extension().and_then(|e| e.to_str()) {
                if ext.eq_ignore_ascii_case("lnk")
                    || ext.eq_ignore_ascii_case("exe")
                    || ext.eq_ignore_ascii_case("url")
                {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        if fuzzy_match(stem, query_lower) && seen.insert(stem.to_lowercase()) {
                            matches.push(SearchResult {
                                title: stem.to_string(),
                                subtitle: p.display().to_string(),
                                command: p.display().to_string(),
                                kind: "App".to_string(),
                            });
                        }
                    }
                }
            }
        }
    }
    matches
}

pub fn fuzzy_match(text: &str, pattern: &str) -> bool {
    let t = text.to_lowercase();
    if t.contains(pattern) {
        return true;
    }
    let mut chars = t.chars();
    pattern.chars().all(|pc| chars.any(|tc| tc == pc))
}

/// Safe recursive-descent arithmetic evaluator (`+`, `-`, `*`, `/`, parentheses).
pub fn eval_inline_math(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() || !s.chars().any(|c| "+-*/".contains(c)) {
        return None;
    }
    if !s.chars().all(|c| c.is_ascii_digit() || "+-*/(). ".contains(c)) {
        return None;
    }
    let mut parser = MathParser::new(s);
    let val = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() || !val.is_finite() {
        return None;
    }
    if (val - val.round()).abs() < 1e-9 {
        Some(format!("{}", val.round() as i64))
    } else {
        Some(format!("{:.4}", val).trim_end_matches('0').trim_end_matches('.').to_string())
    }
}

struct MathParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> MathParser<'a> {
    fn new(s: &'a str) -> Self {
        Self { bytes: s.as_bytes(), pos: 0 }
    }
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        loop {
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b'+') => { self.pos += 1; left += self.parse_term()?; }
                Some(b'-') => { self.pos += 1; left -= self.parse_term()?; }
                _ => break,
            }
        }
        Some(left)
    }
    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_factor()?;
        loop {
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b'*') => { self.pos += 1; left *= self.parse_factor()?; }
                Some(b'/') => {
                    self.pos += 1;
                    let r = self.parse_factor()?;
                    if r == 0.0 { return None; }
                    left /= r;
                }
                _ => break,
            }
        }
        Some(left)
    }
    fn parse_factor(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.bytes.get(self.pos) {
            Some(b'(') => {
                self.pos += 1;
                let v = self.parse_expr()?;
                self.skip_ws();
                if self.bytes.get(self.pos) == Some(&b')') {
                    self.pos += 1;
                    Some(v)
                } else {
                    None
                }
            }
            Some(b'-') => {
                self.pos += 1;
                Some(-self.parse_factor()?)
            }
            _ => {
                let start = self.pos;
                while self.pos < self.bytes.len()
                    && (self.bytes[self.pos].is_ascii_digit() || self.bytes[self.pos] == b'.')
                {
                    self.pos += 1;
                }
                if start == self.pos {
                    return None;
                }
                std::str::from_utf8(&self.bytes[start..self.pos]).ok()?.parse::<f64>().ok()
            }
        }
    }
}

pub fn execute_external(target: &str) {
    let t = target.trim();
    if t.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if t.starts_with("shell:") {
            let _ = std::process::Command::new(r"C:\Windows\explorer.exe")
                .arg(t)
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        } else {
            let _ = std::process::Command::new("cmd.exe")
                .args(["/C", "start", "", t])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    }
    #[cfg(not(windows))]
    {
        let _ = t;
    }
}
