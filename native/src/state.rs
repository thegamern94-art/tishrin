use crate::config::{load_config, save_config, AppConfig};
use crate::db::Database;
use crate::models::{
    AiUsageSnapshot, AudioOutputDevice, BluetoothDevice, InstalledApp, KeyboardLayoutInfo,
    MediaState, NotificationItem, TelemetrySnapshot, ThemePalette, WallpaperEntry, WeatherData,
    WindowInfo,
};
use crate::{
    bluetooth, media, notify, system, theme, weather, widgets,
    win32::{icons, taskbar, windows},
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use ::windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use ::windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub const WM_APP_REDRAW: u32 = 0x8000 + 101;
pub const WM_APP_OPEN_SEARCH: u32 = 0x8000 + 102;
pub const WM_APP_TOGGLE_SWITCHER: u32 = 0x8000 + 103;
pub const WM_APP_OPEN_SETTINGS: u32 = 0x8000 + 104;
pub const WM_APP_QUIT: u32 = 0x8000 + 105;
#[allow(dead_code)]
pub const WM_APP_TRAY: u32 = 0x8000 + 110;

pub const MASCOT_IDLE: &[u8] = include_bytes!("../../src/assets/mascot/idle.png");
pub const MASCOT_IDLE_LIGHT: &[u8] = include_bytes!("../../src/assets/mascot/idle-light.png");
pub const EARBUDS_SOUNDCORE: &[u8] = include_bytes!("../../src/assets/bluetooth/soundcore-r60i.png");
pub const CONTROLLER_PS5: &[u8] = include_bytes!("../../src/assets/bluetooth/dualsense-ps5.png");
pub const CONTROLLER_XBOX: &[u8] = include_bytes!("../../src/assets/bluetooth/xbox-controller.png");

#[derive(Clone, Debug)]
pub struct ActiveTimer {
    pub total_secs: u64,
    pub remaining_secs: u64,
    pub label: String,
    pub running: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PanelKind {
    None,
    Home,
    Search,
    QuickControls,
    AiUsage,
    Cpu,
    Gpu,
    Memory,
    Network,
    Temp,
    Disk,
    Settings,
    Wallpaper,
    Calendar,
    Alerts,
    AudioOutputs,
    // Interactive Everyday Widgets Pack (1:1 Oriel parity, zero 2FA)
    Stopwatch,
    Pomodoro,
    Countdown,
    Todos,
    Notes,
    RecycleBin,
    DeviceBatteries,
    Weather,
    Units,
    Currency,
    ColorPicker,
    Progress,
    // Phase 3: Live Online & Connector Widgets
    Headlines,
    Markets,
    Github,
    Connectors,
}

pub struct SharedData {
    pub config: AppConfig,
    pub theme: ThemePalette,
    pub telemetry: Option<TelemetrySnapshot>,
    pub media: Option<MediaState>,
    pub weather: Option<WeatherData>,
    pub ai_usage: Option<AiUsageSnapshot>,
    pub controls: Option<crate::models::SystemControlsState>,
    pub audio_outputs: Vec<AudioOutputDevice>,
    pub kbd_layouts: Vec<KeyboardLayoutInfo>,
    pub pinned_apps: Vec<InstalledApp>,
    pub live_windows: Vec<WindowInfo>,
    pub installed_apps: Vec<InstalledApp>,
    pub icon_cache: HashMap<String, Option<String>>,
    pub toast: Option<(NotificationItem, u64)>,
    pub timer: Option<ActiveTimer>,
    pub wallhaven_items: Vec<WallpaperEntry>,
    pub wallhaven_page: u32,
    pub wallhaven_sort: String,
    pub wallhaven_loading: bool,
    pub wallhaven_has_more: bool,
    pub history_items: Vec<WallpaperEntry>,
    pub wallpaper_tab: usize, // 0 = Wallhaven, 1 = History
    pub status_note: String,
    pub backdrop_key: String,
    pub backdrop_bytes: Option<Vec<u8>>,
    pub pending_bt_popup: Option<BluetoothDevice>,
    pub bt_devices: Vec<BluetoothDevice>,
    pub update_status: crate::updater::UpdateStatus,
    pub files_status: crate::files_mgr::FilesStatus,
    pub widgets_ui: crate::widgets_ui::WidgetsUiState,
    pub extra: crate::widgets_extra::ExtraWidgetsState,
    pub bar_hwnd: isize,
    pub panel_hwnd: isize,
    pub switcher_hwnd: isize,
}

pub struct AppState {
    pub data: Mutex<SharedData>,
    pub db: Arc<Database>,
    pub telemetry_svc: Arc<system::telemetry::TelemetryService>,
    pub rt: tokio::runtime::Handle,
}

impl AppState {
    pub fn new(rt: tokio::runtime::Handle) -> Arc<Self> {
        let cfg = load_config();
        let db = Arc::new(Database::open().expect("open tishrin.db"));
        let telemetry_svc = Arc::new(system::telemetry::TelemetryService::new());
        let wp_path = theme::palette::get_active_wallpaper_path();
        let pal = wp_path
            .as_deref()
            .map(theme::palette::extract_palette_from_path)
            .unwrap_or_default();

        let state = Arc::new(Self {
            data: Mutex::new(SharedData {
                config: cfg,
                theme: pal,
                telemetry: None,
                media: None,
                weather: None,
                ai_usage: None,
                controls: None,
                audio_outputs: Vec::new(),
                kbd_layouts: system::controls::list_keyboard_layouts(),
                pinned_apps: Vec::new(),
                live_windows: Vec::new(),
                installed_apps: Vec::new(),
                icon_cache: HashMap::new(),
                toast: None,
                timer: None,
                wallhaven_items: Vec::new(),
                wallhaven_page: 1,
                wallhaven_sort: "toplist".into(),
                wallhaven_loading: false,
                wallhaven_has_more: true,
                history_items: Vec::new(),
                wallpaper_tab: 0,
                status_note: String::new(),
                backdrop_key: String::new(),
                backdrop_bytes: None,
                pending_bt_popup: None,
                bt_devices: Vec::new(),
                update_status: crate::updater::UpdateStatus::Idle,
                files_status: if crate::files_mgr::find_tishrin_files_exe().is_some() {
                    crate::files_mgr::FilesStatus::Ready
                } else {
                    crate::files_mgr::FilesStatus::Idle
                },
                widgets_ui: crate::widgets_ui::WidgetsUiState::new(),
                extra: crate::widgets_extra::ExtraWidgetsState::default(),
                bar_hwnd: 0,
                panel_hwnd: 0,
                switcher_hwnd: 0,
            }),
            db,
            telemetry_svc,
            rt,
        });
        state
    }

    pub fn notify_redraw(&self) {
        let (bar, panel) = {
            let d = self.data.lock().unwrap();
            (d.bar_hwnd, d.panel_hwnd)
        };
        unsafe {
            if bar != 0 {
                let _ = PostMessageW(Some(HWND(bar as *mut _)), WM_APP_REDRAW, WPARAM(0), LPARAM(0));
            }
            if panel != 0 {
                let _ = PostMessageW(Some(HWND(panel as *mut _)), WM_APP_REDRAW, WPARAM(0), LPARAM(0));
            }
        }
    }

    pub fn save_config(&self) {
        let cfg = self.data.lock().unwrap().config.clone();
        let _ = save_config(&cfg);
        self.notify_redraw();
    }

    pub fn refresh_currency(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            {
                let mut d = st.data.lock().unwrap();
                if d.widgets_ui.cur_loading {
                    return;
                }
                d.widgets_ui.cur_loading = true;
            }
            let res = crate::widgets_ui::fetch_currency_rates("USD").await;
            {
                let mut d = st.data.lock().unwrap();
                d.widgets_ui.cur_loading = false;
                if let Ok(rates) = res {
                    d.widgets_ui.cur_rates = Some(rates);
                }
            }
            st.notify_redraw();
        });
    }

    pub fn refresh_ping_ip(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            let ip = crate::widgets_ui::get_local_ip();
            let ping = tokio::task::spawn_blocking(crate::widgets_ui::measure_ping_ms)
                .await
                .ok()
                .flatten();
            {
                let mut d = st.data.lock().unwrap();
                d.widgets_ui.local_ip = ip;
                d.widgets_ui.ping_ms = ping;
            }
            st.notify_redraw();
        });
    }

    pub fn refresh_headlines(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            let (src, custom) = {
                let mut d = st.data.lock().unwrap();
                if d.extra.headlines_loading { return; }
                d.extra.headlines_loading = true;
                (
                    crate::widgets_extra::RSS_SOURCES[d.extra.rss_source.min(2)].to_string(),
                    d.config.custom_rss_url.clone(),
                )
            };
            st.notify_redraw();
            let items = widgets::service::fetch_headlines(&src, &custom).await;
            {
                let mut d = st.data.lock().unwrap();
                d.extra.headlines_loading = false;
                d.extra.headlines = items;
            }
            st.notify_redraw();
        });
    }

    pub fn refresh_markets(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            {
                let mut d = st.data.lock().unwrap();
                if d.extra.markets_loading { return; }
                d.extra.markets_loading = true;
            }
            st.notify_redraw();
            let quotes = widgets::service::fetch_crypto_quotes().await;
            {
                let mut d = st.data.lock().unwrap();
                d.extra.markets_loading = false;
                d.extra.markets = quotes;
            }
            st.notify_redraw();
        });
    }

    pub fn refresh_github(self: &Arc<Self>, username: String) {
        let st = self.clone();
        self.rt.spawn(async move {
            let user = username.trim().to_string();
            if user.is_empty() { return; }
            let token = {
                let mut d = st.data.lock().unwrap();
                d.extra.github_loading = true;
                d.config.github_username = user.clone();
                d.config.api_keys.get("github").cloned()
            };
            st.save_config();
            let summary = widgets::service::fetch_github_summary(&user, token.as_deref()).await;
            {
                let mut d = st.data.lock().unwrap();
                d.extra.github_loading = false;
                d.extra.github = Some(summary);
            }
            st.notify_redraw();
        });
    }

    pub fn refresh_connector(self: &Arc<Self>, provider: String) {
        let st = self.clone();
        self.rt.spawn(async move {
            let key = {
                let mut d = st.data.lock().unwrap();
                let k = d.config.api_keys.get(&provider).cloned().unwrap_or_default();
                if k.trim().is_empty() {
                    d.extra.connector_data = None;
                    d.extra.connector_status = "Paste a read-only API key and click Save.".into();
                    return;
                }
                d.extra.connector_loading = true;
                d.extra.connector_status = format!("Querying {provider}…");
                k
            };
            st.notify_redraw();
            let data = widgets::connectors::fetch_connector_data(&provider, &key).await;
            {
                let mut d = st.data.lock().unwrap();
                d.extra.connector_loading = false;
                d.extra.connector_status = if data.ok { "Live data loaded".into() } else { data.subtitle.clone() };
                d.extra.connector_data = Some(data);
            }
            st.notify_redraw();
        });
    }

    pub fn spawn_background(self: &Arc<Self>) {
        // Initial fast load of pinned taskbar apps, live windows, brightness support, installed apps
        {
            let st = self.clone();
            self.rt.spawn_blocking(move || {
                let _ = system::controls::is_brightness_supported();
                let pins = icons::list_windows_taskbar_pinned();
                let wins = windows::list_windows(false);
                let apps = crate::search::engine::index_installed_apps();
                {
                    let mut d = st.data.lock().unwrap();
                    d.pinned_apps = pins;
                    d.live_windows = wins;
                    d.installed_apps = apps;
                }
                st.notify_redraw();
            });
        }

        // Initial controls read
        {
            let st = self.clone();
            self.rt.spawn_blocking(move || {
                let ctrl = system::controls::controls_state();
                let outs = system::controls::list_audio_outputs();
                let mut d = st.data.lock().unwrap();
                d.controls = Some(ctrl);
                d.audio_outputs = outs;
                drop(d);
                st.notify_redraw();
            });
        }

        // Telemetry loop (3s)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(3));
                loop {
                    tick.tick().await;
                    let svc = st.telemetry_svc.clone();
                    if let Ok(snap) = tokio::task::spawn_blocking(move || svc.snapshot()).await {
                        st.data.lock().unwrap().telemetry = Some(snap);
                        st.notify_redraw();
                    }
                }
            });
        }

        // SMTC Media + synced lyrics (2s poll; shows track immediately, then enriches with lyrics)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_millis(1200));
                let mut last_sig = String::new();
                loop {
                    tick.tick().await;
                    let lyrics_enabled = st.data.lock().unwrap().config.lyrics_enabled;
                    if let Ok(mut m) = tokio::task::spawn_blocking(media::smtc::get_media_state).await {
                        // Show active track + album art immediately without waiting on LRCLIB HTTP calls.
                        if m.active {
                            let prev_same_track = st
                                .data
                                .lock()
                                .unwrap()
                                .media
                                .as_ref()
                                .map(|p| p.title == m.title && p.artist == m.artist)
                                .unwrap_or(false);
                            if !prev_same_track {
                                st.data.lock().unwrap().media = Some(m.clone());
                                st.notify_redraw();
                            }
                            if lyrics_enabled {
                                let lines = media::lyrics::fetch_synced_lyrics(&m.title, &m.artist).await;
                                m.lyric_line = media::lyrics::current_line(&lines, m.position_secs);
                                m.lyrics = lines;
                            }
                        }
                        let sig = format!(
                            "{}|{}|{}|{}|{}",
                            m.active,
                            m.playing,
                            m.title,
                            m.lyric_line.as_deref().unwrap_or(""),
                            if m.playing { m.position_secs as u64 / 2 } else { 0 }
                        );
                        if sig != last_sig {
                            last_sig = sig;
                            st.data.lock().unwrap().media = Some(m);
                            st.notify_redraw();
                        }
                    }
                }
            });
        }

        // Live windows & keyboard layout (4s)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(4));
                loop {
                    tick.tick().await;
                    if let Ok((wins, kbds)) = tokio::task::spawn_blocking(|| {
                        (windows::list_windows(false), system::controls::list_keyboard_layouts())
                    })
                    .await
                    {
                        let mut d = st.data.lock().unwrap();
                        d.live_windows = wins;
                        d.kbd_layouts = kbds;
                    }
                    st.notify_redraw();
                }
            });
        }

        // AI Usage (`agy /usage` + local today tokens, 5 min)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(300));
                loop {
                    tick.tick().await;
                    let keys = st.data.lock().unwrap().config.api_keys.clone();
                    let snap = widgets::ai_usage::fetch_ai_usage(&keys).await;
                    st.data.lock().unwrap().ai_usage = Some(snap);
                    st.notify_redraw();
                }
            });
        }

        // Weather (15 min)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(900));
                loop {
                    tick.tick().await;
                    let city = st.data.lock().unwrap().config.weather_city.clone();
                    if let Ok(w) = weather::open_meteo::fetch_weather(&city).await {
                        st.data.lock().unwrap().weather = Some(w);
                        st.notify_redraw();
                    }
                }
            });
        }

        // Build initial frosted wallpaper backdrop for true Apple Liquid Glass refraction
        {
            let st = self.clone();
            self.rt.spawn_blocking(move || {
                if let Some(p) = theme::palette::get_active_wallpaper_path() {
                    if let Some(bytes) = build_frosted_backdrop(&p) {
                        let mut d = st.data.lock().unwrap();
                        d.backdrop_key = p;
                        d.backdrop_bytes = Some(bytes);
                        drop(d);
                        st.notify_redraw();
                    }
                }
            });
        }

        // Wallpaper watcher (10s)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(10));
                loop {
                    tick.tick().await;
                    let cur = theme::palette::get_active_wallpaper_path();
                    let changed = st.data.lock().unwrap().theme.wallpaper_path != cur;
                    if changed {
                        if let Some(p) = cur {
                            let p2 = p.clone();
                            let p3 = p.clone();
                            let pal = tokio::task::spawn_blocking(move || {
                                theme::palette::extract_palette_from_path(&p2)
                            })
                            .await
                            .ok();
                            let backdrop = tokio::task::spawn_blocking(move || build_frosted_backdrop(&p3))
                                .await
                                .ok()
                                .flatten();
                            let mut d = st.data.lock().unwrap();
                            if let Some(new_pal) = pal {
                                d.theme = new_pal;
                            }
                            if let Some(bytes) = backdrop {
                                d.backdrop_key = p;
                                d.backdrop_bytes = Some(bytes);
                            }
                            drop(d);
                            st.notify_redraw();
                        }
                    }
                }
            });
        }

        // Notifications watcher (6s)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(2));
                loop {
                    tick.tick().await;
                    let fresh = tokio::task::spawn_blocking(notify::listener::poll_windows_notifications)
                        .await
                        .unwrap_or_default();
                    let now_ms = chrono::Utc::now().timestamp_millis() as u64;
                    let mut changed = false;
                    let mut latest_toast: Option<NotificationItem> = None;
                    for item in fresh {
                        let _ = st.db.record_notification(&item);
                        let mut d = st.data.lock().unwrap();
                        let dnd = d.controls.as_ref().map(|c| c.dnd).unwrap_or(false);
                        let app_lc = item.app_name.to_lowercase();
                        let muted = d.config.muted_notification_apps.iter().any(|m| m.eq_ignore_ascii_case(&app_lc));
                        let show_pop = d.config.show_toast_popups;
                        if show_pop && !dnd && !muted {
                            latest_toast = Some(item);
                        }
                        changed = true;
                    }
                    if let Some(item) = latest_toast {
                        let mut d = st.data.lock().unwrap();
                        let dur_ms = d.config.toast_duration_secs.clamp(2, 30) * 1000;
                        d.toast = Some((item, now_ms + dur_ms));
                    }
                    {
                        let mut d = st.data.lock().unwrap();
                        if let Some((_, exp)) = d.toast {
                            if now_ms >= exp {
                                d.toast = None;
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        st.notify_redraw();
                    }
                }
            });
        }

        // Bluetooth audio headset & controller watcher (8s — pops up only on genuine new connections)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                let mut tick = tokio::time::interval(Duration::from_secs(8));
                let mut prev_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
                let mut initialized = false;
                loop {
                    tick.tick().await;
                    let devs = tokio::task::spawn_blocking(bluetooth::devices::list_bluetooth_devices)
                        .await
                        .unwrap_or_default();
                    let mut newly_connected: Option<BluetoothDevice> = None;
                    let cur_ids: std::collections::HashSet<String> =
                        devs.iter().map(|d| d.id.clone()).collect();
                    if initialized {
                        for d in &devs {
                            let popup_kind = matches!(
                                d.category.as_str(),
                                "audio" | "controller_ps5" | "controller_xbox"
                            );
                            if popup_kind && !prev_ids.contains(&d.id) {
                                newly_connected = Some(d.clone());
                                break;
                            }
                        }
                    } else {
                        initialized = true;
                    }
                    prev_ids = cur_ids;
                    {
                        let mut data = st.data.lock().unwrap();
                        data.bt_devices = devs;
                        if let Some(dev) = newly_connected {
                            data.pending_bt_popup = Some(dev);
                        }
                    }
                }
            });
        }

        // Auto-update checker (15s after startup, then every 6h when enabled)
        {
            let st = self.clone();
            self.rt.spawn(async move {
                tokio::time::sleep(Duration::from_secs(15)).await;
                let mut tick = tokio::time::interval(Duration::from_secs(6 * 3600));
                loop {
                    tick.tick().await;
                    let enabled = st.data.lock().unwrap().config.auto_update;
                    if enabled {
                        st.check_for_updates(false);
                    }
                }
            });
        }
    }

    pub fn install_tishrin_files(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            {
                let d = st.data.lock().unwrap();
                if matches!(
                    d.files_status,
                    crate::files_mgr::FilesStatus::Downloading { .. }
                        | crate::files_mgr::FilesStatus::Extracting
                ) {
                    return;
                }
            }
            let st_prog = st.clone();
            let res = crate::files_mgr::download_and_install_files(move |fs| {
                st_prog.data.lock().unwrap().files_status = fs;
                st_prog.notify_redraw();
            })
            .await;
            match res {
                Ok(_exe) => {
                    let now_ms = chrono::Utc::now().timestamp_millis() as u64;
                    let mut d = st.data.lock().unwrap();
                    d.files_status = crate::files_mgr::FilesStatus::Ready;
                    d.config.use_tishrin_files = true;
                    d.toast = Some((
                        NotificationItem {
                            id: "files:ready".into(),
                            app_name: "Tishrīn".into(),
                            title: "Tishrīn Files installed".into(),
                            body: "Opening rustyfiles…".into(),
                            timestamp_ms: now_ms as i64,
                            otp_code: None,
                            otp_expires_ms: None,
                        },
                        now_ms + 5000,
                    ));
                    drop(d);
                    st.save_config();
                    crate::files_mgr::open_files(true, None);
                }
                Err(e) => {
                    st.data.lock().unwrap().files_status =
                        crate::files_mgr::FilesStatus::Error(e);
                }
            }
            st.notify_redraw();
        });
    }

    pub fn check_for_updates(self: &Arc<Self>, manual: bool) {
        let st = self.clone();
        self.rt.spawn(async move {
            {
                let mut d = st.data.lock().unwrap();
                if matches!(
                    d.update_status,
                    crate::updater::UpdateStatus::Checking
                        | crate::updater::UpdateStatus::Downloading { .. }
                        | crate::updater::UpdateStatus::Installing
                ) {
                    return;
                }
                d.update_status = crate::updater::UpdateStatus::Checking;
            }
            st.notify_redraw();

            match crate::updater::check_latest_release().await {
                Ok(Some(info)) => {
                    let tag = info.tag.clone();
                    let now_ms = chrono::Utc::now().timestamp_millis() as u64;
                    let mut d = st.data.lock().unwrap();
                    d.update_status = crate::updater::UpdateStatus::Available(info);
                    d.toast = Some((
                        NotificationItem {
                            id: format!("upd:{tag}"),
                            app_name: "Tishrīn".into(),
                            title: "Update available".into(),
                            body: format!("{tag} is ready · Settings → About"),
                            timestamp_ms: now_ms as i64,
                            otp_code: None,
                            otp_expires_ms: None,
                        },
                        now_ms + 7500,
                    ));
                }
                Ok(None) => {
                    st.data.lock().unwrap().update_status = crate::updater::UpdateStatus::UpToDate;
                }
                Err(e) => {
                    let mut d = st.data.lock().unwrap();
                    d.update_status = if manual {
                        crate::updater::UpdateStatus::Error(e)
                    } else {
                        crate::updater::UpdateStatus::Idle
                    };
                }
            }
            st.notify_redraw();
        });
    }

    pub fn install_update(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            let info = {
                let mut d = st.data.lock().unwrap();
                match d.update_status.clone() {
                    crate::updater::UpdateStatus::Available(info) => {
                        d.update_status = crate::updater::UpdateStatus::Downloading {
                            info: info.clone(),
                            pct: 0,
                            downloaded_bytes: 0,
                        };
                        info
                    }
                    _ => return,
                }
            };
            st.notify_redraw();

            let st_prog = st.clone();
            let info_prog = info.clone();
            match crate::updater::download_update_binary(&info, move |pct, bytes| {
                st_prog.data.lock().unwrap().update_status =
                    crate::updater::UpdateStatus::Downloading {
                        info: info_prog.clone(),
                        pct,
                        downloaded_bytes: bytes,
                    };
                st_prog.notify_redraw();
            })
            .await
            {
                Ok(pending) => {
                    st.data.lock().unwrap().update_status = crate::updater::UpdateStatus::Installing;
                    st.notify_redraw();
                    match crate::updater::spawn_self_replace_and_relaunch(&pending) {
                        Ok(()) => {
                            let hwnd_raw = st.data.lock().unwrap().bar_hwnd;
                            if hwnd_raw != 0 {
                                unsafe {
                                    let _ = PostMessageW(Some(HWND(hwnd_raw as *mut _)), WM_APP_QUIT, WPARAM(0), LPARAM(0));
                                }
                            }
                        }
                        Err(e) => {
                            st.data.lock().unwrap().update_status =
                                crate::updater::UpdateStatus::Error(e);
                            st.notify_redraw();
                        }
                    }
                }
                Err(e) => {
                    st.data.lock().unwrap().update_status = crate::updater::UpdateStatus::Error(e);
                    st.notify_redraw();
                }
            }
        });
    }

    pub fn refresh_ai_usage(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn(async move {
            let keys = st.data.lock().unwrap().config.api_keys.clone();
            let snap = widgets::ai_usage::fetch_ai_usage(&keys).await;
            st.data.lock().unwrap().ai_usage = Some(snap);
            st.notify_redraw();
        });
    }

    pub fn refresh_controls(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn_blocking(move || {
            let ctrl = system::controls::controls_state();
            let outs = system::controls::list_audio_outputs();
            let mut d = st.data.lock().unwrap();
            d.controls = Some(ctrl);
            d.audio_outputs = outs;
            drop(d);
            st.notify_redraw();
        });
    }

    pub fn load_wallhaven(self: &Arc<Self>, query: String, category: String) {
        let sort = self.data.lock().unwrap().wallhaven_sort.clone();
        self.load_wallhaven_page(query, category, sort, 1, false);
    }

    pub fn set_wallhaven_sort(self: &Arc<Self>, sort: String) {
        self.data.lock().unwrap().wallhaven_sort = sort.clone();
        self.load_wallhaven_page(String::new(), "All".into(), sort, 1, false);
    }

    pub fn load_more_wallhaven(self: &Arc<Self>) {
        let (loading, has_more, next_page, sort) = {
            let d = self.data.lock().unwrap();
            (d.wallhaven_loading, d.wallhaven_has_more, d.wallhaven_page + 1, d.wallhaven_sort.clone())
        };
        if loading || !has_more || next_page > 40 {
            return;
        }
        self.load_wallhaven_page(String::new(), "All".into(), sort, next_page, true);
    }

    fn load_wallhaven_page(
        self: &Arc<Self>,
        query: String,
        category: String,
        sort: String,
        page: u32,
        append: bool,
    ) {
        let st = self.clone();
        self.rt.spawn(async move {
            use base64::{engine::general_purpose::STANDARD as B64, Engine};
            {
                let mut d = st.data.lock().unwrap();
                if append && d.wallhaven_loading {
                    return;
                }
                d.wallhaven_loading = true;
                if !append {
                    d.wallhaven_page = 1;
                    d.wallhaven_has_more = true;
                    d.wallhaven_items.clear();
                    d.status_note = "Loading Wallhaven…".into();
                } else {
                    d.status_note = format!("Loading page {page} from Wallhaven…");
                }
            }
            st.notify_redraw();

            match widgets::service::search_wallhaven(&query, &category, &sort, page).await {
                Ok(new_list) => {
                    let received = new_list.len();
                    let start_idx;
                    let mut all_ids_len;
                    {
                        let mut d = st.data.lock().unwrap();
                        if !append {
                            d.wallhaven_items.clear();
                        }
                        let existing: std::collections::HashSet<String> =
                            d.wallhaven_items.iter().map(|x| x.id.clone()).collect();
                        start_idx = d.wallhaven_items.len();
                        for item in new_list {
                            if !existing.contains(&item.id) {
                                d.wallhaven_items.push(item);
                            }
                        }
                        d.wallhaven_page = page;
                        d.wallhaven_has_more = received >= 12 && d.wallhaven_items.len() < 240;
                        all_ids_len = d.wallhaven_items.len();
                        d.status_note = format!("Loading previews… ({all_ids_len} total · page {page})");
                    }
                    st.notify_redraw();

                    let client = reqwest::Client::builder()
                        .timeout(Duration::from_secs(6))
                        .user_agent("Tishrin/2.0")
                        .build()
                        .ok();
                    if let Some(client) = client {
                        let urls: Vec<(usize, String)> = {
                            let d = st.data.lock().unwrap();
                            d.wallhaven_items
                                .iter()
                                .enumerate()
                                .skip(start_idx)
                                .filter(|(_, it)| it.thumb_url.starts_with("http"))
                                .map(|(i, it)| (i, it.thumb_url.clone()))
                                .collect()
                        };
                        for (idx, url) in urls {
                            if let Ok(resp) = client.get(&url).send().await {
                                if resp.status().is_success() {
                                    if let Ok(bytes) = resp.bytes().await {
                                        if !bytes.is_empty() {
                                            let mime = if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
                                                "image/png"
                                            } else if bytes.len() > 12 && &bytes[8..12] == b"WEBP" {
                                                "image/webp"
                                            } else {
                                                "image/jpeg"
                                            };
                                            let data_url = format!("data:{mime};base64,{}", B64.encode(&bytes));
                                            let mut d = st.data.lock().unwrap();
                                            if let Some(slot) = d.wallhaven_items.get_mut(idx) {
                                                slot.thumb_url = data_url;
                                            }
                                            all_ids_len = d.wallhaven_items.len();
                                            drop(d);
                                            st.notify_redraw();
                                        }
                                    }
                                }
                            }
                        }
                    }
                    let mut d = st.data.lock().unwrap();
                    d.wallhaven_loading = false;
                    d.status_note = if all_ids_len == 0 {
                        "No wallpapers found".into()
                    } else if d.wallhaven_has_more {
                        format!("{all_ids_len} wallpapers · page {page} · scroll for more")
                    } else {
                        format!("{all_ids_len} wallpapers loaded")
                    };
                }
                Err(e) => {
                    let mut d = st.data.lock().unwrap();
                    d.wallhaven_loading = false;
                    d.status_note = format!("Wallhaven: {e}");
                }
            }
            st.notify_redraw();
        });
    }

    pub fn load_wallpaper_history(self: &Arc<Self>) {
        let st = self.clone();
        self.rt.spawn_blocking(move || {
            use base64::{engine::general_purpose::STANDARD as B64, Engine};
            use image::GenericImageView;
            let mut paths = st.data.lock().unwrap().config.wallpaper_history.clone();
            if let Some(cur) = theme::palette::get_active_wallpaper_path() {
                if !paths.contains(&cur) {
                    paths.insert(0, cur);
                }
            }
            let wp_dir = crate::config::app_data_dir().join("wallpapers");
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
            for (i, p) in paths.into_iter().take(24).enumerate() {
                let path = std::path::Path::new(&p);
                if !path.exists() {
                    continue;
                }
                let Ok(img) = image::open(path) else {
                    continue;
                };
                let (w, h) = img.dimensions();
                let thumb = img
                    .resize_to_fill(220, 128, image::imageops::FilterType::Triangle)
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
                    id: format!("hist-{i}"),
                    title,
                    artist: "History".into(),
                    category: "History".into(),
                    kind: "local".into(),
                    resolution: format!("{w}x{h}"),
                    thumb_url: format!("data:image/jpeg;base64,{}", B64.encode(jpg.into_inner())),
                    full_url: p,
                });
            }
            st.data.lock().unwrap().history_items = out;
            st.notify_redraw();
        });
    }

    pub fn apply_wallpaper(self: &Arc<Self>, id: String, url: String) {
        let st = self.clone();
        self.rt.spawn(async move {
            st.data.lock().unwrap().status_note = "Applying wallpaper…".into();
            st.notify_redraw();
            let prev = theme::palette::get_active_wallpaper_path();
            let dest = if std::path::Path::new(&url).exists() {
                Ok(std::path::PathBuf::from(&url))
            } else {
                widgets::service::download_wallpaper(&id, &url).await
            };
            match dest {
                Ok(path) => {
                    let dest_str = path.to_string_lossy().to_string();
                    if theme::palette::set_windows_wallpaper(&dest_str).is_ok() {
                        let pal = theme::palette::extract_palette_from_path(&dest_str);
                        let mut d = st.data.lock().unwrap();
                        if let Some(p) = prev {
                            if p != dest_str {
                                d.config.previous_wallpaper = Some(p.clone());
                                d.config.wallpaper_history.retain(|x| x != &p);
                                d.config.wallpaper_history.push(p);
                            }
                        }
                        d.config.wallpaper_history.retain(|x| x != &dest_str);
                        d.config.wallpaper_history.insert(0, dest_str);
                        d.config.wallpaper_history.truncate(60);
                        let _ = save_config(&d.config);
                        d.theme = pal;
                        d.status_note = "Applied — theme recolored".into();
                    }
                }
                Err(e) => {
                    st.data.lock().unwrap().status_note = format!("Failed: {e}");
                }
            }
            st.notify_redraw();
        });
    }
}

pub fn build_frosted_backdrop(path: &str) -> Option<Vec<u8>> {
    let p = std::path::Path::new(path);
    if !p.exists() {
        return None;
    }
    let img = image::open(p).ok()?;
    let small = img.resize_to_fill(480, 270, image::imageops::FilterType::Triangle);
    let blurred = image::imageops::blur(&small, 11.5);
    let mut rgb = image::DynamicImage::ImageRgba8(blurred).to_rgb8();
    // Slight saturation boost + deeper blacks so frosted liquid glass stays crystal clear (never milky grey!)
    for px in rgb.pixels_mut() {
        let r = px[0] as f32;
        let g = px[1] as f32;
        let b = px[2] as f32;
        let lum = 0.299 * r + 0.587 * g + 0.114 * b;
        let sat = 1.45;
        let dim = 0.72;
        px[0] = ((lum + (r - lum) * sat) * dim).clamp(0.0, 255.0) as u8;
        px[1] = ((lum + (g - lum) * sat) * dim).clamp(0.0, 255.0) as u8;
        px[2] = ((lum + (b - lum) * sat) * dim).clamp(0.0, 255.0) as u8;
    }
    let mut out = std::io::Cursor::new(Vec::new());
    rgb.write_to(&mut out, image::ImageFormat::Jpeg).ok()?;
    Some(out.into_inner())
}

pub fn format_compact_tokens(n: u64) -> String {
    if n >= 1_000_000 {
        let v = n as f64 / 1_000_000.0;
        if (v * 10.0).round() % 10.0 == 0.0 {
            format!("{:.0}M", v)
        } else {
            format!("{:.1}M", v)
        }
    } else if n >= 1_000 {
        format!("{}K", (n as f64 / 1_000.0).round() as u64)
    } else {
        n.to_string()
    }
}

pub fn format_countdown(iso: Option<&str>) -> String {
    let Some(s) = iso else {
        return String::new();
    };
    let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) else {
        return String::new();
    };
    let secs = (dt.with_timezone(&chrono::Utc) - chrono::Utc::now()).num_seconds();
    if secs <= 0 {
        return "now".into();
    }
    let mins = (secs + 30) / 60;
    let days = mins / 1440;
    let hrs = (mins % 1440) / 60;
    let m = mins % 60;
    if days > 0 {
        format!("{days}d {hrs}h")
    } else if hrs > 0 {
        format!("{hrs}h {m}m")
    } else {
        format!("{m}m")
    }
}

pub fn format_reset_day_time(iso: Option<&str>) -> String {
    let Some(s) = iso else {
        return String::new();
    };
    let Ok(dt) = chrono::DateTime::parse_from_rfc3339(s) else {
        return String::new();
    };
    dt.with_timezone(&chrono::Local)
        .format("%a %l:%M %p")
        .to_string()
        .replace("  ", " ")
}

pub fn restore_taskbar_safe() {
    taskbar::restore_windows_taskbar();
}
