use std::sync::atomic::{AtomicBool, Ordering};

static TASKBAR_HIDDEN: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        UI::{
            Shell::{
                SHAppBarMessage, ABE_BOTTOM, ABE_TOP, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS,
                ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA,
            },
            WindowsAndMessaging::{
                FindWindowExW, FindWindowW, GetSystemMetrics, SetWindowPos, ShowWindow,
                SystemParametersInfoW, HWND_TOPMOST, SM_CXSCREEN, SM_CYSCREEN, SPIF_SENDCHANGE,
                SPI_GETWORKAREA, SPI_SETWORKAREA, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW,
            },
        },
    },
};

#[cfg(windows)]
fn set_taskbar_autohide_state(autohide: bool) {
    unsafe {
        if let Ok(hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !hwnd.is_invalid() {
                let mut abd = APPBARDATA {
                    cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                    hWnd: hwnd,
                    lParam: LPARAM(if autohide {
                        ABS_AUTOHIDE as isize
                    } else {
                        ABS_ALWAYSONTOP as isize
                    }),
                    ..Default::default()
                };
                let _ = SHAppBarMessage(ABM_SETSTATE, &mut abd);
            }
        }
    }
}

#[cfg(windows)]
pub fn is_fullscreen_foreground(screen_w: i32, screen_h: i32) -> bool {
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
        GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
    };

    unsafe {
        if let Ok(state) = SHQueryUserNotificationState() {
            if state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE {
                return true;
            }
        }

        let fg = GetForegroundWindow();
        if fg.is_invalid() || !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return false;
        }
        // Ignore our own shell windows
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return false;
        }
        // Ignore tool windows / floating overlays
        let ex = GetWindowLongW(fg, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_TOOLWINDOW.0) != 0 {
            return false;
        }
        // Ignore Windows desktop/shell host windows
        let mut cls_buf = [0u16; 128];
        let len = GetClassNameW(fg, &mut cls_buf);
        if len > 0 {
            let cls = String::from_utf16_lossy(&cls_buf[..len as usize]);
            if matches!(
                cls.as_str(),
                "Progman"
                    | "WorkerW"
                    | "Shell_TrayWnd"
                    | "Shell_SecondaryTrayWnd"
                    | "Windows.UI.Core.CoreWindow"
            ) {
                return false;
            }
        }
        let mut rc = RECT::default();
        if GetWindowRect(fg, &mut rc).is_err() {
            return false;
        }
        // Borderless-fullscreen or exclusive fullscreen window covering the primary monitor
        rc.left <= 0 && rc.top <= 0 && rc.right >= screen_w && rc.bottom >= screen_h
    }
}

#[cfg(not(windows))]
pub fn is_fullscreen_foreground(_screen_w: i32, _screen_h: i32) -> bool {
    false
}

#[cfg(windows)]
pub fn reclaim_work_area(position: &str, height_px: i32) {
    unsafe {
        let (screen_w, screen_h) = primary_screen_size();
        let mut rc = if position == "bottom" {
            RECT {
                left: 0,
                top: 0,
                right: screen_w,
                bottom: screen_h - height_px,
            }
        } else {
            RECT {
                left: 0,
                top: height_px,
                right: screen_w,
                bottom: screen_h,
            }
        };
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            Some(&mut rc as *mut _ as *mut _),
            SPIF_SENDCHANGE,
        );
    }
}

#[cfg(not(windows))]
pub fn reclaim_work_area(_position: &str, _height_px: i32) {}

#[cfg(windows)]
fn restore_default_work_area() {
    unsafe {
        let (screen_w, screen_h) = primary_screen_size();
        // Query actual Shell_TrayWnd height so restore always matches real Windows taskbar
        let mut taskbar_h = 48;
        if let Ok(hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !hwnd.is_invalid() {
                let mut tr = RECT::default();
                if windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut tr).is_ok() {
                    let h = tr.bottom - tr.top;
                    if (24..=120).contains(&h) {
                        taskbar_h = h;
                    }
                }
            }
        }
        let mut cur = RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut cur as *mut _ as *mut _),
            windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let mut rc = RECT {
            left: 0,
            top: 0,
            right: screen_w,
            bottom: screen_h - taskbar_h,
        };
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            Some(&mut rc as *mut _ as *mut _),
            SPIF_SENDCHANGE,
        );
    }
}

#[cfg(windows)]
fn set_taskbars_visible(visible: bool) {
    unsafe {
        let cmd = if visible { SW_SHOW } else { SW_HIDE };
        let primary = FindWindowW(w!("Shell_TrayWnd"), None);
        if let Ok(hwnd) = primary {
            if !hwnd.is_invalid() {
                let _ = ShowWindow(hwnd, cmd);
            }
        }
        let mut prev: HWND = HWND::default();
        loop {
            match FindWindowExW(Some(HWND::default()), Some(prev), w!("Shell_SecondaryTrayWnd"), None) {
                Ok(hwnd) if !hwnd.is_invalid() => {
                    let _ = ShowWindow(hwnd, cmd);
                    prev = hwnd;
                }
                _ => break,
            }
        }
    }
}

pub fn hide_windows_taskbar() {
    #[cfg(windows)]
    {
        // Tell Explorer to stop reserving bottom taskbar WorkArea, then hide it completely.
        set_taskbar_autohide_state(true);
        set_taskbars_visible(false);
        TASKBAR_HIDDEN.store(true, Ordering::SeqCst);
    }
}

pub fn restore_windows_taskbar() {
    #[cfg(windows)]
    {
        set_taskbar_autohide_state(false);
        set_taskbars_visible(true);
        restore_default_work_area();
        TASKBAR_HIDDEN.store(false, Ordering::SeqCst);
    }
}

pub fn restore_if_hidden() {
    if TASKBAR_HIDDEN.load(Ordering::SeqCst) {
        restore_windows_taskbar();
    }
}

pub fn primary_screen_size() -> (i32, i32) {
    #[cfg(windows)]
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1280);
        let h = GetSystemMetrics(SM_CYSCREEN).max(720);
        (w, h)
    }
    #[cfg(not(windows))]
    {
        (1920, 1080)
    }
}

pub fn register_appbar(hwnd_raw: isize, position: &str, height_px: i32) {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let (screen_w, screen_h) = primary_screen_size();
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: hwnd,
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_NEW, &mut abd);

        let is_bottom = position == "bottom";
        abd.uEdge = if is_bottom { ABE_BOTTOM } else { ABE_TOP };
        abd.rc = if is_bottom {
            RECT {
                left: 0,
                top: screen_h - height_px,
                right: screen_w,
                bottom: screen_h,
            }
        } else {
            RECT {
                left: 0,
                top: 0,
                right: screen_w,
                bottom: height_px,
            }
        };

        // Win32 AppBar contract: QUERYPOS -> clamp thickness -> SETPOS -> SetWindowPos!
        let _ = SHAppBarMessage(ABM_QUERYPOS, &mut abd);
        if is_bottom {
            abd.rc.top = abd.rc.bottom - height_px;
        } else {
            // Anchor strictly to physical top edge (0..height_px)
            abd.rc.top = 0;
            abd.rc.bottom = height_px;
        }
        let _ = SHAppBarMessage(ABM_SETPOS, &mut abd);

        let w = (abd.rc.right - abd.rc.left).max(screen_w);
        let h = (abd.rc.bottom - abd.rc.top).max(height_px);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            abd.rc.left,
            abd.rc.top,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd_raw, position, height_px);
    }
}

pub fn force_bar_bounds(hwnd_raw: isize, position: &str, height_px: i32) {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        let (screen_w, screen_h) = primary_screen_size();
        let y = if position == "bottom" { screen_h - height_px } else { 0 };
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            0,
            y,
            screen_w,
            height_px,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
    #[cfg(not(windows))]
    {
        let _ = (hwnd_raw, position, height_px);
    }
}

pub fn unregister_appbar(hwnd_raw: isize) {
    #[cfg(windows)]
    unsafe {
        let mut abd = APPBARDATA {
            cbSize: std::mem::size_of::<APPBARDATA>() as u32,
            hWnd: HWND(hwnd_raw as *mut _),
            ..Default::default()
        };
        let _ = SHAppBarMessage(ABM_REMOVE, &mut abd);
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
    }
}

pub fn install_panic_restore_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_windows_taskbar();
        prev(info);
    }));
}
