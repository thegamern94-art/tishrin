use crate::gfx::{Align, Color, Painter, Rect};
use crate::state::{ActiveTimer, AppState, PanelKind};
use chrono::{Datelike, Local, NaiveDate, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CountdownEntry {
    pub id: String,
    pub label: String,
    pub date: String, // YYYY-MM-DD
}

#[derive(Clone, Debug)]
pub struct RecycleBinInfo {
    pub items: u64,
    pub bytes: u64,
}

#[derive(Clone, Debug)]
pub struct CurrencyRates {
    #[allow(dead_code)]
    pub base: String,
    pub rates: HashMap<String, f64>,
    pub updated_label: String,
}

#[derive(Clone)]
pub struct WidgetsUiState {
    // Stopwatch
    pub sw_running: bool,
    pub sw_elapsed: f64,
    pub sw_laps: Vec<f64>,
    // Pomodoro
    pub pomo_work_mins: u64,
    pub pomo_break_mins: u64,
    pub pomo_in_break: bool,
    pub pomo_round: u32,
    pub pomo_running: bool,
    pub pomo_remaining: f64,
    #[allow(dead_code)]
    pub pomo_hold_notifs: bool,
    // Countdown
    pub countdowns: Vec<CountdownEntry>,
    pub cd_input: String,
    // To-dos / Notes input
    pub todo_input: String,
    pub note_input: String,
    // Units
    pub unit_cat: usize, // 0=Len, 1=Wt, 2=Spd, 3=Temp, 4=Data
    pub unit_input: String,
    // Currency
    pub cur_amount: String,
    pub cur_from: usize,
    #[allow(dead_code)]
    pub cur_to: usize,
    pub cur_rates: Option<CurrencyRates>,
    pub cur_loading: bool,
    // Colour picker
    pub picker_live: bool,
    pub picker_rgb: (u8, u8, u8),
    pub picker_history: Vec<(u8, u8, u8)>,
    // Recycle Bin cache
    pub recycle: RecycleBinInfo,
    // Progress / Network info
    pub local_ip: String,
    pub ping_ms: Option<u32>,
    // Settings Widgets tab scroll
    pub widgets_scroll: f32,
    pub widgets_max_scroll: f32,
}

pub const CURRENCIES: [&str; 6] = ["USD", "EUR", "GBP", "JPY", "DZD", "CAD"];

impl Default for WidgetsUiState {
    fn default() -> Self {
        Self::new()
    }
}

impl WidgetsUiState {
    pub fn new() -> Self {
        Self {
            sw_running: false,
            sw_elapsed: 0.0,
            sw_laps: Vec::new(),
            pomo_work_mins: 25,
            pomo_break_mins: 5,
            pomo_in_break: false,
            pomo_round: 1,
            pomo_running: false,
            pomo_remaining: 25.0 * 60.0,
            pomo_hold_notifs: false,
            countdowns: load_countdowns(),
            cd_input: String::new(),
            todo_input: String::new(),
            note_input: String::new(),
            unit_cat: 0,
            unit_input: "1".into(),
            cur_amount: "100".into(),
            cur_from: 0,
            cur_to: 1,
            cur_rates: None,
            cur_loading: false,
            picker_live: true,
            picker_rgb: (201, 98, 60),
            picker_history: Vec::new(),
            recycle: query_recycle_bin(),
            local_ip: get_local_ip(),
            ping_ms: None,
            widgets_scroll: 0.0,
            widgets_max_scroll: 0.0,
        }
    }

    pub fn tick(&mut self, dt: f32, active_kind: &PanelKind) -> bool {
        let mut dirty = false;
        if self.sw_running {
            self.sw_elapsed += dt as f64;
            if *active_kind == PanelKind::Stopwatch {
                dirty = true;
            }
        }
        if self.pomo_running {
            self.pomo_remaining -= dt as f64;
            if self.pomo_remaining <= 0.0 {
                if !self.pomo_in_break {
                    self.pomo_in_break = true;
                    let is_long = self.pomo_round % 4 == 0;
                    self.pomo_remaining =
                        (if is_long { self.pomo_break_mins * 3 } else { self.pomo_break_mins } * 60)
                            as f64;
                } else {
                    self.pomo_in_break = false;
                    self.pomo_round += 1;
                    self.pomo_remaining = (self.pomo_work_mins * 60) as f64;
                }
            }
            if *active_kind == PanelKind::Pomodoro {
                dirty = true;
            }
        }
        if *active_kind == PanelKind::ColorPicker && self.picker_live {
            if let Some(rgb) = sample_cursor_pixel() {
                if rgb != self.picker_rgb {
                    self.picker_rgb = rgb;
                    dirty = true;
                }
            }
        }
        dirty
    }
}

fn countdowns_path() -> std::path::PathBuf {
    crate::config::app_data_dir().join("countdowns.json")
}

pub fn load_countdowns() -> Vec<CountdownEntry> {
    std::fs::read_to_string(countdowns_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_countdowns(list: &[CountdownEntry]) {
    if let Ok(json) = serde_json::to_string_pretty(list) {
        let _ = std::fs::write(countdowns_path(), json);
    }
}

pub fn parse_countdown_input(raw: &str) -> Option<CountdownEntry> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let today = Local::now().date_naive();
    // Try explicit YYYY-MM-DD at end
    let toks: Vec<&str> = s.split_whitespace().collect();
    if toks.len() >= 2 {
        if let Ok(d) = NaiveDate::parse_from_str(toks[toks.len() - 1], "%Y-%m-%d") {
            let label = toks[..toks.len() - 1].join(" ");
            if !label.is_empty() {
                return Some(CountdownEntry {
                    id: uuid::Uuid::new_v4().to_string(),
                    label,
                    date: d.format("%Y-%m-%d").to_string(),
                });
            }
        }
    }
    // Try "Label 24 Dec" / "Label Dec 24"
    if toks.len() >= 3 {
        let last2 = format!("{} {} {}", toks[toks.len() - 2], toks[toks.len() - 1], today.year());
        for fmt in ["%d %b %Y", "%b %d %Y", "%d %B %Y", "%B %d %Y"] {
            if let Ok(mut d) = NaiveDate::parse_from_str(&last2, fmt) {
                if d < today {
                    d = NaiveDate::from_ymd_opt(today.year() + 1, d.month(), d.day()).unwrap_or(d);
                }
                let label = toks[..toks.len() - 2].join(" ");
                if !label.is_empty() {
                    return Some(CountdownEntry {
                        id: uuid::Uuid::new_v4().to_string(),
                        label,
                        date: d.format("%Y-%m-%d").to_string(),
                    });
                }
            }
        }
    }
    None
}

pub fn format_stopwatch(secs: f64) -> String {
    let total_t = (secs.max(0.0) * 10.0).floor() as u64;
    let tenths = total_t % 10;
    let s = (total_t / 10) % 60;
    let m = (total_t / 600) % 60;
    let h = total_t / 36000;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{tenths}")
    } else {
        format!("{m:02}:{s:02}.{tenths}")
    }
}

pub fn format_mmss(secs: f64) -> String {
    let s = secs.max(0.0).ceil() as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

pub fn format_bytes(b: u64) -> String {
    if b >= 1_073_741_824 {
        format!("{:.2} GB", b as f64 / 1_073_741_824.0)
    } else if b >= 1_048_576 {
        format!("{:.1} MB", b as f64 / 1_048_576.0)
    } else if b >= 1024 {
        format!("{:.0} KB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}

pub fn query_recycle_bin() -> RecycleBinInfo {
    #[repr(C)]
    struct ShQueryRbInfo {
        cb_size: u32,
        i64_size: i64,
        i64_num_items: i64,
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHQueryRecycleBinW(psz_root: *const u16, info: *mut ShQueryRbInfo) -> i32;
    }
    let mut info = ShQueryRbInfo {
        cb_size: std::mem::size_of::<ShQueryRbInfo>() as u32,
        i64_size: 0,
        i64_num_items: 0,
    };
    let hr = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    if hr == 0 {
        RecycleBinInfo {
            items: info.i64_num_items.max(0) as u64,
            bytes: info.i64_size.max(0) as u64,
        }
    } else {
        RecycleBinInfo { items: 0, bytes: 0 }
    }
}

pub fn empty_recycle_bin() {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHEmptyRecycleBinW(hwnd: *mut std::ffi::c_void, psz_root: *const u16, flags: u32) -> i32;
    }
    // SHERB_NOCONFIRMATION (1) | SHERB_NOPROGRESSUI (2) | SHERB_NOSOUND (4)
    unsafe {
        let _ = SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), 0x07);
    }
}

pub fn sample_cursor_pixel() -> Option<(u8, u8, u8)> {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return None;
        }
        let hdc = GetDC(None);
        if hdc.0.is_null() {
            return None;
        }
        let px = GetPixel(hdc, pt.x, pt.y).0;
        let _ = ReleaseDC(None, hdc);
        if px == 0xFFFF_FFFF {
            return None;
        }
        Some(((px & 0xFF) as u8, ((px >> 8) & 0xFF) as u8, ((px >> 16) & 0xFF) as u8))
    }
}

pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (u16, u8, u8) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) / 2.0;
    if (max - min).abs() < 1e-5 {
        return (0, 0, (l * 100.0).round() as u8);
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if (max - rf).abs() < 1e-5 {
        (gf - bf) / d + if gf < bf { 6.0 } else { 0.0 }
    } else if (max - gf).abs() < 1e-5 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    (((h * 60.0).round() as u16) % 360, (s * 100.0).round() as u8, (l * 100.0).round() as u8)
}

pub fn get_local_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("1.1.1.1:80")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "Offline".into())
}

pub fn measure_ping_ms() -> Option<u32> {
    let start = std::time::Instant::now();
    std::net::TcpStream::connect_timeout(
        &"1.1.1.1:443".parse().ok()?,
        std::time::Duration::from_millis(1200),
    )
    .ok()?;
    Some(start.elapsed().as_millis().min(9999) as u32)
}

pub async fn fetch_currency_rates(base: &str) -> Result<CurrencyRates, String> {
    let url = format!("https://open.er-api.com/v6/latest/{base}");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("Tishrin/2.0")
        .build()
        .map_err(|e| e.to_string())?;
    let v: serde_json::Value = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?
        .json()
        .await
        .map_err(|e| format!("Invalid rates JSON: {e}"))?;
    let obj = v.get("rates").and_then(|x| x.as_object()).ok_or("Missing rates")?;
    let mut rates = HashMap::new();
    for (k, val) in obj {
        if let Some(f) = val.as_f64() {
            rates.insert(k.clone(), f);
        }
    }
    Ok(CurrencyRates {
        base: base.to_string(),
        rates,
        updated_label: Local::now().format("%H:%M").to_string(),
    })
}

/// Real moon phase illumination (0..1) and name from current UTC date.
pub fn moon_phase_info() -> (&'static str, f32) {
    let now_days = chrono::Utc::now().timestamp() as f64 / 86400.0;
    // Reference new moon: 2000-01-06 18:14 UTC (day 10962.76)
    let synodic = 29.53058867;
    let phase = ((now_days - 10962.76).rem_euclid(synodic)) / synodic;
    let illum = ((1.0 - (phase * std::f64::consts::TAU).cos()) * 0.5) as f32;
    let name = match phase {
        p if p < 0.04 || p > 0.96 => "New moon",
        p if p < 0.22 => "Waxing crescent",
        p if p < 0.28 => "First quarter",
        p if p < 0.47 => "Waxing gibbous",
        p if p < 0.53 => "Full moon",
        p if p < 0.72 => "Waning gibbous",
        p if p < 0.78 => "Last quarter",
        _ => "Waning crescent",
    };
    (name, illum)
}

pub fn format_countdown_days(date_str: &str) -> i64 {
    let today = Local::now().date_naive();
    NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map(|d| (d - today).num_days())
        .unwrap_or(0)
}

pub fn draw_stopwatch(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    p.draw_text("Stopwatch", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let cy = 88.0;
    let pct = ((ws.sw_elapsed % 60.0) / 60.0 * 100.0) as f32;
    p.arc_ring(68.0, cy, 42.0, pct, 6.0, Color::rgba(255, 255, 255, 0.10), accent);
    let txt = format_stopwatch(ws.sw_elapsed);
    p.draw_text(&txt, Rect::new(128.0, cy - 26.0, w - 146.0, 34.0), 28.0, 700, Color::WHITE, Align::Left, false);
    p.draw_text(if ws.sw_running { "Running" } else if ws.sw_elapsed > 0.0 { "Paused" } else { "Ready" }, Rect::new(128.0, cy + 8.0, 160.0, 18.0), 11.5, 500, if ws.sw_running { accent } else { Color::INK3 }, Align::Left, false);

    // Controls: Start/Stop, Lap, Reset
    let by = 148.0;
    let b1 = Rect::new(18.0, by, 108.0, 34.0);
    p.fill_rounded(b1, 17.0, if ws.sw_running { Color::ROSE } else { accent });
    p.draw_text(if ws.sw_running { "Stop" } else { "Start" }, b1, 12.0, 700, Color::rgb(16, 17, 22), Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b1, id: "sw:toggle".into(), tooltip: None });

    let b2 = Rect::new(136.0, by, 96.0, 34.0);
    p.fill_rounded(b2, 17.0, Color::CARD_HOVER);
    p.draw_text("Lap", b2, 12.0, 600, Color::WHITE, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b2, id: "sw:lap".into(), tooltip: None });

    let b3 = Rect::new(242.0, by, 96.0, 34.0);
    p.fill_rounded(b3, 17.0, Color::CARD);
    p.draw_text("Reset", b3, 12.0, 500, Color::INK2, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b3, id: "sw:reset".into(), tooltip: None });

    // Laps
    let mut ly = 198.0;
    if ws.sw_laps.is_empty() {
        p.draw_text("Press Lap while running to record splits.", Rect::new(18.0, ly + 8.0, w - 36.0, 20.0), 11.5, 400, Color::INK3, Align::Left, false);
    } else {
        for (i, lap) in ws.sw_laps.iter().rev().take(5).enumerate() {
            let num = ws.sw_laps.len() - i;
            let lr = Rect::new(18.0, ly, w - 36.0, 30.0);
            p.fill_rounded(lr, 10.0, Color::CARD);
            p.draw_text(&format!("Lap {num}"), Rect::new(lr.x + 12.0, lr.y, 100.0, lr.h), 11.5, 500, Color::INK2, Align::Left, false);
            p.draw_text(&format_stopwatch(*lap), Rect::new(lr.x + lr.w - 110.0, lr.y, 98.0, lr.h), 12.0, 600, Color::WHITE, Align::Right, false);
            ly += 36.0;
            if ly > h - 18.0 { break; }
        }
    }
}

pub fn draw_pomodoro(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    _h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    let phase = if ws.pomo_in_break {
        if ws.pomo_round % 4 == 0 { "Long break" } else { "Break" }
    } else {
        "Focus"
    };
    let total = (if ws.pomo_in_break {
        if ws.pomo_round % 4 == 0 { ws.pomo_break_mins * 3 } else { ws.pomo_break_mins }
    } else {
        ws.pomo_work_mins
    } * 60) as f64;
    let pct = ((1.0 - (ws.pomo_remaining / total.max(1.0))) * 100.0).clamp(0.0, 100.0) as f32;
    let ring_c = if ws.pomo_in_break { Color::EMERALD } else { accent };

    p.draw_text("Pomodoro", Rect::new(18.0, 14.0, 180.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    p.draw_text(&format!("Round {}", ws.pomo_round), Rect::new(w - 118.0, 14.0, 100.0, 22.0), 11.5, 500, Color::INK3, Align::Right, false);

    p.arc_ring(w * 0.5, 114.0, 56.0, pct, 7.0, Color::rgba(255, 255, 255, 0.10), ring_c);
    p.draw_text(&format_mmss(ws.pomo_remaining), Rect::new(w * 0.5 - 60.0, 92.0, 120.0, 32.0), 26.0, 700, Color::WHITE, Align::Center, false);
    p.draw_text(phase, Rect::new(w * 0.5 - 60.0, 124.0, 120.0, 18.0), 11.0, 500, ring_c, Align::Center, false);

    let b1 = Rect::new(18.0, 188.0, 160.0, 34.0);
    p.fill_rounded(b1, 17.0, ring_c);
    p.draw_text(if ws.pomo_running { "Pause" } else { "Start" }, b1, 12.0, 700, Color::rgb(16, 17, 22), Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b1, id: "pomo:toggle".into(), tooltip: None });

    let b2 = Rect::new(188.0, 188.0, 82.0, 34.0);
    p.fill_rounded(b2, 17.0, Color::CARD_HOVER);
    p.draw_text("Skip", b2, 11.5, 600, Color::WHITE, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b2, id: "pomo:skip".into(), tooltip: None });

    let b3 = Rect::new(280.0, 188.0, 82.0, 34.0);
    p.fill_rounded(b3, 17.0, Color::CARD);
    p.draw_text("Reset", b3, 11.5, 500, Color::INK2, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b3, id: "pomo:reset".into(), tooltip: None });

    // Presets
    let presets = [(25u64, 5u64, "25 / 5"), (50, 10, "50 / 10"), (15, 3, "15 / 3")];
    let pw = (w - 56.0) / 3.0;
    for (i, (wk, br, lbl)) in presets.iter().enumerate() {
        let sel = ws.pomo_work_mins == *wk && ws.pomo_break_mins == *br;
        let pr = Rect::new(18.0 + i as f32 * (pw + 10.0), 238.0, pw, 32.0);
        p.fill_rounded(pr, 12.0, if sel { accent.with_alpha(0.28) } else { Color::CARD });
        if sel {
            p.stroke_rounded(pr, 12.0, accent, 1.0);
        }
        p.draw_text(lbl, pr, 11.5, 600, Color::WHITE, Align::Center, false);
        hits.push(crate::gfx::HitRegion { rect: pr, id: format!("pomo:preset:{wk}:{br}"), tooltip: None });
    }
    p.draw_text("Every fourth break is a long one.", Rect::new(18.0, 282.0, w - 36.0, 18.0), 11.0, 400, Color::INK3, Align::Center, false);
}

pub fn draw_countdown(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    p.draw_text("Countdowns", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let ib = Rect::new(18.0, 44.0, w - 36.0, 34.0);
    p.fill_rounded(ib, 12.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 12.0, accent.with_alpha(0.45), 1.0);
    let disp = if ws.cd_input.is_empty() {
        "Holiday 24 Dec (or 2027-01-15), Enter…"
    } else {
        &ws.cd_input
    };
    p.draw_text(disp, Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h), 11.5, 500, if ws.cd_input.is_empty() { Color::INK3 } else { Color::WHITE }, Align::Left, false);

    let mut cy = 92.0;
    if ws.countdowns.is_empty() {
        p.draw_text("No countdowns yet. Type above & press Enter.", Rect::new(18.0, cy + 16.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
    } else {
        for (i, c) in ws.countdowns.iter().take(6).enumerate() {
            let days = format_countdown_days(&c.date);
            let r = Rect::new(18.0, cy, w - 36.0, 44.0);
            p.fill_rounded(r, 12.0, if i == 0 { accent.with_alpha(0.18) } else { Color::CARD });
            let d_txt = if days == 0 { "Today!".into() } else if days > 0 { format!("{days}d") } else { format!("{}d ago", -days) };
            p.draw_text(&d_txt, Rect::new(r.x + 12.0, r.y, 70.0, r.h), 17.0, 700, if i == 0 { accent } else { Color::WHITE }, Align::Left, false);
            p.draw_text(&c.label, Rect::new(r.x + 86.0, r.y + 4.0, r.w - 128.0, 20.0), 12.5, 600, Color::WHITE, Align::Left, false);
            p.draw_text(&c.date, Rect::new(r.x + 86.0, r.y + 23.0, r.w - 128.0, 16.0), 10.0, 400, Color::INK3, Align::Left, false);
            let xr = Rect::new(r.x + r.w - 32.0, r.y + 10.0, 24.0, 24.0);
            p.draw_text("×", xr, 14.0, 600, Color::INK3, Align::Center, false);
            hits.push(crate::gfx::HitRegion { rect: xr, id: format!("cd:del:{}", c.id), tooltip: Some("Remove".into()) });
            cy += 50.0;
            if cy > h - 22.0 { break; }
        }
    }
}

pub fn draw_todos(
    p: &mut Painter,
    ws: &WidgetsUiState,
    state: &Arc<AppState>,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    let items = state.db.list_todos().unwrap_or_default();
    let open = items.iter().filter(|t| !t.done).count();
    p.draw_text(&format!("To-dos ({open} open)"), Rect::new(18.0, 14.0, 240.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);

    let ib = Rect::new(18.0, 44.0, w - 36.0, 34.0);
    p.fill_rounded(ib, 12.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 12.0, accent.with_alpha(0.45), 1.0);
    let disp = if ws.todo_input.is_empty() { "Something else to do, then Enter…" } else { &ws.todo_input };
    p.draw_text(disp, Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h), 11.5, 500, if ws.todo_input.is_empty() { Color::INK3 } else { Color::WHITE }, Align::Left, false);

    let mut cy = 92.0;
    for t in items.iter().take(7) {
        let r = Rect::new(18.0, cy, w - 36.0, 38.0);
        p.fill_rounded(r, 11.0, Color::CARD);
        let chk = Rect::new(r.x + 10.0, r.y + 10.0, 18.0, 18.0);
        if t.done {
            p.fill_rounded(chk, 9.0, accent);
            p.draw_text("✓", chk, 11.0, 700, Color::rgb(16, 17, 22), Align::Center, false);
        } else {
            p.stroke_rounded(chk, 9.0, Color::INK3, 1.3);
        }
        p.draw_text(&t.text, Rect::new(r.x + 36.0, r.y, r.w - 72.0, r.h), 12.0, 500, if t.done { Color::INK3 } else { Color::WHITE }, Align::Left, false);
        hits.push(crate::gfx::HitRegion { rect: Rect::new(r.x, r.y, r.w - 34.0, r.h), id: format!("todo:tog:{}", t.id), tooltip: None });
        let xr = Rect::new(r.x + r.w - 32.0, r.y + 7.0, 24.0, 24.0);
        p.draw_text("×", xr, 14.0, 600, Color::INK3, Align::Center, false);
        hits.push(crate::gfx::HitRegion { rect: xr, id: format!("todo:del:{}", t.id), tooltip: None });
        cy += 44.0;
        if cy > h - 18.0 { break; }
    }
}

pub fn draw_notes(
    p: &mut Painter,
    ws: &WidgetsUiState,
    state: &Arc<AppState>,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    let notes = state.db.list_notes().unwrap_or_default();
    p.draw_text("Notes", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    p.draw_text("Click note to copy", Rect::new(w - 150.0, 16.0, 132.0, 18.0), 10.5, 400, Color::INK3, Align::Right, false);

    let ib = Rect::new(18.0, 44.0, w - 36.0, 34.0);
    p.fill_rounded(ib, 12.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 12.0, accent.with_alpha(0.45), 1.0);
    let disp = if ws.note_input.is_empty() { "Quick note, then Enter…" } else { &ws.note_input };
    p.draw_text(disp, Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h), 11.5, 500, if ws.note_input.is_empty() { Color::INK3 } else { Color::WHITE }, Align::Left, false);

    let mut cy = 92.0;
    if notes.is_empty() {
        p.draw_text("No notes saved yet.", Rect::new(18.0, cy + 16.0, w - 36.0, 20.0), 12.0, 400, Color::INK3, Align::Center, false);
    } else {
        for n in notes.iter().take(6) {
            let r = Rect::new(18.0, cy, w - 36.0, 44.0);
            p.fill_rounded(r, 11.0, Color::CARD);
            p.draw_text(&n.text, Rect::new(r.x + 12.0, r.y + 4.0, r.w - 48.0, r.h - 8.0), 11.5, 500, Color::WHITE, Align::Left, true);
            hits.push(crate::gfx::HitRegion { rect: Rect::new(r.x, r.y, r.w - 34.0, r.h), id: format!("note:copy:{}", n.id), tooltip: Some("Copy".into()) });
            let xr = Rect::new(r.x + r.w - 32.0, r.y + 10.0, 24.0, 24.0);
            p.draw_text("×", xr, 14.0, 600, Color::INK3, Align::Center, false);
            hits.push(crate::gfx::HitRegion { rect: xr, id: format!("note:del:{}", n.id), tooltip: None });
            cy += 50.0;
            if cy > h - 18.0 { break; }
        }
    }
}

pub fn draw_recycle_bin(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    _h: f32,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    p.draw_text("Recycle Bin", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    p.draw_text(&format!("{}", ws.recycle.items), Rect::new(18.0, 50.0, 140.0, 42.0), 34.0, 700, Color::WHITE, Align::Left, false);
    p.draw_text(
        &format!("items · {}", format_bytes(ws.recycle.bytes)),
        Rect::new(18.0, 94.0, w - 36.0, 20.0),
        12.5,
        500,
        Color::INK2,
        Align::Left,
        false,
    );
    let b1 = Rect::new(18.0, 134.0, 110.0, 34.0);
    p.fill_rounded(b1, 17.0, Color::CARD_HOVER);
    p.draw_text("Open", b1, 12.0, 600, Color::WHITE, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: b1, id: "rb:open".into(), tooltip: None });

    let b2 = Rect::new(138.0, 134.0, 118.0, 34.0);
    p.fill_rounded(b2, 17.0, if ws.recycle.items > 0 { Color::ROSE.with_alpha(0.28) } else { Color::CARD });
    p.draw_text("Empty", b2, 12.0, 600, if ws.recycle.items > 0 { Color::ROSE } else { Color::INK3 }, Align::Center, false);
    if ws.recycle.items > 0 {
        hits.push(crate::gfx::HitRegion { rect: b2, id: "rb:empty".into(), tooltip: Some("Permanently empty Recycle Bin".into()) });
    }
}

pub fn draw_device_batteries(
    p: &mut Painter,
    state: &Arc<AppState>,
    w: f32,
    h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    let devs = state.data.lock().unwrap().bt_devices.clone();
    p.draw_text("Device batteries", Rect::new(18.0, 14.0, 240.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let mut cy = 48.0;
    if devs.is_empty() {
        p.draw_text("No Bluetooth devices connected right now.", Rect::new(18.0, cy + 14.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Left, false);
    } else {
        for dev in devs.iter().take(5) {
            let r = Rect::new(18.0, cy, w - 36.0, 50.0);
            p.fill_rounded(r, 12.0, Color::CARD);
            p.draw_text(&dev.name, Rect::new(r.x + 12.0, r.y + 6.0, r.w - 92.0, 20.0), 12.5, 600, Color::WHITE, Align::Left, false);
            let sub = if dev.connected { "Connected" } else { "Paired" };
            p.draw_text(sub, Rect::new(r.x + 12.0, r.y + 26.0, 140.0, 16.0), 10.5, 400, if dev.connected { Color::EMERALD } else { Color::INK3 }, Align::Left, false);
            if let Some(pct) = dev.battery_left.or(dev.battery_right).or(dev.battery_case) {
                p.draw_text(&format!("{pct}%"), Rect::new(r.x + r.w - 64.0, r.y + 8.0, 52.0, 18.0), 13.0, 700, accent, Align::Right, false);
                let br = Rect::new(r.x + r.w - 64.0, r.y + 30.0, 52.0, 6.0);
                p.fill_rounded(br, 3.0, Color::rgba(255, 255, 255, 0.12));
                p.fill_rounded(Rect::new(br.x, br.y, (br.w * pct as f32 / 100.0).max(4.0), br.h), 3.0, accent);
            } else {
                p.draw_text("—", Rect::new(r.x + r.w - 50.0, r.y, 38.0, r.h), 13.0, 500, Color::INK3, Align::Right, false);
            }
            cy += 58.0;
            if cy > h - 54.0 { break; }
        }
    }
    let btn = Rect::new(18.0, h - 46.0, 160.0, 30.0);
    p.fill_rounded(btn, 15.0, Color::CARD_HOVER);
    p.draw_text("Bluetooth in Windows", btn, 11.0, 500, Color::INK2, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: btn, id: "open:bt_settings".into(), tooltip: None });
}

pub fn draw_weather_full(p: &mut Painter, state: &Arc<AppState>, w: f32, _h: f32, accent: Color) {
    let weather = state.data.lock().unwrap().weather.clone();
    let Some(wd) = weather else {
        p.draw_text("Weather", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Fetching Open-Meteo forecast…", Rect::new(18.0, 60.0, w - 36.0, 24.0), 12.5, 400, Color::INK3, Align::Left, false);
        return;
    };
    p.draw_text(&wd.city, Rect::new(18.0, 14.0, 220.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    if let Some(aqi) = wd.aqi {
        let (lbl, col) = if aqi <= 50 { ("Good", Color::EMERALD) } else if aqi <= 100 { ("Fair", Color::AMBER) } else { ("Poor", Color::ROSE) };
        let ar = Rect::new(w - 118.0, 14.0, 100.0, 22.0);
        p.fill_rounded(ar, 11.0, col.with_alpha(0.20));
        p.draw_text(&format!("AQI {aqi} · {lbl}"), ar, 10.5, 600, col, Align::Center, false);
    }

    p.draw_text(&format!("{:.0}°", wd.temp_c), Rect::new(18.0, 42.0, 92.0, 48.0), 38.0, 700, Color::WHITE, Align::Left, false);
    p.draw_text(&wd.condition, Rect::new(112.0, 48.0, w - 130.0, 20.0), 13.5, 600, Color::WHITE, Align::Left, false);
    p.draw_text(
        &format!("Feels {:.0}° · {}% hum · {:.0} km/h", wd.feels_like_c, wd.humidity, wd.wind_kph),
        Rect::new(112.0, 68.0, w - 130.0, 18.0),
        11.0,
        400,
        Color::INK2,
        Align::Left,
        false,
    );

    // Solar & Moon mini card
    let (mname, millum) = moon_phase_info();
    let sm = Rect::new(18.0, 100.0, w - 36.0, 40.0);
    p.fill_rounded(sm, 12.0, Color::CARD);
    p.draw_text(
        &format!("Sunrise {}   ·   Sunset {}", wd.sunrise, wd.sunset),
        Rect::new(sm.x + 12.0, sm.y + 4.0, sm.w - 24.0, 17.0),
        11.0,
        500,
        Color::GOLD,
        Align::Left,
        false,
    );
    p.draw_text(
        &format!("Moon: {mname} ({:.0}% lit)", millum * 100.0),
        Rect::new(sm.x + 12.0, sm.y + 20.0, sm.w - 24.0, 16.0),
        10.5,
        400,
        Color::INK2,
        Align::Left,
        false,
    );

    // Hourly strip
    p.draw_text("Next hours", Rect::new(18.0, 150.0, 160.0, 16.0), 11.0, 600, Color::INK3, Align::Left, false);
    let hrs: Vec<_> = wd.hourly.iter().take(6).collect();
    if !hrs.is_empty() {
        let hw = (w - 36.0) / hrs.len() as f32;
        for (i, hr) in hrs.iter().enumerate() {
            let hr_r = Rect::new(18.0 + i as f32 * hw, 168.0, hw - 4.0, 46.0);
            p.fill_rounded(hr_r, 10.0, Color::CARD);
            p.draw_text(&hr.label, Rect::new(hr_r.x, hr_r.y + 6.0, hr_r.w, 14.0), 9.5, 500, Color::INK3, Align::Center, false);
            p.draw_text(&format!("{:.0}°", hr.temp_c), Rect::new(hr_r.x, hr_r.y + 22.0, hr_r.w, 18.0), 12.5, 700, Color::WHITE, Align::Center, false);
        }
    }

    // 7-day forecast range bars
    p.draw_text("7-day forecast", Rect::new(18.0, 224.0, 160.0, 16.0), 11.0, 600, Color::INK3, Align::Left, false);
    let min_all = wd.daily.iter().map(|d| d.min_c).fold(f32::MAX, f32::min);
    let max_all = wd.daily.iter().map(|d| d.max_c).fold(f32::MIN, f32::max);
    let span = (max_all - min_all).max(1.0);
    let mut dy = 244.0;
    for d in wd.daily.iter().take(7) {
        p.draw_text(&d.day, Rect::new(18.0, dy, 54.0, 22.0), 11.5, 500, Color::WHITE, Align::Left, false);
        p.draw_text(&format!("{:.0}°", d.min_c), Rect::new(72.0, dy, 36.0, 22.0), 11.0, 500, Color::INK3, Align::Right, false);
        let bx = 116.0;
        let bw = w - 178.0;
        p.fill_rounded(Rect::new(bx, dy + 8.0, bw, 6.0), 3.0, Color::rgba(255, 255, 255, 0.10));
        let lx = bx + ((d.min_c - min_all) / span) * bw;
        let rx = bx + ((d.max_c - min_all) / span) * bw;
        p.fill_rounded(Rect::new(lx, dy + 8.0, (rx - lx).max(6.0), 6.0), 3.0, accent);
        p.draw_text(&format!("{:.0}°", d.max_c), Rect::new(w - 56.0, dy, 38.0, 22.0), 11.5, 600, Color::WHITE, Align::Right, false);
        dy += 26.0;
    }
}

pub fn draw_units(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    _h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    p.draw_text("Unit converter", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let cats = ["Length", "Weight", "Speed", "Temp", "Data"];
    let cw = (w - 52.0) / 5.0;
    for (i, c) in cats.iter().enumerate() {
        let cr = Rect::new(18.0 + i as f32 * (cw + 4.0), 44.0, cw, 26.0);
        let sel = ws.unit_cat == i;
        p.fill_rounded(cr, 13.0, if sel { accent } else { Color::CARD });
        p.draw_text(c, cr, 10.5, 600, if sel { Color::rgb(16, 17, 22) } else { Color::INK2 }, Align::Center, false);
        hits.push(crate::gfx::HitRegion { rect: cr, id: format!("unit:cat:{i}"), tooltip: None });
    }
    let ib = Rect::new(18.0, 82.0, w - 36.0, 36.0);
    p.fill_rounded(ib, 12.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 12.0, accent.with_alpha(0.45), 1.0);
    let unit_lbl = match ws.unit_cat { 0 => "km", 1 => "kg", 2 => "km/h", 3 => "°C", _ => "GB" };
    p.draw_text(&format!("{}  {unit_lbl}", ws.unit_input), Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h), 15.0, 700, Color::WHITE, Align::Left, false);
    let val: f64 = ws.unit_input.trim().parse().unwrap_or(0.0);
    let rows: Vec<(String, String)> = match ws.unit_cat {
        0 => vec![
            ("Meters".into(), format!("{:.1} m", val * 1000.0)),
            ("Miles".into(), format!("{:.4} mi", val * 0.621371)),
            ("Feet".into(), format!("{:.1} ft", val * 3280.84)),
            ("Yards".into(), format!("{:.1} yd", val * 1093.61)),
            ("Inches".into(), format!("{:.0} in", val * 39370.1)),
        ],
        1 => vec![
            ("Grams".into(), format!("{:.0} g", val * 1000.0)),
            ("Pounds".into(), format!("{:.3} lb", val * 2.20462)),
            ("Ounces".into(), format!("{:.2} oz", val * 35.274)),
            ("Stone".into(), format!("{:.3} st", val * 0.157473)),
        ],
        2 => vec![
            ("mph".into(), format!("{:.2} mph", val * 0.621371)),
            ("m/s".into(), format!("{:.2} m/s", val / 3.6)),
            ("Knots".into(), format!("{:.2} kn", val * 0.539957)),
        ],
        3 => vec![
            ("Fahrenheit".into(), format!("{:.1} °F", val * 9.0 / 5.0 + 32.0)),
            ("Kelvin".into(), format!("{:.2} K", val + 273.15)),
        ],
        _ => vec![
            ("Megabytes".into(), format!("{:.0} MB", val * 1024.0)),
            ("Terabytes".into(), format!("{:.4} TB", val / 1024.0)),
            ("Gibibytes".into(), format!("{:.3} GiB", val * 0.931323)),
        ],
    };
    let mut cy = 132.0;
    for (k, v) in rows {
        let r = Rect::new(18.0, cy, w - 36.0, 34.0);
        p.fill_rounded(r, 10.0, Color::CARD);
        p.draw_text(&k, Rect::new(r.x + 12.0, r.y, 120.0, r.h), 12.0, 500, Color::INK2, Align::Left, false);
        p.draw_text(&v, Rect::new(r.x + r.w - 150.0, r.y, 138.0, r.h), 13.0, 700, Color::WHITE, Align::Right, false);
        cy += 40.0;
    }
}

pub fn draw_currency(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    _h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    p.draw_text("Currency", Rect::new(18.0, 14.0, 180.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    if let Some(ref cr) = ws.cur_rates {
        p.draw_text(&format!("Live · {}", cr.updated_label), Rect::new(w - 130.0, 16.0, 112.0, 18.0), 10.5, 500, Color::EMERALD, Align::Right, false);
    } else if ws.cur_loading {
        p.draw_text("Loading…", Rect::new(w - 120.0, 16.0, 102.0, 18.0), 10.5, 500, accent, Align::Right, false);
    }
    let ib = Rect::new(18.0, 46.0, w - 36.0, 36.0);
    p.fill_rounded(ib, 12.0, Color::rgba(255, 255, 255, 0.08));
    p.stroke_rounded(ib, 12.0, accent.with_alpha(0.45), 1.0);
    p.draw_text(&format!("{}  {}", ws.cur_amount, CURRENCIES[ws.cur_from]), Rect::new(ib.x + 12.0, ib.y, ib.w - 24.0, ib.h), 15.0, 700, Color::WHITE, Align::Left, false);

    // Base currency chips
    let cw = (w - 56.0) / 6.0;
    for (i, c) in CURRENCIES.iter().enumerate() {
        let cr = Rect::new(18.0 + i as f32 * (cw + 4.0), 92.0, cw, 26.0);
        let sel = ws.cur_from == i;
        p.fill_rounded(cr, 13.0, if sel { accent } else { Color::CARD });
        p.draw_text(c, cr, 10.5, 600, if sel { Color::rgb(16, 17, 22) } else { Color::INK2 }, Align::Center, false);
        hits.push(crate::gfx::HitRegion { rect: cr, id: format!("cur:from:{i}"), tooltip: None });
    }

    let amt: f64 = ws.cur_amount.trim().parse().unwrap_or(0.0);
    let mut cy = 132.0;
    if let Some(ref cr) = ws.cur_rates {
        let from_rate = cr.rates.get(CURRENCIES[ws.cur_from]).copied().unwrap_or(1.0).max(0.0001);
        for (i, code) in CURRENCIES.iter().enumerate() {
            if i == ws.cur_from { continue; }
            let to_rate = cr.rates.get(*code).copied().unwrap_or(1.0);
            let out = amt * (to_rate / from_rate);
            let r = Rect::new(18.0, cy, w - 36.0, 34.0);
            p.fill_rounded(r, 10.0, Color::CARD);
            p.draw_text(code, Rect::new(r.x + 12.0, r.y, 70.0, r.h), 12.5, 700, Color::WHITE, Align::Left, false);
            p.draw_text(&format!("{out:.2}"), Rect::new(r.x + r.w - 150.0, r.y, 138.0, r.h), 13.5, 700, accent, Align::Right, false);
            cy += 40.0;
        }
    } else {
        p.draw_text("Fetching open.er-api.com exchange rates…", Rect::new(18.0, cy + 20.0, w - 36.0, 22.0), 12.0, 400, Color::INK3, Align::Center, false);
    }
}

pub fn draw_color_picker(
    p: &mut Painter,
    ws: &WidgetsUiState,
    w: f32,
    _h: f32,
    accent: Color,
    hits: &mut Vec<crate::gfx::HitRegion>,
) {
    let (r, g, b) = ws.picker_rgb;
    let hex = format!("#{r:02X}{g:02X}{b:02X}");
    let (h_deg, s_pct, l_pct) = rgb_to_hsl(r, g, b);
    p.draw_text("Colour picker", Rect::new(18.0, 14.0, 200.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    let sw = Rect::new(18.0, 48.0, 88.0, 88.0);
    p.fill_rounded(sw, 18.0, Color::rgb(r, g, b));
    p.stroke_rounded(sw, 18.0, Color::rgba(255, 255, 255, 0.35), 1.5);

    p.draw_text(&hex, Rect::new(122.0, 52.0, w - 140.0, 32.0), 26.0, 700, Color::WHITE, Align::Left, false);
    p.draw_text(&format!("RGB({r}, {g}, {b})"), Rect::new(122.0, 88.0, w - 140.0, 18.0), 12.0, 500, Color::INK2, Align::Left, false);
    p.draw_text(&format!("HSL({h_deg}°, {s_pct}%, {l_pct}%)"), Rect::new(122.0, 108.0, w - 140.0, 18.0), 12.0, 500, Color::INK2, Align::Left, false);

    let btn = Rect::new(18.0, 152.0, 162.0, 34.0);
    p.fill_rounded(btn, 17.0, if ws.picker_live { accent } else { Color::CARD_HOVER });
    p.draw_text(if ws.picker_live { "Freeze & Copy HEX" } else { "Resume Eyedropper" }, btn, 11.5, 700, if ws.picker_live { Color::rgb(16, 17, 22) } else { Color::WHITE }, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: btn, id: "pick:toggle".into(), tooltip: None });

    let cp = Rect::new(190.0, 152.0, 104.0, 34.0);
    p.fill_rounded(cp, 17.0, Color::CARD);
    p.draw_text("Copy HEX", cp, 11.5, 600, Color::WHITE, Align::Center, false);
    hits.push(crate::gfx::HitRegion { rect: cp, id: "pick:copy".into(), tooltip: None });

    if !ws.picker_history.is_empty() {
        p.draw_text("Saved swatches (click to copy)", Rect::new(18.0, 200.0, w - 36.0, 16.0), 10.5, 500, Color::INK3, Align::Left, false);
        for (i, &(sr, sg, sb)) in ws.picker_history.iter().rev().take(8).enumerate() {
            let sr_rect = Rect::new(18.0 + i as f32 * 39.0, 222.0, 32.0, 32.0);
            p.fill_rounded(sr_rect, 10.0, Color::rgb(sr, sg, sb));
            p.stroke_rounded(sr_rect, 10.0, Color::rgba(255, 255, 255, 0.25), 1.0);
            hits.push(crate::gfx::HitRegion {
                rect: sr_rect,
                id: format!("pick:hex:#{sr:02X}{sg:02X}{sb:02X}"),
                tooltip: Some(format!("#{sr:02X}{sg:02X}{sb:02X}")),
            });
        }
    }
}

pub fn draw_progress(p: &mut Painter, ws: &WidgetsUiState, state: &Arc<AppState>, w: f32, _h: f32, accent: Color) {
    let now = Local::now();
    let secs_today = now.hour() as f32 * 3600.0 + now.minute() as f32 * 60.0 + now.second() as f32;
    let day_pct = secs_today / 86400.0 * 100.0;
    let days_in_month = match now.month() {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31.0,
        4 | 6 | 9 | 11 => 30.0,
        _ => if now.year() % 4 == 0 && (now.year() % 100 != 0 || now.year() % 400 == 0) { 29.0 } else { 28.0 },
    };
    let month_pct = (now.day() as f32 - 1.0 + secs_today / 86400.0) / days_in_month * 100.0;
    let days_in_year = if now.year() % 4 == 0 && (now.year() % 100 != 0 || now.year() % 400 == 0) { 366.0 } else { 365.0 };
    let year_pct = (now.ordinal() as f32 - 1.0 + secs_today / 86400.0) / days_in_year * 100.0;

    let uptime_s = state.data.lock().unwrap().telemetry.as_ref().map(|t| t.uptime_secs).unwrap_or(0);
    let uh = uptime_s / 3600;
    let um = (uptime_s % 3600) / 60;

    p.draw_text("Time & Connection", Rect::new(18.0, 14.0, 220.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
    p.draw_text(&format!("W{}", now.iso_week().week()), Rect::new(w - 90.0, 16.0, 72.0, 18.0), 11.5, 600, accent, Align::Right, false);

    let rows = [
        ("Today", day_pct, format!("{:.0}% · {:.0}h left", day_pct, (86400.0 - secs_today) / 3600.0)),
        ("Month", month_pct, format!("{:.0}% · {:.0}d left", month_pct, (days_in_month - now.day() as f32).max(0.0))),
        ("Year", year_pct, format!("{:.0}% · {:.0}d left", year_pct, (days_in_year - now.ordinal() as f32).max(0.0))),
    ];
    let mut cy = 50.0;
    for (lbl, pct, sub) in rows {
        let r = Rect::new(18.0, cy, w - 36.0, 44.0);
        p.fill_rounded(r, 12.0, Color::CARD);
        p.draw_text(lbl, Rect::new(r.x + 12.0, r.y + 6.0, 120.0, 18.0), 12.5, 600, Color::WHITE, Align::Left, false);
        p.draw_text(&sub, Rect::new(r.x + r.w - 140.0, r.y + 6.0, 128.0, 18.0), 10.5, 500, Color::INK2, Align::Right, false);
        let br = Rect::new(r.x + 12.0, r.y + 29.0, r.w - 24.0, 6.0);
        p.fill_rounded(br, 3.0, Color::rgba(255, 255, 255, 0.10));
        p.fill_rounded(Rect::new(br.x, br.y, (br.w * pct / 100.0).max(4.0), br.h), 3.0, accent);
        cy += 52.0;
    }

    let info = Rect::new(18.0, cy + 4.0, w - 36.0, 64.0);
    p.fill_rounded(info, 12.0, Color::CARD);
    p.draw_text(&format!("Uptime: {uh}h {um}m"), Rect::new(info.x + 12.0, info.y + 10.0, info.w - 24.0, 20.0), 12.0, 600, Color::WHITE, Align::Left, false);
    let ping_s = ws.ping_ms.map(|m| format!("{m} ms")).unwrap_or_else(|| "—".into());
    p.draw_text(&format!("Local IP: {}   ·   Ping 1.1.1.1: {ping_s}", ws.local_ip), Rect::new(info.x + 12.0, info.y + 34.0, info.w - 24.0, 20.0), 11.0, 500, Color::INK2, Align::Left, false);
}

#[allow(dead_code)]
pub fn start_quick_timer(state: &Arc<AppState>, secs: u64, label: &str) {
    state.data.lock().unwrap().timer = Some(ActiveTimer {
        total_secs: secs,
        remaining_secs: secs,
        label: label.into(),
        running: true,
    });
}
