use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PinnedApp {
    pub id: String,
    pub name: String,
    pub path: String,
    pub icon_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarFeed {
    pub id: String,
    pub name: String,
    pub url: String,
    pub color: String,
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

fn default_auto() -> String {
    "auto".into()
}

fn default_qc_actions() -> Vec<String> {
    vec![
        "mic".into(),
        "snip".into(),
        "night".into(),
        "output".into(),
        "lock".into(),
    ]
}

fn default_toast_secs() -> u64 {
    5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub bar_position: String, // "top" | "bottom"
    pub hide_windows_taskbar: bool,
    pub intercept_win_key: bool,
    pub intercept_alt_tab: bool,
    pub auto_start: bool,
    pub temperature_unit: String, // "F" | "C"
    pub time_format_24h: bool,
    pub user_name: String,
    pub weather_city: String,
    pub world_clocks: Vec<String>,
    pub left_widgets: Vec<String>,
    pub right_widgets: Vec<String>,
    pub pinned_apps: Vec<PinnedApp>,
    pub calendar_feeds: Vec<CalendarFeed>,
    pub custom_rss_url: String,
    pub api_keys: HashMap<String, String>,
    pub github_username: String,
    pub previous_wallpaper: Option<String>,
    pub mascot_enabled: bool,
    pub mascot_reactions: bool,
    pub lyrics_enabled: bool,
    pub otp_extraction_enabled: bool,
    #[serde(default = "default_true")]
    pub qc_show_wifi: bool,
    #[serde(default = "default_true")]
    pub qc_show_bluetooth: bool,
    #[serde(default = "default_auto")]
    pub qc_brightness_mode: String, // "auto" | "show" | "hide"
    #[serde(default = "default_true")]
    pub qc_show_volume: bool,
    #[serde(default = "default_auto")]
    pub qc_battery_mode: String, // "auto" | "show" | "hide"
    #[serde(default = "default_qc_actions")]
    pub qc_actions: Vec<String>,
    #[serde(default)]
    pub ai_usage_migrated: bool,
    #[serde(default)]
    pub wallpaper_history: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_update: bool,
    #[serde(default)]
    pub use_tishrin_files: bool,
    #[serde(default)]
    pub muted_notification_apps: Vec<String>,
    #[serde(default = "default_toast_secs")]
    pub toast_duration_secs: u64,
    #[serde(default = "default_true")]
    pub show_toast_popups: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        let user_name = std::env::var("USERNAME").unwrap_or_else(|_| "Friend".into());
        Self {
            bar_position: "top".into(),
            hide_windows_taskbar: true,
            intercept_win_key: true,
            intercept_alt_tab: true,
            auto_start: false,
            temperature_unit: "C".into(),
            time_format_24h: false,
            user_name,
            weather_city: "London".into(),
            world_clocks: vec!["Europe/London".into(), "America/New_York".into(), "Asia/Tokyo".into()],
            left_widgets: vec![
                "memory".into(),
                "cpu".into(),
                "gpu".into(),
            ],
            right_widgets: vec![
                "wallpaper".into(),
                "ai_usage".into(),
                "desktop".into(),
            ],
            pinned_apps: vec![
                PinnedApp {
                    id: "terminal".into(),
                    name: "Terminal".into(),
                    path: "wt.exe".into(),
                    icon_key: Some("terminal".into()),
                },
                PinnedApp {
                    id: "explorer".into(),
                    name: "Files".into(),
                    path: "explorer.exe".into(),
                    icon_key: Some("folder".into()),
                },
                PinnedApp {
                    id: "edge".into(),
                    name: "Edge".into(),
                    path: "msedge.exe".into(),
                    icon_key: Some("globe".into()),
                },
                PinnedApp {
                    id: "vscode".into(),
                    name: "VS Code".into(),
                    path: "code".into(),
                    icon_key: Some("code".into()),
                },
                PinnedApp {
                    id: "notepad".into(),
                    name: "Notepad".into(),
                    path: "notepad.exe".into(),
                    icon_key: Some("file-text".into()),
                },
            ],
            calendar_feeds: Vec::new(),
            custom_rss_url: String::new(),
            api_keys: HashMap::new(),
            github_username: String::new(),
            previous_wallpaper: None,
            mascot_enabled: true,
            mascot_reactions: true,
            lyrics_enabled: true,
            otp_extraction_enabled: true,
            qc_show_wifi: true,
            qc_show_bluetooth: true,
            qc_brightness_mode: default_auto(),
            qc_show_volume: true,
            qc_battery_mode: default_auto(),
            qc_actions: default_qc_actions(),
            ai_usage_migrated: true,
            wallpaper_history: Vec::new(),
            auto_update: true,
            use_tishrin_files: false,
            muted_notification_apps: Vec::new(),
            toast_duration_secs: 5,
            show_toast_popups: true,
        }
    }
}

pub fn app_data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Tishrin");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
            if !cfg.ai_usage_migrated {
                let mut replaced = false;
                for w in cfg.right_widgets.iter_mut() {
                    if w == "github" {
                        *w = "ai_usage".into();
                        replaced = true;
                    }
                }
                if !replaced && !cfg.right_widgets.iter().any(|w| w == "ai_usage") {
                    cfg.right_widgets.insert(0, "ai_usage".into());
                }
                cfg.ai_usage_migrated = true;
                let _ = save_config(&cfg);
            }
            return cfg;
        }
    }
    let cfg = AppConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path();
    let data = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, data).map_err(|e| e.to_string())
}
