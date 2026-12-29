#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

mod apps;
mod config;
mod media;
mod shell;
mod win32;

use std::rc::Rc;
use std::time::Duration;
use slint::{ComponentHandle, ModelRc, VecModel};

/// CLI mode flags parsed from argv for single-binary zero-duplication launches.
#[derive(Debug, Clone)]
enum LaunchMode {
    Shell,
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
        _ => LaunchMode::Shell,
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let mode = parse_args();
    let settings = config::load_settings();
    let ui = WrmShellWindow::new()?;

    // Apply initial theme & view based on CLI flag
    ui.global::<Theme>().set_dark_mode(settings.dark_mode);
    match &mode {
        LaunchMode::Shell => ui.set_active_view("shell".into()),
        LaunchMode::Launcher => {
            ui.set_active_view("shell".into());
            ui.set_launcher_open(true);
        }
        LaunchMode::Files(_) => ui.set_active_view("files".into()),
        LaunchMode::TaskMgr => ui.set_active_view("taskmgr".into()),
        LaunchMode::Notepad(path) => {
            ui.set_active_view("notepad".into());
            if let Some(p) = path {
                if let Ok(content) = std::fs::read_to_string(p) {
                    let _ = content;
                }
            }
        }
        LaunchMode::Calc => ui.set_active_view("calc".into()),
        LaunchMode::Notes => ui.set_active_view("notes".into()),
        LaunchMode::Settings => ui.set_active_view("settings".into()),
        LaunchMode::Photo(_) => ui.set_active_view("photo".into()),
        LaunchMode::Paint(_) => ui.set_active_view("paint".into()),
        LaunchMode::Play(_) => ui.set_active_view("play".into()),
    }

    // Wire Launcher search & inline math evaluator
    let ui_weak = ui.as_weak();
    ui.on_launcher_query_changed(move |query| {
        if let Some(ui) = ui_weak.upgrade() {
            let q = query.to_string();
            let math = shell::launcher::eval_inline_math(&q).unwrap_or_default();
            ui.set_math_result(math.into());

            let items = shell::launcher::search_items(&q)
                .into_iter()
                .map(|it| LauncherItem {
                    title: it.title.into(),
                    subtitle: it.subtitle.into(),
                    command: it.command.into(),
                    kind: it.kind.into(),
                })
                .collect::<Vec<_>>();
            ui.set_launcher_results(ModelRc::from(Rc::new(VecModel::from(items))));
        }
    });

    // Wire quick commands (:files, :notepad, :calc, :timer, :notes, :paint, :settings, :taskmgr, :lock, :sleep, :restart, :shutdown, :explorer)
    let ui_weak = ui.as_weak();
    ui.on_run_launcher_command(move |raw| {
        let cmd = raw.trim();
        if let Some(ui) = ui_weak.upgrade() {
            match cmd {
                ":files" => ui.set_active_view("files".into()),
                ":taskmgr" => ui.set_active_view("taskmgr".into()),
                ":notepad" => ui.set_active_view("notepad".into()),
                ":calc" | ":timer" => ui.set_active_view("calc".into()),
                ":notes" => ui.set_active_view("notes".into()),
                ":paint" => ui.set_active_view("paint".into()),
                ":photo" => ui.set_active_view("photo".into()),
                ":play" => ui.set_active_view("play".into()),
                ":settings" => ui.set_active_view("settings".into()),
                ":explorer" => win32::launch_explorer_emergency(),
                ":lock" | ":sleep" | ":restart" | ":shutdown" => {
                    win32::trigger_power_action(cmd.trim_start_matches(':'));
                }
                _ => {
                    shell::launcher::execute_external(cmd);
                }
            }
        }
    });

    ui.on_set_volume(|v| win32::set_master_volume(v));
    ui.on_set_brightness(|b| win32::set_screen_brightness(b));
    ui.on_launch_explorer(|| win32::launch_explorer_emergency());
    ui.on_launch_terminal(|| win32::launch_terminal());
    ui.on_open_cpl(|applet| win32::open_control_panel_applet(&applet));
    ui.on_request_power(|act| win32::trigger_power_action(&act));

    // Load saved wallpaper if present
    if let Some(ref wp) = settings.wallpaper_path {
        if let Ok(img) = slint::Image::load_from_path(std::path::Path::new(wp)) {
            ui.set_wallpaper_image(img);
            ui.set_has_custom_wallpaper(true);
        }
    }

    // Load saved custom dock apps
    fn to_dock_models(apps: &[config::DockApp]) -> ModelRc<DockAppItem> {
        let items: Vec<DockAppItem> = apps
            .iter()
            .map(|a| {
                let badge: String = a
                    .name
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .take(2)
                    .collect::<String>()
                    .to_uppercase();
                DockAppItem {
                    name: a.name.clone().into(),
                    badge: if badge.is_empty() { "AP".into() } else { badge.into() },
                    path: a.path.clone().into(),
                    color: slint::Color::from_argb_u8(255, 14, 165, 233),
                }
            })
            .collect();
        ModelRc::from(Rc::new(VecModel::from(items)))
    }
    ui.set_dock_apps(to_dock_models(&settings.dock_apps));

    let ui_weak = ui.as_weak();
    ui.on_pick_wallpaper(move || {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg", "webp", "bmp"])
            .pick_file()
        {
            if let Ok(img) = slint::Image::load_from_path(&path) {
                if let Some(ui) = ui_weak.upgrade() {
                    ui.set_wallpaper_image(img);
                    ui.set_has_custom_wallpaper(true);
                }
                let mut s = config::load_settings();
                s.wallpaper_path = Some(path.display().to_string());
                config::save_settings(&s);
            }
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_reset_wallpaper(move || {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_has_custom_wallpaper(false);
        }
        let mut s = config::load_settings();
        s.wallpaper_path = None;
        config::save_settings(&s);
    });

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

    ui.on_launch_dock_app(|path| {
        shell::launcher::execute_external(&path);
    });

    // Seed initial launcher items & clipboard buffer
    let initial_items = shell::launcher::search_items("")
        .into_iter()
        .map(|it| LauncherItem {
            title: it.title.into(),
            subtitle: it.subtitle.into(),
            command: it.command.into(),
            kind: it.kind.into(),
        })
        .collect::<Vec<_>>();
    ui.set_launcher_results(ModelRc::from(Rc::new(VecModel::from(initial_items))));

    let clips = shell::clipboard::ClipboardRing::load();
    let clip_models = clips
        .items
        .iter()
        .map(|c| ClipboardItem {
            preview: c.preview.clone().into(),
            kind: c.kind.clone().into(),
            timestamp: c.timestamp.clone().into(),
        })
        .collect::<Vec<_>>();
    ui.set_clipboard_items(ModelRc::from(Rc::new(VecModel::from(clip_models))));

    // Periodic clock & lightweight RAM/CPU telemetry timer (2s interval to stay under 70 MB idle)
    let timer = slint::Timer::default();
    let ui_weak = ui.as_weak();
    let mut sys = sysinfo::System::new();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(2), move || {
        if let Some(ui) = ui_weak.upgrade() {
            let now = chrono::Local::now();
            ui.set_clock_time(now.format("%H:%M").to_string().into());
            ui.set_clock_date(now.format("%b %d, %Y").to_string().into());

            sys.refresh_memory();
            sys.refresh_cpu_usage();
            let used_mb = (sys.used_memory() as f64) / (1024.0 * 1024.0);
            let total_mb = (sys.total_memory() as f64) / (1024.0 * 1024.0);
            ui.set_ram_used_mb(used_mb as f32);
            ui.set_ram_total_mb(total_mb as f32);
            ui.set_cpu_percent(sys.global_cpu_usage());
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
                        win32::HotkeyAction::Spotlight => ui.set_launcher_open(!ui.get_launcher_open()),
                        win32::HotkeyAction::Files => ui.set_active_view("files".into()),
                        win32::HotkeyAction::TaskManager => ui.set_active_view("taskmgr".into()),
                        win32::HotkeyAction::Settings => ui.set_active_view("settings".into()),
                        win32::HotkeyAction::ClipboardHistory | win32::HotkeyAction::SymbolPicker => {
                            ui.set_clipboard_open(!ui.get_clipboard_open());
                        }
                        win32::HotkeyAction::ScreenClipper => ui.set_clipper_open(true),
                        win32::HotkeyAction::Terminal => win32::launch_terminal(),
                        win32::HotkeyAction::EmergencyExplorer => {}
                    }
                }
            }
        });
    });

    ui.run()
}
