#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

mod apps;
mod config;
mod media;
mod shell;
mod win32;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

/// CLI mode flags parsed from argv for single-binary zero-duplication launches.
#[derive(Debug, Clone)]
enum LaunchMode {
    Shell { try_mode: bool },
    Guard(u32),
    Restore,
    SmokeShot(String),
    Launcher,
    Files(Option<String>),
    TaskMgr,
    Notepad(Option<String>),
    Calc,
    Notes,
    Settings,
    Photo(Option<String>),
    Paint(Option<String>),
    Play(Option<String>),
}

fn parse_args() -> LaunchMode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = args.first().map(|s| s.as_str()).unwrap_or("");
    let arg = args.get(1).cloned();
    match flag {
        "--restore" => LaunchMode::Restore,
        "--guard" => LaunchMode::Guard(arg.and_then(|p| p.parse::<u32>().ok()).unwrap_or(0)),
        "--smoke-shot" => LaunchMode::SmokeShot(arg.unwrap_or_else(|| "dist/smoke".to_string())),
        "--try" => LaunchMode::Shell { try_mode: true },
        "--launcher" => LaunchMode::Launcher,
        "--files" => LaunchMode::Files(arg),
        "--taskmgr" => LaunchMode::TaskMgr,
        "--notepad" => LaunchMode::Notepad(arg),
        "--calc" => LaunchMode::Calc,
        "--notes" => LaunchMode::Notes,
        "--settings" => LaunchMode::Settings,
        "--photo" => LaunchMode::Photo(arg),
        "--paint" => LaunchMode::Paint(arg),
        "--play" => LaunchMode::Play(arg),
        _ => LaunchMode::Shell { try_mode: false },
    }
}

fn empty_model<T: Clone + 'static>() -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::<T>::default()))
}

fn to_dock_models(apps: &[config::DockApp]) -> ModelRc<DockAppItem> {
    let items: Vec<DockAppItem> = apps
        .iter()
        .map(|a| {
            let icon = win32::extract_file_icon(&a.path);
            DockAppItem {
                name: a.name.clone().into(),
                path: a.path.clone().into(),
                has_icon: icon.is_some(),
                icon_image: icon.unwrap_or_default(),
                color: slint::Color::from_argb_u8(255, 56, 189, 248),
            }
        })
        .collect();
    ModelRc::from(Rc::new(VecModel::from(items)))
}

fn first_icon(candidates: &[(&str, Option<i32>)]) -> Option<slint::Image> {
    for &(path, idx) in candidates {
        if let Some(i) = idx {
            if let Some(img) = win32::extract_indexed_icon(path, i) {
                return Some(img);
            }
        } else if std::path::Path::new(path).exists() {
            if let Some(img) = win32::extract_file_icon(path) {
                return Some(img);
            }
        }
    }
    None
}

fn load_builtin_windows_icons(ui: &WrmShellWindow) {
    if let Some(img) = first_icon(&[
        (r"C:\Windows\System32\shell32.dll", Some(15)),
        (r"C:\Windows\System32\imageres.dll", Some(104)),
    ]) {
        ui.set_icon_thispc(img);
        ui.set_has_icon_thispc(true);
    }
    if let Some(img) = first_icon(&[
        (r"C:\Windows\System32\shell32.dll", Some(31)),
        (r"C:\Windows\System32\imageres.dll", Some(50)),
    ]) {
        ui.set_icon_recycle(img);
        ui.set_has_icon_recycle(true);
    }
    if let Some(img) = first_icon(&[
        (r"C:\Windows\System32\imageres.dll", Some(3)),
        (r"C:\Windows\explorer.exe", None),
    ]) {
        ui.set_icon_files(img);
        ui.set_has_icon_files(true);
    }
    if let Some(img) = first_icon(&[(r"C:\Windows\System32\notepad.exe", None)]) {
        ui.set_icon_notepad(img);
        ui.set_has_icon_notepad(true);
    }
    if let Some(img) = first_icon(&[(r"C:\Windows\System32\mspaint.exe", None)]) {
        ui.set_icon_paint(img);
        ui.set_has_icon_paint(true);
    }
    if let Some(img) = first_icon(&[
        (r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe", None),
        (r"C:\Windows\System32\cmd.exe", None),
    ]) {
        ui.set_icon_terminal(img);
        ui.set_has_icon_terminal(true);
    }
    if let Some(img) = first_icon(&[(r"C:\Windows\explorer.exe", None)]) {
        ui.set_icon_explorer(img);
        ui.set_has_icon_explorer(true);
    }
}

fn load_capped_wallpaper(path: &std::path::Path) -> Option<(slint::Image, Option<(u8, u8, u8)>)> {
    let img = image::open(path).ok()?;
    let small = img.thumbnail(24, 24).to_rgb8();
    let (mut r_sum, mut g_sum, mut b_sum, mut count) = (0u64, 0u64, 0u64, 0u64);
    for px in small.pixels() {
        let max_c = px[0].max(px[1]).max(px[2]) as i32;
        let min_c = px[0].min(px[1]).min(px[2]) as i32;
        if max_c - min_c >= 24 && max_c >= 40 {
            r_sum += px[0] as u64;
            g_sum += px[1] as u64;
            b_sum += px[2] as u64;
            count += 1;
        }
    }
    let accent = if count > 0 {
        Some((
            ((r_sum / count) as u16 / 2 + 48).clamp(80, 170) as u8,
            ((g_sum / count) as u16 / 2 + 86).clamp(130, 210) as u8,
            ((b_sum / count) as u16 / 2 + 115).clamp(175, 250) as u8,
        ))
    } else {
        None
    };

    let resized = if img.width() > 1280 || img.height() > 720 {
        img.thumbnail(1280, 720).to_rgba8()
    } else {
        img.to_rgba8()
    };
    drop(img);
    let (w, h) = (resized.width(), resized.height());
    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(resized.as_raw(), w, h);
    drop(resized);
    Some((slint::Image::from_rgba8(buf), accent))
}

fn load_desktop_shortcuts(ui: &WrmShellWindow) {
    let mut dirs_to_scan = Vec::new();
    if let Some(d) = dirs::desktop_dir() {
        dirs_to_scan.push(d);
    }
    let public_desktop = std::path::PathBuf::from(r"C:\Users\Public\Desktop");
    if public_desktop.exists() && !dirs_to_scan.iter().any(|d| d == &public_desktop) {
        dirs_to_scan.push(public_desktop);
    }

    let mut seen = std::collections::HashSet::new();
    let mut raw_paths: Vec<(u8, String, String)> = Vec::new();
    for desktop in dirs_to_scan {
        if let Ok(entries) = std::fs::read_dir(desktop) {
            for entry in entries.flatten() {
                let p = entry.path();
                let fname = p
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let name = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                if name.is_empty()
                    || fname.starts_with('.')
                    || fname.eq_ignore_ascii_case("desktop.ini")
                    || name.eq_ignore_ascii_case("desktop")
                {
                    continue;
                }
                if !seen.insert(name.to_lowercase()) {
                    continue;
                }
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                let prio = if ext == "lnk" || ext == "url" || ext == "exe" {
                    0u8
                } else {
                    1u8
                };
                raw_paths.push((prio, name, p.display().to_string()));
            }
        }
    }

    // Prioritize third-party app shortcuts (`.lnk`, `.url`, `.exe`) before folders/docs
    raw_paths.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    raw_paths.truncate(21);

    let mut list: Vec<DockAppItem> = raw_paths
        .into_iter()
        .map(|(_, name, path_str)| {
            let icon = win32::extract_file_icon(&path_str);
            DockAppItem {
                name: name.into(),
                path: path_str.into(),
                has_icon: icon.is_some(),
                icon_image: icon.unwrap_or_default(),
                color: slint::Color::from_argb_u8(255, 96, 165, 250),
            }
        })
        .collect();

    let mut col2: Vec<DockAppItem> = if list.len() > 7 {
        list.split_off(7)
    } else {
        Vec::new()
    };
    let col3: Vec<DockAppItem> = if col2.len() > 7 {
        col2.split_off(7)
    } else {
        Vec::new()
    };
    ui.set_desktop_apps(ModelRc::from(Rc::new(VecModel::from(list))));
    ui.set_desktop_apps_col2(ModelRc::from(Rc::new(VecModel::from(col2))));
    ui.set_desktop_apps_col3(ModelRc::from(Rc::new(VecModel::from(col3))));
}

fn load_installed_third_party_apps(ui: &WrmShellWindow) {
    let mut seen = std::collections::HashSet::new();
    let mut all: Vec<DockAppItem> = Vec::new();

    // 1. Installed Win32 + Microsoft Store / UWP apps via shell:AppsFolder
    for app in win32::enumerate_apps_folder(28) {
        let low = app.name.to_lowercase();
        if !seen.insert(low) {
            continue;
        }
        all.push(DockAppItem {
            name: app.name.into(),
            path: app.command.into(),
            has_icon: app.icon.is_some(),
            icon_image: app.icon.unwrap_or_default(),
            color: slint::Color::from_argb_u8(255, 96, 205, 255),
        });
    }

    // 2. Fallback / additional Start Menu `.lnk`/`.url`/`.exe` shortcuts
    if all.len() < 32 {
        for sr in shell::launcher::list_start_menu_apps(32) {
            let low = sr.title.to_lowercase();
            if !seen.insert(low) {
                continue;
            }
            let icon = win32::extract_file_icon(&sr.command);
            all.push(DockAppItem {
                name: sr.title.into(),
                path: sr.command.into(),
                has_icon: icon.is_some(),
                icon_image: icon.unwrap_or_default(),
                color: slint::Color::from_argb_u8(255, 96, 165, 250),
            });
            if all.len() >= 36 {
                break;
            }
        }
    }

    all.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    let pinned: Vec<DockAppItem> = all.iter().take(6).cloned().collect();
    ui.set_start_pinned_apps(ModelRc::from(Rc::new(VecModel::from(pinned))));
    ui.set_all_apps(ModelRc::from(Rc::new(VecModel::from(all))));
}

fn populate_files(ui: &WrmShellWindow, dir: &std::path::Path) {
    ui.set_files_current_path(dir.display().to_string().into());
    let rows = match apps::files::list_directory(dir) {
        Ok(list) => list
            .into_iter()
            .take(200)
            .map(|e| FileRowItem {
                name: e.name.into(),
                path: e.path.display().to_string().into(),
                is_dir: e.is_dir,
                size_label: if e.is_dir {
                    "Folder".into()
                } else if e.size_bytes >= 1024 * 1024 {
                    format!("{:.1} MB", e.size_bytes as f64 / (1024.0 * 1024.0)).into()
                } else {
                    format!("{} KB", (e.size_bytes / 1024).max(1)).into()
                },
            })
            .collect::<Vec<_>>(),
        Err(_) => Vec::new(),
    };
    ui.set_file_entries(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn populate_taskmgr(ui: &WrmShellWindow) {
    let mut sys = sysinfo::System::new();
    let rows = apps::taskmgr::sample_processes(&mut sys)
        .into_iter()
        .take(45)
        .map(|p| ProcessRowItem {
            pid: p.pid as i32,
            name: p.name.into(),
            ram_label: format!("{:.1} MB", p.memory_mb).into(),
            cpu_label: format!("{:.1}%", p.cpu_percent).into(),
        })
        .collect::<Vec<_>>();
    drop(sys);
    ui.set_process_entries(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn resolve_window_icon(
    hwnd: isize,
    cache: &mut std::collections::HashMap<String, Option<slint::Image>>,
) -> Option<slint::Image> {
    let (exe_opt, hicon_opt) = win32::extract_window_exe_and_icon(hwnd);
    if let Some(ref exe) = exe_opt {
        let low = exe.to_lowercase();
        let is_uwp_host = low.ends_with("applicationframehost.exe");
        if is_uwp_host && hicon_opt.is_some() {
            return hicon_opt;
        }
        if let Some(cached) = cache.get(&low) {
            if cached.is_some() {
                return cached.clone();
            }
        } else {
            let img = win32::extract_file_icon(exe).or(hicon_opt.clone());
            if cache.len() >= 36 {
                cache.clear();
            }
            cache.insert(low, img.clone());
            if img.is_some() {
                return img;
            }
        }
    }
    hicon_opt
}

fn populate_switcher(
    ui: &WrmShellWindow,
    cache: &mut std::collections::HashMap<String, Option<slint::Image>>,
) {
    let wins = shell::taskbar::list_top_level_windows()
        .into_iter()
        .map(|w| {
            let icon = resolve_window_icon(w.hwnd, cache);
            WindowSwitchItem {
                hwnd_id: w.hwnd.to_string().into(),
                title: w.title.into(),
                minimized: w.is_minimized,
                has_icon: icon.is_some(),
                icon_image: icon.unwrap_or_default(),
            }
        })
        .collect::<Vec<_>>();
    ui.set_switch_windows(ModelRc::from(Rc::new(VecModel::from(wins))));
}

fn refresh_running_taskbar_apps(
    ui: &WrmShellWindow,
    cache: &mut std::collections::HashMap<String, Option<slint::Image>>,
) {
    let apps: Vec<DockAppItem> = shell::taskbar::list_top_level_windows()
        .into_iter()
        .take(6)
        .map(|w| {
            let icon = resolve_window_icon(w.hwnd, cache);
            DockAppItem {
                name: w.title.into(),
                path: w.hwnd.to_string().into(),
                has_icon: icon.is_some(),
                icon_image: icon.unwrap_or_default(),
                color: slint::Color::from_argb_u8(255, 96, 205, 255),
            }
        })
        .collect();
    ui.set_running_apps(ModelRc::from(Rc::new(VecModel::from(apps))));
}

fn parse_hex_color(hex: &str) -> Option<slint::Color> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(slint::Color::from_argb_u8(255, r, g, b))
}

fn sync_clipboard_and_otp(ui: &WrmShellWindow) {
    let mut ring = shell::clipboard::ClipboardRing::load();
    if let Ok(mut cb) = arboard::Clipboard::new() {
        if let Ok(text) = cb.get_text() {
            if let Some(otp) = shell::pill::detect_otp_code(&text) {
                ui.set_detected_otp(otp.into());
            }
            if !text.trim().is_empty() {
                ring.push_text(text);
            }
        }
    }
    let models = ring
        .items
        .iter()
        .map(|c| ClipboardItem {
            preview: c.preview.clone().into(),
            kind: c.kind.clone().into(),
            timestamp: c.timestamp.clone().into(),
        })
        .collect::<Vec<_>>();
    ui.set_clipboard_items(ModelRc::from(Rc::new(VecModel::from(models))));
}

fn open_utility_view(
    ui: &WrmShellWindow,
    view: &str,
    current_dir: &Rc<RefCell<PathBuf>>,
    arg_path: Option<&str>,
) {
    ui.set_launcher_open(false);
    ui.set_control_center_open(false);
    ui.set_clipboard_open(false);
    ui.set_pill_open(false);
    ui.set_switcher_open(false);
    ui.set_active_view(view.into());

    match view {
        "files" => {
            if let Some(p) = arg_path {
                let pb = PathBuf::from(p);
                if pb.is_dir() {
                    *current_dir.borrow_mut() = pb;
                }
            }
            populate_files(ui, &current_dir.borrow());
        }
        "taskmgr" => {
            populate_taskmgr(ui);
        }
        "notes" => {
            let notes = apps::notes::load_notes();
            if let Some(first) = notes.first() {
                ui.set_notes_body(first.body_markdown.clone().into());
            }
        }
        "notepad" => {
            if let Some(p) = arg_path {
                if let Ok(content) = std::fs::read_to_string(p) {
                    ui.set_notepad_file(p.into());
                    ui.set_notepad_buffer(content.into());
                }
            }
        }
        "photo" => {
            if let Some(p) = arg_path {
                let path = std::path::Path::new(p);
                if let Ok(img) = slint::Image::load_from_path(path) {
                    ui.set_photo_file(p.into());
                    ui.set_photo_image(img);
                    ui.set_photo_has_image(true);
                }
            }
        }
        "play" => {
            if let Some(p) = arg_path {
                let _ = media::player::open_media_foundation(std::path::Path::new(p));
                ui.set_media_track(p.into());
                ui.set_media_playing(true);
            }
        }
        _ => {}
    }
}

fn free_lazy_view_memory(ui: &WrmShellWindow) {
    ui.set_active_view("shell".into());
    ui.set_file_entries(empty_model::<FileRowItem>());
    ui.set_process_entries(empty_model::<ProcessRowItem>());
    ui.set_switch_windows(empty_model::<WindowSwitchItem>());
    ui.set_launcher_results(empty_model::<LauncherItem>());
    ui.set_photo_has_image(false);
    ui.set_photo_image(slint::Image::default());
    win32::trim_working_set();
}

fn main() -> Result<(), slint::PlatformError> {
    let mode = parse_args();
    match mode {
        LaunchMode::Restore => {
            win32::launch_explorer_emergency();
            return Ok(());
        }
        LaunchMode::Guard(pid) => {
            win32::run_guard_loop(pid);
            return Ok(());
        }
        _ => {}
    }

    let settings = config::load_settings();
    let is_try_mode = matches!(mode, LaunchMode::Shell { try_mode: true });
    if matches!(mode, LaunchMode::Shell { try_mode: false }) {
        win32::spawn_crash_guard();
        win32::reclaim_old_shell_bloat();
    }

    let ui = WrmShellWindow::new()?;
    ui.global::<Theme>().set_dark_mode(settings.dark_mode);
    if let Some(ref hex) = settings.accent_hex {
        if let Some(col) = parse_hex_color(hex) {
            ui.global::<Theme>().set_adaptive_accent(col);
        }
    }
    ui.set_auto_hide_dock(settings.auto_hide_dock);
    ui.set_safe_try_mode(is_try_mode);
    ui.set_shell_fullscreen(!is_try_mode);
    let username = std::env::var("USERNAME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Windows User".to_string());
    ui.set_current_user_name(username.into());
    load_builtin_windows_icons(&ui);
    load_desktop_shortcuts(&ui);
    load_installed_third_party_apps(&ui);
    ui.set_dock_apps(to_dock_models(&settings.dock_apps));

    let window_icon_cache = Rc::new(RefCell::new(
        std::collections::HashMap::<String, Option<slint::Image>>::new(),
    ));
    refresh_running_taskbar_apps(&ui, &mut window_icon_cache.borrow_mut());

    let current_dir = Rc::new(RefCell::new(
        dirs::home_dir().unwrap_or_else(|| PathBuf::from(".")),
    ));
    let focus_remaining_secs = Rc::new(RefCell::new(0i32));
    let last_dock_hover = Rc::new(RefCell::new(Instant::now()));

    // Seed AI Quota Rings cleanly
    let quotas = shell::pill::load_ai_quotas()
        .into_iter()
        .map(|q| AiQuotaItem {
            provider: q.provider.into(),
            pct: q.remaining_pct,
            label: q.reset_label.into(),
        })
        .collect::<Vec<_>>();
    ui.set_ai_quotas(ModelRc::from(Rc::new(VecModel::from(quotas))));

    // Load saved custom wallpaper OR real Windows desktop wallpaper (capped to 1280x720 to save RAM)
    let active_wp = settings
        .wallpaper_path
        .clone()
        .or_else(win32::get_windows_wallpaper_path);
    if let Some(ref wp) = active_wp {
        let wp_path = std::path::Path::new(wp);
        if let Some((img, accent)) = load_capped_wallpaper(wp_path) {
            ui.set_wallpaper_image(img);
            ui.set_has_custom_wallpaper(true);
            if settings.accent_hex.is_none() {
                if let Some((r, g, b)) = accent {
                    ui.global::<Theme>()
                        .set_adaptive_accent(slint::Color::from_argb_u8(255, r, g, b));
                }
            }
        }
    }
    win32::trim_working_set();

    // Apply initial CLI route lazily
    match &mode {
        LaunchMode::Shell { .. } => ui.set_active_view("shell".into()),
        LaunchMode::Launcher => {
            ui.set_active_view("shell".into());
            ui.set_launcher_open(true);
        }
        LaunchMode::Files(p) => open_utility_view(&ui, "files", &current_dir, p.as_deref()),
        LaunchMode::TaskMgr => open_utility_view(&ui, "taskmgr", &current_dir, None),
        LaunchMode::Notepad(p) => open_utility_view(&ui, "notepad", &current_dir, p.as_deref()),
        LaunchMode::Calc => open_utility_view(&ui, "calc", &current_dir, None),
        LaunchMode::Notes => open_utility_view(&ui, "notes", &current_dir, None),
        LaunchMode::Settings => open_utility_view(&ui, "settings", &current_dir, None),
        LaunchMode::Photo(p) => open_utility_view(&ui, "photo", &current_dir, p.as_deref()),
        LaunchMode::Paint(p) => open_utility_view(&ui, "paint", &current_dir, p.as_deref()),
        LaunchMode::Play(p) => open_utility_view(&ui, "play", &current_dir, p.as_deref()),
        _ => {}
    }

    // Open / Close Views (Lazy allocation on open, full free + WorkingSet trim on close)
    let ui_weak = ui.as_weak();
    let dir_ref = current_dir.clone();
    ui.on_open_view(move |view| {
        if let Some(ui) = ui_weak.upgrade() {
            open_utility_view(&ui, view.as_str(), &dir_ref, None);
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_close_view(move || {
        if let Some(ui) = ui_weak.upgrade() {
            free_lazy_view_memory(&ui);
        }
    });

    // Cursor edge trigger & grace timer
    let ui_weak = ui.as_weak();
    let hover_ref = last_dock_hover.clone();
    ui.on_dock_edge_hovered(move || {
        *hover_ref.borrow_mut() = Instant::now();
        if let Some(ui) = ui_weak.upgrade() {
            if !ui.get_dock_revealed() {
                ui.set_dock_revealed(true);
            }
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_toggle_auto_hide(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let next = !ui.get_auto_hide_dock();
            ui.set_auto_hide_dock(next);
            if !next {
                ui.set_dock_revealed(true);
            }
            let mut s = config::load_settings();
            s.auto_hide_dock = next;
            config::save_settings(&s);
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_toggle_fullscreen(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let next = !ui.get_shell_fullscreen();
            ui.set_shell_fullscreen(next);
            if let Some(hwnd) = win32::find_wrm_hwnd() {
                win32::set_borderless_fullscreen(hwnd, next);
            }
        }
    });

    ui.on_trim_ram_now(|| {
        win32::trim_working_set();
    });
    ui.on_enable_service_shield(|| {
        win32::enable_service_shield();
    });
    ui.on_restore_service_shield(|| {
        win32::restore_service_shield();
    });

    // Launcher (Lazy scan on open)
    let ui_weak = ui.as_weak();
    ui.on_open_launcher(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let next = !ui.get_launcher_open();
            ui.set_launcher_open(next);
            ui.set_start_all_apps_open(false);
            ui.set_pill_open(false);
            ui.set_control_center_open(false);
            ui.set_clipboard_open(false);
            if next {
                let items = shell::launcher::search_items("")
                    .into_iter()
                    .map(|it| {
                        let icon = if !it.command.starts_with(':') {
                            win32::extract_file_icon(&it.command)
                        } else {
                            None
                        };
                        LauncherItem {
                            title: it.title.into(),
                            subtitle: it.subtitle.into(),
                            command: it.command.into(),
                            kind: it.kind.into(),
                            has_icon: icon.is_some(),
                            icon_image: icon.unwrap_or_default(),
                        }
                    })
                    .collect::<Vec<_>>();
                ui.set_launcher_results(ModelRc::from(Rc::new(VecModel::from(items))));
            } else {
                ui.set_launcher_results(empty_model::<LauncherItem>());
                win32::trim_working_set();
            }
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_launcher_query_changed(move |query| {
        if let Some(ui) = ui_weak.upgrade() {
            let q = query.to_string();
            let math = shell::launcher::eval_inline_math(&q).unwrap_or_default();
            ui.set_math_result(math.into());

            let items = shell::launcher::search_items(&q)
                .into_iter()
                .map(|it| {
                    let icon = if !it.command.starts_with(':') {
                        win32::extract_file_icon(&it.command)
                    } else {
                        None
                    };
                    LauncherItem {
                        title: it.title.into(),
                        subtitle: it.subtitle.into(),
                        command: it.command.into(),
                        kind: it.kind.into(),
                        has_icon: icon.is_some(),
                        icon_image: icon.unwrap_or_default(),
                    }
                })
                .collect::<Vec<_>>();
            ui.set_launcher_results(ModelRc::from(Rc::new(VecModel::from(items))));
        }
    });

    let ui_weak = ui.as_weak();
    let dir_ref = current_dir.clone();
    ui.on_run_launcher_command(move |raw| {
        let cmd = raw.trim();
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_launcher_open(false);
            ui.set_start_all_apps_open(false);
            match cmd {
                ":files" => open_utility_view(&ui, "files", &dir_ref, None),
                ":taskmgr" => open_utility_view(&ui, "taskmgr", &dir_ref, None),
                ":notepad" => open_utility_view(&ui, "notepad", &dir_ref, None),
                ":calc" | ":timer" => open_utility_view(&ui, "calc", &dir_ref, None),
                ":notes" => open_utility_view(&ui, "notes", &dir_ref, None),
                ":paint" => open_utility_view(&ui, "paint", &dir_ref, None),
                ":photo" => open_utility_view(&ui, "photo", &dir_ref, None),
                ":play" => open_utility_view(&ui, "play", &dir_ref, None),
                ":settings" => open_utility_view(&ui, "settings", &dir_ref, None),
                ":explorer" => win32::launch_explorer_emergency(),
                ":lock" | ":sleep" | ":restart" | ":shutdown" => {
                    win32::trigger_power_action(cmd.trim_start_matches(':'));
                }
                _ => shell::launcher::execute_external(cmd),
            }
        }
    });

    // Live Window Switcher (Alt+Q / Ctrl+Alt+Tab / Dock button)
    let ui_weak = ui.as_weak();
    let switcher_cache = window_icon_cache.clone();
    ui.on_open_switcher(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let next = !ui.get_switcher_open();
            ui.set_switcher_open(next);
            if next {
                populate_switcher(&ui, &mut *switcher_cache.borrow_mut());
            } else {
                ui.set_switch_windows(empty_model::<WindowSwitchItem>());
            }
        }
    });
    ui.on_focus_window(|hwnd_id| {
        if let Ok(hwnd) = hwnd_id.parse::<isize>() {
            win32::focus_window_hwnd(hwnd);
        }
    });
    let ui_weak = ui.as_weak();
    let close_cache = window_icon_cache.clone();
    ui.on_close_window(move |hwnd_id| {
        if let Ok(hwnd) = hwnd_id.parse::<isize>() {
            win32::close_window_hwnd(hwnd);
            if let Some(ui) = ui_weak.upgrade() {
                let mut cache = close_cache.borrow_mut();
                populate_switcher(&ui, &mut *cache);
                refresh_running_taskbar_apps(&ui, &mut *cache);
            }
        }
    });

    // Dynamic Center Pill: OTP copy + Focus Timer + Clipboard
    let ui_weak = ui.as_weak();
    ui.on_copy_otp(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let otp = ui.get_detected_otp().to_string();
            if !otp.is_empty() {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(otp);
                }
                ui.set_detected_otp("".into());
            }
        }
    });

    let ui_weak = ui.as_weak();
    let timer_ref = focus_remaining_secs.clone();
    ui.on_start_focus_timer(move |secs| {
        *timer_ref.borrow_mut() = secs.max(0);
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_timer_running(secs > 0);
            ui.set_timer_label(format!("{:02}:{:02}", secs / 60, secs % 60).into());
        }
    });

    let ui_weak = ui.as_weak();
    let timer_ref = focus_remaining_secs.clone();
    ui.on_stop_focus_timer(move || {
        *timer_ref.borrow_mut() = 0;
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_timer_running(false);
            ui.set_timer_label("00:00".into());
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_open_clipboard(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let next = !ui.get_clipboard_open();
            ui.set_clipboard_open(next);
            ui.set_control_center_open(false);
            ui.set_pill_open(false);
            if next {
                sync_clipboard_and_otp(&ui);
            }
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_paste_clip(move |idx| {
        let ring = shell::clipboard::ClipboardRing::load();
        if let Some(entry) = ring.items.get(idx as usize) {
            if let Ok(mut cb) = arboard::Clipboard::new() {
                let _ = cb.set_text(entry.payload.clone());
            }
        }
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_clipboard_open(false);
        }
    });

    ui.on_insert_symbol(|sym| {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(sym.to_string());
        }
    });

    // Control Center & System Calls
    ui.on_set_volume(|v| win32::set_master_volume(v));
    ui.on_set_brightness(|b| win32::set_screen_brightness(b));
    let ui_weak = ui.as_weak();
    ui.on_toggle_wifi(move || {
        if let Some(ui) = ui_weak.upgrade() {
            let next = !ui.get_wifi_on();
            ui.set_wifi_on(next);
            ui.set_network_label(if next { "Wi-Fi" } else { "Offline" }.into());
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_toggle_bluetooth(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_bluetooth_on(!ui.get_bluetooth_on());
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_toggle_night_light(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_night_light_on(!ui.get_night_light_on());
        }
    });
    ui.on_launch_explorer(|| win32::launch_explorer_emergency());
    ui.on_launch_terminal(|| win32::launch_terminal());
    ui.on_open_cpl(|applet| win32::open_control_panel_applet(&applet));
    ui.on_request_power(|act| win32::trigger_power_action(&act));

    // Wallpaper Picker + Adaptive Palette Extraction
    let ui_weak = ui.as_weak();
    ui.on_pick_wallpaper(move || {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            if let Some((img, accent)) = load_capped_wallpaper(&path) {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_wallpaper_image(img);
                    ui.set_has_custom_wallpaper(true);
                    if let Some((r, g, b)) = accent {
                        ui.global::<Theme>()
                            .set_adaptive_accent(slint::Color::from_argb_u8(255, r, g, b));
                    }
                }
                let mut s = config::load_settings();
                s.wallpaper_path = Some(path.display().to_string());
                s.accent_hex = accent.map(|(r, g, b)| format!("#{:02x}{:02x}{:02x}", r, g, b));
                config::save_settings(&s);
                win32::trim_working_set();
            }
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_reset_wallpaper(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_has_custom_wallpaper(false);
            ui.set_wallpaper_image(slint::Image::default());
            ui.global::<Theme>()
                .set_adaptive_accent(slint::Color::from_argb_u8(255, 56, 189, 248));
        }
        let mut s = config::load_settings();
        s.wallpaper_path = None;
        s.accent_hex = None;
        config::save_settings(&s);
        win32::trim_working_set();
    });

    // + Add Dock App
    let ui_weak = ui.as_weak();
    ui.on_add_dock_app(move || {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Apps & Shortcuts", &["exe", "lnk", "bat", "cmd"])
            .pick_file()
        {
            let name = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "App".to_string());
            let mut s = config::load_settings();
            let path_str = path.display().to_string();
            if !s.dock_apps.iter().any(|d| d.path == path_str) {
                s.dock_apps.push(config::DockApp {
                    name,
                    path: path_str,
                    badge_color: "#0ea5e9".to_string(),
                });
                config::save_settings(&s);
            }
            if let Some(ui) = ui_weak.upgrade() {
                ui.set_dock_apps(to_dock_models(&s.dock_apps));
            }
        }
    });
    ui.on_launch_dock_app(|path| shell::launcher::execute_external(&path));

    // Files callbacks
    let ui_weak = ui.as_weak();
    let dir_ref = current_dir.clone();
    ui.on_files_nav_favorite(move |fav| {
        let target = match fav.as_str() {
            "Desktop" => dirs::desktop_dir(),
            "Downloads" => dirs::download_dir(),
            "Documents" => dirs::document_dir(),
            "Pictures" => dirs::picture_dir(),
            _ => dirs::home_dir(),
        }
        .unwrap_or_else(|| PathBuf::from("."));
        *dir_ref.borrow_mut() = target.clone();
        if let Some(ui) = ui_weak.upgrade() {
            populate_files(&ui, &target);
        }
    });

    let ui_weak = ui.as_weak();
    let dir_ref = current_dir.clone();
    ui.on_files_open_entry(move |path_str, is_dir| {
        let pb = PathBuf::from(path_str.as_str());
        if is_dir {
            *dir_ref.borrow_mut() = pb.clone();
            if let Some(ui) = ui_weak.upgrade() {
                populate_files(&ui, &pb);
            }
        } else {
            shell::launcher::execute_external(path_str.as_str());
        }
    });

    let ui_weak = ui.as_weak();
    let dir_ref = current_dir.clone();
    ui.on_files_up(move || {
        let next = dir_ref
            .borrow()
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| dir_ref.borrow().clone());
        *dir_ref.borrow_mut() = next.clone();
        if let Some(ui) = ui_weak.upgrade() {
            populate_files(&ui, &next);
        }
    });

    let ui_weak = ui.as_weak();
    let dir_ref = current_dir.clone();
    ui.on_files_search(move |query| {
        let q = query.trim().to_string();
        if let Some(ui) = ui_weak.upgrade() {
            if q.is_empty() {
                populate_files(&ui, &dir_ref.borrow());
            } else {
                let rows = apps::files::search_folder(&dir_ref.borrow(), &q, 120)
                    .into_iter()
                    .map(|e| FileRowItem {
                        name: e.name.into(),
                        path: e.path.display().to_string().into(),
                        is_dir: e.is_dir,
                        size_label: if e.is_dir { "Folder".into() } else { "Match".into() },
                    })
                    .collect::<Vec<_>>();
                ui.set_file_entries(ModelRc::from(Rc::new(VecModel::from(rows))));
            }
        }
    });

    // TaskMgr callbacks
    let ui_weak = ui.as_weak();
    ui.on_taskmgr_refresh(move || {
        if let Some(ui) = ui_weak.upgrade() {
            populate_taskmgr(&ui);
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_taskmgr_end(move |pid| {
        if pid > 0 {
            let _ = apps::taskmgr::end_task(pid as u32);
            if let Some(ui) = ui_weak.upgrade() {
                populate_taskmgr(&ui);
            }
        }
    });

    // Notepad, Calc, Notes, Photo, Player callbacks
    let ui_weak = ui.as_weak();
    ui.on_notepad_open(move || {
        if let Some(path) = rfd::FileDialog::new().pick_file() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_notepad_file(path.display().to_string().into());
                    ui.set_notepad_buffer(text.into());
                }
            }
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_notepad_save(move |content| {
        if let Some(path) = rfd::FileDialog::new().save_file() {
            if std::fs::write(&path, content.as_str()).is_ok() {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_notepad_file(path.display().to_string().into());
                }
            }
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_calc_eval(move |expr| {
        if let Some(ui) = ui_weak.upgrade() {
            let res = apps::calc::evaluate(expr.as_str()).unwrap_or_else(|| "…".to_string());
            ui.set_calc_result(res.into());
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_notes_save(move |body| {
        let note = apps::notes::StickyNote {
            id: "default".to_string(),
            title: "Quick Checklist".to_string(),
            body_markdown: body.to_string(),
            color_hex: "#fbbf24".to_string(),
            updated_at: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        };
        apps::notes::save_notes(&[note]);
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_notes_status("Saved to %APPDATA%\\WRM\\notes.json".into());
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_photo_open(move || {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp", "gif"])
            .pick_file()
        {
            if let Ok(img) = slint::Image::load_from_path(&path) {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_photo_file(path.display().to_string().into());
                    ui.set_photo_image(img);
                    ui.set_photo_has_image(true);
                }
            }
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_player_open(move || {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Media", &["mp3", "wav", "mp4", "mkv"])
            .pick_file()
        {
            let _ = media::player::open_media_foundation(&path);
            if let Some(ui) = ui_weak.upgrade() {
                let name = path
                    .file_name()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Media Track".to_string());
                ui.set_media_track(name.into());
                ui.set_media_playing(true);
            }
        }
    });
    let ui_weak = ui.as_weak();
    ui.on_player_toggle(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_media_playing(!ui.get_media_playing());
        }
    });

    // Fast 180ms UI Loop: Cursor Auto-Hide Dock tracking, Focus Timer, Waveform (Zero sysinfo heap!)
    let dock_timer = slint::Timer::default();
    let ui_weak = ui.as_weak();
    let hover_ref = last_dock_hover.clone();
    let timer_ref = focus_remaining_secs.clone();
    let timer_icon_cache = window_icon_cache.clone();
    let cached_hwnd = Rc::new(RefCell::new(None::<isize>));
    let backdrop_applied = Rc::new(RefCell::new(false));
    let mut sub_tick: u32 = 0;
    let mut prev_idle: u64 = 0;
    let mut prev_total: u64 = 0;
    let mut was_hidden = false;

    dock_timer.start(slint::TimerMode::Repeated, Duration::from_millis(180), move || {
        sub_tick = sub_tick.wrapping_add(1);
        let Some(ui) = ui_weak.upgrade() else {
            return;
        };

        if cached_hwnd.borrow().is_none() {
            if let Some(hwnd) = win32::find_wrm_hwnd() {
                *cached_hwnd.borrow_mut() = Some(hwnd);
                if !*backdrop_applied.borrow() {
                    win32::apply_glass_backdrop(hwnd, ui.global::<Theme>().get_dark_mode());
                    if ui.get_shell_fullscreen() {
                        win32::set_borderless_fullscreen(hwnd, true);
                    }
                    *backdrop_applied.borrow_mut() = true;
                }
            }
        }

        // Smooth cursor-triggered dock reveal/hide via Windows GetCursorPos
        if ui.get_auto_hide_dock() {
            let in_zone = cached_hwnd
                .borrow()
                .map(|h| win32::cursor_in_bottom_dock_zone(h, 82))
                .unwrap_or(false);
            if in_zone {
                *hover_ref.borrow_mut() = Instant::now();
                if !ui.get_dock_revealed() {
                    ui.set_dock_revealed(true);
                }
                was_hidden = false;
            } else if ui.get_dock_revealed()
                && hover_ref.borrow().elapsed() > Duration::from_millis(750)
            {
                ui.set_dock_revealed(false);
                if !was_hidden {
                    was_hidden = true;
                    win32::trim_working_set();
                }
            }
        }

        // Waveform animation only when playing
        if ui.get_media_playing() {
            let next_w = (ui.get_wave_tick() + 1) % 3;
            ui.set_wave_tick(next_w);
        }

        // Every ~1s (~5 ticks): focus timer countdown
        if sub_tick % 5 == 0 {
            let mut rem = timer_ref.borrow_mut();
            if *rem > 0 {
                *rem -= 1;
                let s = *rem;
                ui.set_timer_label(format!("{:02}:{:02}", s / 60, s % 60).into());
                if s == 0 {
                    ui.set_timer_running(false);
                }
            }
        }

        // Every ~2s (~11 ticks): zero-allocation Win32 telemetry, clock & running taskbar apps
        if sub_tick == 1 || sub_tick % 11 == 0 {
            let dock_visible_or_app =
                !ui.get_auto_hide_dock() || ui.get_dock_revealed() || ui.get_active_view() != "shell";
            if dock_visible_or_app {
                let now = chrono::Local::now();
                ui.set_clock_time(now.format("%l:%M %p").to_string().trim().into());
                ui.set_clock_date(now.format("%m/%d/%Y").to_string().into());

                let mem = win32::sample_light_telemetry();
                let cpu = win32::sample_cpu_percent_light(&mut prev_idle, &mut prev_total);
                ui.set_wrm_ram_mb(mem.wrm_ram_mb);
                ui.set_sys_ram_used_mb(mem.sys_ram_used_mb);
                ui.set_sys_ram_total_mb(mem.sys_ram_total_mb);
                ui.set_cpu_percent(cpu);

                refresh_running_taskbar_apps(&ui, &mut *timer_icon_cache.borrow_mut());
            }
        }
    });

    // Global hotkeys including mandatory Ctrl+Alt+Shift+E emergency explorer.exe recovery
    let hk_weak = ui.as_weak();
    win32::spawn_global_hotkey_listener(move |action| {
        let _ = slint::invoke_from_event_loop({
            let hk_weak = hk_weak.clone();
            move || {
                if let Some(ui) = hk_weak.upgrade() {
                    match action {
                        win32::HotkeyAction::StartMenu | win32::HotkeyAction::Spotlight => {
                            ui.invoke_open_launcher();
                        }
                        win32::HotkeyAction::QuickSettings => {
                            let next = !ui.get_control_center_open();
                            ui.set_control_center_open(next);
                            if next {
                                ui.set_launcher_open(false);
                                ui.set_start_all_apps_open(false);
                                ui.set_clipboard_open(false);
                                ui.set_pill_open(false);
                                ui.set_switcher_open(false);
                            }
                        }
                        win32::HotkeyAction::NotificationsPill => {
                            let next = !ui.get_pill_open();
                            ui.set_pill_open(next);
                            if next {
                                ui.set_launcher_open(false);
                                ui.set_start_all_apps_open(false);
                                ui.set_control_center_open(false);
                                ui.set_clipboard_open(false);
                                ui.set_switcher_open(false);
                            }
                        }
                        win32::HotkeyAction::ShowDesktop | win32::HotkeyAction::MinimizeAll => {
                            ui.set_launcher_open(false);
                            ui.set_start_all_apps_open(false);
                            ui.set_control_center_open(false);
                            ui.set_clipboard_open(false);
                            ui.set_pill_open(false);
                            ui.set_switcher_open(false);
                            if ui.get_active_view() != "shell" {
                                free_lazy_view_memory(&ui);
                            }
                            win32::toggle_show_desktop(matches!(
                                action,
                                win32::HotkeyAction::MinimizeAll
                            ));
                        }
                        win32::HotkeyAction::FocusTaskbar => {
                            ui.set_dock_revealed(true);
                        }
                        win32::HotkeyAction::Files => ui.invoke_open_view("files".into()),
                        win32::HotkeyAction::TaskManager => ui.invoke_open_view("taskmgr".into()),
                        win32::HotkeyAction::Settings => ui.invoke_open_view("settings".into()),
                        win32::HotkeyAction::ClipboardHistory | win32::HotkeyAction::SymbolPicker => {
                            ui.invoke_open_clipboard();
                        }
                        win32::HotkeyAction::ScreenClipper => ui.set_clipper_open(true),
                        win32::HotkeyAction::Terminal => win32::launch_terminal(),
                        win32::HotkeyAction::WindowSwitcher => ui.invoke_open_switcher(),
                        win32::HotkeyAction::EmergencyExplorer => {}
                    }
                }
            }
        });
    });

    let _smoke_timer: Option<slint::Timer> = if let LaunchMode::SmokeShot(ref out_dir) = mode {
        ui.set_auto_hide_dock(false);
        ui.set_dock_revealed(true);
        ui.set_shell_fullscreen(false);
        let out_path = PathBuf::from(out_dir);
        let _ = std::fs::create_dir_all(&out_path);

        fn save_window_shot(ui: &WrmShellWindow, out_dir: &std::path::Path, filename: &str) {
            if let Ok(snap) = ui.window().take_snapshot() {
                if let Some(img) = image::RgbaImage::from_raw(
                    snap.width(),
                    snap.height(),
                    snap.as_bytes().to_vec(),
                ) {
                    let _ = img.save(out_dir.join(filename));
                }
            }
        }

        let w = ui.as_weak();
        let d = out_path;
        let dir_smoke = current_dir.clone();
        let step = Rc::new(RefCell::new(0u8));
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(260), move || {
            let cur = *step.borrow();
            *step.borrow_mut() = cur + 1;
            if cur < 3 {
                return;
            }
            let Some(ui) = w.upgrade() else {
                let _ = slint::quit_event_loop();
                return;
            };
            match cur {
                3 => {
                    let pre_trim = win32::sample_light_telemetry();
                    win32::trim_working_set();
                    save_window_shot(&ui, &d, "desktop.png");
                    win32::trim_working_set();
                    let mem = win32::sample_light_telemetry();
                    let _ = std::fs::write(
                        d.join("smoke_ram.txt"),
                        format!(
                            "wrm_pre_trim_mb={:.2}\nwrm_ram_mb={:.2}\nsys_ram_used_mb={:.1}\nsys_ram_total_mb={:.1}\n",
                            pre_trim.wrm_ram_mb, mem.wrm_ram_mb, mem.sys_ram_used_mb, mem.sys_ram_total_mb
                        ),
                    );
                    ui.set_start_all_apps_open(false);
                    ui.set_launcher_open(true);
                }
                4 => {
                    save_window_shot(&ui, &d, "start_menu.png");
                    ui.set_start_all_apps_open(true);
                }
                5 => {
                    save_window_shot(&ui, &d, "all_apps.png");
                    ui.set_launcher_open(false);
                    ui.set_start_all_apps_open(false);
                    ui.set_control_center_open(true);
                }
                6 => {
                    save_window_shot(&ui, &d, "quick_settings.png");
                    ui.set_control_center_open(false);
                    if ui.get_detected_otp().is_empty() {
                        ui.set_detected_otp("482910".into());
                    }
                    ui.set_pill_open(true);
                }
                7 => {
                    save_window_shot(&ui, &d, "live_pill.png");
                    ui.set_pill_open(false);
                    ui.set_detected_otp("".into());
                    ui.invoke_open_clipboard();
                    if ui.get_clipboard_items().row_count() == 0 {
                        let samples = vec![
                            ClipboardItem {
                                preview: "C:\\Program Files\\WRM\\WRM.exe --shell".into(),
                                kind: "text".into(),
                                timestamp: "Just now".into(),
                            },
                            ClipboardItem {
                                preview: "Ctrl + Alt + Shift + E — Emergency Explorer".into(),
                                kind: "text".into(),
                                timestamp: "1m ago".into(),
                            },
                            ClipboardItem {
                                preview: "WRM v1 Beta 13 — Windows 11 Dark Mica Shell".into(),
                                kind: "text".into(),
                                timestamp: "3m ago".into(),
                            },
                        ];
                        ui.set_clipboard_items(ModelRc::from(Rc::new(VecModel::from(samples))));
                    }
                }
                8 => {
                    save_window_shot(&ui, &d, "clipboard.png");
                    ui.set_clipboard_open(false);
                    ui.invoke_open_switcher();
                    if ui.get_switch_windows().row_count() == 0 {
                        let samples = vec![
                            WindowSwitchItem {
                                hwnd_id: "101".into(),
                                title: "File Explorer — Home".into(),
                                minimized: false,
                                has_icon: ui.get_has_icon_files(),
                                icon_image: ui.get_icon_files(),
                            },
                            WindowSwitchItem {
                                hwnd_id: "102".into(),
                                title: "Windows PowerShell".into(),
                                minimized: false,
                                has_icon: ui.get_has_icon_terminal(),
                                icon_image: ui.get_icon_terminal(),
                            },
                            WindowSwitchItem {
                                hwnd_id: "103".into(),
                                title: "WRM Settings".into(),
                                minimized: true,
                                has_icon: ui.get_has_icon_settings(),
                                icon_image: ui.get_icon_settings(),
                            },
                        ];
                        ui.set_switch_windows(ModelRc::from(Rc::new(VecModel::from(samples))));
                    }
                }
                9 => {
                    save_window_shot(&ui, &d, "window_switcher.png");
                    ui.set_switcher_open(false);
                    ui.set_switch_windows(empty_model::<WindowSwitchItem>());
                    ui.invoke_open_view("files".into());
                }
                10 => {
                    save_window_shot(&ui, &d, "files_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("taskmgr".into());
                }
                11 => {
                    save_window_shot(&ui, &d, "taskmgr_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("notepad".into());
                    if ui.get_notepad_buffer().is_empty() {
                        ui.set_notepad_file("README.txt".into());
                        ui.set_notepad_buffer(
                            "WRM v1 Beta 13 - Minimal Windows 11 Replacement Shell\n\
                            ====================================================\n\
                            - Idle shell memory: < 50 MB RAM (Software Fluent UI)\n\
                            - Emergency Explorer recovery: Ctrl + Alt + Shift + E\n\
                            - Global Spotlight Launcher: Alt + Space\n\
                            - Live Window Switcher: Alt + Q | Clipboard: Win + V"
                                .into(),
                        );
                    }
                }
                12 => {
                    save_window_shot(&ui, &d, "notepad_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("calc".into());
                }
                13 => {
                    save_window_shot(&ui, &d, "calc_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("notes".into());
                }
                14 => {
                    save_window_shot(&ui, &d, "notes_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("settings".into());
                }
                15 => {
                    save_window_shot(&ui, &d, "settings_app.png");
                    free_lazy_view_memory(&ui);
                    let preview_photo = if std::path::Path::new("assets/win11_bloom.jpg").exists() {
                        Some("assets/win11_bloom.jpg")
                    } else {
                        None
                    };
                    open_utility_view(&ui, "photo", &dir_smoke, preview_photo);
                }
                16 => {
                    save_window_shot(&ui, &d, "photo_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("paint".into());
                }
                17 => {
                    save_window_shot(&ui, &d, "paint_app.png");
                    free_lazy_view_memory(&ui);
                    ui.invoke_open_view("play".into());
                }
                _ => {
                    save_window_shot(&ui, &d, "player_app.png");
                    free_lazy_view_memory(&ui);
                    let _ = slint::quit_event_loop();
                }
            }
        });
        Some(timer)
    } else {
        None
    };

    let run_res = ui.run();
    drop(_smoke_timer);
    if matches!(mode, LaunchMode::Shell { try_mode: false }) {
        let _ = std::fs::write(config::data_dir().join("clean_exit.flag"), "1");
    }
    run_res
}
