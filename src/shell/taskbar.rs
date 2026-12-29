//! Glass Taskbar & Dock window tracker (AppBar-backed explorer.exe replacement).

#[derive(Debug, Clone)]
pub struct ActiveWindowInfo {
    pub hwnd: isize,
    pub title: String,
    pub is_minimized: bool,
}

pub fn list_top_level_windows() -> Vec<ActiveWindowInfo> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowLongW, GetWindowTextW, IsIconic, IsWindowVisible, GWL_EXSTYLE,
            WS_EX_TOOLWINDOW,
        };
        unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            if !IsWindowVisible(hwnd).as_bool() {
                return BOOL(1);
            }
            let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if (ex & WS_EX_TOOLWINDOW.0) != 0 {
                return BOOL(1);
            }
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, &mut buf);
            if len > 0 {
                let title = String::from_utf16_lossy(&buf[..len as usize]);
                if !title.starts_with("WRM v1 Beta") {
                    let out = &mut *(lparam.0 as *mut Vec<ActiveWindowInfo>);
                    if out.len() < 24 {
                        out.push(ActiveWindowInfo {
                            hwnd: hwnd.0 as isize,
                            title,
                            is_minimized: IsIconic(hwnd).as_bool(),
                        });
                    }
                }
            }
            BOOL(1)
        }
        let mut windows = Vec::new();
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut windows as *mut _ as isize));
        }
        windows
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}
