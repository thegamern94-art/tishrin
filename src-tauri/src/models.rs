use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePalette {
    pub wallpaper_path: Option<String>,
    pub wallpaper_thumb: Option<String>,
    pub base: String,
    pub bg_pill: String,
    pub bg_panel: String,
    pub bg_card: String,
    pub bg_card_hover: String,
    pub edge: String,
    pub edge_strong: String,
    pub accent: String,
    pub accent2: String,
    pub accent_soft: String,
    pub accent_ink: String,
    pub glow: String,
    pub glow2: String,
    pub is_dark_wallpaper: bool,
}

impl Default for ThemePalette {
    fn default() -> Self {
        Self {
            wallpaper_path: None,
            wallpaper_thumb: None,
            base: "#0b0c10".into(),
            bg_pill: "rgba(10, 10, 14, 0.86)".into(),
            bg_panel: "rgba(10, 11, 16, 0.90)".into(),
            bg_card: "rgba(255, 255, 255, 0.055)".into(),
            bg_card_hover: "rgba(255, 255, 255, 0.105)".into(),
            edge: "rgba(255, 255, 255, 0.13)".into(),
            edge_strong: "rgba(255, 255, 255, 0.24)".into(),
            accent: "#c9623c".into(),
            accent2: "#5a78c8".into(),
            accent_soft: "rgba(201, 98, 60, 0.24)".into(),
            accent_ink: "#fff5f0".into(),
            glow: "rgba(201, 98, 60, 0.28)".into(),
            glow2: "rgba(90, 120, 200, 0.24)".into(),
            is_dark_wallpaper: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TempReading {
    pub label: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TelemetrySnapshot {
    pub cpu_percent: f32,
    pub cpu_history: Vec<f32>,
    pub cpu_per_core: Vec<f32>,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub cpu_threads: usize,
    pub cpu_mhz: u64,
    pub process_count: u32,
    pub memory_percent: f32,
    pub memory_used_gb: f32,
    pub memory_free_gb: f32,
    pub memory_total_gb: f32,
    pub memory_swap_used_gb: f32,
    pub memory_swap_total_gb: f32,
    pub ram_info: String,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
    pub disk_free_gb: f32,
    pub disk_percent: f32,
    pub net_rx_kbps: f64,
    pub net_tx_kbps: f64,
    pub net_rx_history: Vec<f64>,
    pub net_tx_history: Vec<f64>,
    pub net_total_rx_gb: f64,
    pub net_total_tx_gb: f64,
    pub net_adapter: String,
    pub net_ip: String,
    pub net_gateway: String,
    pub net_dns: String,
    pub gpu_name: Option<String>,
    pub gpu_percent: Option<f32>,
    pub gpu_history: Vec<f32>,
    pub gpu_vram_used_mb: Option<u64>,
    pub gpu_vram_total_mb: Option<u64>,
    pub gpu_temp_c: Option<f32>,
    #[serde(default)]
    pub cpu_temp_c: Option<f32>,
    pub display_info: String,
    pub temps: Vec<TempReading>,
    pub uptime_secs: u64,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub battery_minutes_left: Option<u32>,
    pub power_saver: bool,
    pub top_cpu_apps: Vec<ProcessMetric>,
    pub top_memory_apps: Vec<ProcessMetric>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessMetric {
    pub name: String,
    pub cpu_percent: f32,
    pub memory_mb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyboardLayoutInfo {
    pub hkl: u64,
    pub code: String,
    pub name: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioOutputDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemControlsState {
    pub volume: u8,
    pub muted: bool,
    pub mic_muted: bool,
    pub brightness: Option<u8>,
    pub brightness_supported: bool,
    pub wifi_enabled: bool,
    pub bluetooth_enabled: bool,
    pub night_light: bool,
    pub dark_mode: bool,
    pub battery_percent: Option<u8>,
    pub battery_charging: bool,
    pub battery_minutes_left: Option<u32>,
    pub power_saver: bool,
    pub dnd: bool,
    pub keep_awake: bool,
    pub local_ip: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    pub active: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app_name: String,
    pub playing: bool,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub cover_data_url: Option<String>,
    pub lyric_line: Option<String>,
    pub lyrics: Vec<LyricLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    pub time_secs: f64,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationItem {
    pub id: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub timestamp_ms: i64,
    pub otp_code: Option<String>,
    pub otp_expires_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BluetoothDevice {
    pub id: String,
    pub name: String,
    pub category: String,
    pub connected: bool,
    pub battery_left: Option<u8>,
    pub battery_right: Option<u8>,
    pub battery_case: Option<u8>,
    pub battery_single: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowInfo {
    pub hwnd: u64,
    pub title: String,
    pub app_name: String,
    pub exe_path: String,
    pub minimized: bool,
    pub active: bool,
    pub icon_data_url: Option<String>,
    pub preview_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: String,
    pub icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub id: String,
    pub kind: String, // "math" | "command" | "app" | "file" | "setting" | "web"
    pub title: String,
    pub subtitle: String,
    pub action_label: String,
    pub payload: String,
    pub icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub date: String, // YYYY-MM-DD
    pub time: String, // HH:MM (24h) or empty for all-day
    pub source: String, // "local" | "ics"
    pub color: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoItem {
    pub id: String,
    pub text: String,
    pub done: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StashItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub added_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteItem {
    pub id: String,
    pub text: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherData {
    pub city: String,
    pub temp_c: f32,
    pub temp_f: f32,
    pub feels_like_c: f32,
    pub humidity: u8,
    pub wind_kph: f32,
    pub condition: String,
    pub weather_code: u16,
    pub sunrise: String,
    pub sunset: String,
    pub aqi: Option<u32>,
    pub hourly: Vec<HourlyForecast>,
    pub daily: Vec<DailyForecast>,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyForecast {
    pub label: String,
    pub temp_c: f32,
    pub temp_f: f32,
    pub weather_code: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyForecast {
    pub day: String,
    pub min_c: f32,
    pub max_c: f32,
    pub weather_code: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeadlineItem {
    pub title: String,
    pub url: String,
    pub source: String,
    pub published: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperEntry {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub category: String,
    pub kind: String, // "painting" | "photo" | "local"
    pub resolution: String,
    pub thumb_url: String,
    pub full_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiUsageBucket {
    pub label: String,
    pub name: String,
    pub remaining_percent: f32,
    pub reset_time: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiUsageSnapshot {
    pub provider: String,
    pub app_name: String,
    pub app_exe_path: Option<String>,
    pub active_ai_app: Option<String>,
    pub model_name: Option<String>,
    pub headline: String,
    pub sublabel: String,
    pub remaining_percent: Option<f32>,
    pub buckets: Vec<AiUsageBucket>,
    pub sessions_today: u32,
    pub tokens_total: u64,
    pub tokens_in: u64,
    pub tokens_cached: u64,
    pub tokens_out: u64,
    pub source: String,
    pub updated_at: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GithubSummary {
    pub username: String,
    pub commits_today: u32,
    pub recent_days: Vec<u32>,
    pub open_notifications: u32,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarketQuote {
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelOpenPayload {
    pub panel: String,
    pub widget_id: Option<String>,
    pub anchor_x: Option<f64>,
    pub anchor_width: Option<f64>,
}
