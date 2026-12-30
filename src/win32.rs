//! Safe Windows system integration (DWM frosted glass, AppBar taskbar, hotkeys,
//! emergency Explorer recovery, audio volume, monitor brightness, terminal & CPL launchers).

use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    StartMenu,         // Win tap / Ctrl + Esc
    Spotlight,         // Win + S / Win + Q / Win + R / Alt + Space
    QuickSettings,     // Win + A / Win + X
    NotificationsPill, // Win + N / Win + W
    ShowDesktop,       // Win + D / Win + M (minimize_only handled via param or separate)
    MinimizeAll,       // Win + M
    FocusTaskbar,      // Win + B / Win + T
    Files,             // Win + E
    TaskManager,       // Ctrl + Shift + Esc
    Settings,          // Win + I
    ClipboardHistory,  // Win + V
    SymbolPicker,      // Win + . / Win + ;
    ScreenClipper,     // Win + Shift + S / PrintScreen
    Terminal,          // Win + Enter
    WindowSwitcher,    // Win + Tab / Ctrl + Alt + Tab / Alt + Q
    EmergencyExplorer, // Ctrl + Alt + Shift + E
}

pub fn launch_explorer_emergency() {
    #[cfg(windows)]
    {
        let _ = Command::new(r"C:\Windows\explorer.exe").spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("sh").arg("-c").arg("echo 'Emergency Explorer requested'").spawn();
    }
}

pub fn launch_terminal() {
    #[cfg(windows)]
    {
        if Command::new("powershell.exe").spawn().is_err() {
            let _ = Command::new("cmd.exe").spawn();
        }
    }
}

pub fn open_control_panel_applet(applet: &str) {
    let allowed = [
        "ncpa.cpl",
        "mmsys.cpl",
        "powercfg.cpl",
        "appwiz.cpl",
        "sysdm.cpl",
        "desk.cpl",
    ];
    if !allowed.contains(&applet) {
        return;
    }
    #[cfg(windows)]
    {
        let _ = Command::new("control.exe").arg(applet).spawn();
    }
}

pub fn trigger_power_action(action: &str) {
    #[cfg(windows)]
    {
        match action {
            "lock" => {
                let _ = Command::new("rundll32.exe").args(["user32.dll,LockWorkStation"]).spawn();
            }
            "sleep" => {
                let _ = Command::new("rundll32.exe")
                    .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                    .spawn();
            }
            "restart" => {
                let _ = Command::new("shutdown.exe").args(["/r", "/t", "0"]).spawn();
            }
            "shutdown" => {
                let _ = Command::new("shutdown.exe").args(["/s", "/t", "0"]).spawn();
            }
            "explorer" => launch_explorer_emergency(),
            _ => {}
        }
    }
    #[cfg(not(windows))]
    {
        let _ = action;
    }
}

/// Applies Windows 11 rounded corners + frosted acrylic/mica backdrop via DwmSetWindowAttribute.
#[cfg(windows)]
pub fn apply_glass_backdrop(hwnd_raw: isize, dark_mode: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
        DWMWA_WINDOW_CORNER_PREFERENCE,
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let dark: u32 = if dark_mode { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const u32 as _,
            core::mem::size_of::<u32>() as u32,
        );
        // DWMWCP_ROUND = 2
        let corner: u32 = 2;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const u32 as _,
            core::mem::size_of::<u32>() as u32,
        );
        // DWMSBT_TRANSIENTWINDOW (Acrylic) = 3
        let backdrop: u32 = 3;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const u32 as _,
            core::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_glass_backdrop(_hwnd_raw: isize, _dark_mode: bool) {}

/// Registers the resident WRM taskbar dock as a Windows AppBar via SHAppBarMessage.
#[cfg(windows)]
pub fn register_appbar(hwnd_raw: isize, height_px: i32) {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::Shell::{SHAppBarMessage, ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_SETPOS, APPBARDATA};
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe {
        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let mut abd = APPBARDATA {
            cbSize: core::mem::size_of::<APPBARDATA>() as u32,
            hWnd: HWND(hwnd_raw as *mut core::ffi::c_void),
            uEdge: ABE_BOTTOM,
            rc: RECT {
                left: 0,
                top: sh - height_px,
                right: sw,
                bottom: sh,
            },
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_NEW, &mut abd);
        let _ = SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        abd.rc.top = abd.rc.bottom - height_px;
        let _ = SHAppBarMessage(ABM_SETPOS, &mut abd);
    }
}

#[cfg(not(windows))]
pub fn register_appbar(_hwnd_raw: isize, _height_px: i32) {}

/// Spawns global hotkey listener thread (all native Windows 11 shortcuts + Ctrl+Alt+Shift+E recovery).
#[cfg(windows)]
pub fn spawn_global_hotkey_listener(on_action: impl Fn(HotkeyAction) + Send + 'static) {
    use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, VK_ESCAPE,
        VK_RETURN, VK_SNAPSHOT, VK_SPACE, VK_TAB,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, FindWindowW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
        KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_APP, WM_HOTKEY, WM_KEYDOWN, WM_KEYUP,
        WM_SYSKEYDOWN, WM_SYSKEYUP,
    };

    static HOTKEY_THREAD_ID: AtomicU32 = AtomicU32::new(0);
    static WIN_KEY_DOWN: AtomicBool = AtomicBool::new(false);
    static WIN_SOLO: AtomicBool = AtomicBool::new(false);

    unsafe extern "system" fn win_tap_hook_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 && lparam.0 != 0 {
            let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            let msg = wparam.0 as u32;
            let is_win = kb.vkCode == 0x5B || kb.vkCode == 0x5C;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                if is_win {
                    if !WIN_KEY_DOWN.swap(true, Ordering::SeqCst) {
                        WIN_SOLO.store(true, Ordering::SeqCst);
                    }
                } else {
                    WIN_SOLO.store(false, Ordering::SeqCst);
                }
            } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
                if is_win {
                    WIN_KEY_DOWN.store(false, Ordering::SeqCst);
                    if WIN_SOLO.swap(false, Ordering::SeqCst) {
                        let tid = HOTKEY_THREAD_ID.load(Ordering::SeqCst);
                        if tid != 0 {
                            let _ = PostThreadMessageW(tid, WM_APP + 1, WPARAM(0), LPARAM(0));
                        }
                    }
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }

    std::thread::spawn(move || unsafe {
        HOTKEY_THREAD_ID.store(GetCurrentThreadId(), Ordering::SeqCst);
        let none = HWND::default();

        // Native Windows 11 shortcuts for replaced shell components (+ WRM fallbacks)
        let _ = RegisterHotKey(none, 1, MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32);
        let _ = RegisterHotKey(none, 2, MOD_WIN | MOD_NOREPEAT, 'E' as u32);
        let _ = RegisterHotKey(none, 3, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_ESCAPE.0 as u32);
        let _ = RegisterHotKey(none, 4, MOD_WIN | MOD_NOREPEAT, 'I' as u32);
        let _ = RegisterHotKey(none, 5, MOD_WIN | MOD_NOREPEAT, 'V' as u32);
        let _ = RegisterHotKey(none, 6, MOD_WIN | MOD_NOREPEAT, 0xBE); // Win + .
        let _ = RegisterHotKey(none, 7, MOD_NOREPEAT, VK_SNAPSHOT.0 as u32);
        let _ = RegisterHotKey(none, 8, MOD_WIN | MOD_NOREPEAT, VK_RETURN.0 as u32);
        let _ = RegisterHotKey(none, 9, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_TAB.0 as u32);
        let _ = RegisterHotKey(none, 10, MOD_ALT | MOD_NOREPEAT, 'Q' as u32);
        let _ = RegisterHotKey(none, 11, MOD_CONTROL | MOD_NOREPEAT, VK_ESCAPE.0 as u32);
        let _ = RegisterHotKey(none, 12, MOD_WIN | MOD_NOREPEAT, 'S' as u32);
        let _ = RegisterHotKey(none, 13, MOD_WIN | MOD_NOREPEAT, 'Q' as u32);
        let _ = RegisterHotKey(none, 14, MOD_WIN | MOD_NOREPEAT, 'R' as u32);
        let _ = RegisterHotKey(none, 15, MOD_WIN | MOD_NOREPEAT, 'A' as u32);
        let _ = RegisterHotKey(none, 16, MOD_WIN | MOD_NOREPEAT, 'X' as u32);
        let _ = RegisterHotKey(none, 17, MOD_WIN | MOD_NOREPEAT, 'N' as u32);
        let _ = RegisterHotKey(none, 18, MOD_WIN | MOD_NOREPEAT, 'W' as u32);
        let _ = RegisterHotKey(none, 19, MOD_WIN | MOD_NOREPEAT, 'D' as u32);
        let _ = RegisterHotKey(none, 20, MOD_WIN | MOD_NOREPEAT, 'M' as u32);
        let _ = RegisterHotKey(none, 21, MOD_WIN | MOD_NOREPEAT, 'B' as u32);
        let _ = RegisterHotKey(none, 22, MOD_WIN | MOD_NOREPEAT, 'T' as u32);
        let _ = RegisterHotKey(none, 23, MOD_WIN | MOD_NOREPEAT, 0xBA); // Win + ;
        let _ = RegisterHotKey(none, 24, MOD_WIN | MOD_SHIFT | MOD_NOREPEAT, 'S' as u32);
        let _ = RegisterHotKey(none, 25, MOD_WIN | MOD_NOREPEAT, VK_TAB.0 as u32);
        // Emergency Recovery: Ctrl + Alt + Shift + E -> C:\Windows\explorer.exe
        let _ = RegisterHotKey(none, 99, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, 'E' as u32);

        // Only hook bare Windows key tap when explorer.exe (Shell_TrayWnd) is replaced
        let tray_cls: Vec<u16> = "Shell_TrayWnd\0".encode_utf16().collect();
        let explorer_running = FindWindowW(PCWSTR(tray_cls.as_ptr()), PCWSTR::null())
            .map(|h| !h.0.is_null())
            .unwrap_or(false);
        let _win_hook = if !explorer_running {
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(win_tap_hook_proc), None, 0).ok()
        } else {
            None
        };

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, none, 0, 0).as_bool() {
            if msg.message == WM_APP + 1 {
                on_action(HotkeyAction::StartMenu);
            } else if msg.message == WM_HOTKEY {
                match msg.wParam.0 {
                    1 | 12 | 13 | 14 => on_action(HotkeyAction::Spotlight),
                    2 => on_action(HotkeyAction::Files),
                    3 => on_action(HotkeyAction::TaskManager),
                    4 => on_action(HotkeyAction::Settings),
                    5 => on_action(HotkeyAction::ClipboardHistory),
                    6 | 23 => on_action(HotkeyAction::SymbolPicker),
                    7 | 24 => on_action(HotkeyAction::ScreenClipper),
                    8 => on_action(HotkeyAction::Terminal),
                    9 | 10 | 25 => on_action(HotkeyAction::WindowSwitcher),
                    11 => on_action(HotkeyAction::StartMenu),
                    15 | 16 => on_action(HotkeyAction::QuickSettings),
                    17 | 18 => on_action(HotkeyAction::NotificationsPill),
                    19 => on_action(HotkeyAction::ShowDesktop),
                    20 => on_action(HotkeyAction::MinimizeAll),
                    21 | 22 => on_action(HotkeyAction::FocusTaskbar),
                    99 => {
                        launch_explorer_emergency();
                        on_action(HotkeyAction::EmergencyExplorer);
                    }
                    _ => {}
                }
            }
        }
    });
}

#[cfg(not(windows))]
pub fn spawn_global_hotkey_listener(_on_action: impl Fn(HotkeyAction) + Send + 'static) {}

/// Adjusts master endpoint volume (0.0..=1.0) via Core Audio IAudioEndpointVolume.
#[cfg(windows)]
pub fn set_master_volume(level: f32) {
    use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
    use windows::Win32::Media::Audio::{eConsole, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
    let clamped = level.clamp(0.0, 1.0);
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(enumerator) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) {
            if let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) {
                if let Ok(vol) = device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                    let _ = vol.SetMasterVolumeLevelScalar(clamped, core::ptr::null());
                }
            }
        }
    }
}

#[cfg(not(windows))]
pub fn set_master_volume(_level: f32) {}

/// Adjusts monitor brightness (0.0..=1.0) via WMI fallback.
pub fn set_screen_brightness(level: f32) {
    let pct = (level.clamp(0.05, 1.0) * 100.0).round() as u32;
    #[cfg(windows)]
    {
        let script = format!(
            "(Get-WmiObject -Namespace root/WMI -Class WmiMonitorBrightnessMethods).WmiSetBrightness(1,{})",
            pct
        );
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = pct;
    }
}

/// Zero-allocation telemetry snapshot for the resident dock.
#[derive(Debug, Clone, Copy, Default)]
pub struct LightTelemetry {
    pub wrm_ram_mb: f32,
    pub sys_ram_used_mb: f32,
    pub sys_ram_total_mb: f32,
}

#[cfg(windows)]
pub fn sample_light_telemetry() -> LightTelemetry {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::GetCurrentProcess;

    let mut out = LightTelemetry::default();
    unsafe {
        let mut mem_status = MEMORYSTATUSEX {
            dwLength: core::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        if GlobalMemoryStatusEx(&mut mem_status).is_ok() {
            let total = (mem_status.ullTotalPhys as f64) / (1024.0 * 1024.0);
            let avail = (mem_status.ullAvailPhys as f64) / (1024.0 * 1024.0);
            out.sys_ram_total_mb = total as f32;
            out.sys_ram_used_mb = (total - avail).max(0.0) as f32;
        }
        let mut pmc = PROCESS_MEMORY_COUNTERS {
            cb: core::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc, pmc.cb).is_ok() {
            out.wrm_ram_mb = (pmc.WorkingSetSize as f64 / (1024.0 * 1024.0)) as f32;
        }
    }
    out
}

#[cfg(not(windows))]
pub fn sample_light_telemetry() -> LightTelemetry {
    LightTelemetry {
        wrm_ram_mb: 24.0,
        sys_ram_used_mb: 4096.0,
        sys_ram_total_mb: 16384.0,
    }
}

/// Immediately trims cold physical memory pages from WRM's working set when auto-hidden or closing views.
#[cfg(windows)]
pub fn trim_working_set() {
    use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows::Win32::System::Threading::GetCurrentProcess;
    unsafe {
        let _ = EmptyWorkingSet(GetCurrentProcess());
    }
}

#[cfg(not(windows))]
pub fn trim_working_set() {}

/// Brings a selected window to the foreground for Alt+Tab / Window Switcher.
#[cfg(windows)]
pub fn focus_window_hwnd(hwnd_raw: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

#[cfg(not(windows))]
pub fn focus_window_hwnd(_hwnd_raw: isize) {}

/// Requests clean close on a selected window.
#[cfg(windows)]
pub fn close_window_hwnd(hwnd_raw: isize) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
    }
}

#[cfg(not(windows))]
pub fn close_window_hwnd(_hwnd_raw: isize) {}

/// Minimizes all visible desktop windows (Win+M) or toggles Show Desktop / Restore (Win+D).
#[cfg(windows)]
pub fn toggle_show_desktop(minimize_only: bool) {
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_MINIMIZE, SW_RESTORE};

    static SAVED_MINIMIZED: OnceLock<Mutex<Vec<isize>>> = OnceLock::new();
    let store = SAVED_MINIMIZED.get_or_init(|| Mutex::new(Vec::new()));

    let wins = crate::shell::taskbar::list_top_level_windows();
    let active: Vec<isize> = wins
        .iter()
        .filter(|w| !w.is_minimized)
        .map(|w| w.hwnd)
        .collect();

    unsafe {
        if !active.is_empty() || minimize_only {
            for &hwnd_raw in &active {
                let _ = ShowWindow(HWND(hwnd_raw as *mut core::ffi::c_void), SW_MINIMIZE);
            }
            if !minimize_only && !active.is_empty() {
                if let Ok(mut guard) = store.lock() {
                    *guard = active;
                }
            }
        } else if let Ok(mut guard) = store.lock() {
            for &hwnd_raw in guard.iter() {
                let _ = ShowWindow(HWND(hwnd_raw as *mut core::ffi::c_void), SW_RESTORE);
            }
            guard.clear();
        }
    }
}

#[cfg(not(windows))]
pub fn toggle_show_desktop(_minimize_only: bool) {}

/// Spawns tiny `<1 MB` crash-guard companion process (`WRM.exe --guard <pid>`)
/// so if WRM ever exits unexpectedly without `--quit`, Windows `explorer.exe` is restored automatically.
pub fn spawn_crash_guard() {
    #[cfg(windows)]
    {
        if let Ok(exe) = std::env::current_exe() {
            let pid = std::process::id().to_string();
            let _ = Command::new(exe).args(["--guard", &pid]).spawn();
        }
    }
}

#[cfg(windows)]
pub fn run_guard_loop(parent_pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE,
    };
    let flag = crate::config::data_dir().join("clean_exit.flag");
    let _ = std::fs::remove_file(&flag);
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_SYNCHRONIZE, false, parent_pid) {
            let _ = WaitForSingleObject(handle, INFINITE);
            let _ = CloseHandle(handle);
        }
    }
    if flag.exists() {
        let _ = std::fs::remove_file(&flag);
    } else {
        launch_explorer_emergency();
    }
}

#[cfg(not(windows))]
pub fn run_guard_loop(_parent_pid: u32) {}

#[cfg(windows)]
pub fn find_wrm_hwnd() -> Option<isize> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    let wide: Vec<u16> = "WRM v1 Beta 13\0".encode_utf16().collect();
    unsafe {
        FindWindowW(PCWSTR::null(), PCWSTR(wide.as_ptr()))
            .ok()
            .filter(|h| !h.0.is_null())
            .map(|h| h.0 as isize)
    }
}

#[cfg(not(windows))]
pub fn find_wrm_hwnd() -> Option<isize> {
    None
}

#[cfg(windows)]
pub fn cursor_in_bottom_dock_zone(hwnd_raw: isize, band_px: i32) -> bool {
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};
    unsafe {
        let mut pt = POINT::default();
        let mut rc = RECT::default();
        if GetCursorPos(&mut pt).is_ok()
            && GetWindowRect(HWND(hwnd_raw as *mut core::ffi::c_void), &mut rc).is_ok()
        {
            return pt.x >= rc.left
                && pt.x <= rc.right
                && pt.y >= (rc.bottom - band_px)
                && pt.y <= (rc.bottom + 4);
        }
    }
    false
}

#[cfg(not(windows))]
pub fn cursor_in_bottom_dock_zone(_hwnd_raw: isize, _band_px: i32) -> bool {
    false
}

#[cfg(windows)]
pub fn sample_cpu_percent_light(prev_idle: &mut u64, prev_total: &mut u64) -> f32 {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::GetSystemTimes;

    #[inline]
    fn to_u64(ft: FILETIME) -> u64 {
        ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
    }

    unsafe {
        let (mut idle, mut kernel, mut user) =
            (FILETIME::default(), FILETIME::default(), FILETIME::default());
        if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
            let idle_u = to_u64(idle);
            let total_u = to_u64(kernel).saturating_add(to_u64(user));
            let d_idle = idle_u.saturating_sub(*prev_idle);
            let d_total = total_u.saturating_sub(*prev_total);
            *prev_idle = idle_u;
            *prev_total = total_u;
            if d_total > 0 {
                let busy = d_total.saturating_sub(d_idle) as f64;
                return ((busy / d_total as f64) * 100.0).clamp(0.0, 100.0) as f32;
            }
        }
    }
    0.0
}

#[cfg(not(windows))]
pub fn sample_cpu_percent_light(_prev_idle: &mut u64, _prev_total: &mut u64) -> f32 {
    3.5
}

fn resolve_shield_script(script_name: &str) -> Option<std::path::PathBuf> {
    let candidate = crate::config::exe_dir().join(script_name);
    if candidate.exists() {
        return Some(candidate);
    }
    let fallback = std::path::PathBuf::from(r"C:\Program Files\WRM").join(script_name);
    if fallback.exists() {
        return Some(fallback);
    }
    None
}

/// Immediately stops heavy stock Windows shell host processes (Widgets, SearchHost, StartMenuExperienceHost, ShellExperienceHost)
/// in user space so older shell UI services do not hold RAM while WRM is running.
pub fn reclaim_old_shell_bloat() {
    #[cfg(windows)]
    {
        let script = "foreach ($p in @('Widgets','WidgetService','SearchHost','StartMenuExperienceHost','ShellExperienceHost')) { Get-Process -Name $p -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue }";
        let _ = Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
            .spawn();
    }
}

/// Backs up and stops older RAM-hungry Windows services & shell policies (UAC prompt if not already Admin).
pub fn enable_service_shield() {
    reclaim_old_shell_bloat();
    #[cfg(windows)]
    {
        if let Some(script) = resolve_shield_script("Enable-Service-Shield.ps1") {
            let _ = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    &script.display().to_string(),
                    "-Silent",
                ])
                .spawn();
        }
    }
}

/// Restores backed-up Windows services & policies from `%APPDATA%\WRM\services_backup.json`.
pub fn restore_service_shield() {
    #[cfg(windows)]
    {
        if let Some(script) = resolve_shield_script("Restore-Service-Shield.ps1") {
            let _ = Command::new("powershell.exe")
                .args([
                    "-NoProfile",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    &script.display().to_string(),
                    "-Silent",
                ])
                .spawn();
        }
    }
}

/// Converts a Windows `HICON` into a crisp native RGBA `slint::Image` (48x48 target)
/// reading the HICON's actual pixel dimensions without blurry 32px forced scaling.
#[cfg(windows)]
unsafe fn hicon_to_slint_image(hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> Option<slint::Image> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    if hicon.is_invalid() {
        return None;
    }

    let mut info = ICONINFO::default();
    if GetIconInfo(hicon, &mut info).is_err() {
        let _ = DestroyIcon(hicon);
        return None;
    }

    let mut w: i32 = 48;
    let mut h: i32 = 48;
    if !info.hbmColor.is_invalid() {
        let mut bmp = BITMAP::default();
        if GetObjectW(
            HGDIOBJ(info.hbmColor.0),
            core::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut core::ffi::c_void),
        ) != 0
        {
            w = bmp.bmWidth.max(1);
            h = bmp.bmHeight.abs().max(1);
        }
    } else if !info.hbmMask.is_invalid() {
        let mut bmp = BITMAP::default();
        if GetObjectW(
            HGDIOBJ(info.hbmMask.0),
            core::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut core::ffi::c_void),
        ) != 0
        {
            w = bmp.bmWidth.max(1);
            h = (bmp.bmHeight.abs() / 2).max(1);
        }
    }

    let hdc = GetDC(HWND::default());
    let mem_dc = CreateCompatibleDC(hdc);

    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: core::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // Top-down RGBA layout
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let px_bytes = (w as usize) * (h as usize) * 4;
    let mut bgra = vec![0u8; px_bytes];
    let mut ok = false;
    if !info.hbmColor.is_invalid() {
        let scan = GetDIBits(
            mem_dc,
            info.hbmColor,
            0,
            h as u32,
            Some(bgra.as_mut_ptr() as *mut core::ffi::c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        ok = scan != 0;
    }

    let has_alpha = ok && bgra.chunks_exact(4).any(|px| px[3] != 0);
    let mut mask_bgra = vec![0u8; px_bytes];
    if ok && !has_alpha && !info.hbmMask.is_invalid() {
        let mut mask_bmi = bmi;
        let _ = GetDIBits(
            mem_dc,
            info.hbmMask,
            0,
            h as u32,
            Some(mask_bgra.as_mut_ptr() as *mut core::ffi::c_void),
            &mut mask_bmi,
            DIB_RGB_COLORS,
        );
    }

    if !info.hbmColor.is_invalid() {
        let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
    }
    if !info.hbmMask.is_invalid() {
        let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
    }
    let _ = DeleteDC(mem_dc);
    let _ = ReleaseDC(HWND::default(), hdc);
    let _ = DestroyIcon(hicon);

    if !ok {
        return None;
    }

    let mut rgba = vec![0u8; px_bytes];
    for (idx, (src, dst)) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)).enumerate() {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        dst[3] = if has_alpha {
            src[3]
        } else if mask_bgra[idx * 4] == 0 {
            255
        } else {
            0
        };
    }

    if w > 64 || h > 64 {
        if let Some(raw_img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
            let resized = image::imageops::resize(
                &raw_img,
                48,
                48,
                image::imageops::FilterType::Lanczos3,
            );
            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                resized.as_raw(),
                48,
                48,
            );
            return Some(slint::Image::from_rgba8(buf));
        }
        return None;
    }

    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, w as u32, h as u32);
    Some(slint::Image::from_rgba8(buf))
}

#[cfg(windows)]
fn ensure_com() {
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

#[cfg(windows)]
fn expand_env_vars(raw: &str) -> String {
    let mut out = raw.trim().trim_matches('"').to_string();
    for var in [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "ProgramData",
        "LocalAppData",
        "AppData",
        "SystemRoot",
        "windir",
        "USERPROFILE",
    ] {
        let token = format!("%{}%", var);
        if out.to_lowercase().contains(&token.to_lowercase()) {
            if let Ok(val) = std::env::var(var) {
                if let Some(pos) = out.to_lowercase().find(&token.to_lowercase()) {
                    out.replace_range(pos..pos + token.len(), &val);
                }
            }
        }
    }
    out
}

#[cfg(windows)]
unsafe fn hbitmap_to_slint_image(
    hbmp: windows::Win32::Graphics::Gdi::HBITMAP,
    destroy_bmp: bool,
) -> Option<slint::Image> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC,
        BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };

    if hbmp.is_invalid() {
        return None;
    }

    let mut bmp = BITMAP::default();
    if GetObjectW(
        HGDIOBJ(hbmp.0),
        core::mem::size_of::<BITMAP>() as i32,
        Some(&mut bmp as *mut _ as *mut core::ffi::c_void),
    ) == 0
    {
        if destroy_bmp {
            let _ = DeleteObject(HGDIOBJ(hbmp.0));
        }
        return None;
    }

    let w = bmp.bmWidth.max(1);
    let h = bmp.bmHeight.abs().max(1);
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: core::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let hdc = GetDC(HWND::default());
    let mem_dc = CreateCompatibleDC(hdc);
    let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
    let scan = GetDIBits(
        mem_dc,
        hbmp,
        0,
        h as u32,
        Some(bgra.as_mut_ptr() as *mut core::ffi::c_void),
        &mut bmi,
        DIB_RGB_COLORS,
    );
    let _ = DeleteDC(mem_dc);
    let _ = ReleaseDC(HWND::default(), hdc);
    if destroy_bmp {
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
    }

    if scan == 0 {
        return None;
    }

    let has_alpha = bgra.chunks_exact(4).any(|px| px[3] != 0);
    let mut rgba = vec![0u8; (w as usize) * (h as usize) * 4];
    for (src, dst) in bgra.chunks_exact(4).zip(rgba.chunks_exact_mut(4)) {
        let a = if has_alpha { src[3] } else { 255 };
        if has_alpha && a > 0 && a < 255 {
            let af = a as u16;
            dst[0] = ((src[2] as u16 * 255) / af).min(255) as u8;
            dst[1] = ((src[1] as u16 * 255) / af).min(255) as u8;
            dst[2] = ((src[0] as u16 * 255) / af).min(255) as u8;
        } else {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
        }
        dst[3] = a;
    }

    if w > 64 || h > 64 {
        if let Some(raw_img) = image::RgbaImage::from_raw(w as u32, h as u32, rgba) {
            let resized = image::imageops::resize(
                &raw_img,
                48,
                48,
                image::imageops::FilterType::Lanczos3,
            );
            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                resized.as_raw(),
                48,
                48,
            );
            return Some(slint::Image::from_rgba8(buf));
        }
        return None;
    }

    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&rgba, w as u32, h as u32);
    Some(slint::Image::from_rgba8(buf))
}

#[cfg(windows)]
unsafe fn hicon_to_slint_image_borrowed(
    hicon: windows::Win32::UI::WindowsAndMessaging::HICON,
) -> Option<slint::Image> {
    use windows::Win32::UI::WindowsAndMessaging::CopyIcon;
    if hicon.is_invalid() {
        return None;
    }
    if let Ok(cloned) = CopyIcon(hicon) {
        return hicon_to_slint_image(cloned);
    }
    None
}

#[cfg(windows)]
unsafe fn extract_via_shell_item_image_factory(parsing_name: &str) -> Option<slint::Image> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    };

    ensure_com();
    let wide: Vec<u16> = parsing_name.encode_utf16().chain(std::iter::once(0)).collect();
    let factory: IShellItemImageFactory =
        SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
    let hbmp = factory
        .GetImage(SIZE { cx: 48, cy: 48 }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
        .ok()?;
    hbitmap_to_slint_image(hbmp, true)
}

#[cfg(windows)]
unsafe fn resolve_lnk_icon(lnk_path: &str) -> Option<slint::Image> {
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::System::Com::{
        CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink, SLGP_RAWPATH};

    ensure_com();
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
    let pf: IPersistFile = link.cast().ok()?;
    let wide: Vec<u16> = lnk_path.encode_utf16().chain(std::iter::once(0)).collect();
    pf.Load(PCWSTR(wide.as_ptr()), STGM_READ).ok()?;

    let mut icon_buf = [0u16; 520];
    let mut icon_idx: i32 = 0;
    if link.GetIconLocation(&mut icon_buf, &mut icon_idx).is_ok() {
        let len = icon_buf.iter().position(|&c| c == 0).unwrap_or(icon_buf.len());
        let icon_path = expand_env_vars(&String::from_utf16_lossy(&icon_buf[..len]));
        if !icon_path.is_empty() && std::path::Path::new(&icon_path).exists() {
            if let Some(img) = extract_indexed_icon(&icon_path, icon_idx) {
                return Some(img);
            }
            if let Some(img) = extract_via_shell_item_image_factory(&icon_path) {
                return Some(img);
            }
        }
    }

    let mut target_buf = [0u16; 520];
    if link
        .GetPath(&mut target_buf, core::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
        .is_ok()
    {
        let len = target_buf.iter().position(|&c| c == 0).unwrap_or(target_buf.len());
        let target = expand_env_vars(&String::from_utf16_lossy(&target_buf[..len]));
        if !target.is_empty() && std::path::Path::new(&target).exists() {
            if let Some(img) = extract_via_shell_item_image_factory(&target) {
                return Some(img);
            }
            if let Some(img) = extract_indexed_icon(&target, 0) {
                return Some(img);
            }
        }
    }
    None
}

#[cfg(windows)]
fn resolve_url_icon(url_path: &str) -> Option<slint::Image> {
    let text = std::fs::read_to_string(url_path).ok()?;
    let mut icon_file = None;
    let mut icon_idx: i32 = 0;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some((k, v)) = trimmed.split_once('=') {
            if k.trim().eq_ignore_ascii_case("IconFile") {
                icon_file = Some(expand_env_vars(v));
            } else if k.trim().eq_ignore_ascii_case("IconIndex") {
                icon_idx = v.trim().parse::<i32>().unwrap_or(0);
            }
        }
    }
    if let Some(ref ic) = icon_file {
        if std::path::Path::new(ic).exists() {
            if let Some(img) = extract_indexed_icon(ic, icon_idx) {
                return Some(img);
            }
            unsafe {
                if let Some(img) = extract_via_shell_item_image_factory(ic) {
                    return Some(img);
                }
            }
        }
    }
    None
}

/// Extracts the authentic Windows 11 icon for any `.exe`, `.lnk`, `.url`, `.ico`, folder, or `shell:AppsFolder\...` app.
#[cfg(windows)]
pub fn extract_file_icon(path: &str) -> Option<slint::Image> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};

    ensure_com();
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Support UWP / Store `shell:AppsFolder\<AUMID>` targets directly
    if let Some(aumid) = trimmed.strip_prefix("appsfolder:") {
        let parsing = format!(r"shell:AppsFolder\{}", aumid);
        unsafe {
            if let Some(img) = extract_via_shell_item_image_factory(&parsing) {
                return Some(img);
            }
        }
        return None;
    }

    // 1. Primary: IShellItemImageFactory (renders `.exe`, `.lnk`, `.url`, `.ico`, folders & MSIX identically to Windows 11 Explorer)
    unsafe {
        if let Some(img) = extract_via_shell_item_image_factory(trimmed) {
            return Some(img);
        }
    }

    // 2. `.lnk` deep COM fallback (`IShellLinkW` GetIconLocation / target `.exe`)
    let lower = trimmed.to_lowercase();
    if lower.ends_with(".lnk") {
        unsafe {
            if let Some(img) = resolve_lnk_icon(trimmed) {
                return Some(img);
            }
        }
    }

    // 3. `.url` INI shortcut icon fallback (Steam, PWAs, web shortcuts)
    if lower.ends_with(".url") {
        if let Some(img) = resolve_url_icon(trimmed) {
            return Some(img);
        }
    }

    // 4. Classic `SHGetFileInfoW` HICON fallback
    let wide: Vec<u16> = trimmed.encode_utf16().chain(std::iter::once(0)).collect();
    let mut sfi = SHFILEINFOW::default();
    unsafe {
        let res = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut sfi),
            core::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res != 0 && !sfi.hIcon.is_invalid() {
            return hicon_to_slint_image(sfi.hIcon);
        }
    }
    None
}

#[cfg(not(windows))]
pub fn extract_file_icon(_path: &str) -> Option<slint::Image> {
    None
}

pub struct InstalledAppEntry {
    pub name: String,
    pub command: String,
    pub icon: Option<slint::Image>,
}

/// Enumerates installed Win32 + Microsoft Store / UWP apps via `shell:AppsFolder` with their authentic Windows 11 icons.
#[cfg(windows)]
pub fn enumerate_apps_folder(limit: usize) -> Vec<InstalledAppEntry> {
    use windows::core::{Interface, PCWSTR};
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        BHID_EnumItems, IEnumShellItems, IShellItem, IShellItemImageFactory,
        SHCreateItemFromParsingName, SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY,
        SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY,
    };

    ensure_com();
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    unsafe {
        let root_w: Vec<u16> = "shell:AppsFolder\0".encode_utf16().collect();
        let folder: IShellItem = match SHCreateItemFromParsingName(PCWSTR(root_w.as_ptr()), None) {
            Ok(f) => f,
            Err(_) => return out,
        };
        let enum_items: IEnumShellItems = match folder.BindToHandler(None, &BHID_EnumItems) {
            Ok(e) => e,
            Err(_) => return out,
        };
        let mut batch = [None::<IShellItem>; 1];
        let mut fetched = 0u32;
        while enum_items.Next(&mut batch, Some(&mut fetched)).is_ok() && fetched > 0 {
            if let Some(item) = batch[0].take() {
                let name = item
                    .GetDisplayName(SIGDN_NORMALDISPLAY)
                    .ok()
                    .map(|p| {
                        let s = p.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
                        s
                    })
                    .unwrap_or_default();
                let parsing = item
                    .GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)
                    .ok()
                    .map(|p| {
                        let s = p.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(p.0 as *const core::ffi::c_void));
                        s
                    })
                    .unwrap_or_default();

                let lower_name = name.to_lowercase();
                if name.is_empty()
                    || parsing.is_empty()
                    || lower_name.contains("uninstall")
                    || lower_name.contains("wrm ")
                    || !seen.insert(lower_name)
                {
                    continue;
                }

                let icon = item
                    .cast::<IShellItemImageFactory>()
                    .ok()
                    .and_then(|fac| {
                        fac.GetImage(
                            SIZE { cx: 48, cy: 48 },
                            SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
                        )
                        .ok()
                    })
                    .and_then(|hb| hbitmap_to_slint_image(hb, true));

                if icon.is_none() {
                    continue;
                }

                out.push(InstalledAppEntry {
                    name,
                    command: format!(r"shell:AppsFolder\{}", parsing),
                    icon,
                });
                if out.len() >= limit {
                    break;
                }
            }
        }
    }
    out
}

#[cfg(not(windows))]
pub fn enumerate_apps_folder(_limit: usize) -> Vec<InstalledAppEntry> {
    Vec::new()
}

/// Extracts the full `.exe` path and fallback window HICON for any running top-level window.
#[cfg(windows)]
pub fn extract_window_exe_and_icon(hwnd_raw: isize) -> (Option<String>, Option<slint::Image>) {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassLongPtrW, GetWindowThreadProcessId, SendMessageTimeoutW, GCLP_HICON,
        GCLP_HICONSM, HICON, ICON_BIG, ICON_SMALL2, SMTO_ABORTIFHUNG, WM_GETICON,
    };

    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    let mut pid: u32 = 0;
    let mut exe_path: Option<String> = None;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != 0 {
            if let Ok(hproc) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                let mut buf = [0u16; 520];
                let mut size = buf.len() as u32;
                if QueryFullProcessImageNameW(
                    hproc,
                    PROCESS_NAME_WIN32,
                    PWSTR(buf.as_mut_ptr()),
                    &mut size,
                )
                .is_ok()
                {
                    let p = String::from_utf16_lossy(&buf[..size as usize]);
                    if !p.is_empty() {
                        exe_path = Some(p);
                    }
                }
                let _ = CloseHandle(hproc);
            }
        }

        // Skip ApplicationFrameHost exe fallback if window supplies its own live HICON (e.g. UWP / Settings / Store apps)
        let mut hres: usize = 0;
        let _ = SendMessageTimeoutW(
            hwnd,
            WM_GETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            60,
            Some(&mut hres),
        );
        if hres == 0 {
            let _ = SendMessageTimeoutW(
                hwnd,
                WM_GETICON,
                WPARAM(ICON_SMALL2 as usize),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                60,
                Some(&mut hres),
            );
        }
        if hres == 0 {
            hres = GetClassLongPtrW(hwnd, GCLP_HICON) as usize;
        }
        if hres == 0 {
            hres = GetClassLongPtrW(hwnd, GCLP_HICONSM) as usize;
        }
        let icon = if hres != 0 {
            hicon_to_slint_image_borrowed(HICON(hres as *mut core::ffi::c_void))
        } else {
            None
        };
        (exe_path, icon)
    }
}

#[cfg(not(windows))]
pub fn extract_window_exe_and_icon(_hwnd_raw: isize) -> (Option<String>, Option<slint::Image>) {
    (None, None)
}

/// Extracts a specific indexed icon directly from a Windows binary/DLL at crisp 48x48 native size
/// (e.g., `imageres.dll`, `shell32.dll`, `taskmgr.exe`) via `PrivateExtractIconsW`.
#[cfg(windows)]
pub fn extract_indexed_icon(module_path: &str, index: i32) -> Option<slint::Image> {
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::ExtractIconExW;
    use windows::Win32::UI::WindowsAndMessaging::HICON;

    #[link(name = "user32")]
    extern "system" {
        fn PrivateExtractIconsW(
            sz_file_name: *const u16,
            n_icon_index: i32,
            cx_icon: i32,
            cy_icon: i32,
            phicon: *mut HICON,
            piconid: *mut u32,
            n_icons: u32,
            flags: u32,
        ) -> u32;
    }

    let wide: Vec<u16> = module_path.encode_utf16().chain(std::iter::once(0)).collect();
    let mut hicon = HICON::default();
    let mut icon_id: u32 = 0;
    unsafe {
        let count = PrivateExtractIconsW(
            wide.as_ptr(),
            index,
            48,
            48,
            &mut hicon,
            &mut icon_id,
            1,
            0,
        );
        if count > 0 && count != u32::MAX && !hicon.is_invalid() {
            return hicon_to_slint_image(hicon);
        }
        let mut fallback = HICON::default();
        let ex_count = ExtractIconExW(PCWSTR(wide.as_ptr()), index, Some(&mut fallback), None, 1);
        if ex_count > 0 && !fallback.is_invalid() {
            return hicon_to_slint_image(fallback);
        }
    }
    None
}

#[cfg(not(windows))]
pub fn extract_indexed_icon(_module_path: &str, _index: i32) -> Option<slint::Image> {
    None
}

/// Reads the user's current Windows desktop wallpaper path (or checks native Windows 11 Bloom location).
#[cfg(windows)]
pub fn get_windows_wallpaper_path() -> Option<String> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETDESKWALLPAPER, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut buf = [0u16; 260];
    unsafe {
        if SystemParametersInfoW(
            SPI_GETDESKWALLPAPER,
            buf.len() as u32,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let p = String::from_utf16_lossy(&buf[..end]);
            if !p.is_empty() && std::path::Path::new(&p).exists() {
                return Some(p);
            }
        }
    }
    for candidate in [
        r"C:\Windows\Web\Wallpaper\Windows\img19.jpg",
        r"C:\Windows\Web\Wallpaper\Windows\img0.jpg",
    ] {
        if std::path::Path::new(candidate).exists() {
            return Some(candidate.to_string());
        }
    }
    None
}

#[cfg(not(windows))]
pub fn get_windows_wallpaper_path() -> Option<String> {
    None
}

/// Switches WRM into clean borderless fullscreen desktop mode (no black Win32 caption frame) or windowed mode.
#[cfg(windows)]
pub fn set_borderless_fullscreen(hwnd_raw: isize, fullscreen: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_STYLE, HWND_TOP,
        SM_CXSCREEN, SM_CYSCREEN, SWP_FRAMECHANGED, SWP_SHOWWINDOW, WS_CAPTION, WS_MAXIMIZEBOX,
        WS_MINIMIZEBOX, WS_OVERLAPPEDWINDOW, WS_SYSMENU, WS_THICKFRAME,
    };
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if fullscreen {
            let clean = style
                & !(WS_CAPTION.0 | WS_THICKFRAME.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0 | WS_SYSMENU.0);
            let _ = SetWindowLongW(hwnd, GWL_STYLE, clean as i32);
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let _ = SetWindowPos(hwnd, HWND_TOP, 0, 0, sw, sh, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
        } else {
            let restored = style | WS_OVERLAPPEDWINDOW.0;
            let _ = SetWindowLongW(hwnd, GWL_STYLE, restored as i32);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOP,
                80,
                50,
                1280,
                760,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            );
        }
    }
}

#[cfg(not(windows))]
pub fn set_borderless_fullscreen(_hwnd_raw: isize, _fullscreen: bool) {}
