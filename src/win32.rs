//! Safe Windows system integration (DWM frosted glass, AppBar taskbar, hotkeys,
//! emergency Explorer recovery, audio volume, monitor brightness, terminal & CPL launchers).

use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyAction {
    Spotlight,         // Alt + Space
    Files,             // Win + E
    TaskManager,       // Ctrl + Shift + Esc
    Settings,          // Win + I
    ClipboardHistory,  // Win + V
    SymbolPicker,      // Win + .
    ScreenClipper,     // PrintScreen / Win + Shift + S
    Terminal,          // Win + Enter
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

/// Spawns global hotkey listener thread (Ctrl+Alt+Shift+E emergency recovery + shell shortcuts).
#[cfg(windows)]
pub fn spawn_global_hotkey_listener(on_action: impl Fn(HotkeyAction) + Send + 'static) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN, VK_ESCAPE, VK_RETURN,
        VK_SNAPSHOT, VK_SPACE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    std::thread::spawn(move || unsafe {
        let none = HWND::default();
        let _ = RegisterHotKey(none, 1, MOD_ALT | MOD_NOREPEAT, VK_SPACE.0 as u32);
        let _ = RegisterHotKey(none, 2, MOD_WIN | MOD_NOREPEAT, 'E' as u32);
        let _ = RegisterHotKey(none, 3, MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT, VK_ESCAPE.0 as u32);
        let _ = RegisterHotKey(none, 4, MOD_WIN | MOD_NOREPEAT, 'I' as u32);
        let _ = RegisterHotKey(none, 5, MOD_WIN | MOD_NOREPEAT, 'V' as u32);
        let _ = RegisterHotKey(none, 6, MOD_WIN | MOD_NOREPEAT, 0xBE); // VK_OEM_PERIOD
        let _ = RegisterHotKey(none, 7, MOD_NOREPEAT, VK_SNAPSHOT.0 as u32);
        let _ = RegisterHotKey(none, 8, MOD_WIN | MOD_NOREPEAT, VK_RETURN.0 as u32);
        // Emergency Recovery: Ctrl + Alt + Shift + E -> C:\Windows\explorer.exe
        let _ = RegisterHotKey(none, 99, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, 'E' as u32);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, none, 0, 0).as_bool() {
            if msg.message == WM_HOTKEY {
                match msg.wParam.0 {
                    1 => on_action(HotkeyAction::Spotlight),
                    2 => on_action(HotkeyAction::Files),
                    3 => on_action(HotkeyAction::TaskManager),
                    4 => on_action(HotkeyAction::Settings),
                    5 => on_action(HotkeyAction::ClipboardHistory),
                    6 => on_action(HotkeyAction::SymbolPicker),
                    7 => on_action(HotkeyAction::ScreenClipper),
                    8 => on_action(HotkeyAction::Terminal),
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

/// Adjusts monitor brightness (0.0..=1.0) via DXVA2 / WMI fallback.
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
