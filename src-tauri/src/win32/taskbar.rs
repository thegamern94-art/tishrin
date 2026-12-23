use std::sync::atomic::{AtomicBool, Ordering};

static TASKBAR_HIDDEN: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, RECT},
        UI::{
            Shell::{
                SHAppBarMessage, ABE_BOTTOM, ABE_TOP, ABM_NEW, ABM_REMOVE, ABM_SETPOS, APPBARDATA,
            },
            WindowsAndMessaging::{
                FindWindowExW, FindWindowW, GetSystemMetrics, ShowWindow, SM_CXSCREEN, SM_CYSCREEN,
                SW_HIDE, SW_SHOW,
            },
        },
    },
};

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
            match FindWindowExW(HWND::default(), prev, w!("Shell_SecondaryTrayWnd"), None) {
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
        set_taskbars_visible(false);
        TASKBAR_HIDDEN.store(true, Ordering::SeqCst);
    }
}

pub fn restore_windows_taskbar() {
    #[cfg(windows)]
    {
        set_taskbars_visible(true);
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
        abd.uEdge = if position == "bottom" { ABE_BOTTOM } else { ABE_TOP };
        abd.rc = if position == "bottom" {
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
        let _ = SHAppBarMessage(ABM_SETPOS, &mut abd);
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
