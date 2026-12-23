pub mod bluetooth;
pub mod calendar;
pub mod config;
pub mod db;
pub mod explorer;
pub mod media;
pub mod models;
pub mod notify;
pub mod search;
pub mod system;
pub mod theme;
pub mod weather;
pub mod widgets;
pub mod win32;

use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State,
};

use config::{load_config, save_config, AppConfig};
use db::Database;
use models::*;
use search::engine::index_installed_apps;
use system::telemetry::TelemetryService;

pub struct AppState {
    pub config: Mutex<AppConfig>,
    pub db: Arc<Database>,
    pub telemetry: Arc<TelemetryService>,
    pub apps_cache: Mutex<Vec<InstalledApp>>,
    pub theme_cache: Mutex<ThemePalette>,
    pub last_wallpaper: Mutex<Option<String>>,
    pub bar_hwnd: Mutex<Option<isize>>,
}

fn bar_height_px() -> i32 {
    50
}

fn position_bar_window(app: &AppHandle, position: &str) {
    let Some(bar) = app.get_webview_window("bar") else {
        return;
    };
    let (sw, sh) = win32::taskbar::primary_screen_size();
    let bh = bar_height_px();
    let y = if position == "bottom" { sh - bh } else { 0 };
    let _ = bar.set_size(PhysicalSize::new(sw as u32, bh as u32));
    let _ = bar.set_position(PhysicalPosition::new(0, y));
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<AppConfig, String> {
    let prev_pos = state.config.lock().unwrap().bar_position.clone();
    let prev_hide = state.config.lock().unwrap().hide_windows_taskbar;
    let prev_autostart = state.config.lock().unwrap().auto_start;

    save_config(&config)?;
    win32::hotkeys::set_flags(config.intercept_win_key, config.intercept_alt_tab);

    if config.hide_windows_taskbar != prev_hide {
        if config.hide_windows_taskbar {
            win32::taskbar::hide_windows_taskbar();
            win32::taskbar::reclaim_work_area(&config.bar_position, bar_height_px());
        } else {
            win32::taskbar::restore_windows_taskbar();
        }
    }
    if config.bar_position != prev_pos {
        position_bar_window(&app, &config.bar_position);
        if let Some(hwnd) = *state.bar_hwnd.lock().unwrap() {
            win32::taskbar::unregister_appbar(hwnd);
            win32::taskbar::register_appbar(hwnd, &config.bar_position, bar_height_px());
            win32::taskbar::force_bar_bounds(hwnd, &config.bar_position, bar_height_px());
        }
        if config.hide_windows_taskbar {
            win32::taskbar::reclaim_work_area(&config.bar_position, bar_height_px());
        }
    }
    if config.auto_start != prev_autostart {
        let _ = win32::tray::set_autostart(config.auto_start);
    }

    *state.config.lock().unwrap() = config.clone();
    let _ = app.emit("config:updated", &config);
    Ok(config)
}

#[tauri::command]
fn get_theme(state: State<'_, AppState>) -> ThemePalette {
    state.theme_cache.lock().unwrap().clone()
}

#[tauri::command]
fn get_telemetry(state: State<'_, AppState>) -> TelemetrySnapshot {
    state.telemetry.snapshot()
}

#[tauri::command]
fn get_controls() -> SystemControlsState {
    system::controls::controls_state()
}

#[tauri::command]
fn set_volume(percent: u8) -> Result<(), String> {
    system::controls::set_volume(percent)
}

#[tauri::command]
fn set_mute(muted: bool) -> Result<(), String> {
    system::controls::set_mute(muted)
}

#[tauri::command]
fn toggle_mic_mute() -> Result<bool, String> {
    system::controls::toggle_mic_mute()
}

#[tauri::command]
fn set_brightness(percent: u8) -> Result<(), String> {
    system::controls::set_brightness(percent)
}

#[tauri::command]
fn set_dark_mode(dark: bool) -> Result<(), String> {
    system::controls::set_dark_mode(dark)
}

#[tauri::command]
fn set_keep_awake(enabled: bool) {
    system::controls::set_keep_awake(enabled);
}

#[tauri::command]
fn set_dnd(enabled: bool) {
    system::controls::set_dnd(enabled);
}

#[tauri::command]
async fn toggle_wifi() -> Result<bool, String> {
    tokio::task::spawn_blocking(|| system::controls::toggle_radio("wifi"))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn toggle_bluetooth() -> Result<bool, String> {
    tokio::task::spawn_blocking(|| system::controls::toggle_radio("bluetooth"))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn toggle_night_light() -> Result<bool, String> {
    system::controls::toggle_night_light()
}

#[tauri::command]
fn list_audio_outputs() -> Vec<models::AudioOutputDevice> {
    system::controls::list_audio_outputs()
}

#[tauri::command]
fn set_audio_output(device_id: String) -> Result<(), String> {
    system::controls::set_audio_output(&device_id)
}

#[tauri::command]
fn run_power_action(action: String) -> Result<(), String> {
    win32::tray::power_action(&action)
}

#[tauri::command]
fn launch_target(target: String) -> Result<(), String> {
    win32::tray::launch_target(&target)
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_media(state: State<'_, AppState>) -> Result<MediaState, String> {
    let lyrics_enabled = state.config.lock().unwrap().lyrics_enabled;
    let mut m = tokio::task::spawn_blocking(media::smtc::get_media_state)
        .await
        .map_err(|e| e.to_string())?;
    if m.active && lyrics_enabled {
        let lines = media::lyrics::fetch_synced_lyrics(&m.title, &m.artist).await;
        m.lyric_line = media::lyrics::current_line(&lines, m.position_secs);
        m.lyrics = lines;
    }
    Ok(m)
}

#[tauri::command]
fn media_action(action: String) -> Result<(), String> {
    media::smtc::media_control(&action)
}

#[tauri::command]
fn media_seek(seconds: f64) -> Result<(), String> {
    media::smtc::media_seek(seconds)
}

#[tauri::command]
fn get_app_icon(target: String) -> Option<String> {
    win32::icons::extract_app_icon_png(&target)
}

#[tauri::command]
fn list_taskbar_pinned() -> Vec<InstalledApp> {
    win32::icons::list_windows_taskbar_pinned()
}

#[tauri::command]
fn list_windows(include_previews: bool) -> Vec<WindowInfo> {
    let mut wins = win32::windows::list_windows(include_previews);
    for w in &mut wins {
        // Resolve ApplicationFrameHost ("Settings", etc.) by title for clean real icons!
        let exe_key = if w.exe_path.to_lowercase().contains("applicationframehost") && !w.title.is_empty() {
            w.title.as_str()
        } else {
            w.exe_path.as_str()
        };
        if !exe_key.is_empty() {
            w.icon_data_url = win32::icons::extract_app_icon_png(exe_key);
        }
    }
    wins
}

#[tauri::command]
fn activate_window(app: AppHandle, hwnd: u64) -> Result<(), String> {
    if let Some(sw) = app.get_webview_window("switcher") {
        let _ = sw.hide();
    }
    win32::windows::activate_window(hwnd)
}

#[tauri::command]
fn close_window(hwnd: u64) -> Result<(), String> {
    win32::windows::close_window(hwnd)
}

#[tauri::command]
fn list_apps(state: State<'_, AppState>) -> Vec<InstalledApp> {
    state.apps_cache.lock().unwrap().clone()
}

#[tauri::command]
fn search(state: State<'_, AppState>, query: String) -> Vec<SearchResult> {
    let apps = state.apps_cache.lock().unwrap().clone();
    search::engine::run_search(&query, &apps)
}

#[tauri::command]
fn list_events(state: State<'_, AppState>) -> Result<Vec<CalendarEvent>, String> {
    state.db.list_events()
}

#[tauri::command]
fn add_natural_event(
    state: State<'_, AppState>,
    input: String,
    default_date: Option<String>,
) -> Result<CalendarEvent, String> {
    let ev = calendar::service::parse_natural_event(&input, default_date.as_deref())
        .ok_or_else(|| "Could not understand that event — try 'Dentist Friday 3pm'".to_string())?;
    state.db.add_event(ev)
}

#[tauri::command]
fn delete_event(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.delete_event(&id)
}

#[tauri::command]
async fn sync_calendar_feeds(state: State<'_, AppState>) -> Result<Vec<CalendarEvent>, String> {
    let feeds = state.config.lock().unwrap().calendar_feeds.clone();
    let mut added = Vec::new();
    for f in feeds.into_iter().filter(|f| f.enabled && !f.url.trim().is_empty()) {
        let events = calendar::service::fetch_ics_feed(&f.url, &f.color).await;
        for ev in events {
            let _ = state.db.add_event(ev.clone());
            added.push(ev);
        }
    }
    Ok(added)
}

#[tauri::command]
fn list_todos(state: State<'_, AppState>) -> Result<Vec<TodoItem>, String> {
    state.db.list_todos()
}

#[tauri::command]
fn add_todo(state: State<'_, AppState>, text: String) -> Result<TodoItem, String> {
    state.db.add_todo(&text)
}

#[tauri::command]
fn toggle_todo(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.toggle_todo(&id)
}

#[tauri::command]
fn delete_todo(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.delete_todo(&id)
}

#[tauri::command]
fn list_stash(state: State<'_, AppState>) -> Result<Vec<StashItem>, String> {
    state.db.list_stash()
}

#[tauri::command]
fn add_stash_path(state: State<'_, AppState>, path: String) -> Result<StashItem, String> {
    state.db.add_stash_path(&path)
}

#[tauri::command]
fn remove_stash(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.remove_stash(&id)
}

#[tauri::command]
fn clear_stash(state: State<'_, AppState>) -> Result<(), String> {
    state.db.clear_stash()
}

#[tauri::command]
fn list_notes(state: State<'_, AppState>) -> Result<Vec<NoteItem>, String> {
    state.db.list_notes()
}

#[tauri::command]
fn save_note(state: State<'_, AppState>, id: Option<String>, text: String) -> Result<NoteItem, String> {
    state.db.save_note(id, &text)
}

#[tauri::command]
fn delete_note(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.delete_note(&id)
}

#[tauri::command]
fn clear_notifications(state: State<'_, AppState>) -> Result<(), String> {
    state.db.clear_notifications()
}

#[tauri::command]
fn list_notifications(state: State<'_, AppState>) -> Result<Vec<NotificationItem>, String> {
    state.db.list_notifications()
}

#[tauri::command]
async fn get_weather(city: String) -> Result<WeatherData, String> {
    weather::open_meteo::fetch_weather(&city).await
}

#[tauri::command]
fn get_bluetooth_devices() -> Vec<BluetoothDevice> {
    bluetooth::devices::list_bluetooth_devices()
}

#[tauri::command]
async fn list_wallpaper_history(state: State<'_, AppState>) -> Result<Vec<WallpaperEntry>, String> {
    let mut paths = state.config.lock().unwrap().wallpaper_history.clone();
    // Seed current desktop wallpaper & any already-downloaded wallpapers so nothing is missed
    tokio::task::spawn_blocking(move || {
        use base64::{engine::general_purpose::STANDARD as B64, Engine};
        use image::GenericImageView;
        if let Some(cur) = theme::palette::get_active_wallpaper_path() {
            if !paths.contains(&cur) {
                paths.insert(0, cur);
            }
        }
        let wp_dir = config::app_data_dir().join("wallpapers");
        if let Ok(entries) = std::fs::read_dir(wp_dir) {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_file() {
                    let s = p.to_string_lossy().to_string();
                    if !paths.contains(&s) {
                        paths.push(s);
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (idx, p) in paths.into_iter().take(48).enumerate() {
            let path = std::path::Path::new(&p);
            if !path.exists() {
                continue;
            }
            let Ok(img) = image::open(path) else {
                continue;
            };
            let (w, h) = img.dimensions();
            let thumb = img
                .resize_to_fill(280, 160, image::imageops::FilterType::Triangle)
                .to_rgb8();
            let mut jpg = std::io::Cursor::new(Vec::new());
            if thumb.write_to(&mut jpg, image::ImageFormat::Jpeg).is_err() {
                continue;
            }
            let title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Wallpaper")
                .to_string();
            out.push(WallpaperEntry {
                id: format!("hist-{idx}"),
                title,
                artist: "Previously used".into(),
                category: "History".into(),
                kind: "local".into(),
                resolution: format!("{w}x{h}"),
                thumb_url: format!("data:image/jpeg;base64,{}", B64.encode(jpg.into_inner())),
                full_url: p,
            });
        }
        out
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_fine_art(query: String, page: Option<u32>) -> Result<Vec<WallpaperEntry>, String> {
    widgets::service::search_art_institute(&query, page.unwrap_or(1)).await
}

#[tauri::command]
async fn search_wallpapers(
    query: String,
    category: String,
    sorting: String,
    page: Option<u32>,
) -> Result<Vec<WallpaperEntry>, String> {
    widgets::service::search_wallhaven(&query, &category, &sorting, page.unwrap_or(1)).await
}

#[tauri::command]
async fn apply_wallpaper(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    url: String,
) -> Result<ThemePalette, String> {
    let prev = theme::palette::get_active_wallpaper_path();
    let dest = if std::path::Path::new(&url).exists() {
        std::path::PathBuf::from(&url)
    } else {
        widgets::service::download_wallpaper(&id, &url).await?
    };
    let dest_str = dest.to_string_lossy().to_string();
    theme::palette::set_windows_wallpaper(&dest_str)?;

    let palette = theme::palette::extract_palette_from_path(&dest_str);
    {
        let mut cfg = state.config.lock().unwrap();
        if let Some(p) = prev {
            if p != dest_str {
                cfg.previous_wallpaper = Some(p.clone());
                cfg.wallpaper_history.retain(|x| x != &p);
                cfg.wallpaper_history.push(p);
            }
        }
        cfg.wallpaper_history.retain(|x| x != &dest_str);
        cfg.wallpaper_history.insert(0, dest_str.clone());
        cfg.wallpaper_history.truncate(60);
        let _ = save_config(&cfg);
    }
    *state.last_wallpaper.lock().unwrap() = Some(dest_str);
    *state.theme_cache.lock().unwrap() = palette.clone();
    let _ = app.emit("theme:updated", &palette);
    Ok(palette)
}

#[tauri::command]
fn restore_previous_wallpaper(app: AppHandle, state: State<'_, AppState>) -> Result<ThemePalette, String> {
    let prev = state
        .config
        .lock()
        .unwrap()
        .previous_wallpaper
        .clone()
        .ok_or_else(|| "No previous wallpaper recorded".to_string())?;
    theme::palette::set_windows_wallpaper(&prev)?;
    let palette = theme::palette::extract_palette_from_path(&prev);
    *state.last_wallpaper.lock().unwrap() = Some(prev);
    *state.theme_cache.lock().unwrap() = palette.clone();
    let _ = app.emit("theme:updated", &palette);
    Ok(palette)
}

#[tauri::command]
async fn get_headlines(source: String, custom_url: String) -> Vec<HeadlineItem> {
    widgets::service::fetch_headlines(&source, &custom_url).await
}

#[tauri::command]
async fn get_github_summary(state: State<'_, AppState>) -> Result<GithubSummary, String> {
    let (user, tok) = {
        let cfg = state.config.lock().unwrap();
        (cfg.github_username.clone(), cfg.api_keys.get("github").cloned())
    };
    Ok(widgets::service::fetch_github_summary(&user, tok.as_deref()).await)
}

#[tauri::command]
async fn get_ai_usage(state: State<'_, AppState>) -> Result<models::AiUsageSnapshot, String> {
    let api_keys = state.config.lock().unwrap().api_keys.clone();
    Ok(widgets::ai_usage::fetch_ai_usage(&api_keys).await)
}

#[tauri::command]
async fn get_crypto_quotes() -> Vec<MarketQuote> {
    widgets::service::fetch_crypto_quotes().await
}

#[tauri::command]
fn open_panel(
    app: AppHandle,
    state: State<'_, AppState>,
    panel: String,
    widget_id: Option<String>,
    anchor_x: Option<f64>,
    anchor_width: Option<f64>,
) {
    let Some(win) = app.get_webview_window("panel") else {
        return;
    };
    let (sw, sh) = win32::taskbar::primary_screen_size();
    let bar_pos = state.config.lock().unwrap().bar_position.clone();
    let (pw, ph): (i32, i32) = match panel.as_str() {
        "wallpaper" => (600, 470),
        "search" | "all_apps" => (560, 460),
        "settings" => (680, 560),
        "calendar" => (390, 540),
        "alerts" => (380, 480),
        "quick_settings" => {
            let cfg = state.config.lock().unwrap().clone();
            let (bat, _, _, _) = system::telemetry::read_battery();
            let show_tiles = cfg.qc_show_wifi || cfg.qc_show_bluetooth;
            let show_brightness = cfg.qc_brightness_mode == "show"
                || (cfg.qc_brightness_mode == "auto" && system::controls::is_brightness_supported());
            let show_battery = cfg.qc_battery_mode == "show"
                || (cfg.qc_battery_mode == "auto" && bat.is_some());
            let action_rows = if cfg.qc_actions.is_empty() {
                0
            } else {
                (cfg.qc_actions.len() as i32 + 4) / 5
            };
            let mut h = 92; // header + vertical padding
            if show_tiles {
                h += 118;
            }
            if show_brightness {
                h += 44;
            }
            if cfg.qc_show_volume {
                h += 44;
            }
            if show_battery {
                h += 70;
            }
            if action_rows > 0 {
                h += action_rows * 72;
            }
            (370, h.clamp(160, 620))
        },
        "home" => (410, 665),
        _ => (380, 420),
    };
    let center_x = anchor_x
        .map(|ax| ax + anchor_width.unwrap_or(0.0) / 2.0)
        .unwrap_or(sw as f64 / 2.0);
    let x = ((center_x - pw as f64 / 2.0).round() as i32)
        .clamp(12, (sw - pw - 12).max(12));
    let y = if bar_pos == "bottom" {
        sh - bar_height_px() - ph - 8
    } else {
        bar_height_px() + 8
    };

    let _ = win.set_size(PhysicalSize::new(pw as u32, ph as u32));
    let _ = win.set_position(PhysicalPosition::new(x, y));
    let _ = win.show();
    #[cfg(windows)]
    if let Ok(hwnd) = win.hwnd() {
        unsafe {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
            use windows::Win32::UI::WindowsAndMessaging::{
                BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId,
                SetForegroundWindow,
            };
            let target = HWND(hwnd.0 as *mut _);
            let fg = GetForegroundWindow();
            let cur_tid = GetCurrentThreadId();
            let fg_tid = GetWindowThreadProcessId(fg, None);
            if fg_tid != 0 && fg_tid != cur_tid {
                let _ = AttachThreadInput(cur_tid, fg_tid, true);
                let _ = BringWindowToTop(target);
                let _ = SetForegroundWindow(target);
                let _ = AttachThreadInput(cur_tid, fg_tid, false);
            } else {
                let _ = BringWindowToTop(target);
                let _ = SetForegroundWindow(target);
            }
        }
    }
    let _ = win.set_focus();
    let _ = app.emit(
        "panel:open",
        PanelOpenPayload {
            panel,
            widget_id,
            anchor_x,
            anchor_width,
        },
    );
}

#[tauri::command]
fn close_panel(app: AppHandle) {
    // Emit panel:closing so the UI plays its reverse melt-back animation before hiding.
    let _ = app.emit("panel:closing", ());
}

#[tauri::command]
fn hide_panel_now(app: AppHandle) {
    if let Some(win) = app.get_webview_window("panel") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn snap_window(zone: String) -> Result<(), String> {
    win32::windows::snap_last_window(&zone)
}

#[tauri::command]
async fn fetch_connector_data(
    state: State<'_, AppState>,
    provider: String,
) -> Result<widgets::connectors::ConnectorData, String> {
    let key = state
        .config
        .lock()
        .unwrap()
        .api_keys
        .get(&provider)
        .cloned()
        .unwrap_or_default();
    Ok(widgets::connectors::fetch_connector_data(&provider, &key).await)
}

#[tauri::command]
fn set_bar_click_through(_app: AppHandle, _ignore: bool) {
    // Bar reserves its own edge strip via SHAppBarMessage; keeping cursor events enabled
    // ensures hover, drag-drop stash, and pill clicks remain responsive on Windows WebView2.
}

#[tauri::command]
fn toggle_switcher(app: AppHandle, show: bool) {
    let Some(win) = app.get_webview_window("switcher") else {
        return;
    };
    if show {
        let (sw, sh) = win32::taskbar::primary_screen_size();
        let w = (sw - 120).clamp(560, 1180);
        let h = 320;
        let _ = win.set_size(PhysicalSize::new(w as u32, h as u32));
        let _ = win.set_position(PhysicalPosition::new((sw - w) / 2, (sh - h) / 2));
        let _ = win.show();
        let _ = win.set_focus();
        let _ = app.emit("switcher:refresh", ());
    } else {
        let _ = win.hide();
    }
}

#[tauri::command]
fn trigger_timer(app: AppHandle, seconds: u64, label: Option<String>) {
    let _ = app.emit(
        "pill:timer",
        serde_json::json!({ "seconds": seconds, "label": label.unwrap_or_else(|| "Timer".into()) }),
    );
}

#[tauri::command]
async fn test_connector(
    provider: String,
    api_key: String,
) -> Result<widgets::connectors::ConnectorTestResult, String> {
    Ok(widgets::connectors::test_connector(&provider, &api_key).await)
}

#[tauri::command]
fn open_explorer(app: AppHandle, path: Option<String>) {
    if let Some(win) = app.get_webview_window("explorer") {
        let _ = win.show();
        let _ = win.set_focus();
        if let Some(p) = path {
            let _ = app.emit("explorer:navigate", p);
        }
    }
}

#[tauri::command]
fn close_explorer(app: AppHandle) {
    if let Some(win) = app.get_webview_window("explorer") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn explorer_home_info() -> explorer::service::ExplorerHomeInfo {
    explorer::service::home_info()
}

#[tauri::command]
fn explorer_list_dir(path: String, show_hidden: bool) -> Result<Vec<explorer::service::ExplorerEntry>, String> {
    explorer::service::list_dir(&path, show_hidden)
}

#[tauri::command]
fn explorer_search(root: String, query: String) -> Vec<explorer::service::ExplorerEntry> {
    explorer::service::search_dir(&root, &query, 150)
}

#[tauri::command]
fn explorer_preview(path: String) -> Result<explorer::service::ExplorerPreview, String> {
    explorer::service::preview_file(&path)
}

#[tauri::command]
fn explorer_create_folder(parent: String, name: String) -> Result<String, String> {
    explorer::service::create_folder(&parent, &name)
}

#[tauri::command]
fn explorer_rename(path: String, new_name: String) -> Result<String, String> {
    explorer::service::rename_entry(&path, &new_name)
}

#[tauri::command]
fn explorer_copy_item(src: String, dest_dir: String) -> Result<String, String> {
    explorer::service::copy_entry(&src, &dest_dir)
}

#[tauri::command]
fn explorer_move_item(src: String, dest_dir: String) -> Result<String, String> {
    explorer::service::move_entry(&src, &dest_dir)
}

#[tauri::command]
fn explorer_delete_to_trash(path: String) -> Result<(), String> {
    explorer::service::delete_to_trash(&path)
}

#[tauri::command]
fn explorer_open_terminal(path: String) -> Result<(), String> {
    explorer::service::open_terminal_at(&path)
}

#[tauri::command]
fn restore_taskbar() {
    win32::taskbar::restore_windows_taskbar();
}

#[tauri::command]
fn quit_app(app: AppHandle, state: State<'_, AppState>) {
    if let Some(hwnd) = *state.bar_hwnd.lock().unwrap() {
        win32::taskbar::unregister_appbar(hwnd);
    }
    win32::taskbar::restore_windows_taskbar();
    app.exit(0);
}

fn spawn_background_loops(app: AppHandle, db: Arc<Database>, telemetry: Arc<TelemetryService>) {
    // 1. Telemetry loop (1.5s)
    let app_t = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_millis(1500));
        loop {
            tick.tick().await;
            let snap = telemetry.snapshot();
            let _ = app_t.emit("telemetry:updated", &snap);
        }
    });

    // 2. Wallpaper change watcher (4s)
    let app_w = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(4));
        loop {
            tick.tick().await;
            let current = theme::palette::get_active_wallpaper_path();
            let state = app_w.state::<AppState>();
            let changed = {
                let last = state.last_wallpaper.lock().unwrap();
                *last != current
            };
            if changed {
                if let Some(ref p) = current {
                    let pal = theme::palette::extract_palette_from_path(p);
                    *state.last_wallpaper.lock().unwrap() = Some(p.clone());
                    *state.theme_cache.lock().unwrap() = pal.clone();
                    let _ = app_w.emit("theme:updated", &pal);
                }
            }
        }
    });

    // 3. Notifications + OTP + Upcoming Meeting watcher (3s)
    let app_n = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(3));
        loop {
            tick.tick().await;
            let fresh = tauri::async_runtime::spawn_blocking(notify::listener::poll_windows_notifications)
            .await
            .unwrap_or_default();
            for item in fresh {
                let _ = db.record_notification(&item);
                let _ = app_n.emit("notification:new", &item);
            }
            if let Ok(events) = db.list_events() {
                if let Some((ev, mins)) = calendar::service::next_upcoming_meeting(&events) {
                    let _ = app_n.emit(
                        "pill:meeting",
                        serde_json::json!({ "event": ev, "minutesAway": mins }),
                    );
                }
            }
        }
    });

    // 4. SMTC Media + synced lyrics loop (2s)
    let app_m = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(2));
        loop {
            tick.tick().await;
            let lyrics_enabled = app_m
                .state::<AppState>()
                .config
                .lock()
                .unwrap()
                .lyrics_enabled;
            if let Ok(mut m) = tauri::async_runtime::spawn_blocking(media::smtc::get_media_state).await {
                if m.active && lyrics_enabled {
                    let lines = media::lyrics::fetch_synced_lyrics(&m.title, &m.artist).await;
                    m.lyric_line = media::lyrics::current_line(&lines, m.position_secs);
                    m.lyrics = lines;
                }
                let _ = app_m.emit("media:updated", &m);
            }
        }
    });
}

fn setup_tray(app: &AppHandle) -> Result<(), String> {
    let settings_item = MenuItemBuilder::with_id("settings", "Settings").build(app).map_err(|e| e.to_string())?;
    let restore_item = MenuItemBuilder::with_id("restore", "Restore Windows Taskbar").build(app).map_err(|e| e.to_string())?;
    let quit_item = MenuItemBuilder::with_id("quit", "Quit Tishrīn").build(app).map_err(|e| e.to_string())?;

    let menu = MenuBuilder::new(app)
        .item(&settings_item)
        .item(&restore_item)
        .separator()
        .item(&quit_item)
        .build()
        .map_err(|e| e.to_string())?;

    let icon = app.default_window_icon().cloned();
    let mut builder = TrayIconBuilder::new().menu(&menu).tooltip("Tishrīn (تِشْرِين)");
    if let Some(ic) = icon {
        builder = builder.icon(ic);
    }

    builder
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "settings" => {
                let state = app.state::<AppState>();
                open_panel(app.clone(), state, "settings".into(), None, None, None);
            }
            "restore" => {
                win32::taskbar::restore_windows_taskbar();
            }
            "quit" => {
                let state = app.state::<AppState>();
                if let Some(hwnd) = *state.bar_hwnd.lock().unwrap() {
                    win32::taskbar::unregister_appbar(hwnd);
                }
                win32::taskbar::restore_windows_taskbar();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let state = app.state::<AppState>();
                open_panel(app.clone(), state, "home".into(), None, None, None);
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;

    Ok(())
}

pub fn run() {
    if std::env::args().any(|a| a == "--restore-taskbar") {
        win32::taskbar::restore_windows_taskbar();
        return;
    }

    win32::taskbar::install_panic_restore_hook();

    let cfg = load_config();
    let db = Arc::new(Database::open().expect("Failed to open Tishrin database"));
    let telemetry = Arc::new(TelemetryService::new());
    let initial_wp = theme::palette::get_active_wallpaper_path();
    let initial_theme = initial_wp
        .as_deref()
        .map(theme::palette::extract_palette_from_path)
        .unwrap_or_default();
    let mut initial_apps = index_installed_apps();
    for a in initial_apps.iter_mut().take(48) {
        a.icon_data_url = win32::icons::extract_app_icon_png(&a.path);
    }

    let state = AppState {
        config: Mutex::new(cfg.clone()),
        db: db.clone(),
        telemetry: telemetry.clone(),
        apps_cache: Mutex::new(initial_apps),
        theme_cache: Mutex::new(initial_theme),
        last_wallpaper: Mutex::new(initial_wp),
        bar_hwnd: Mutex::new(None),
    };

    let app = tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_config,
            update_config,
            get_theme,
            get_telemetry,
            get_controls,
            set_volume,
            set_mute,
            toggle_mic_mute,
            set_brightness,
            set_dark_mode,
            set_keep_awake,
            set_dnd,
            toggle_wifi,
            toggle_bluetooth,
            toggle_night_light,
            list_audio_outputs,
            set_audio_output,
            run_power_action,
            launch_target,
            copy_text,
            get_media,
            media_action,
            media_seek,
            get_app_icon,
            list_taskbar_pinned,
            list_windows,
            activate_window,
            close_window,
            list_apps,
            search,
            list_events,
            add_natural_event,
            delete_event,
            sync_calendar_feeds,
            list_todos,
            add_todo,
            toggle_todo,
            delete_todo,
            list_stash,
            add_stash_path,
            remove_stash,
            clear_stash,
            list_notes,
            save_note,
            delete_note,
            list_notifications,
            clear_notifications,
            get_weather,
            get_bluetooth_devices,
            search_fine_art,
            list_wallpaper_history,
            search_wallpapers,
            apply_wallpaper,
            restore_previous_wallpaper,
            get_headlines,
            get_github_summary,
            get_ai_usage,
            get_crypto_quotes,
            open_panel,
            close_panel,
            hide_panel_now,
            snap_window,
            fetch_connector_data,
            set_bar_click_through,
            toggle_switcher,
            trigger_timer,
            test_connector,
            open_explorer,
            close_explorer,
            explorer_home_info,
            explorer_list_dir,
            explorer_search,
            explorer_preview,
            explorer_create_folder,
            explorer_rename,
            explorer_copy_item,
            explorer_move_item,
            explorer_delete_to_trash,
            explorer_open_terminal,
            restore_taskbar,
            quit_app,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            let cfg_snap = handle.state::<AppState>().config.lock().unwrap().clone();

            position_bar_window(&handle, &cfg_snap.bar_position);
            // Warm up brightness WMI support cache in background so Quick Controls opens instantaneously
            tauri::async_runtime::spawn_blocking(|| {
                let _ = system::controls::is_brightness_supported();
            });
            if cfg_snap.hide_windows_taskbar {
                win32::taskbar::hide_windows_taskbar();
                win32::taskbar::reclaim_work_area(&cfg_snap.bar_position, bar_height_px());
            }

            if let Some(bar) = handle.get_webview_window("bar") {
                #[cfg(windows)]
                if let Ok(hwnd) = bar.hwnd() {
                    let raw = hwnd.0 as isize;
                    *handle.state::<AppState>().bar_hwnd.lock().unwrap() = Some(raw);
                    win32::taskbar::register_appbar(raw, &cfg_snap.bar_position, bar_height_px());
                    // Re-assert exact top/bottom coordinates and reclaimed work area after WebView2 settles
                    let pos_clone = cfg_snap.bar_position.clone();
                    let hide_tb = cfg_snap.hide_windows_taskbar;
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(350)).await;
                        win32::taskbar::force_bar_bounds(raw, &pos_clone, bar_height_px());
                        if hide_tb {
                            win32::taskbar::reclaim_work_area(&pos_clone, bar_height_px());
                        }
                        tokio::time::sleep(Duration::from_millis(750)).await;
                        win32::taskbar::force_bar_bounds(raw, &pos_clone, bar_height_px());
                        if hide_tb {
                            win32::taskbar::reclaim_work_area(&pos_clone, bar_height_px());
                        }
                    });
                }
            }

            // Remove DWM border/corner artifacts on transparent floating overlays; keep native rounding on Explorer.
            #[cfg(windows)]
            {
                use windows::Win32::Foundation::HWND;
                use windows::Win32::Graphics::Dwm::{
                    DwmSetWindowAttribute, DWMWCP_DONOTROUND, DWMWCP_ROUND, DWMWA_BORDER_COLOR,
                    DWMWA_COLOR_NONE, DWMWA_WINDOW_CORNER_PREFERENCE,
                };
                for label in ["bar", "panel", "switcher"] {
                    if let Some(w) = handle.get_webview_window(label) {
                        if let Ok(hwnd) = w.hwnd() {
                            unsafe {
                                let h = HWND(hwnd.0 as *mut _);
                                let corner = DWMWCP_DONOTROUND.0;
                                let _ = DwmSetWindowAttribute(
                                    h,
                                    DWMWA_WINDOW_CORNER_PREFERENCE,
                                    &corner as *const _ as *const _,
                                    std::mem::size_of_val(&corner) as u32,
                                );
                                let border_none = DWMWA_COLOR_NONE;
                                let _ = DwmSetWindowAttribute(
                                    h,
                                    DWMWA_BORDER_COLOR,
                                    &border_none as *const _ as *const _,
                                    std::mem::size_of_val(&border_none) as u32,
                                );
                            }
                        }
                    }
                }
                if let Some(w) = handle.get_webview_window("explorer") {
                    if let Ok(hwnd) = w.hwnd() {
                        unsafe {
                            let pref = DWMWCP_ROUND.0;
                            let _ = DwmSetWindowAttribute(
                                HWND(hwnd.0 as *mut _),
                                DWMWA_WINDOW_CORNER_PREFERENCE,
                                &pref as *const _ as *const _,
                                std::mem::size_of_val(&pref) as u32,
                            );
                        }
                    }
                }
            }

            let _ = setup_tray(&handle);
            win32::hotkeys::start_keyboard_hook(
                handle.clone(),
                cfg_snap.intercept_win_key,
                cfg_snap.intercept_alt_tab,
            );
            spawn_background_loops(handle, db.clone(), telemetry.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building Tishrīn");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { .. } | RunEvent::Exit = event {
            if let Some(state) = app_handle.try_state::<AppState>() {
                if let Some(hwnd) = *state.bar_hwnd.lock().unwrap() {
                    win32::taskbar::unregister_appbar(hwnd);
                }
            }
            win32::taskbar::restore_windows_taskbar();
        }
    });
}
