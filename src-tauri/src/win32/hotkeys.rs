use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use tauri::{AppHandle, Emitter};

static INTERCEPT_WIN: AtomicBool = AtomicBool::new(true);
static INTERCEPT_ALT_TAB: AtomicBool = AtomicBool::new(true);
static APP_HANDLE: OnceLock<AppHandle> = OnceLock::new();

pub fn set_flags(win_enabled: bool, alt_tab_enabled: bool) {
    INTERCEPT_WIN.store(win_enabled, Ordering::SeqCst);
    INTERCEPT_ALT_TAB.store(alt_tab_enabled, Ordering::SeqCst);
}

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::Win32::{
        Foundation::{LPARAM, LRESULT, WPARAM},
        UI::{
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, VK_LMENU, VK_LWIN, VK_RMENU, VK_RWIN, VK_SHIFT, VK_TAB,
            },
            WindowsAndMessaging::{
                CallNextHookEx, DispatchMessageW, GetMessageW, SetWindowsHookExW,
                TranslateMessage, HHOOK, KBDLLHOOKSTRUCT, MSG, WH_KEYBOARD_LL, WM_KEYDOWN,
                WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
            },
        },
    };

    static WIN_DOWN: AtomicBool = AtomicBool::new(false);
    static WIN_CHORD_USED: AtomicBool = AtomicBool::new(false);
    static SWITCHER_ACTIVE: AtomicBool = AtomicBool::new(false);

    unsafe extern "system" fn ll_keyboard_proc(
        code: i32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if code >= 0 {
            let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            let msg = wparam.0 as u32;
            let vk = kb.vkCode;
            let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            let is_win = vk == VK_LWIN.0 as u32 || vk == VK_RWIN.0 as u32;

            // Track bare Win tap vs Win+<key> combo
            if INTERCEPT_WIN.load(Ordering::Relaxed) {
                if is_win && is_down {
                    WIN_DOWN.store(true, Ordering::Relaxed);
                    WIN_CHORD_USED.store(false, Ordering::Relaxed);
                } else if !is_win && is_down && WIN_DOWN.load(Ordering::Relaxed) {
                    WIN_CHORD_USED.store(true, Ordering::Relaxed);
                } else if is_win && is_up {
                    let chord = WIN_CHORD_USED.swap(false, Ordering::Relaxed);
                    let was_down = WIN_DOWN.swap(false, Ordering::Relaxed);
                    if was_down && !chord {
                        if let Some(app) = APP_HANDLE.get() {
                            let _ = app.emit("hotkey:search", ());
                        }
                        // Swallow the bare Win key-up so Windows Start menu stays closed
                        return LRESULT(1);
                    }
                }
            }

            // Intercept Alt+Tab / Alt+Shift+Tab
            if INTERCEPT_ALT_TAB.load(Ordering::Relaxed) {
                let alt_down = (GetAsyncKeyState(VK_LMENU.0 as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RMENU.0 as i32) as u16 & 0x8000) != 0;
                if vk == VK_TAB.0 as u32 && is_down && alt_down {
                    let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
                    SWITCHER_ACTIVE.store(true, Ordering::Relaxed);
                    if let Some(app) = APP_HANDLE.get() {
                        let _ = app.emit("hotkey:alt-tab", if shift_down { -1 } else { 1 });
                    }
                    return LRESULT(1);
                }
                if (vk == VK_LMENU.0 as u32 || vk == VK_RMENU.0 as u32)
                    && is_up
                    && SWITCHER_ACTIVE.swap(false, Ordering::Relaxed)
                {
                    if let Some(app) = APP_HANDLE.get() {
                        let _ = app.emit("hotkey:alt-release", ());
                    }
                }
            }
        }
        CallNextHookEx(HHOOK::default(), code, wparam, lparam)
    }

    pub fn spawn_hook() {
        std::thread::Builder::new()
            .name("tishrin-hotkeys".into())
            .spawn(|| unsafe {
                let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0);
                if hook.is_err() {
                    return;
                }
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            })
            .ok();
    }
}

pub fn start_keyboard_hook(app: AppHandle, win_enabled: bool, alt_tab_enabled: bool) {
    let _ = APP_HANDLE.set(app);
    set_flags(win_enabled, alt_tab_enabled);
    #[cfg(windows)]
    imp::spawn_hook();
}
