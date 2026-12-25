#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Re-export every pure-Rust backend module from `src-tauri/src/` at crate root
// so zero backend files need modification or duplication.
#[path = "../../src-tauri/src/config.rs"]
pub mod config;
#[path = "../../src-tauri/src/db.rs"]
pub mod db;
#[path = "../../src-tauri/src/models.rs"]
pub mod models;

pub mod bluetooth {
    #[path = "../../../src-tauri/src/bluetooth/devices.rs"]
    pub mod devices;
}
pub mod calendar {
    #[path = "../../../src-tauri/src/calendar/service.rs"]
    pub mod service;
}
pub mod media {
    #[path = "../../../src-tauri/src/media/lyrics.rs"]
    pub mod lyrics;
    #[path = "../../../src-tauri/src/media/smtc.rs"]
    pub mod smtc;
}
pub mod notify {
    #[path = "../../../src-tauri/src/notify/listener.rs"]
    pub mod listener;
}
pub mod search {
    #[path = "../../../src-tauri/src/search/engine.rs"]
    pub mod engine;
}
pub mod system {
    #[path = "../../../src-tauri/src/system/controls.rs"]
    pub mod controls;
    #[path = "../../../src-tauri/src/system/telemetry.rs"]
    pub mod telemetry;
}
pub mod theme {
    #[path = "../../../src-tauri/src/theme/palette.rs"]
    pub mod palette;
}
pub mod weather {
    #[path = "../../../src-tauri/src/weather/open_meteo.rs"]
    pub mod open_meteo;
}
pub mod widgets {
    #[path = "../../../src-tauri/src/widgets/ai_usage.rs"]
    pub mod ai_usage;
    #[path = "../../../src-tauri/src/widgets/connectors.rs"]
    pub mod connectors;
    #[path = "../../../src-tauri/src/widgets/service.rs"]
    pub mod service;
}
pub mod win32 {
    #[path = "../../../src-tauri/src/win32/icons.rs"]
    pub mod icons;
    #[path = "../../../src-tauri/src/win32/taskbar.rs"]
    pub mod taskbar;
    #[path = "../../../src-tauri/src/win32/tray.rs"]
    pub mod tray;
    #[path = "../../../src-tauri/src/win32/windows.rs"]
    pub mod windows;
}

mod bar;
mod bt_popup;
mod files_mgr;
mod gfx;
mod hotkeys;
mod mascot;
mod panel;
mod state;
mod switcher;
mod updater;
mod widgets_extra;
mod widgets_ui;

use bar::{handle_direct_bar_action, id_to_panel, BarView, BAR_HEIGHT};
use bt_popup::{BtPopupView, BT_POPUP_H, BT_POPUP_W};
use gfx::GfxContext;
use panel::PanelView;
use state::{
    restore_taskbar_safe, AppState, PanelKind, WM_APP_OPEN_SEARCH, WM_APP_OPEN_SETTINGS,
    WM_APP_QUIT, WM_APP_REDRAW, WM_APP_TOGGLE_SWITCHER,
};
use std::cell::RefCell;
use std::sync::Arc;
use switcher::SwitcherView;
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_BACK, VK_DOWN,
    VK_ESCAPE, VK_RETURN, VK_UP,
};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, LoadCursorW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, SetTimer, SetWindowPos, ShowWindow, TranslateMessage,
    CW_USEDEFAULT, IDC_ARROW, MSG, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOW, SW_SHOWNA,
    WM_ACTIVATE, WM_CHAR, WM_DESTROY, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE,
    WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
const WM_MOUSELEAVE_MSG: u32 = 0x02A3;
const WM_MOUSEWHEEL_MSG: u32 = 0x020A;
const WM_DROPFILES_MSG: u32 = 0x0233;
const VK_TAB_KEY: u16 = 0x09;
const VK_DELETE_KEY: u16 = 0x2E;

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hwnd: HWND, f_accept: i32);
    fn DragQueryFileW(hdrop: isize, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    fn DragFinish(hdrop: isize);
}

#[cfg(windows)]
#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(uPeriod: u32) -> u32;
    fn timeEndPeriod(uPeriod: u32) -> u32;
}

struct GlassIsland {
    hwnd: HWND,
    rect: (i32, i32, i32, i32),
    shown: bool,
}

struct UiHost {
    state: Arc<AppState>,
    gfx: GfxContext,
    bar: BarView,
    panel: PanelView,
    switcher: SwitcherView,
    bt_popup: BtPopupView,
    bar_hwnd: HWND,
    panel_hwnd: HWND,
    switcher_hwnd: HWND,
    bt_hwnd: HWND,
    glass_islands: Vec<GlassIsland>,
    last_bar_pills: Vec<(i32, i32, i32, i32)>,
    screen_w: i32,
    screen_h: i32,
    last_frame: std::time::Instant,
    timer_accum: f32,
    trim_accum: f32,
    panel_refresh_accum: f32,
    fullscreen_accum: f32,
    fullscreen_hidden: bool,
    home_hover_secs: f32,
    home_hover_fired: bool,
}

unsafe extern "system" fn island_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn sync_bar_glass_islands(h: &mut UiHost, bx: i32, by: i32) {
    let rects: Vec<(i32, i32, i32, i32)> = h
        .bar
        .surface
        .pills
        .borrow()
        .iter()
        .take(20)
        .map(|r| (bx + r.x.round() as i32, by + r.y.round() as i32, r.w.round().max(1.0) as i32, r.h.round().max(1.0) as i32))
        .collect();

    if h.fullscreen_hidden {
        for isl in &mut h.glass_islands {
            if isl.shown {
                unsafe {
                    let _ = ShowWindow(isl.hwnd, SW_HIDE);
                }
                isl.shown = false;
            }
        }
        return;
    }

    if rects == h.last_bar_pills {
        return;
    }
    h.last_bar_pills = rects.clone();

    unsafe {
        // 1. Update bar_hwnd hit-test region so transparent gaps between pills are click-through
        let region = CreateRectRgn(0, 0, 0, 0);
        for &(sx, sy, sw, sh) in &rects {
            let lx = sx - bx;
            let ly = sy - by;
            let pr = CreateRoundRectRgn(lx, ly, lx + sw + 1, ly + sh + 1, sh, sh);
            let _ = CombineRgn(Some(region), Some(region), Some(pr), RGN_OR);
            let _ = DeleteObject(pr.into());
        }
        let _ = SetWindowRgn(h.bar_hwnd, Some(region), true);

        // 2. Grow click-through rf-glass island pool right behind bar_hwnd
        let hinst = GetModuleHandleW(None).unwrap();
        let isl_cls = w!("TishrinGlassIsland");
        while h.glass_islands.len() < rects.len() {
            let hwnd = CreateWindowExW(
                WS_EX_NOREDIRECTIONBITMAP | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
                isl_cls,
                w!(""),
                WS_POPUP,
                0,
                0,
                10,
                10,
                None,
                None,
                Some(hinst.into()),
                None,
            )
            .expect("glass island hwnd");
            let id = hwnd.0 as isize;
            rf_glass::set_rim_cap(id, Some(10.0));
            rf_glass::attach_with(
                id,
                rf_glass::GlassOptions {
                    dark: true,
                    radius_px: Some(16.0),
                    cut_corners: true,
                    shape: None,
                    shadow: None,
                },
            );
            h.glass_islands.push(GlassIsland {
                hwnd,
                rect: (0, 0, 10, 10),
                shown: false,
            });
        }

        // 3. Position active islands immediately behind bar_hwnd in z-order; hide unused slots
        let mut any_failed = false;
        for (i, isl) in h.glass_islands.iter_mut().enumerate() {
            if let Some(&r) = rects.get(i) {
                let id = isl.hwnd.0 as isize;
                if matches!(rf_glass::state(id), rf_glass::GlassState::Failed(_)) {
                    any_failed = true;
                }
                if isl.rect != r || !isl.shown {
                    let radius = r.3 as f32 / 2.0;
                    let _ = SetWindowPos(
                        isl.hwnd,
                        Some(h.bar_hwnd),
                        r.0,
                        r.1,
                        r.2,
                        r.3,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                    rf_glass::set_options(
                        id,
                        rf_glass::GlassOptions {
                            dark: true,
                            radius_px: Some(radius),
                            cut_corners: true,
                            shape: None,
                            shadow: None,
                        },
                    );
                    isl.rect = r;
                    isl.shown = true;
                }
            } else if isl.shown {
                let _ = ShowWindow(isl.hwnd, SW_HIDE);
                isl.shown = false;
            }
        }
        h.bar.live_glass = !any_failed;
    }
}

fn detach_all_glass(h: &UiHost) {
    rf_glass::detach(h.panel_hwnd.0 as isize);
    rf_glass::detach(h.switcher_hwnd.0 as isize);
    rf_glass::detach(h.bt_hwnd.0 as isize);
    rf_glass::exclude_from_capture(h.bar_hwnd.0 as isize, false);
    for isl in &h.glass_islands {
        rf_glass::detach(isl.hwnd.0 as isize);
    }
}

thread_local! {
    static HOST: RefCell<Option<UiHost>> = const { RefCell::new(None) };
}

fn bar_position_xy(state: &Arc<AppState>, sh: i32) -> (i32, i32) {
    let pos = state.data.lock().unwrap().config.bar_position.clone();
    if pos == "bottom" {
        (0, sh - BAR_HEIGHT)
    } else {
        (0, 0)
    }
}

fn trim_working_set() {
    unsafe {
        use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--restore-taskbar") {
        restore_taskbar_safe();
        return;
    }

    // Panic hook logs crash details and guarantees Windows taskbar + work area are restored cleanly
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let log_path = config::app_data_dir().join("native-panic.log");
        let _ = std::fs::write(log_path, format!("{info}\n"));
        restore_taskbar_safe();
        default_hook(info);
    }));

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio runtime");
    let state = AppState::new(rt.handle().clone());

    let (sw, sh) = win32::taskbar::primary_screen_size();
    let gfx = GfxContext::new().expect("Direct2D/DirectWrite/DirectComposition init");
    let mut bar_view = BarView::new(&gfx, sw).expect("bar surface");
    let mut panel_view = PanelView::new(&gfx).expect("panel surface");
    let mut switcher_view = SwitcherView::new(&gfx).expect("switcher surface");
    let mut bt_view = BtPopupView::new(&gfx).expect("bt popup surface");

    unsafe {
        let hinst = GetModuleHandleW(None).unwrap();
        let cursor = LoadCursorW(None, IDC_ARROW).unwrap();

        let bar_cls = w!("TishrinNativeBar");
        let panel_cls = w!("TishrinNativePanel");
        let sw_cls = w!("TishrinNativeSwitcher");
        let bt_cls = w!("TishrinNativeBtPopup");
        let isl_cls = w!("TishrinGlassIsland");

        let _ = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(bar_wndproc),
            hInstance: hinst.into(),
            hCursor: cursor,
            lpszClassName: bar_cls,
            ..Default::default()
        });
        let _ = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(panel_wndproc),
            hInstance: hinst.into(),
            hCursor: cursor,
            lpszClassName: panel_cls,
            ..Default::default()
        });
        let _ = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(switcher_wndproc),
            hInstance: hinst.into(),
            hCursor: cursor,
            lpszClassName: sw_cls,
            ..Default::default()
        });
        let _ = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(bt_wndproc),
            hInstance: hinst.into(),
            hCursor: cursor,
            lpszClassName: bt_cls,
            ..Default::default()
        });
        let _ = RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(island_wndproc),
            hInstance: hinst.into(),
            hCursor: cursor,
            lpszClassName: isl_cls,
            ..Default::default()
        });

        let bar_hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            bar_cls,
            w!("Tishrin Bar"),
            WS_POPUP,
            0,
            0,
            sw,
            BAR_HEIGHT,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .expect("bar hwnd");

        let panel_hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            panel_cls,
            w!("Tishrin Panel"),
            WS_POPUP,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            400,
            480,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .expect("panel hwnd");

        let switcher_hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            sw_cls,
            w!("Tishrin Switcher"),
            WS_POPUP,
            0,
            0,
            600,
            160,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .expect("switcher hwnd");

        let bt_hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            bt_cls,
            w!("Tishrin Bluetooth"),
            WS_POPUP,
            (sw - BT_POPUP_W) / 2,
            BAR_HEIGHT + 12,
            BT_POPUP_W,
            BT_POPUP_H,
            None,
            None,
            Some(hinst.into()),
            None,
        )
        .expect("bt popup hwnd");

        // Bind DirectComposition topmost=true visual trees for crisp UI over rf-glass
        bar_view.surface.attach_hwnd(bar_hwnd).expect("bar dcomp");
        panel_view.surface.attach_hwnd(panel_hwnd).expect("panel dcomp");
        switcher_view.surface.attach_hwnd(switcher_hwnd).expect("switcher dcomp");
        bt_view.surface.attach_hwnd(bt_hwnd).expect("bt dcomp");
        bar_view.live_glass = true;

        // Configure HyperGlass (rf-glass): crystal-clear live optical refraction matching real background
        rf_glass::set_look(rf_glass::LookParams {
            frost: 46.0,
            tint: 44.0,
            refraction: 72.0,
            saturation: 66.0,
        });
        // Keep bar icons/text out of capture so glass islands never refract their own text
        rf_glass::exclude_from_capture(bar_hwnd.0 as isize, true);
        // Attach live refraction to panel, Alt+Tab switcher, and Bluetooth/controller popup
        rf_glass::set_rim_cap(panel_hwnd.0 as isize, Some(22.0));
        rf_glass::attach_with(
            panel_hwnd.0 as isize,
            rf_glass::GlassOptions {
                dark: true,
                radius_px: Some(22.0),
                cut_corners: true,
                shape: None,
                shadow: None,
            },
        );
        rf_glass::set_rim_cap(switcher_hwnd.0 as isize, Some(22.0));
        rf_glass::attach_with(
            switcher_hwnd.0 as isize,
            rf_glass::GlassOptions {
                dark: true,
                radius_px: Some(22.0),
                cut_corners: true,
                shape: None,
                shadow: None,
            },
        );
        rf_glass::set_rim_cap(bt_hwnd.0 as isize, Some(18.0));
        rf_glass::attach_with(
            bt_hwnd.0 as isize,
            rf_glass::GlassOptions {
                dark: true,
                radius_px: Some(28.0),
                cut_corners: true,
                shape: None,
                shadow: None,
            },
        );

        {
            let mut d = state.data.lock().unwrap();
            d.bar_hwnd = bar_hwnd.0 as isize;
            d.panel_hwnd = panel_hwnd.0 as isize;
            d.switcher_hwnd = switcher_hwnd.0 as isize;
        }

        let cfg = state.data.lock().unwrap().config.clone();
        win32::taskbar::register_appbar(bar_hwnd.0 as isize, &cfg.bar_position, BAR_HEIGHT);
        if cfg.hide_windows_taskbar {
            win32::taskbar::hide_windows_taskbar();
            win32::taskbar::reclaim_work_area(&cfg.bar_position, BAR_HEIGHT);
        }

        hotkeys::start_hook(
            bar_hwnd.0 as isize,
            cfg.intercept_win_key,
            cfg.intercept_alt_tab,
        );

        #[cfg(windows)]
        let _ = timeBeginPeriod(1);
        // Enable drag-and-drop File Stash directly onto the floating bar!
        DragAcceptFiles(bar_hwnd, 1);
        let _ = ShowWindow(bar_hwnd, SW_SHOW);
        // 8 ms tick (~120 FPS with timeBeginPeriod(1)) driven by real Instant dt
        let _ = SetTimer(Some(bar_hwnd), 1, 8, None);

        HOST.with(|cell| {
            *cell.borrow_mut() = Some(UiHost {
                state: state.clone(),
                gfx,
                bar: bar_view,
                panel: panel_view,
                switcher: switcher_view,
                bt_popup: bt_view,
                bar_hwnd,
                panel_hwnd,
                switcher_hwnd,
                bt_hwnd,
                glass_islands: Vec::new(),
                last_bar_pills: Vec::new(),
                screen_w: sw,
                screen_h: sh,
                last_frame: std::time::Instant::now(),
                timer_accum: 0.0,
                trim_accum: 0.0,
                panel_refresh_accum: 0.0,
                fullscreen_accum: 0.0,
                fullscreen_hidden: false,
                home_hover_secs: 0.0,
                home_hover_fired: false,
            });
        });

        render_bar();
        state.spawn_background();

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        #[cfg(windows)]
        let _ = timeEndPeriod(1);
    }

    restore_taskbar_safe();
}

fn render_bar() {
    HOST.with(|cell| {
        if let Some(h) = cell.borrow_mut().as_mut() {
            let (bx, by) = bar_position_xy(&h.state, h.screen_h);
            h.bar.render(h.bar_hwnd, &mut h.gfx, &h.state, bx, by, h.screen_w);
            sync_bar_glass_islands(h, bx, by);
        }
    });
}

fn render_panel() {
    HOST.with(|cell| {
        if let Some(h) = cell.borrow_mut().as_mut() {
            if h.panel.kind != PanelKind::None {
                h.panel
                    .render(h.panel_hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
            }
        }
    });
}

fn open_panel_kind(kind: PanelKind, anchor_cx: i32) {
    let mut show_hwnd: Option<HWND> = None;
    let hide_now = false;
    HOST.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else { return };
        if let Some(h) = guard.as_mut() {
            if h.panel.kind == kind && !h.panel.closing {
                let _ = h.panel.start_close();
                return;
            }
            h.bar.center_panel_open = matches!(
                kind,
                PanelKind::Search | PanelKind::Home | PanelKind::Alerts | PanelKind::Calendar
            );
            h.bar.pulse_flare();
            h.panel.origin_pill_w = h.bar.pill_w;
            h.panel.open(kind, anchor_cx, &h.state);
            h.panel
                .render(h.panel_hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
            show_hwnd = Some(h.panel_hwnd);
        }
    });
    // Redraw bar immediately so the center pill swaps seamlessly into the Dynamic Island on frame 0!
    render_bar();
    if let Some(hwnd) = show_hwnd {
        unsafe {
            if hide_now {
                let _ = ShowWindow(hwnd, SW_HIDE);
            } else {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
        }
        if hide_now {
            trim_working_set();
        }
    }
}

fn force_close_panel() {
    let mut hide_hwnd: Option<HWND> = None;
    HOST.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else { return };
        if let Some(h) = guard.as_mut() {
            if h.panel.kind == PanelKind::None {
                return;
            }
            h.panel.kind = PanelKind::None;
            h.panel.closing = false;
            h.bar.center_panel_open = h.bt_popup.visible;
            h.bar.pulse_flare();
            let _ = h.panel.surface.resize(1, 1);
            h.panel.surface.clear_bitmap_cache();
            hide_hwnd = Some(h.panel_hwnd);
        }
    });
    if let Some(hwnd) = hide_hwnd {
        unsafe {
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        render_bar();
        trim_working_set();
    }
}

fn close_panel() {
    let started = HOST.with(|cell| {
        let Ok(mut guard) = cell.try_borrow_mut() else { return false };
        if let Some(h) = guard.as_mut() {
            if h.panel.kind != PanelKind::None {
                h.panel.start_close();
                return true;
            }
        }
        false
    });
    if !started {
        force_close_panel();
    }
}

unsafe extern "system" fn bar_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_APP_REDRAW => {
            render_bar();
            let search_open = HOST.with(|c| {
                c.borrow()
                    .as_ref()
                    .map(|h| h.panel.kind == PanelKind::Search)
                    .unwrap_or(false)
            });
            if search_open {
                render_panel();
            }
            LRESULT(0)
        }
        WM_APP_OPEN_SEARCH => {
            let sw = HOST.with(|c| {
                if let Some(h) = c.borrow_mut().as_mut() {
                    h.bar.pulse_flare();
                    h.screen_w
                } else {
                    1920
                }
            });
            open_panel_kind(PanelKind::Search, sw / 2);
            LRESULT(0)
        }
        WM_APP_OPEN_SETTINGS => {
            let sw = HOST.with(|c| c.borrow().as_ref().map(|h| h.screen_w).unwrap_or(1920));
            open_panel_kind(PanelKind::Settings, sw / 2);
            LRESULT(0)
        }
        WM_APP_TOGGLE_SWITCHER => {
            let mut show_hwnd: Option<HWND> = None;
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    h.switcher.open_or_cycle(&h.state);
                    if h.switcher.visible {
                        h.switcher
                            .render(h.switcher_hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                        show_hwnd = Some(h.switcher_hwnd);
                    }
                }
            });
            if let Some(hwnd) = show_hwnd {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = SetForegroundWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DROPFILES_MSG => {
            let hdrop = wparam.0 as isize;
            let count = unsafe { DragQueryFileW(hdrop, 0xFFFF_FFFF, std::ptr::null_mut(), 0) };
            let mut stashed_name: Option<String> = None;
            HOST.with(|cell| {
                if let Some(h) = cell.borrow().as_ref() {
                    for i in 0..count {
                        let len = unsafe { DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0) };
                        if len == 0 {
                            continue;
                        }
                        let mut buf = vec![0u16; (len + 1) as usize];
                        unsafe { DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1) };
                        let path = String::from_utf16_lossy(&buf[..len as usize]);
                        if let Ok(item) = h.state.db.add_stash_path(&path) {
                            stashed_name = Some(item.name);
                        }
                    }
                    if let Some(name) = stashed_name.take() {
                        let now_ms = chrono::Utc::now().timestamp_millis() as u64;
                        let body = if count > 1 {
                            format!("{name} +{} more · open Home", count - 1)
                        } else {
                            format!("{name} · open Home")
                        };
                        h.state.data.lock().unwrap().toast = Some((
                            crate::models::NotificationItem {
                                id: format!("stash:{now_ms}"),
                                app_name: "Tishrīn".into(),
                                title: "Stashed".into(),
                                body,
                                timestamp_ms: now_ms as i64,
                                otp_code: None,
                                otp_expires_ms: None,
                            },
                            now_ms + 4500,
                        ));
                    }
                }
            });
            unsafe { DragFinish(hdrop) };
            HOST.with(|cell| {
                if let Some(h) = cell.borrow_mut().as_mut() {
                    h.bar.pulse_flare();
                }
            });
            render_bar();
            LRESULT(0)
        }
        WM_APP_QUIT => {
            HOST.with(|cell| {
                if let Some(h) = cell.borrow().as_ref() {
                    detach_all_glass(h);
                }
            });
            restore_taskbar_safe();
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_TIMER => {
            let mut need_bar = false;
            let mut need_panel_redraw = false;
            let mut fs_change: Option<(HWND, bool)> = None;
            let mut bt_vis_change: Option<(HWND, bool)> = None;
            let mut close_for_fs = false;
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    let now = std::time::Instant::now();
                    let dt = now
                        .duration_since(h.last_frame)
                        .as_secs_f32()
                        .clamp(0.001, 0.05);
                    h.last_frame = now;

                    // Auto-hide over fullscreen & borderless-fullscreen games/videos (check 4x/sec)
                    h.fullscreen_accum += dt;
                    if h.fullscreen_accum >= 0.25 {
                        h.fullscreen_accum = 0.0;
                        let is_fs = win32::taskbar::is_fullscreen_foreground(h.screen_w, h.screen_h);
                        if is_fs != h.fullscreen_hidden {
                            h.fullscreen_hidden = is_fs;
                            fs_change = Some((h.bar_hwnd, is_fs));
                            if is_fs && h.panel.kind != PanelKind::None {
                                close_for_fs = true;
                            }
                        }
                    }

                    // While gaming fullscreen, skip ALL rendering so games get 100% of CPU/GPU
                    if h.fullscreen_hidden {
                        return;
                    }

                    h.bar.dt = dt;
                    h.bar.anim_t += dt;

                    let timer_active = h.state.data.lock().unwrap().timer.as_ref().map(|t| t.running).unwrap_or(false);
                    if timer_active {
                        h.timer_accum += dt;
                        if h.timer_accum >= 1.0 {
                            h.timer_accum -= 1.0;
                            let mut d = h.state.data.lock().unwrap();
                            if let Some(ref mut tm) = d.timer {
                                if tm.remaining_secs <= 1 {
                                    d.timer = None;
                                } else {
                                    tm.remaining_secs -= 1;
                                }
                            }
                            need_panel_redraw = h.panel.kind == PanelKind::Home;
                        }
                    } else {
                        h.timer_accum = 0.0;
                    }

                    // Seamless Dynamic Island open/close morph
                    if h.panel.step_anim(h.panel_hwnd, dt) {
                        h.panel.kind = PanelKind::None;
                        h.bar.center_panel_open = h.bt_popup.visible;
                        h.bar.pulse_flare();
                        let _ = h.panel.surface.resize(1, 1);
                        h.panel.surface.clear_bitmap_cache();
                        unsafe { let _ = ShowWindow(h.panel_hwnd, SW_HIDE); }
                        need_bar = true;
                    }

                    // Live tick Stopwatch / Pomodoro / Colour Picker
                    if h.state.data.lock().unwrap().widgets_ui.tick(dt, &h.panel.kind) {
                        need_panel_redraw = true;
                    }

                    // Oriel-style hover-to-open Home panel (rest on center pill ~380ms)
                    let on_home = h.bar.mouse_in_bar && h.bar.hover_id.as_deref() == Some("p:home");
                    if !on_home {
                        h.home_hover_secs = 0.0;
                        h.home_hover_fired = false;
                    } else if h.panel.kind == PanelKind::None && !h.home_hover_fired {
                        h.home_hover_secs += dt;
                        if h.home_hover_secs >= 0.38 {
                            h.home_hover_fired = true;
                            let cx = h.screen_w / 2;
                            h.panel.open(PanelKind::Home, cx, &h.state);
                            h.panel.render(h.panel_hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                            bt_vis_change = Some((h.panel_hwnd, true));
                        }
                    }

                    // AirPods / Soundcore R60i NC floating connection popup card
                    let pending_bt = h.state.data.lock().unwrap().pending_bt_popup.take();
                    if let Some(dev) = pending_bt {
                        h.bt_popup.show(dev);
                        h.bar.center_panel_open = true;
                        h.bar.pulse_flare();
                        need_bar = true;
                        bt_vis_change = Some((h.bt_hwnd, true));
                    }
                    if h.bt_popup.visible {
                        let still_vis = h.bt_popup.step_and_render(
                            h.bt_hwnd,
                            &mut h.gfx,
                            &h.state,
                            h.screen_w,
                            h.screen_h,
                            dt,
                        );
                        if !still_vis {
                            h.bar.center_panel_open = matches!(
                                h.panel.kind,
                                PanelKind::Search | PanelKind::Home | PanelKind::Alerts | PanelKind::Calendar
                            );
                            h.bar.pulse_flare();
                            need_bar = true;
                            bt_vis_change = Some((h.bt_hwnd, false));
                        }
                    }

                    // Refresh open live panels gently (1s) instead of every frame
                    if h.panel.kind != PanelKind::None {
                        h.panel_refresh_accum += dt;
                        if h.panel_refresh_accum >= 1.0 {
                            h.panel_refresh_accum = 0.0;
                            need_panel_redraw = true;
                        }
                    } else {
                        h.panel_refresh_accum = 0.0;
                    }

                    // Periodic working-set trim (every 30s) to stay well under 50 MB RAM
                    h.trim_accum += dt;
                    if h.trim_accum >= 30.0 {
                        h.trim_accum = 0.0;
                        trim_working_set();
                    }
                    need_bar = true;
                }
            });
            if close_for_fs {
                force_close_panel();
            }
            if let Some((hwnd, hide)) = fs_change {
                let _ = ShowWindow(hwnd, if hide { SW_HIDE } else { SW_SHOWNA });
                HOST.with(|cell| {
                    if let Some(h) = cell.borrow_mut().as_mut() {
                        h.last_bar_pills.clear();
                        let (bx, by) = bar_position_xy(&h.state, h.screen_h);
                        sync_bar_glass_islands(h, bx, by);
                    }
                });
            }
            if let Some((hwnd, show)) = bt_vis_change {
                let _ = ShowWindow(hwnd, if show { SW_SHOWNA } else { SW_HIDE });
            }
            if need_bar {
                render_bar();
            }
            if need_panel_redraw {
                render_panel();
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    h.bar.mouse_x = x;
                    h.bar.mouse_in_bar = true;
                    h.bar.hover_id = h.bar.hit_test(x, y);
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE_MSG => {
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    h.bar.mouse_in_bar = false;
                    h.bar.hover_id = None;
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let action = HOST.with(|cell| {
                cell.borrow().as_ref().and_then(|h| {
                    let id = h.bar.hit_test(x, y)?;
                    let r = h.bar.hit_rect(&id)?;
                    Some((id, (r.x + r.w / 2.0).round() as i32, h.state.clone()))
                })
            });
            if let Some((id, cx, state)) = action {
                if id == "p:about" {
                    HOST.with(|cell| {
                        let Ok(mut guard) = cell.try_borrow_mut() else { return };
                        if let Some(h) = guard.as_mut() {
                            h.panel.settings_tab = 3;
                        }
                    });
                    open_panel_kind(PanelKind::Settings, cx);
                } else if !handle_direct_bar_action(&state, &id) {
                    if let Some(pk) = id_to_panel(&id) {
                        open_panel_kind(pk, cx);
                    }
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            restore_taskbar_safe();
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn panel_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_APP_REDRAW => {
            render_panel();
            LRESULT(0)
        }
        WM_ACTIVATE => {
            // Close panel when user clicks away
            if (wparam.0 & 0xFFFF) == 0 {
                close_panel();
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            HOST.with(|cell| {
                if let Some(h) = cell.borrow_mut().as_mut() {
                    if h.panel.dragging_vol || h.panel.dragging_bri {
                        h.panel.on_drag(x, &h.state);
                    } else {
                        let hit = h.panel.hit_test(x, y);
                        if hit != h.panel.hover_id {
                            h.panel.hover_id = hit;
                            h.panel.render(h.panel_hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut should_close = false;
            HOST.with(|cell| {
                if let Some(h) = cell.borrow_mut().as_mut() {
                    if let Some(id) = h.panel.hit_test(x, y) {
                        should_close = h.panel.handle_click(&id, x, &h.state);
                        if h.panel.dragging_vol || h.panel.dragging_bri {
                            let _ = SetCapture(hwnd);
                        }
                    }
                }
            });
            if should_close {
                close_panel();
            } else {
                render_panel();
                render_bar();
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL_MSG => {
            let delta = ((wparam.0 >> 16) as u16 as i16) as f32;
            let mut scrolled = false;
            let mut load_more_state: Option<Arc<AppState>> = None;
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    if h.panel.kind == PanelKind::Wallpaper {
                        let next = (h.panel.wp_scroll_y - delta * 0.60)
                            .clamp(0.0, h.panel.wp_max_scroll);
                        if (next - h.panel.wp_scroll_y).abs() > 0.5 {
                            h.panel.wp_scroll_y = next;
                            scrolled = true;
                        }
                        // Infinite scroll: auto-pull next live Wallhaven page near the bottom!
                        let tab = h.state.data.lock().unwrap().wallpaper_tab;
                        if tab == 0 && h.panel.wp_max_scroll > 0.0 && next >= h.panel.wp_max_scroll - 160.0 {
                            load_more_state = Some(h.state.clone());
                        }
                    } else if h.panel.kind == PanelKind::Settings && h.panel.settings_tab == 2 {
                        let mut d = h.state.data.lock().unwrap();
                        let next = (d.widgets_ui.widgets_scroll - delta * 0.55)
                            .clamp(0.0, d.widgets_ui.widgets_max_scroll);
                        if (next - d.widgets_ui.widgets_scroll).abs() > 0.5 {
                            d.widgets_ui.widgets_scroll = next;
                            scrolled = true;
                        }
                    } else if h.panel.kind == PanelKind::Alerts {
                        let next = (h.panel.alerts_scroll_y - delta * 0.55)
                            .clamp(0.0, h.panel.alerts_max_scroll);
                        if (next - h.panel.alerts_scroll_y).abs() > 0.5 {
                            h.panel.alerts_scroll_y = next;
                            scrolled = true;
                        }
                    }
                }
            });
            if let Some(st) = load_more_state {
                st.load_more_wallhaven();
            }
            if scrolled {
                render_panel();
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            HOST.with(|cell| {
                if let Some(h) = cell.borrow_mut().as_mut() {
                    if h.panel.dragging_vol || h.panel.dragging_bri {
                        h.panel.dragging_vol = false;
                        h.panel.dragging_bri = false;
                        let _ = ReleaseCapture();
                    }
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let mut should_close = false;
            HOST.with(|cell| {
                if let Some(h) = cell.borrow_mut().as_mut() {
                    if vk == VK_ESCAPE.0 {
                        should_close = true;
                    } else if h.panel.kind == PanelKind::Search {
                        if vk == VK_BACK.0 {
                            h.panel.search_query.pop();
                            h.panel.search_selected = 0;
                        } else if vk == VK_DOWN.0 {
                            h.panel.search_selected = h.panel.search_selected.saturating_add(1).min(7);
                        } else if vk == VK_UP.0 {
                            h.panel.search_selected = h.panel.search_selected.saturating_sub(1);
                        } else if vk == VK_RETURN.0 {
                            let apps = h.state.data.lock().unwrap().installed_apps.clone();
                            let results = search::engine::run_search(&h.panel.search_query, &apps);
                            if let Some(res) = results.get(h.panel.search_selected).or_else(|| results.first()) {
                                h.panel.execute_search_payload(&res.payload, &h.state);
                                should_close = true;
                            }
                        }
                    } else {
                        let mut d = h.state.data.lock().unwrap();
                        match h.panel.kind {
                            PanelKind::Countdown => {
                                if vk == VK_BACK.0 { d.widgets_ui.cd_input.pop(); }
                                else if vk == VK_RETURN.0 {
                                    if let Some(entry) = widgets_ui::parse_countdown_input(&d.widgets_ui.cd_input) {
                                        d.widgets_ui.countdowns.insert(0, entry);
                                        widgets_ui::save_countdowns(&d.widgets_ui.countdowns);
                                        d.widgets_ui.cd_input.clear();
                                    }
                                }
                            }
                            PanelKind::Todos => {
                                if vk == VK_BACK.0 { d.widgets_ui.todo_input.pop(); }
                                else if vk == VK_RETURN.0 && !d.widgets_ui.todo_input.trim().is_empty() {
                                    let txt = d.widgets_ui.todo_input.trim().to_string();
                                    let _ = h.state.db.add_todo(&txt);
                                    d.widgets_ui.todo_input.clear();
                                }
                            }
                            PanelKind::Notes => {
                                if vk == VK_BACK.0 { d.widgets_ui.note_input.pop(); }
                                else if vk == VK_RETURN.0 && !d.widgets_ui.note_input.trim().is_empty() {
                                    let txt = d.widgets_ui.note_input.trim().to_string();
                                    let _ = h.state.db.save_note(None, &txt);
                                    d.widgets_ui.note_input.clear();
                                }
                            }
                            PanelKind::Units => {
                                if vk == VK_BACK.0 { d.widgets_ui.unit_input.pop(); }
                            }
                            PanelKind::Currency => {
                                if vk == VK_BACK.0 { d.widgets_ui.cur_amount.pop(); }
                            }
                            PanelKind::Calendar => {
                                if vk == VK_BACK.0 { h.panel.cal_input.pop(); }
                                else if vk == VK_RETURN.0 && !h.panel.cal_input.trim().is_empty() {
                                    if let Some(ev) = panel::parse_nl_event(&h.panel.cal_input) {
                                        let _ = h.state.db.add_event(ev);
                                        h.panel.cal_input.clear();
                                    }
                                }
                            }
                            PanelKind::Github => {
                                if vk == VK_BACK.0 { d.extra.github_input.pop(); }
                                else if vk == VK_RETURN.0 {
                                    let u = d.extra.github_input.clone();
                                    drop(d);
                                    h.state.refresh_github(u);
                                    return;
                                }
                            }
                            PanelKind::Connectors => {
                                if vk == VK_BACK.0 { d.extra.connector_key_input.pop(); }
                                else if vk == VK_RETURN.0 && !d.extra.connector_key_input.trim().is_empty() {
                                    let prov = widgets_extra::CONNECTORS[d.extra.connector_idx].0.to_string();
                                    let k = d.extra.connector_key_input.trim().to_string();
                                    d.config.api_keys.insert(prov.clone(), k);
                                    d.extra.connector_key_input.clear();
                                    drop(d);
                                    h.state.save_config();
                                    h.state.refresh_connector(prov);
                                    return;
                                }
                            }
                            PanelKind::ColorPicker => {
                                if vk == VK_RETURN.0 {
                                    let (r, g, b) = d.widgets_ui.picker_rgb;
                                    d.widgets_ui.picker_live = false;
                                    d.widgets_ui.picker_history.push((r, g, b));
                                    if let Ok(mut cb) = arboard::Clipboard::new() {
                                        let _ = cb.set_text(format!("#{r:02X}{g:02X}{b:02X}"));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            });
            if should_close {
                close_panel();
            } else {
                render_panel();
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let ch = char::from_u32(wparam.0 as u32);
            HOST.with(|cell| {
                if let Some(h) = cell.borrow_mut().as_mut() {
                    if let Some(c) = ch {
                        if !c.is_control() {
                            match h.panel.kind {
                                PanelKind::Search => {
                                    h.panel.search_query.push(c);
                                    h.panel.search_selected = 0;
                                }
                                PanelKind::Countdown => {
                                    h.state.data.lock().unwrap().widgets_ui.cd_input.push(c);
                                }
                                PanelKind::Todos => {
                                    h.state.data.lock().unwrap().widgets_ui.todo_input.push(c);
                                }
                                PanelKind::Notes => {
                                    h.state.data.lock().unwrap().widgets_ui.note_input.push(c);
                                }
                                PanelKind::Units if c.is_ascii_digit() || c == '.' || c == '-' => {
                                    h.state.data.lock().unwrap().widgets_ui.unit_input.push(c);
                                }
                                PanelKind::Currency if c.is_ascii_digit() || c == '.' => {
                                    h.state.data.lock().unwrap().widgets_ui.cur_amount.push(c);
                                }
                                PanelKind::Calendar => {
                                    h.panel.cal_input.push(c);
                                }
                                PanelKind::Github => {
                                    h.state.data.lock().unwrap().extra.github_input.push(c);
                                }
                                PanelKind::Connectors => {
                                    h.state.data.lock().unwrap().extra.connector_key_input.push(c);
                                }
                                _ => {}
                            }
                        }
                    }
                }
            });
            render_panel();
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn bt_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    h.bt_popup.dismiss();
                }
            });
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn switcher_wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) == 0 {
                let mut hide = false;
                HOST.with(|cell| {
                    let Ok(mut guard) = cell.try_borrow_mut() else { return };
                    if let Some(h) = guard.as_mut() {
                        if h.switcher.visible {
                            h.switcher.visible = false;
                            hide = true;
                        }
                    }
                });
                if hide {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as f32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
            let mut hide = false;
            let mut redraw = false;
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    if h.switcher.on_click(x, y) {
                        hide = true;
                    } else if h.switcher.visible {
                        h.switcher.render(hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                        redraw = true;
                    }
                }
            });
            let _ = redraw;
            if hide {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            let ch = char::from_u32(wparam.0 as u32);
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    if let Some(c) = ch {
                        if !c.is_control() {
                            h.switcher.filter.push(c);
                            h.switcher.selected = 0;
                            h.switcher.render(hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let mut hide = false;
            HOST.with(|cell| {
                let Ok(mut guard) = cell.try_borrow_mut() else { return };
                if let Some(h) = guard.as_mut() {
                    if vk == VK_ESCAPE.0 {
                        h.switcher.visible = false;
                        hide = true;
                    } else if vk == VK_RETURN.0 {
                        h.switcher.confirm();
                        hide = true;
                    } else if vk == VK_TAB_KEY {
                        let list_len = h.switcher.filtered().len();
                        if list_len > 0 {
                            h.switcher.selected = (h.switcher.selected + 1) % list_len;
                            h.switcher.render(hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                        }
                    } else if vk == VK_BACK.0 {
                        h.switcher.filter.pop();
                        h.switcher.selected = 0;
                        h.switcher.render(hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                    } else if vk == VK_DELETE_KEY {
                        h.switcher.close_selected();
                        if !h.switcher.visible {
                            hide = true;
                        } else {
                            h.switcher.render(hwnd, &mut h.gfx, &h.state, h.screen_w, h.screen_h);
                        }
                    } else if (b'1' as u16..=b'9' as u16).contains(&vk) {
                        let idx = (vk - b'1' as u16) as usize;
                        if idx < h.switcher.filtered().len() {
                            h.switcher.selected = idx;
                            h.switcher.confirm();
                            hide = true;
                        }
                    }
                }
            });
            if hide {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
