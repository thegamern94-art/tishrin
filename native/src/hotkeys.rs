use crate::state::{WM_APP_OPEN_SEARCH, WM_APP_TOGGLE_SWITCHER};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    keybd_event, GetAsyncKeyState, KEYEVENTF_KEYUP, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN,
    VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PostMessageW, SetWindowsHookExW,
    TranslateMessage, KBDLLHOOKSTRUCT, LLKHF_INJECTED, MSG, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

static INTERCEPT_WIN: AtomicBool = AtomicBool::new(true);
static INTERCEPT_ALT_TAB: AtomicBool = AtomicBool::new(true);
static TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
static WIN_DOWN: AtomicBool = AtomicBool::new(false);
static WIN_COMBO_USED: AtomicBool = AtomicBool::new(false);
static SENTINEL_MASK_VK: u8 = 0xE8;

pub fn update_flags(win: bool, alt_tab: bool) {
    INTERCEPT_WIN.store(win, Ordering::SeqCst);
    INTERCEPT_ALT_TAB.store(alt_tab, Ordering::SeqCst);
}

pub fn start_hook(target_hwnd: isize, intercept_win: bool, intercept_alt_tab: bool) {
    TARGET_HWND.store(target_hwnd, Ordering::SeqCst);
    update_flags(intercept_win, intercept_alt_tab);
    std::thread::spawn(|| unsafe {
        if let Ok(hook) = SetWindowsHookExW(WH_KEYBOARD_LL, Some(ll_keyboard_proc), None, 0) {
            let _ = hook;
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    });
}

unsafe extern "system" fn ll_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let kb = *(lparam.0 as *const KBDLLHOOKSTRUCT);
        let injected = (kb.flags.0 & LLKHF_INJECTED.0) != 0;
        let msg = wparam.0 as u32;
        let vk = kb.vkCode as u16;
        let is_win = vk == VK_LWIN.0 || vk == VK_RWIN.0;

        if !injected && INTERCEPT_WIN.load(Ordering::SeqCst) {
            if is_win && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) {
                WIN_DOWN.store(true, Ordering::SeqCst);
                WIN_COMBO_USED.store(false, Ordering::SeqCst);
            } else if !is_win && WIN_DOWN.load(Ordering::SeqCst) && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) {
                WIN_COMBO_USED.store(true, Ordering::SeqCst);
            } else if is_win && (msg == WM_KEYUP || msg == WM_SYSKEYUP) {
                let was_down = WIN_DOWN.swap(false, Ordering::SeqCst);
                let combo = WIN_COMBO_USED.swap(false, Ordering::SeqCst);
                let ctrl = GetAsyncKeyState(VK_LCONTROL.0 as i32) < 0 || GetAsyncKeyState(VK_RCONTROL.0 as i32) < 0;
                let shift = GetAsyncKeyState(VK_LSHIFT.0 as i32) < 0 || GetAsyncKeyState(VK_RSHIFT.0 as i32) < 0;
                let alt = GetAsyncKeyState(VK_LMENU.0 as i32) < 0 || GetAsyncKeyState(VK_RMENU.0 as i32) < 0;
                if was_down && !combo && !ctrl && !shift && !alt {
                    // Neutralize Windows Start menu using 0xE8 sentinel mask tap, never swallowing Win key-up
                    keybd_event(SENTINEL_MASK_VK, 0, Default::default(), 0);
                    keybd_event(SENTINEL_MASK_VK, 0, KEYEVENTF_KEYUP, 0);
                    let hwnd = TARGET_HWND.load(Ordering::SeqCst);
                    if hwnd != 0 {
                        let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_APP_OPEN_SEARCH, WPARAM(0), LPARAM(0));
                    }
                }
            }
        }

        if !injected && INTERCEPT_ALT_TAB.load(Ordering::SeqCst) && vk == VK_TAB.0 && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN) {
            let alt = (GetAsyncKeyState(VK_LMENU.0 as i32) as u16 & 0x8000) != 0
                || (GetAsyncKeyState(VK_RMENU.0 as i32) as u16 & 0x8000) != 0;
            if alt {
                let hwnd = TARGET_HWND.load(Ordering::SeqCst);
                if hwnd != 0 {
                    let _ = PostMessageW(Some(HWND(hwnd as *mut _)), WM_APP_TOGGLE_SWITCHER, WPARAM(0), LPARAM(0));
                    return LRESULT(1);
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}
