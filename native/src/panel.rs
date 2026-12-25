use crate::models::ThemePalette;
use crate::{media, search, system, win32};
use crate::bar::BAR_HEIGHT;
use crate::gfx::{Align, Color, GfxContext, HitRegion, LayeredSurface, Painter, Rect};
use crate::state::{
    format_compact_tokens, format_reset_day_time, ActiveTimer, AppState, PanelKind, MASCOT_IDLE,
    MASCOT_IDLE_LIGHT,
};
use std::sync::Arc;
use windows::Win32::Foundation::HWND;

pub struct PanelView {
    pub surface: LayeredSurface,
    pub hits: Vec<HitRegion>,
    pub kind: PanelKind,
    pub anchor_cx: i32,
    pub hover_id: Option<String>,
    pub search_query: String,
    pub search_selected: usize,
    pub cal_input: String,
    pub settings_tab: usize, // 0=General, 1=Quick, 2=Widgets, 3=About
    pub anim_alpha: u8,
    pub anim_t: f32,
    pub closing: bool,
    pub origin_pill_w: f32,
    pub from_w: f32,
    pub from_h: f32,
    pub slide_from_top: bool,
    pub dragging_vol: bool,
    pub dragging_bri: bool,
    pub wp_scroll_y: f32,
    pub wp_max_scroll: f32,
    pub alerts_scroll_y: f32,
    pub alerts_max_scroll: f32,
    pub alerts_filter: u8, // 0=All, 1=Active, 2=Muted
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl PanelView {
    pub fn new(gfx: &GfxContext) -> Result<Self, String> {
        Ok(Self {
            surface: LayeredSurface::new(gfx, 400, 480)?,
            hits: Vec::new(),
            kind: PanelKind::None,
            anchor_cx: 960,
            hover_id: None,
            search_query: String::new(),
            search_selected: 0,
            cal_input: String::new(),
            settings_tab: 0,
            anim_alpha: 255,
            anim_t: 1.0,
            closing: false,
            origin_pill_w: 170.0,
            from_w: 170.0,
            from_h: 36.0,
            slide_from_top: true,
            dragging_vol: false,
            dragging_bri: false,
            wp_scroll_y: 0.0,
            wp_max_scroll: 0.0,
            alerts_scroll_y: 0.0,
            alerts_max_scroll: 0.0,
            alerts_filter: 0,
            x: 0,
            y: BAR_HEIGHT + 8,
            w: 400,
            h: 480,
        })
    }

    pub fn panel_size(&self, state: &Arc<AppState>) -> (i32, i32) {
        let d = state.data.lock().unwrap();
        match self.kind {
            PanelKind::None => (1, 1),
            PanelKind::AiUsage => (392, 496),
            PanelKind::Cpu => (400, 520),
            PanelKind::Memory => (400, 492),
            PanelKind::Network => (392, 412),
            PanelKind::Gpu => (388, 308),
            PanelKind::Temp => {
                let n = d
                    .telemetry
                    .as_ref()
                    .map(|t| t.temps.len() as i32)
                    .unwrap_or(2)
                    .max(1);
                (372, (164 + n * 44).clamp(248, 420))
            }
            PanelKind::Disk => (376, 232),
            PanelKind::QuickControls => {
                let c = &d.config;
                let has_bat = d.controls.as_ref().and_then(|x| x.battery_percent).is_some();
                let show_tiles = c.qc_show_wifi || c.qc_show_bluetooth;
                let show_bri = c.qc_brightness_mode == "show"
                    || (c.qc_brightness_mode == "auto" && system::controls::is_brightness_supported());
                let show_bat = c.qc_battery_mode == "show"
                    || (c.qc_battery_mode == "auto" && has_bat);
                let rows = if c.qc_actions.is_empty() { 0 } else { (c.qc_actions.len() as i32 + 4) / 5 };
                let mut h = 92;
                if show_tiles { h += 116; }
                if show_bri { h += 44; }
                if c.qc_show_volume { h += 44; }
                if show_bat { h += 68; }
                if rows > 0 { h += rows * 72 + 12; }
                (372, h.clamp(150, 620))
            }
            PanelKind::AudioOutputs => (372, 320),
            PanelKind::Home => (412, 520),
            PanelKind::Search => {
                // Keep ONE stable swapchain height while typing (zero DXGI resize stutter per keystroke!)
                if self.search_query.trim().is_empty() {
                    (480, 214)
                } else {
                    (480, 446)
                }
            }
            PanelKind::Wallpaper => (560, 430),
            PanelKind::Settings => (560, 548),
            PanelKind::Calendar => (544, 412),
            PanelKind::Alerts => (408, 496),
            PanelKind::Stopwatch => (368, 396),
            PanelKind::Pomodoro => (380, 318),
            PanelKind::Countdown => (380, 412),
            PanelKind::Todos => (392, 420),
            PanelKind::Notes => (392, 412),
            PanelKind::RecycleBin => (320, 186),
            PanelKind::DeviceBatteries => (376, 360),
            PanelKind::Weather => (410, 444),
            PanelKind::Units => (372, 344),
            PanelKind::Currency => (372, 348),
            PanelKind::ColorPicker => (360, 274),
            PanelKind::Progress => (380, 290),
            PanelKind::Headlines => (420, 424),
            PanelKind::Markets => (384, 388),
            PanelKind::Github => (396, 286),
            PanelKind::Connectors => (432, 386),
        }
    }

    pub fn open(&mut self, kind: PanelKind, anchor_cx: i32, state: &Arc<AppState>) {
        // If already open, morph seamlessly from previous panel dimensions instead of snapping from pill!
        if self.kind != PanelKind::None && !self.closing {
            self.from_w = self.w.max(120) as f32;
            self.from_h = self.h.max(36) as f32;
        } else {
            self.from_w = self.origin_pill_w.max(120.0);
            self.from_h = 36.0;
        }
        self.kind = kind.clone();
        self.anchor_cx = anchor_cx;
        self.closing = false;
        self.anim_t = 0.0;
        self.anim_alpha = 20;
        self.slide_from_top = state.data.lock().unwrap().config.bar_position != "bottom";
        if kind == PanelKind::Search {
            self.search_query.clear();
            self.search_selected = 0;
        }
        if kind == PanelKind::QuickControls {
            state.refresh_controls();
        }
        if kind == PanelKind::AiUsage {
            state.refresh_ai_usage();
        }
        if kind == PanelKind::Wallpaper {
            self.wp_scroll_y = 0.0;
            let tab = state.data.lock().unwrap().wallpaper_tab;
            if tab == 0 {
                state.load_wallhaven(String::new(), "Top".into());
            } else {
                state.load_wallpaper_history();
            }
        }
        if kind == PanelKind::RecycleBin {
            state.data.lock().unwrap().widgets_ui.recycle = crate::widgets_ui::query_recycle_bin();
        }
        if kind == PanelKind::Currency {
            let need = state.data.lock().unwrap().widgets_ui.cur_rates.is_none();
            if need {
                state.refresh_currency();
            }
        }
        if kind == PanelKind::Progress {
            state.refresh_ping_ip();
        }
        if kind == PanelKind::ColorPicker {
            state.data.lock().unwrap().widgets_ui.picker_live = true;
        }
        if kind == PanelKind::Headlines {
            if state.data.lock().unwrap().extra.headlines.is_empty() {
                state.refresh_headlines();
            }
        }
        if kind == PanelKind::Markets {
            if state.data.lock().unwrap().extra.markets.is_empty() {
                state.refresh_markets();
            }
        }
        if kind == PanelKind::Github {
            let user = state.data.lock().unwrap().config.github_username.clone();
            if !user.is_empty() && state.data.lock().unwrap().extra.github.is_none() {
                state.refresh_github(user);
            }
        }
        if kind == PanelKind::Connectors {
            let prov = {
                let d = state.data.lock().unwrap();
                crate::widgets_extra::CONNECTORS[d.extra.connector_idx].0.to_string()
            };
            state.refresh_connector(prov);
        }
    }

    pub fn start_close(&mut self) -> bool {
        if self.kind == PanelKind::None || self.closing {
            return false;
        }
        self.closing = true;
        self.from_w = self.origin_pill_w.max(120.0);
        self.from_h = 36.0;
        self.anim_t = 1.0;
        true
    }

    fn apply_morph_effects(&mut self, hwnd: HWND) {
        if !self.closing && self.anim_t >= 0.995 {
            self.anim_alpha = 255;
            rf_glass::set_effects(
                hwnd.0 as isize,
                rf_glass::GlassEffects {
                    opacity: 1.0,
                    clip_rect: None,
                    ..Default::default()
                },
            );
            return;
        }
        let t = self.anim_t.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        // Fast physical glass snap + soft elastic cushion (runs forwards on open, backwards on close!)
        let ease = 1.0 - inv * inv * inv * inv;
        let c1 = 1.25;
        let c3 = c1 + 1.0;
        let spring = if self.closing {
            ease
        } else {
            (1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)).clamp(0.0, 1.0)
        };
        // Content fades in gracefully after the glass island opens halfway
        let content_t = ((t - 0.22) / 0.78).clamp(0.0, 1.0);
        let content_alpha = content_t * content_t;
        self.anim_alpha = (content_alpha * 255.0).round().clamp(0.0, 255.0) as u8;

        let fw = self.w.max(1) as f32;
        let fh = self.h.max(1) as f32;
        let sw = self.from_w.clamp(96.0, fw.max(self.from_w));
        let sh = self.from_h.clamp(36.0, fh.max(self.from_h));
        let cur_w = (sw + (fw - sw) * ease).clamp(80.0, fw);
        let cur_h = (sh + (fh - sh) * spring).clamp(36.0, fh);
        // Anchor horizontally to the exact pill you clicked (center for notch, local x for side widgets!)
        let local_ax = ((self.anchor_cx - self.x) as f32).clamp(cur_w * 0.5, (fw - cur_w * 0.5).max(cur_w * 0.5));
        let x0 = (local_ax - cur_w * 0.5).clamp(0.0, (fw - cur_w).max(0.0));
        let x1 = (x0 + cur_w).min(fw);
        // Smooth liquid corner radius: pill-round (18px) when compact -> panel (22px) when open
        let rad = 18.0 + (22.0 - 18.0) * ease;
        rf_glass::set_options(
            hwnd.0 as isize,
            rf_glass::GlassOptions {
                dark: true,
                radius_px: Some(rad),
                cut_corners: true,
                shape: None,
                shadow: None,
            },
        );
        let clip = if self.slide_from_top {
            Some([x0, 0.0, x1, cur_h])
        } else {
            Some([x0, (fh - cur_h).max(0.0), x1, fh])
        };

        rf_glass::set_effects(
            hwnd.0 as isize,
            rf_glass::GlassEffects {
                opacity: 0.72 + 0.28 * ease,
                clip_rect: clip,
                ..Default::default()
            },
        );
    }

    /// True seamless Dynamic Island morph (returns `Some(true)` on final closing frame!).
    pub fn step_anim(&mut self, hwnd: HWND, dt: f32) -> bool {
        if self.kind == PanelKind::None {
            return false;
        }
        if self.closing {
            self.anim_t = (self.anim_t - dt / 0.30).max(0.0);
            self.apply_morph_effects(hwnd);
            self.surface.present_only(hwnd, self.x, self.y, self.anim_alpha);
            if self.anim_t <= 0.001 {
                self.closing = false;
                return true; // finished closing!
            }
            return false;
        }
        if self.anim_t >= 1.0 {
            return false;
        }
        self.anim_t = (self.anim_t + dt / 0.46).min(1.0);
        self.apply_morph_effects(hwnd);
        self.surface.present_only(hwnd, self.x, self.y, self.anim_alpha);
        false
    }

    pub fn render(&mut self, hwnd: HWND, gfx: &mut GfxContext, state: &Arc<AppState>, sw: i32, sh: i32) {
        if self.kind == PanelKind::None {
            return;
        }
        let (pw, ph) = self.panel_size(state);
        self.w = pw;
        self.h = ph;
        let bar_pos = state.data.lock().unwrap().config.bar_position.clone();
        self.x = (self.anchor_cx - pw / 2).clamp(12, (sw - pw - 12).max(12));
        let is_island = matches!(
            self.kind,
            PanelKind::Search | PanelKind::Home | PanelKind::Alerts | PanelKind::Calendar
        );
        self.y = if is_island {
            // 1:1 Oriel Dynamic Island: all notch panels sit flush in the top-center slot!
            if bar_pos == "bottom" { sh - ph - 7 } else { 7 }
        } else if bar_pos == "bottom" {
            sh - BAR_HEIGHT - ph - 8
        } else {
            BAR_HEIGHT + 8
        };

        let _ = self.surface.resize(pw, ph);
        self.hits.clear();

        let pal: ThemePalette = state.data.lock().unwrap().theme.clone();
        let base = Color::from_hex(&pal.base, 0.90);
        let wp_accent = Color::from_hex(&pal.accent, 1.0);
        let wp_accent2 = Color::from_hex(&pal.accent2, 1.0);
        // Follow the active wallpaper palette across Quick Controls / Audio / Home / Settings;
        // keep subtle semantic accents on dedicated telemetry cards.
        let (panel_g1, panel_g2, accent) = match self.kind {
            PanelKind::AiUsage => (Color::rgb(36, 136, 255), Color::rgb(126, 194, 255), Color::rgb(56, 152, 255)),
            PanelKind::Cpu => (Color::rgb(109, 124, 255), Color::rgb(158, 107, 255), Color::rgb(120, 132, 255)),
            PanelKind::Gpu => (Color::rgb(56, 189, 248), Color::rgb(34, 211, 238), Color::rgb(72, 206, 255)),
            PanelKind::Memory => (Color::rgb(245, 200, 82), Color::rgb(224, 163, 61), Color::rgb(245, 208, 97)),
            PanelKind::Network => (Color::rgb(52, 211, 153), Color::rgb(56, 189, 248), Color::rgb(52, 211, 153)),
            PanelKind::Temp => (Color::rgb(245, 158, 11), Color::rgb(251, 113, 133), Color::rgb(249, 173, 56)),
            PanelKind::Disk => (Color::rgb(249, 115, 22), Color::rgb(224, 122, 71), Color::rgb(249, 130, 52)),
            _ => (wp_accent, wp_accent2, wp_accent),
        };

        let (bd_key, bd_bytes) = {
            let d = state.data.lock().unwrap();
            (d.backdrop_key.clone(), d.backdrop_bytes.clone())
        };
        let backdrop = bd_bytes.and_then(|bytes| {
            let key = format!("bd:{bd_key}");
            self.surface.get_or_load_bytes(&key, &bytes).map(|bmp| crate::gfx::Backdrop {
                bmp,
                origin_x: self.x as f32,
                origin_y: self.y as f32,
                screen_w: sw as f32,
                screen_h: sh as f32,
                bmp_w: 480.0,
                bmp_h: 270.0,
            })
        });

        let live_glass = !matches!(
            rf_glass::state(hwnd.0 as isize),
            rf_glass::GlassState::Off | rf_glass::GlassState::Failed(_)
        );
        self.surface.begin();
        let rt: windows::Win32::Graphics::Direct2D::ID2D1RenderTarget =
            windows_core::Interface::cast(&self.surface.rt).expect("cast to ID2D1RenderTarget");
        {
            let mut p = Painter {
                rt: &rt,
                gfx,
                backdrop,
                live_glass,
                pills: None,
            };
            p.glass_panel(Rect::new(0.0, 0.0, pw as f32, ph as f32), 22.0, base, panel_g1, panel_g2);

            match self.kind {
                PanelKind::AiUsage => self.draw_ai_usage(&mut p, state, pw as f32, ph as f32),
                PanelKind::Cpu => self.draw_cpu(&mut p, state, pw as f32, ph as f32),
                PanelKind::Gpu => self.draw_gpu(&mut p, state, pw as f32, ph as f32),
                PanelKind::Memory => self.draw_memory(&mut p, state, pw as f32, ph as f32),
                PanelKind::Network => self.draw_network(&mut p, state, pw as f32, ph as f32),
                PanelKind::Temp => self.draw_temp(&mut p, state, pw as f32, ph as f32),
                PanelKind::Disk => self.draw_disk(&mut p, state, pw as f32, ph as f32),
                PanelKind::QuickControls => self.draw_quick_controls(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::AudioOutputs => self.draw_audio_outputs(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::Home => self.draw_home(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::Search => self.draw_search(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::Wallpaper => self.draw_wallpaper(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::Settings => self.draw_settings(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::Calendar => self.draw_calendar(&mut p, state, pw as f32, ph as f32, accent),
                PanelKind::Alerts => self.draw_alerts(&mut p, state, pw as f32, ph as f32),
                PanelKind::Stopwatch => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_stopwatch(&mut p, &ws, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Pomodoro => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_pomodoro(&mut p, &ws, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Countdown => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_countdown(&mut p, &ws, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Todos => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_todos(&mut p, &ws, state, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Notes => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_notes(&mut p, &ws, state, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::RecycleBin => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_recycle_bin(&mut p, &ws, pw as f32, ph as f32, &mut self.hits);
                }
                PanelKind::DeviceBatteries => {
                    crate::widgets_ui::draw_device_batteries(&mut p, state, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Weather => {
                    crate::widgets_ui::draw_weather_full(&mut p, state, pw as f32, ph as f32, accent);
                }
                PanelKind::Units => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_units(&mut p, &ws, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Currency => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_currency(&mut p, &ws, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::ColorPicker => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_color_picker(&mut p, &ws, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Progress => {
                    let ws = snapshot_ws(state);
                    crate::widgets_ui::draw_progress(&mut p, &ws, state, pw as f32, ph as f32, accent);
                }
                PanelKind::Headlines => {
                    let ex = state.data.lock().unwrap().extra.clone();
                    crate::widgets_extra::draw_headlines(&mut p, &ex, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Markets => {
                    let ex = state.data.lock().unwrap().extra.clone();
                    crate::widgets_extra::draw_markets(&mut p, &ex, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Github => {
                    let (ex, user) = {
                        let d = state.data.lock().unwrap();
                        (d.extra.clone(), d.config.github_username.clone())
                    };
                    crate::widgets_extra::draw_github(&mut p, &ex, &user, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::Connectors => {
                    let (ex, has_key) = {
                        let d = state.data.lock().unwrap();
                        let prov = crate::widgets_extra::CONNECTORS[d.extra.connector_idx].0;
                        let hk = d.config.api_keys.get(prov).map(|s| !s.trim().is_empty()).unwrap_or(false);
                        (d.extra.clone(), hk)
                    };
                    crate::widgets_extra::draw_connectors(&mut p, &ex, has_key, pw as f32, ph as f32, accent, &mut self.hits);
                }
                PanelKind::None => {}
            }

            // Universal liquid-glass hover glow, specular rim, and floating tooltip pill
            // for EVERY interactive button across ALL 28+ panels!
            if let Some(ref hid) = self.hover_id {
                if let Some(hit) = self.hits.iter().rev().find(|h| h.id == *hid) {
                    let hr = hit.rect;
                    // Skip giant container hit regions
                    if hr.w < pw as f32 * 0.96 && hr.h < ph as f32 * 0.5 {
                        let rad = (hr.h * 0.42).clamp(8.0, 16.0);
                        p.fill_rounded(
                            Rect::new(hr.x - 1.5, hr.y - 1.5, hr.w + 3.0, hr.h + 3.0),
                            rad + 1.5,
                            accent.with_alpha(0.18),
                        );
                        p.fill_rounded(hr, rad, Color::rgba(255, 255, 255, 0.08));
                        p.stroke_rounded(hr, rad, Color::rgba(255, 255, 255, 0.34), 1.0);
                        if hr.w > 24.0 {
                            let inset = (rad * 0.65).min(hr.w * 0.25);
                            p.line(
                                hr.x + inset,
                                hr.y + 1.0,
                                hr.x + hr.w - inset,
                                hr.y + 1.0,
                                Color::rgba(255, 255, 255, 0.62),
                                1.1,
                            );
                        }
                    }
                    if let Some(ref tip) = hit.tooltip {
                        let tw = p.gfx.measure_text(tip, 11.0, 600);
                        let pill_w = tw + 20.0;
                        let pill_h = 24.0;
                        let cx = hr.x + hr.w * 0.5;
                        let px = (cx - pill_w * 0.5).clamp(8.0, (pw as f32 - pill_w - 8.0).max(8.0));
                        let py = if hr.y > pill_h + 10.0 {
                            hr.y - pill_h - 8.0
                        } else {
                            (hr.y + hr.h + 8.0).min(ph as f32 - pill_h - 6.0)
                        };
                        let tr = Rect::new(px, py, pill_w, pill_h);
                        p.fill_rounded(Rect::new(tr.x - 1.5, tr.y - 1.5, tr.w + 3.0, tr.h + 3.0), 13.5, accent.with_alpha(0.24));
                        p.fill_rounded(tr, 12.0, Color::rgba(14, 16, 22, 0.90));
                        p.stroke_rounded(tr, 12.0, Color::rgba(255, 255, 255, 0.34), 1.0);
                        p.line(tr.x + 10.0, tr.y + 1.0, tr.x + tr.w - 10.0, tr.y + 1.0, Color::rgba(255, 255, 255, 0.58), 1.0);
                        p.draw_text(tip, tr, 11.0, 600, Color::WHITE, Align::Center, false);
                    }
                }
            }
        }
        self.apply_morph_effects(hwnd);
        self.surface.end_and_present(hwnd, self.x, self.y, self.anim_alpha);
    }

    fn draw_ai_usage(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32) {
        let ai = state.data.lock().unwrap().ai_usage.clone();
        p.draw_text("Antigravity usage", Rect::new(18.0, 14.0, 160.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        let src = ai.as_ref().map(|a| a.source.as_str()).unwrap_or("agy /usage");
        p.fill_rounded(Rect::new(124.0, 14.0, 76.0, 20.0), 10.0, Color::rgba(255, 255, 255, 0.08));
        p.draw_text(src, Rect::new(124.0, 14.0, 76.0, 20.0), 10.0, 500, Color::INK2, Align::Center, false);

        // Refresh button
        let ref_r = Rect::new(w - 42.0, 12.0, 26.0, 26.0);
        p.fill_circle(ref_r.x + 13.0, ref_r.y + 13.0, 13.0, if self.hover_id.as_deref() == Some("ai:refresh") { Color::CARD_HOVER } else { Color::CARD });
        p.draw_text("↻", ref_r, 13.0, 600, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: ref_r, id: "ai:refresh".into(), tooltip: Some("Refresh".into()) });

        // Hero app icon + name
        let ir = Rect::new(18.0, 46.0, 44.0, 44.0);
        p.fill_rounded(ir, 12.0, Color::rgba(255, 255, 255, 0.95));
        if let Some(exe) = ai.as_ref().and_then(|a| a.app_exe_path.clone()) {
            if let Some(url) = win32::icons::extract_app_icon_png(&exe) {
                if let Some(bmp) = self.surface.get_or_load_data_url(&format!("p_ai:{exe}"), &url) {
                    p.draw_bitmap(&bmp, Rect::new(ir.x + 7.0, ir.y + 7.0, 30.0, 30.0));
                }
            }
        } else {
            p.fill_circle(ir.x + 22.0, ir.y + 22.0, 10.0, Color::BLUE);
        }
        let app_name = ai.as_ref().map(|a| a.app_name.clone()).unwrap_or_else(|| "Antigravity".into());
        p.draw_text(&app_name, Rect::new(74.0, 46.0, 170.0, 24.0), 18.0, 600, Color::WHITE, Align::Left, false);
        if ai.as_ref().and_then(|a| a.active_ai_app.as_ref()).is_some() {
            let nw = p.gfx.measure_text(&app_name, 18.0, 600);
            let br = Rect::new(74.0 + nw + 10.0, 49.0, 40.0, 19.0);
            p.fill_rounded(br, 6.0, Color::rgba(255, 255, 255, 0.13));
            p.draw_text("Live", br, 10.5, 600, Color::WHITE, Align::Center, false);
        }
        p.draw_text(
            &format!("Plan limits, as {app_name} last told us"),
            Rect::new(74.0, 71.0, w - 92.0, 18.0),
            11.0,
            400,
            Color::INK3,
            Align::Left,
            false,
        );

        let weekly = ai.as_ref().and_then(|a| a.buckets.iter().find(|b| b.label == "Weekly"));
        let five_h = ai.as_ref().and_then(|a| a.buckets.iter().find(|b| b.label == "5h"));
        let w_pct = weekly.map(|b| b.remaining_percent.round() as u32).unwrap_or(0);
        let h_pct = five_h.map(|b| b.remaining_percent.round() as u32).unwrap_or(0);

        // Concentric dual ring gauge
        let cx = 68.0;
        let cy = 158.0;
        p.arc_ring(cx, cy, 43.0, w_pct as f32, 9.0, Color::rgba(255, 255, 255, 0.10), Color::BLUE);
        p.arc_ring(cx, cy, 30.0, h_pct as f32, 9.0, Color::rgba(255, 255, 255, 0.08), Color::SKY);
        p.draw_text(&format!("{h_pct}"), Rect::new(cx - 24.0, cy - 15.0, 48.0, 22.0), 18.0, 700, Color::WHITE, Align::Center, false);
        p.draw_text("LEFT", Rect::new(cx - 24.0, cy + 6.0, 48.0, 12.0), 8.5, 600, Color::INK3, Align::Center, false);

        // Legend breakdown right of ring
        let lx = 132.0;
        let w_reset = format_reset_day_time(weekly.and_then(|b| b.reset_time.as_deref()));
        let h_reset = format_reset_day_time(five_h.and_then(|b| b.reset_time.as_deref()));
        p.fill_circle(lx, 128.0, 4.0, Color::BLUE);
        p.draw_text(&format!("Weekly  {w_pct}%"), Rect::new(lx + 11.0, 118.0, 100.0, 20.0), 12.0, 600, Color::WHITE, Align::Left, false);
        if !w_reset.is_empty() {
            p.draw_text(&format!("resets {w_reset}"), Rect::new(lx + 100.0, 118.0, w - lx - 118.0, 20.0), 10.5, 400, Color::INK3, Align::Right, false);
        }

        p.fill_circle(lx, 158.0, 4.0, Color::SKY);
        p.draw_text(&format!("5-hour  {h_pct}%"), Rect::new(lx + 11.0, 148.0, 100.0, 20.0), 12.0, 600, Color::WHITE, Align::Left, false);
        if !h_reset.is_empty() {
            p.draw_text(&format!("resets {h_reset}"), Rect::new(lx + 100.0, 148.0, w - lx - 118.0, 20.0), 10.5, 400, Color::AMBER, Align::Right, false);
        }

        p.fill_circle(lx, 188.0, 4.0, Color::rgba(255, 255, 255, 0.28));
        p.draw_text(&format!("Left  {w_pct}%"), Rect::new(lx + 11.0, 178.0, 100.0, 20.0), 12.0, 400, Color::INK2, Align::Left, false);
        let daily_budget = if let Some(iso) = weekly.and_then(|b| b.reset_time.as_deref()) {
            if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
                let days = ((dt.with_timezone(&chrono::Utc) - chrono::Utc::now()).num_seconds() as f64 / 86400.0).max(0.2);
                format!("about {}% a day", (w_pct as f64 / days).round() as u32)
            } else { String::new() }
        } else { String::new() };
        p.draw_text(&daily_budget, Rect::new(lx + 100.0, 178.0, w - lx - 118.0, 20.0), 10.5, 400, Color::INK3, Align::Right, false);

        // Today sessions + 2x2 real token grid
        let sess = ai.as_ref().map(|a| a.sessions_today).unwrap_or(0);
        let model = ai.as_ref().and_then(|a| a.model_name.clone()).unwrap_or_default();
        let hdr = if model.is_empty() {
            format!("Today · {sess} sessions")
        } else {
            format!("Today · {sess} sessions · {model}")
        };
        p.draw_text(&hdr, Rect::new(18.0, 224.0, w - 36.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);

        let t_tot = ai.as_ref().map(|a| a.tokens_total).unwrap_or(0);
        let t_in = ai.as_ref().map(|a| a.tokens_in).unwrap_or(0);
        let t_ca = ai.as_ref().map(|a| a.tokens_cached).unwrap_or(0);
        let t_out = ai.as_ref().map(|a| a.tokens_out).unwrap_or(0);
        let cw = (w - 46.0) / 2.0;
        let ch = 64.0;
        for (idx, (val, lbl)) in [
            (format_compact_tokens(t_tot), "Tokens"),
            (format_compact_tokens(t_in), "In"),
            (format_compact_tokens(t_ca), "Cached"),
            (format_compact_tokens(t_out), "Out"),
        ]
        .iter()
        .enumerate()
        {
            let col = (idx % 2) as f32;
            let row = (idx / 2) as f32;
            let r = Rect::new(18.0 + col * (cw + 10.0), 252.0 + row * (ch + 10.0), cw, ch);
            p.fill_rounded(r, 14.0, Color::CARD);
            p.stroke_rounded(r, 14.0, Color::rgba(255, 255, 255, 0.06), 1.0);
            p.draw_text(val, Rect::new(r.x + 14.0, r.y + 12.0, r.w - 28.0, 24.0), 18.0, 600, Color::WHITE, Align::Left, false);
            p.draw_text(lbl, Rect::new(r.x + 14.0, r.y + 38.0, r.w - 28.0, 16.0), 10.5, 400, Color::INK3, Align::Left, false);
        }

        // Segmented ratio bar
        let sum = (t_ca + t_in + t_out).max(1) as f32;
        let bx = 18.0;
        let by = 406.0;
        let bw = w - 36.0;
        p.fill_rounded(Rect::new(bx, by, bw, 6.0), 3.0, Color::rgba(255, 255, 255, 0.08));
        let w_ca = (t_ca as f32 / sum) * bw;
        let w_in = (t_in as f32 / sum) * bw;
        let w_out = (t_out as f32 / sum) * bw;
        if w_ca > 1.0 { p.fill_rounded(Rect::new(bx, by, w_ca, 6.0), 3.0, Color::rgb(29, 84, 166)); }
        if w_in > 1.0 { p.fill_rounded(Rect::new(bx + w_ca + 2.0, by, w_in.max(4.0), 6.0), 3.0, Color::BLUE); }
        if w_out > 1.0 { p.fill_rounded(Rect::new(bx + w_ca + w_in + 4.0, by, w_out.max(4.0), 6.0), 3.0, Color::EMERALD); }

        let upd = ai.as_ref().map(|a| a.updated_at.as_str()).unwrap_or("");
        p.draw_text(
            &format!("Real tokens logged locally today across your Antigravity sessions (cached, new in, and out). Updated {upd}."),
            Rect::new(18.0, 424.0, w - 36.0, h - 434.0),
            10.5,
            400,
            Color::INK3,
            Align::Left,
            true,
        );
    }

    fn draw_live_badge(p: &mut Painter, w: f32, dot: Color) {
        let br = Rect::new(w - 64.0, 14.0, 46.0, 18.0);
        p.fill_rounded(br, 9.0, Color::rgba(255, 255, 255, 0.07));
        p.fill_circle(br.x + 10.0, br.y + 9.0, 2.8, dot);
        p.draw_text("Live", Rect::new(br.x + 15.0, br.y, br.w - 19.0, br.h), 9.5, 500, Color::INK2, Align::Center, false);
    }

    fn draw_cpu(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, _h: f32) {
        let Some(tel) = state.data.lock().unwrap().telemetry.clone() else {
            p.draw_text("Reading processor…", Rect::new(20.0, 20.0, w - 40.0, 30.0), 12.5, 400, Color::INK2, Align::Left, false);
            return;
        };
        let indigo = Color::INDIGO;
        let pct = tel.cpu_percent.round() as u32;
        p.draw_text("Processor", Rect::new(18.0, 14.0, 200.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        Self::draw_live_badge(p, w, indigo);
        p.arc_ring(50.0, 72.0, 27.0, pct as f32, 5.5, Color::rgba(255, 255, 255, 0.10), indigo);
        p.draw_text(&format!("{pct}%"), Rect::new(23.0, 56.0, 54.0, 32.0), 14.5, 700, Color::WHITE, Align::Center, false);

        // 16 vertical per-core bars
        let bx = 94.0;
        let bw = w - bx - 18.0;
        let cores = &tel.cpu_per_core[..tel.cpu_per_core.len().min(16)];
        let bar_gap = 3.0;
        let count = cores.len().max(1);
        let each = (bw - bar_gap * (count as f32 - 1.0)) / count as f32;
        for (i, &c) in cores.iter().enumerate() {
            let x = bx + i as f32 * (each + bar_gap);
            p.fill_rounded(Rect::new(x, 45.0, each, 38.0), 2.5, Color::rgba(255, 255, 255, 0.08));
            let fh = (38.0 * (c.clamp(8.0, 100.0) / 100.0)).max(3.0);
            p.fill_rounded(Rect::new(x, 83.0 - fh, each, fh), 2.0, indigo);
        }
        let ghz = if tel.cpu_mhz > 0 { format!("{:.2} GHz", tel.cpu_mhz as f32 / 1000.0) } else { String::new() };
        p.draw_text(&format!("{} threads · {ghz}", tel.cpu_threads), Rect::new(bx, 88.0, bw, 16.0), 10.5, 400, Color::INK3, Align::Left, false);

        p.line(18.0, 112.0, w - 18.0, 112.0, Color::rgba(255, 255, 255, 0.08), 1.0);
        p.draw_text(&tel.cpu_name, Rect::new(18.0, 121.0, w - 36.0, 22.0), 13.5, 600, Color::WHITE, Align::Left, false);
        p.draw_text(&format!("{} cores, {} threads · {ghz}", tel.cpu_cores, tel.cpu_threads), Rect::new(18.0, 141.0, w - 36.0, 16.0), 11.0, 400, Color::INK3, Align::Left, false);

        // Area chart
        let cr = Rect::new(18.0, 166.0, w - 36.0, 56.0);
        p.fill_rounded(cr, 12.0, Color::rgba(255, 255, 255, 0.04));
        p.area_chart(cr, &tel.cpu_history, 100.0, indigo, indigo.with_alpha(0.24), 1.8);

        let up = tel.uptime_secs;
        let up_s = if up >= 86400 {
            format!("{}d {}h", up / 86400, (up % 86400) / 3600)
        } else {
            format!("{}h {}m", up / 3600, (up % 3600) / 60)
        };
        let cw = (w - 46.0) / 2.0;
        for (idx, (val, lbl)) in [
            (tel.process_count.to_string(), "Programs running"),
            (up_s, "Running for"),
            (tel.cpu_cores.to_string(), "Physical cores"),
            (tel.cpu_threads.to_string(), "Threads"),
        ]
        .iter()
        .enumerate()
        {
            let col = (idx % 2) as f32;
            let row = (idx / 2) as f32;
            let r = Rect::new(18.0 + col * (cw + 10.0), 234.0 + row * 56.0, cw, 47.0);
            p.fill_rounded(r, 11.0, Color::rgba(255, 255, 255, 0.055));
            p.stroke_rounded(r, 11.0, Color::rgba(255, 255, 255, 0.06), 1.0);
            p.draw_text(val, Rect::new(r.x + 12.0, r.y + 6.0, r.w - 24.0, 20.0), 14.5, 600, Color::WHITE, Align::Left, false);
            p.draw_text(lbl, Rect::new(r.x + 12.0, r.y + 25.0, r.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);
        }

        p.line(18.0, 348.0, w - 18.0, 348.0, Color::rgba(255, 255, 255, 0.08), 1.0);
        p.draw_text("Using the most", Rect::new(18.0, 356.0, w - 36.0, 16.0), 10.5, 400, Color::INK3, Align::Left, false);
        let dots = [Color::CYAN, indigo, Color::EMERALD, Color::AMBER, Color::ROSE];
        for (i, app) in tel.top_cpu_apps.iter().take(5).enumerate() {
            let y = 378.0 + i as f32 * 26.0;
            let norm = (app.cpu_percent / tel.cpu_threads.max(1) as f32).clamp(0.0, 100.0);
            p.fill_rounded(Rect::new(18.0, y + 6.0, 7.0, 7.0), 2.0, dots[i % dots.len()]);
            p.draw_text(&app.name, Rect::new(31.0, y, w - 172.0, 20.0), 11.5, 500, Color::WHITE, Align::Left, false);
            p.draw_text(&format!("{norm:.1}%"), Rect::new(w - 135.0, y, 48.0, 20.0), 11.0, 600, Color::INK2, Align::Right, false);
            p.fill_rounded(Rect::new(w - 78.0, y + 7.0, 60.0, 5.5), 2.8, Color::rgba(255, 255, 255, 0.10));
            p.fill_rounded(Rect::new(w - 78.0, y + 7.0, (60.0 * norm / 100.0).max(2.0), 5.5), 2.8, indigo);
        }
    }

    fn draw_gpu(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, _h: f32) {
        let Some(tel) = state.data.lock().unwrap().telemetry.clone() else { return; };
        let cyan = Color::rgb(34, 211, 238);
        let pct = tel.gpu_percent.unwrap_or(0.0).round() as u32;
        let tu = state.data.lock().unwrap().config.temperature_unit.clone();
        p.draw_text("Graphics", Rect::new(18.0, 14.0, 200.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        Self::draw_live_badge(p, w, cyan);
        p.arc_ring(50.0, 74.0, 27.0, pct as f32, 5.5, Color::rgba(255, 255, 255, 0.10), cyan);
        p.draw_text(&format!("{pct}%"), Rect::new(23.0, 58.0, 54.0, 32.0), 14.5, 700, Color::WHITE, Align::Center, false);

        let cr = Rect::new(94.0, 48.0, w - 112.0, 44.0);
        p.fill_rounded(cr, 10.0, Color::rgba(255, 255, 255, 0.04));
        p.area_chart(cr, &tel.gpu_history, 100.0, cyan, cyan.with_alpha(0.22), 1.8);
        let v_used = tel.gpu_vram_used_mb.unwrap_or(0) as f32 / 1024.0;
        let v_tot = tel.gpu_vram_total_mb.unwrap_or(0) as f32 / 1024.0;
        p.draw_text(&format!("{v_used:.1} / {v_tot:.1} GB VRAM"), Rect::new(94.0, 96.0, w - 112.0, 16.0), 10.5, 400, Color::INK3, Align::Left, false);

        p.line(18.0, 120.0, w - 18.0, 120.0, Color::rgba(255, 255, 255, 0.08), 1.0);
        p.draw_text(tel.gpu_name.as_deref().unwrap_or("Graphics adapter"), Rect::new(18.0, 130.0, w - 36.0, 22.0), 14.0, 600, Color::WHITE, Align::Left, false);
        p.draw_text(&tel.display_info, Rect::new(18.0, 152.0, w - 36.0, 16.0), 11.0, 400, Color::INK3, Align::Left, false);

        // VRAM bar
        let v_pct = if v_tot > 0.0 { (v_used / v_tot * 100.0).clamp(2.0, 100.0) } else { 0.0 };
        p.fill_rounded(Rect::new(18.0, 180.0, w - 36.0, 6.0), 3.0, Color::rgba(255, 255, 255, 0.10));
        if v_pct > 0.0 {
            p.fill_rounded(Rect::new(18.0, 180.0, (w - 36.0) * v_pct / 100.0, 6.0), 3.0, cyan);
        }

        let cw = (w - 52.0) / 3.0;
        let temp_s = tel.gpu_temp_c.map(|c| {
            if tu == "F" { format!("{}°F", (c * 1.8 + 32.0).round() as i32) } else { format!("{}°C", c.round() as i32) }
        }).unwrap_or_else(|| "—".into());
        for (i, (val, lbl)) in [
            (format!("{pct}%"), "Busy"),
            (if v_tot > 0.0 { format!("{v_used:.1}/{v_tot:.0}G") } else { "—".into() }, "VRAM"),
            (temp_s, "Temp"),
        ].iter().enumerate() {
            let r = Rect::new(18.0 + i as f32 * (cw + 8.0), 206.0, cw, 62.0);
            p.fill_rounded(r, 12.0, Color::rgba(255, 255, 255, 0.055));
            p.stroke_rounded(r, 12.0, Color::rgba(255, 255, 255, 0.06), 1.0);
            p.draw_text(val, Rect::new(r.x + 12.0, r.y + 12.0, r.w - 24.0, 22.0), 14.5, 600, Color::WHITE, Align::Left, false);
            p.draw_text(lbl, Rect::new(r.x + 12.0, r.y + 36.0, r.w - 24.0, 16.0), 10.0, 400, Color::INK3, Align::Left, false);
        }
    }

    fn draw_memory(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, _h: f32) {
        let Some(tel) = state.data.lock().unwrap().telemetry.clone() else { return; };
        let yel = Color::rgb(234, 179, 8);
        let pct = tel.memory_percent.round() as u32;
        p.draw_text("Memory", Rect::new(18.0, 14.0, 200.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        Self::draw_live_badge(p, w, yel);

        // Website-style big hero metric
        p.draw_text(&format!("{:.1} GB", tel.memory_used_gb), Rect::new(18.0, 36.0, 220.0, 36.0), 30.0, 700, Color::rgb(250, 204, 21), Align::Left, false);
        p.draw_text(&format!("{pct}%"), Rect::new(w - 92.0, 44.0, 74.0, 26.0), 20.0, 600, Color::WHITE, Align::Right, false);
        p.draw_text(&format!("of {:.1} GB in use", tel.memory_total_gb), Rect::new(18.0, 74.0, w - 36.0, 16.0), 11.0, 400, Color::INK3, Align::Left, false);

        // 24-cell crisp LED matrix (12x2)
        let cols = 12usize;
        let gap = 4.0;
        let cw_cell = (w - 36.0 - gap * (cols as f32 - 1.0)) / cols as f32;
        let lit = ((pct as f32 / 100.0) * 24.0).round() as usize;
        for i in 0..24 {
            let col = (i % cols) as f32;
            let row = (i / cols) as f32;
            let c = if i < lit { yel } else { Color::rgba(255, 255, 255, 0.09) };
            p.fill_rounded(Rect::new(18.0 + col * (cw_cell + gap), 100.0 + row * 16.0, cw_cell, 12.0), 3.0, c);
        }

        // Thin vivid bar
        p.fill_rounded(Rect::new(18.0, 138.0, w - 36.0, 6.0), 3.0, Color::rgba(255, 255, 255, 0.10));
        p.fill_rounded(Rect::new(18.0, 138.0, (w - 36.0) * (pct.min(100) as f32 / 100.0), 6.0), 3.0, yel);

        let cw = (w - 46.0) / 2.0;
        let r1 = Rect::new(18.0, 158.0, cw, 50.0);
        p.fill_rounded(r1, 11.0, Color::rgba(255, 255, 255, 0.055));
        p.stroke_rounded(r1, 11.0, Color::rgba(255, 255, 255, 0.06), 1.0);
        p.draw_text(&format!("{:.1} of {:.1} GB", tel.memory_swap_used_gb, tel.memory_swap_total_gb), Rect::new(r1.x + 12.0, r1.y + 7.0, r1.w - 24.0, 20.0), 13.5, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Page file used", Rect::new(r1.x + 12.0, r1.y + 27.0, r1.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);

        let r2 = Rect::new(28.0 + cw, 158.0, cw, 50.0);
        p.fill_rounded(r2, 11.0, Color::rgba(255, 255, 255, 0.055));
        p.stroke_rounded(r2, 11.0, Color::rgba(255, 255, 255, 0.06), 1.0);
        p.draw_text(&format!("{:.1} GB", tel.memory_free_gb), Rect::new(r2.x + 12.0, r2.y + 7.0, r2.w - 24.0, 20.0), 13.5, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Available now", Rect::new(r2.x + 12.0, r2.y + 27.0, r2.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);

        if !tel.ram_info.is_empty() {
            p.draw_text(&tel.ram_info, Rect::new(18.0, 218.0, w - 36.0, 16.0), 10.5, 400, Color::INK3, Align::Left, false);
        }

        p.line(18.0, 244.0, w - 18.0, 244.0, Color::rgba(255, 255, 255, 0.08), 1.0);
        p.draw_text("Using the most", Rect::new(18.0, 253.0, w - 36.0, 16.0), 10.5, 400, Color::INK3, Align::Left, false);
        let max_mb = tel.top_memory_apps.iter().map(|a| a.memory_mb).fold(1.0_f32, f32::max);
        for (i, app) in tel.top_memory_apps.iter().take(5).enumerate() {
            let y = 276.0 + i as f32 * 30.0;
            let sz = if app.memory_mb >= 1024.0 {
                format!("{:.1} GB", app.memory_mb / 1024.0)
            } else {
                format!("{} MB", app.memory_mb.round() as u32)
            };
            p.draw_text(&app.name, Rect::new(18.0, y, w - 165.0, 22.0), 11.5, 500, Color::WHITE, Align::Left, false);
            p.draw_text(&sz, Rect::new(w - 142.0, y, 56.0, 22.0), 11.0, 600, Color::INK2, Align::Right, false);
            p.fill_rounded(Rect::new(w - 78.0, y + 8.0, 60.0, 5.5), 2.8, Color::rgba(255, 255, 255, 0.10));
            p.fill_rounded(Rect::new(w - 78.0, y + 8.0, (60.0 * (app.memory_mb / max_mb)).max(3.0), 5.5), 2.8, yel);
        }
    }

    fn draw_network(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32) {
        let Some(tel) = state.data.lock().unwrap().telemetry.clone() else { return; };
        let em = Color::EMERALD;
        let fmt = |kb: f64| if kb >= 1024.0 { format!("{:.1} MB/s", kb / 1024.0) } else { format!("{:.1} KB/s", kb) };
        p.draw_text("Network", Rect::new(18.0, 14.0, 200.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        Self::draw_live_badge(p, w, em);

        // Website-style big emerald hero readout + smooth area chart
        p.draw_text(&fmt(tel.net_rx_kbps), Rect::new(18.0, 36.0, w - 36.0, 36.0), 30.0, 700, em, Align::Left, false);
        let adapter = if tel.net_adapter.is_empty() { "Connected" } else { &tel.net_adapter };
        p.draw_text(&format!("Down  ·  Up {}  ·  {adapter}", fmt(tel.net_tx_kbps)), Rect::new(18.0, 74.0, w - 36.0, 16.0), 11.0, 400, Color::INK3, Align::Left, false);

        let rx_hist: Vec<f32> = tel.net_rx_history.iter().map(|&v| v as f32).collect();
        let max_rx = rx_hist.iter().copied().fold(20.0_f32, f32::max);
        let cr = Rect::new(18.0, 98.0, w - 36.0, 56.0);
        p.fill_rounded(cr, 11.0, Color::rgba(255, 255, 255, 0.04));
        p.area_chart(cr, &rx_hist, max_rx, em, em.with_alpha(0.24), 1.8);

        let cw = (w - 46.0) / 2.0;
        let r1 = Rect::new(18.0, 168.0, cw, 52.0);
        p.fill_rounded(r1, 11.0, Color::rgba(255, 255, 255, 0.055));
        p.stroke_rounded(r1, 11.0, Color::rgba(255, 255, 255, 0.06), 1.0);
        p.draw_text(&format!("{:.2} GB", tel.net_total_rx_gb), Rect::new(r1.x + 12.0, r1.y + 8.0, r1.w - 24.0, 20.0), 14.5, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Received since start", Rect::new(r1.x + 12.0, r1.y + 29.0, r1.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);

        let r2 = Rect::new(28.0 + cw, 168.0, cw, 52.0);
        p.fill_rounded(r2, 11.0, Color::rgba(255, 255, 255, 0.055));
        p.stroke_rounded(r2, 11.0, Color::rgba(255, 255, 255, 0.06), 1.0);
        p.draw_text(&format!("{:.2} GB", tel.net_total_tx_gb), Rect::new(r2.x + 12.0, r2.y + 8.0, r2.w - 24.0, 20.0), 14.5, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Sent since start", Rect::new(r2.x + 12.0, r2.y + 29.0, r2.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);

        p.line(18.0, 234.0, w - 18.0, 234.0, Color::rgba(255, 255, 255, 0.08), 1.0);
        for (i, (k, v)) in [
            ("This PC's address", if tel.net_ip.is_empty() { "—" } else { &tel.net_ip }),
            ("The router", if tel.net_gateway.is_empty() { "—" } else { &tel.net_gateway }),
            ("Name servers", if tel.net_dns.is_empty() { "—" } else { &tel.net_dns }),
        ].iter().enumerate() {
            let y = 246.0 + i as f32 * 26.0;
            p.draw_text(k, Rect::new(18.0, y, 160.0, 20.0), 11.5, 400, Color::INK3, Align::Left, false);
            p.draw_text(v, Rect::new(180.0, y, w - 198.0, 20.0), 11.5, 500, Color::WHITE, Align::Right, false);
        }

        let br = Rect::new(18.0, h - 50.0, 170.0, 32.0);
        p.fill_rounded(br, 10.0, if self.hover_id.as_deref() == Some("act:wifi_settings") { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.08) });
        p.draw_text("Open Network settings", br, 11.5, 500, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: br, id: "act:wifi_settings".into(), tooltip: None });
    }

    fn draw_temp(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32) {
        let (tel, tu) = {
            let d = state.data.lock().unwrap();
            (d.telemetry.clone(), d.config.temperature_unit.clone())
        };
        let temps = tel.map(|t| t.temps).unwrap_or_default();
        let warmest = temps.iter().map(|t| t.celsius).reduce(f32::max);
        let unit = if tu == "F" { "°F" } else { "°C" };
        let fmt = |c: f32| if tu == "F" { format!("{}{unit}", (c * 1.8 + 32.0).round() as i32) } else { format!("{}{unit}", c.round() as i32) };
        let orange = Color::rgb(249, 115, 22);
        let hero_col = warmest.map(|c| {
            if c >= 80.0 { Color::ROSE } else if c >= 65.0 { Color::rgb(251, 191, 36) } else { orange }
        }).unwrap_or(Color::INK2);

        p.draw_text("Temperature", Rect::new(18.0, 14.0, 200.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        Self::draw_live_badge(p, w, hero_col);

        // Website-style big vivid hero readout + subtitle + hairline divider
        p.draw_text(&warmest.map(fmt).unwrap_or_else(|| "—".into()), Rect::new(18.0, 36.0, w - 36.0, 40.0), 34.0, 700, hero_col, Align::Left, false);
        p.draw_text(
            if warmest.is_some() { "Thermal zone overview" } else { "No thermal sensor exposed" },
            Rect::new(18.0, 78.0, w - 36.0, 18.0),
            11.5,
            400,
            Color::INK3,
            Align::Left,
            false,
        );
        p.line(18.0, 108.0, w - 18.0, 108.0, Color::rgba(255, 255, 255, 0.08), 1.0);

        for (i, t) in temps.iter().enumerate() {
            let y = 122.0 + i as f32 * 44.0;
            let lbl_lower = t.label.to_lowercase();
            let bc = if t.celsius >= 80.0 {
                Color::ROSE
            } else if i == 0 || lbl_lower.contains("cpu") {
                orange
            } else if i == 1 || lbl_lower.contains("rtx") || lbl_lower.contains("gpu") || lbl_lower.contains("radeon") {
                Color::rgb(251, 191, 36)
            } else {
                Color::GOLD
            };
            p.draw_text(&t.label, Rect::new(18.0, y, w - 90.0, 18.0), 12.0, 500, Color::rgba(245, 245, 247, 0.84), Align::Left, false);
            p.draw_text(&fmt(t.celsius), Rect::new(w - 78.0, y, 60.0, 18.0), 12.0, 600, Color::WHITE, Align::Right, false);
            let fp = ((t.celsius - 20.0) / 80.0 * 100.0).clamp(8.0, 100.0);
            p.fill_rounded(Rect::new(18.0, y + 23.0, w - 36.0, 6.0), 3.0, Color::rgba(255, 255, 255, 0.10));
            p.fill_rounded(Rect::new(18.0, y + 23.0, (w - 36.0) * fp / 100.0, 6.0), 3.0, bc);
        }

        p.draw_text("Live ACPI thermal zone & GPU hardware sensors.", Rect::new(18.0, h - 30.0, w - 36.0, 18.0), 10.0, 400, Color::INK3, Align::Left, false);
    }

    fn draw_disk(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32) {
        let Some(tel) = state.data.lock().unwrap().telemetry.clone() else { return; };
        let terra = Color::ORANGE;
        p.draw_text("Storage", Rect::new(18.0, 14.0, 200.0, 20.0), 11.5, 500, Color::INK2, Align::Left, false);
        Self::draw_live_badge(p, w, terra);

        p.draw_text(&format!("{:.0} GB free", tel.disk_free_gb), Rect::new(18.0, 38.0, w - 36.0, 34.0), 28.0, 700, Color::WHITE, Align::Left, false);
        p.draw_text(&format!("C: Windows · {:.0} of {:.0} GB used ({}%)", tel.disk_used_gb, tel.disk_total_gb, tel.disk_percent.round() as u32), Rect::new(18.0, 74.0, w - 36.0, 16.0), 11.0, 400, Color::INK3, Align::Left, false);
        p.fill_rounded(Rect::new(18.0, 100.0, w - 36.0, 6.5), 3.2, Color::rgba(255, 255, 255, 0.10));
        p.fill_rounded(Rect::new(18.0, 100.0, (w - 36.0) * (tel.disk_percent.clamp(0.0, 100.0) / 100.0), 6.5), 3.2, terra);

        let cw = (w - 46.0) / 2.0;
        let r1 = Rect::new(18.0, 120.0, cw, 48.0);
        p.fill_rounded(r1, 10.0, Color::rgba(255, 255, 255, 0.055));
        p.stroke_rounded(r1, 10.0, Color::rgba(255, 255, 255, 0.06), 1.0);
        p.draw_text(&format!("{:.0} GB", tel.disk_used_gb), Rect::new(r1.x + 12.0, r1.y + 6.0, r1.w - 24.0, 20.0), 14.0, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Used space", Rect::new(r1.x + 12.0, r1.y + 26.0, r1.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);

        let r2 = Rect::new(28.0 + cw, 120.0, cw, 48.0);
        p.fill_rounded(r2, 10.0, Color::rgba(255, 255, 255, 0.055));
        p.stroke_rounded(r2, 10.0, Color::rgba(255, 255, 255, 0.06), 1.0);
        p.draw_text(&format!("{}%", tel.disk_percent.round() as u32), Rect::new(r2.x + 12.0, r2.y + 6.0, r2.w - 24.0, 20.0), 14.0, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Capacity full", Rect::new(r2.x + 12.0, r2.y + 26.0, r2.w - 24.0, 15.0), 10.0, 400, Color::INK3, Align::Left, false);

        let br = Rect::new(18.0, h - 46.0, 162.0, 30.0);
        p.fill_rounded(br, 9.0, Color::rgba(255, 255, 255, 0.08));
        p.draw_text("Open Storage settings", br, 11.5, 500, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: br, id: "act:storage".into(), tooltip: None });
    }

    fn draw_quick_controls(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, _h: f32, accent: Color) {
        let (cfg, ctrl) = {
            let d = state.data.lock().unwrap();
            (d.config.clone(), d.controls.clone())
        };
        let now = chrono::Local::now();
        // Header
        p.fill_circle(36.0, 36.0, 18.0, accent);
        if let Some(bmp) = self.surface.get_or_load_bytes("m:idle_light", MASCOT_IDLE_LIGHT) {
            p.draw_bitmap(&bmp, Rect::new(23.0, 28.0, 26.0, 16.0));
        }
        p.draw_text(&cfg.user_name, Rect::new(64.0, 18.0, 180.0, 20.0), 14.0, 600, Color::WHITE, Align::Left, false);
        p.draw_text(&now.format("%A, %B %e").to_string().replace("  ", " "), Rect::new(64.0, 38.0, 180.0, 16.0), 11.0, 400, Color::INK2, Align::Left, false);

        let dark_r = Rect::new(w - 88.0, 20.0, 32.0, 32.0);
        p.fill_circle(dark_r.x + 16.0, dark_r.y + 16.0, 16.0, Color::CARD_HOVER);
        p.draw_text(if ctrl.as_ref().map(|c| c.dark_mode).unwrap_or(true) { "☾" } else { "☀" }, dark_r, 13.0, 600, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: dark_r, id: "qc:dark".into(), tooltip: Some("Theme".into()) });

        let set_r = Rect::new(w - 48.0, 20.0, 32.0, 32.0);
        p.fill_circle(set_r.x + 16.0, set_r.y + 16.0, 16.0, Color::CARD_HOVER);
        p.icon_gear(set_r.x + 16.0, set_r.y + 16.0, 15.0, Color::WHITE);
        self.hits.push(HitRegion { rect: set_r, id: "open:settings".into(), tooltip: Some("Settings".into()) });

        let mut cy = 72.0;
        let show_wifi = cfg.qc_show_wifi;
        let show_bt = cfg.qc_show_bluetooth;
        let accent_lum = 0.2126 * accent.r + 0.7152 * accent.g + 0.0722 * accent.b;
        let on_accent = if accent_lum > 0.56 {
            Color::rgb(17, 18, 22)
        } else {
            Color::WHITE
        };
        let on_accent_chip = if accent_lum > 0.56 {
            Color::rgba(0, 0, 0, 0.80)
        } else {
            Color::rgba(0, 0, 0, 0.32)
        };
        let on_accent_icon = if accent_lum > 0.56 { accent } else { Color::WHITE };

        if show_wifi || show_bt {
            let cols = if show_wifi && show_bt { 2.0 } else { 1.0 };
            let tw = (w - 32.0 - if cols == 2.0 { 10.0 } else { 0.0 }) / cols;
            let mut tx = 16.0;
            if show_wifi {
                let on = ctrl.as_ref().map(|c| c.wifi_enabled).unwrap_or(false);
                let r = Rect::new(tx, cy, tw, 102.0);
                p.fill_rounded(r, 20.0, if on { accent } else { Color::CARD });
                let ic = Rect::new(r.x + 14.0, r.y + 14.0, 32.0, 32.0);
                p.fill_circle(ic.x + 16.0, ic.y + 16.0, 16.0, if on { on_accent_chip } else { Color::rgba(255, 255, 255, 0.12) });
                p.icon_wifi(ic.x + 16.0, ic.y + 16.0, 15.0, if on { on_accent_icon } else { Color::WHITE });
                let chev = Rect::new(r.x + r.w - 34.0, r.y + 14.0, 22.0, 22.0);
                p.icon_chevron_right(chev.x + 11.0, chev.y + 11.0, 13.0, if on { on_accent.with_alpha(0.68) } else { Color::INK3 });
                let txt_c = if on { on_accent } else { Color::WHITE };
                p.draw_text("Wi-Fi", Rect::new(r.x + 14.0, r.y + 58.0, r.w - 28.0, 20.0), 13.5, 600, txt_c, Align::Left, false);
                p.draw_text(if ctrl.is_none() { "Checking…" } else if on { "On" } else { "Off" }, Rect::new(r.x + 14.0, r.y + 76.0, r.w - 28.0, 16.0), 11.0, 400, txt_c.with_alpha(0.78), Align::Left, false);
                self.hits.push(HitRegion { rect: r, id: "qc:wifi".into(), tooltip: Some("Toggle Wi-Fi".into()) });
                self.hits.push(HitRegion { rect: chev, id: "act:wifi_settings".into(), tooltip: Some("Wi-Fi networks".into()) });
                tx += tw + 10.0;
            }
            if show_bt {
                let on = ctrl.as_ref().map(|c| c.bluetooth_enabled).unwrap_or(false);
                let r = Rect::new(tx, cy, tw, 102.0);
                p.fill_rounded(r, 20.0, if on { accent } else { Color::CARD });
                let ic = Rect::new(r.x + 14.0, r.y + 14.0, 32.0, 32.0);
                p.fill_circle(ic.x + 16.0, ic.y + 16.0, 16.0, if on { on_accent_chip } else { Color::rgba(255, 255, 255, 0.12) });
                p.icon_bt(ic.x + 16.0, ic.y + 16.0, 15.0, if on { on_accent_icon } else { Color::WHITE });
                let chev = Rect::new(r.x + r.w - 34.0, r.y + 14.0, 22.0, 22.0);
                p.icon_chevron_right(chev.x + 11.0, chev.y + 11.0, 13.0, if on { on_accent.with_alpha(0.68) } else { Color::INK3 });
                let txt_c = if on { on_accent } else { Color::WHITE };
                p.draw_text("Bluetooth", Rect::new(r.x + 14.0, r.y + 58.0, r.w - 28.0, 20.0), 13.5, 600, txt_c, Align::Left, false);
                p.draw_text(if ctrl.is_none() { "Checking…" } else if on { "On" } else { "Off" }, Rect::new(r.x + 14.0, r.y + 76.0, r.w - 28.0, 16.0), 11.0, 400, txt_c.with_alpha(0.78), Align::Left, false);
                self.hits.push(HitRegion { rect: r, id: "qc:bt".into(), tooltip: Some("Toggle Bluetooth".into()) });
                self.hits.push(HitRegion { rect: chev, id: "act:bt_settings".into(), tooltip: Some("Bluetooth devices".into()) });
            }
            cy += 116.0;
        }

        // Brightness slider (auto-hidden when unsupported!)
        let show_bri = cfg.qc_brightness_mode == "show"
            || (cfg.qc_brightness_mode == "auto" && system::controls::is_brightness_supported());
        if show_bri {
            let bv = ctrl.as_ref().and_then(|c| c.brightness).unwrap_or(70);
            let br = Rect::new(16.0, cy, w - 72.0, 36.0);
            p.fill_rounded(br, 14.0, Color::rgba(255, 255, 255, 0.10));
            p.fill_rounded(Rect::new(br.x, br.y, (br.w * bv as f32 / 100.0).max(20.0), br.h), 14.0, accent);
            p.draw_text("☀", Rect::new(br.x + 10.0, br.y, 20.0, br.h), 13.0, 600, on_accent, Align::Left, false);
            p.draw_text(&format!("{bv}"), Rect::new(w - 50.0, cy, 34.0, 36.0), 12.5, 600, Color::INK2, Align::Right, false);
            self.hits.push(HitRegion { rect: br, id: "qc:bri".into(), tooltip: None });
            cy += 44.0;
        }

        // Volume slider
        if cfg.qc_show_volume {
            let vv = if ctrl.as_ref().map(|c| c.muted).unwrap_or(false) { 0 } else { ctrl.as_ref().map(|c| c.volume).unwrap_or(50) };
            let vr = Rect::new(16.0, cy, w - 72.0, 36.0);
            p.fill_rounded(vr, 14.0, Color::rgba(255, 255, 255, 0.10));
            p.fill_rounded(Rect::new(vr.x, vr.y, (vr.w * vv as f32 / 100.0).max(20.0), vr.h), 14.0, Color::rgb(245, 241, 230));
            p.draw_text(if vv == 0 { "🔇" } else { "🔊" }, Rect::new(vr.x + 10.0, vr.y, 24.0, vr.h), 12.5, 600, Color::rgb(24, 24, 27), Align::Left, false);
            p.draw_text(&format!("{vv}"), Rect::new(w - 50.0, cy, 34.0, 36.0), 12.5, 600, Color::INK2, Align::Right, false);
            self.hits.push(HitRegion { rect: vr, id: "qc:vol".into(), tooltip: None });
            cy += 44.0;
        }

        // Battery card (auto-hidden on desktop!)
        let bat = ctrl.as_ref().and_then(|c| c.battery_percent);
        if (cfg.qc_battery_mode == "auto" && bat.is_some()) || cfg.qc_battery_mode == "show" {
            let bp = bat.unwrap_or(100);
            let r = Rect::new(16.0, cy, w - 32.0, 56.0);
            p.fill_rounded(r, 16.0, Color::CARD);
            p.draw_text(&format!("{bp}%"), Rect::new(r.x + 14.0, r.y + 8.0, 80.0, 24.0), 18.0, 600, Color::WHITE, Align::Left, false);
            p.fill_rounded(Rect::new(r.x + 92.0, r.y + 24.0, r.w - 110.0, 8.0), 4.0, Color::rgba(255, 255, 255, 0.12));
            p.fill_rounded(Rect::new(r.x + 92.0, r.y + 24.0, (r.w - 110.0) * (bp as f32 / 100.0), 8.0), 4.0, Color::WHITE);
            cy += 68.0;
        }

        // Customizable bottom action buttons
        if !cfg.qc_actions.is_empty() {
            let gap = 8.0;
            let bw = (w - 32.0 - gap * 4.0) / 5.0;
            for (i, id) in cfg.qc_actions.iter().enumerate() {
                let col = (i % 5) as f32;
                let row = (i / 5) as f32;
                let r = Rect::new(16.0 + col * (bw + gap), cy + row * 70.0, bw, 60.0);
                let (lbl, active) = match id.as_str() {
                    "mic" => ("Mic", ctrl.as_ref().map(|c| c.mic_muted).unwrap_or(false)),
                    "snip" => ("Snip", false),
                    "night" => ("Night", ctrl.as_ref().map(|c| c.night_light).unwrap_or(false)),
                    "output" => ("Output", false),
                    "lock" => ("Lock", false),
                    "awake" => ("Awake", ctrl.as_ref().map(|c| c.keep_awake).unwrap_or(false)),
                    "dnd" => ("DND", ctrl.as_ref().map(|c| c.dnd).unwrap_or(false)),
                    "sleep" => ("Sleep", false),
                    _ => continue,
                };
                p.fill_rounded(r, 16.0, if active { accent.with_alpha(0.30) } else { Color::CARD });
                p.stroke_rounded(r, 16.0, if active { accent.with_alpha(0.6) } else { Color::rgba(255, 255, 255, 0.06) }, 1.0);
                p.draw_text(lbl, Rect::new(r.x, r.y + 34.0, r.w, 18.0), 10.5, 500, if active { Color::WHITE } else { Color::INK2 }, Align::Center, false);
                let sym = match id.as_str() {
                    "mic" => "🎙",
                    "snip" => "✂",
                    "night" => "☾",
                    "output" => "🎧",
                    "lock" => "🔒",
                    "awake" => "☕",
                    "dnd" => "🔕",
                    "sleep" => "⏻",
                    _ => "•",
                };
                p.draw_text(sym, Rect::new(r.x, r.y + 8.0, r.w, 24.0), 14.0, 500, Color::WHITE, Align::Center, false);
                self.hits.push(HitRegion { rect: r, id: format!("qca:{id}"), tooltip: Some(lbl.into()) });
            }
        }
    }

    fn draw_audio_outputs(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, _h: f32, accent: Color) {
        let outs = state.data.lock().unwrap().audio_outputs.clone();
        let back_r = Rect::new(16.0, 14.0, 28.0, 28.0);
        p.fill_circle(back_r.x + 14.0, back_r.y + 14.0, 14.0, Color::CARD_HOVER);
        p.draw_text("‹", back_r, 16.0, 600, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: back_r, id: "open:quick".into(), tooltip: Some("Back".into()) });
        p.draw_text("Audio output", Rect::new(54.0, 14.0, w - 70.0, 20.0), 14.0, 600, Color::WHITE, Align::Left, false);
        p.draw_text("Switch default playback device", Rect::new(54.0, 32.0, w - 70.0, 14.0), 10.5, 400, Color::INK3, Align::Left, false);

        for (i, dev) in outs.iter().enumerate() {
            let r = Rect::new(16.0, 60.0 + i as f32 * 52.0, w - 32.0, 44.0);
            p.fill_rounded(r, 13.0, if dev.is_default { accent.with_alpha(0.24) } else { Color::CARD });
            p.stroke_rounded(r, 13.0, if dev.is_default { accent.with_alpha(0.55) } else { Color::rgba(255, 255, 255, 0.06) }, 1.0);
            p.draw_text(&dev.name, Rect::new(r.x + 14.0, r.y, r.w - 44.0, r.h), 12.0, 500, Color::WHITE, Align::Left, false);
            if dev.is_default {
                p.draw_text("✓", Rect::new(r.x + r.w - 30.0, r.y, 20.0, r.h), 13.0, 700, Color::WHITE, Align::Center, false);
            }
            self.hits.push(HitRegion { rect: r, id: format!("out:{}", dev.id), tooltip: None });
        }
    }

    fn draw_home(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32, accent: Color) {
        let (cfg, media, weather, timer) = {
            let d = state.data.lock().unwrap();
            (d.config.clone(), d.media.clone(), d.weather.clone(), d.timer.clone())
        };
        let now = chrono::Local::now();
        let hr = chrono::Timelike::hour(&now);
        let greet = if hr < 12 { "Good morning" } else if hr < 18 { "Good afternoon" } else { "Good evening" };
        p.draw_text(&format!("{greet}, {}", cfg.user_name), Rect::new(18.0, 16.0, 260.0, 26.0), 17.0, 600, Color::WHITE, Align::Left, false);
        let bell_r = Rect::new(w - 78.0, 16.0, 28.0, 28.0);
        p.fill_circle(bell_r.x + 14.0, bell_r.y + 14.0, 14.0, Color::CARD);
        p.icon_bell(bell_r.x + 14.0, bell_r.y + 14.0, 14.0, Color::INK2);
        self.hits.push(HitRegion { rect: bell_r, id: "open:alerts".into(), tooltip: Some("Notifications".into()) });
        if cfg.mascot_enabled {
            if let Some(bmp) = self.surface.get_or_load_bytes("m:idle", MASCOT_IDLE) {
                p.draw_bitmap(&bmp, Rect::new(w - 118.0, 21.0, 32.0, 18.0));
            }
        }
        let set_r = Rect::new(w - 44.0, 16.0, 28.0, 28.0);
        p.fill_circle(set_r.x + 14.0, set_r.y + 14.0, 14.0, Color::CARD);
        p.icon_gear(set_r.x + 14.0, set_r.y + 14.0, 14.0, Color::INK2);
        self.hits.push(HitRegion { rect: set_r, id: "open:settings".into(), tooltip: Some("Settings".into()) });
        p.draw_text(&now.format("%a, %b %e").to_string().replace("  ", " "), Rect::new(18.0, 42.0, 260.0, 16.0), 11.5, 400, Color::INK3, Align::Left, false);

        // Hero card: Media or Weather
        let hero = Rect::new(16.0, 72.0, w - 32.0, 86.0);
        p.fill_rounded(hero, 16.0, Color::CARD);
        if let Some(ref m) = media.filter(|x| x.active) {
            if let Some(ref cov) = m.cover_data_url {
                if let Some(bmp) = self.surface.get_or_load_data_url(&format!("cov:{}", m.title), cov) {
                    p.draw_bitmap_rounded(&bmp, Rect::new(hero.x + 12.0, hero.y + 16.0, 52.0, 52.0), 10.0);
                }
            }
            p.draw_text(&m.title, Rect::new(hero.x + 76.0, hero.y + 16.0, hero.w - 190.0, 22.0), 13.0, 600, Color::WHITE, Align::Left, false);
            p.draw_text(&m.artist, Rect::new(hero.x + 76.0, hero.y + 38.0, hero.w - 190.0, 18.0), 11.5, 400, Color::INK2, Align::Left, false);
            let pr = Rect::new(hero.x + hero.w - 50.0, hero.y + 27.0, 34.0, 34.0);
            p.fill_circle(pr.x + 17.0, pr.y + 17.0, 17.0, Color::WHITE);
            if m.playing { p.icon_pause(pr.x + 17.0, pr.y + 17.0, 13.0, Color::rgb(17, 18, 22)); } else { p.icon_play(pr.x + 17.0, pr.y + 17.0, 13.0, Color::rgb(17, 18, 22)); }
            self.hits.push(HitRegion { rect: pr, id: "med:toggle".into(), tooltip: None });
        } else if let Some(ref wt) = weather {
            let temp = if cfg.temperature_unit == "F" { format!("{}°", wt.temp_f) } else { format!("{}°", wt.temp_c) };
            p.draw_text(&temp, Rect::new(hero.x + 18.0, hero.y + 16.0, 80.0, 36.0), 28.0, 600, Color::WHITE, Align::Left, false);
            p.draw_text(&wt.condition, Rect::new(hero.x + 90.0, hero.y + 24.0, 180.0, 20.0), 12.5, 500, Color::INK2, Align::Left, false);
            p.draw_text(&wt.city, Rect::new(hero.x + 18.0, hero.y + 56.0, 200.0, 18.0), 11.0, 400, Color::INK3, Align::Left, false);
        } else {
            p.draw_text("Clear schedule ahead", Rect::new(hero.x + 18.0, hero.y + 30.0, 260.0, 24.0), 13.0, 500, Color::INK2, Align::Left, false);
        }

        // Timer / Focus row
        if let Some(ref tm) = timer {
            let r = Rect::new(16.0, 170.0, w - 32.0, 64.0);
            p.fill_rounded(r, 14.0, Color::CARD);
            let m = tm.remaining_secs / 60;
            let s = tm.remaining_secs % 60;
            p.draw_text(&format!("{}   {m:02}:{s:02}", tm.label), Rect::new(r.x + 14.0, r.y + 10.0, 200.0, 26.0), 15.0, 600, Color::AMBER, Align::Left, false);
            let pr = Rect::new(r.x + r.w - 76.0, r.y + 12.0, 30.0, 30.0);
            p.fill_circle(pr.x + 15.0, pr.y + 15.0, 15.0, Color::CARD_HOVER);
            if tm.running { p.icon_pause(pr.x + 15.0, pr.y + 15.0, 11.0, Color::WHITE); } else { p.icon_play(pr.x + 15.0, pr.y + 15.0, 11.0, Color::WHITE); }
            self.hits.push(HitRegion { rect: pr, id: "t:toggle".into(), tooltip: None });
            let xr = Rect::new(r.x + r.w - 40.0, r.y + 12.0, 30.0, 30.0);
            p.fill_circle(xr.x + 15.0, xr.y + 15.0, 15.0, Color::rgba(244, 63, 94, 0.25));
            p.icon_close(xr.x + 15.0, xr.y + 15.0, 10.0, Color::ROSE);
            self.hits.push(HitRegion { rect: xr, id: "t:stop".into(), tooltip: None });
            let pct = if tm.total_secs > 0 { tm.remaining_secs as f32 / tm.total_secs as f32 } else { 0.0 };
            p.fill_rounded(Rect::new(r.x + 14.0, r.y + 46.0, r.w - 28.0, 6.0), 3.0, Color::rgba(255, 255, 255, 0.1));
            p.fill_rounded(Rect::new(r.x + 14.0, r.y + 46.0, (r.w - 28.0) * pct, 6.0), 3.0, Color::AMBER);
        } else {
            let cw = (w - 42.0) / 2.0;
            let t1 = Rect::new(16.0, 170.0, cw, 62.0);
            p.fill_rounded(t1, 14.0, Color::CARD);
            p.draw_text("Timer", Rect::new(t1.x + 14.0, t1.y + 12.0, cw - 28.0, 16.0), 11.0, 400, Color::INK2, Align::Left, false);
            p.draw_text("Start 10 min", Rect::new(t1.x + 14.0, t1.y + 30.0, cw - 28.0, 22.0), 13.5, 600, Color::WHITE, Align::Left, false);
            self.hits.push(HitRegion { rect: t1, id: "tm:10".into(), tooltip: None });

            let t2 = Rect::new(26.0 + cw, 170.0, cw, 62.0);
            p.fill_rounded(t2, 14.0, Color::CARD);
            p.draw_text("Focus", Rect::new(t2.x + 14.0, t2.y + 12.0, cw - 28.0, 16.0), 11.0, 400, Color::INK2, Align::Left, false);
            p.draw_text("Start 25 min", Rect::new(t2.x + 14.0, t2.y + 30.0, cw - 28.0, 22.0), 13.5, 600, Color::WHITE, Align::Left, false);
            self.hits.push(HitRegion { rect: t2, id: "tm:25".into(), tooltip: None });
        }

        // Quick jump buttons
        let row_y = 246.0;
        let qbw = (w - 48.0) / 3.0;
        for (i, (lbl, target)) in [("Search", "open:search"), ("Wallpaper", "open:wallpaper"), ("Controls", "open:quick")].iter().enumerate() {
            let r = Rect::new(16.0 + i as f32 * (qbw + 8.0), row_y, qbw, 36.0);
            p.fill_rounded(r, 12.0, Color::CARD);
            p.draw_text(lbl, r, 11.5, 500, Color::WHITE, Align::Center, false);
            self.hits.push(HitRegion { rect: r, id: target.to_string(), tooltip: None });
        }

        // File Stash preview (drag files onto the bar pill to stash!)
        let stash = state.db.list_stash().unwrap_or_default();
        let sy = 294.0;
        p.draw_text(
            &format!("Stash ({}) · drop files on the bar", stash.len()),
            Rect::new(18.0, sy, w - 36.0, 16.0),
            10.5,
            600,
            Color::INK3,
            Align::Left,
            false,
        );
        if stash.is_empty() {
            let er = Rect::new(16.0, sy + 20.0, w - 32.0, 34.0);
            p.fill_rounded(er, 11.0, Color::CARD);
            p.draw_text("Drop any file onto Tishrīn to keep it handy", er, 11.0, 400, Color::INK3, Align::Center, false);
        } else {
            let sw = (w - 42.0) / 2.0;
            for (i, it) in stash.iter().take(2).enumerate() {
                let r = Rect::new(16.0 + i as f32 * (sw + 10.0), sy + 20.0, sw, 34.0);
                p.fill_rounded(r, 11.0, Color::CARD);
                p.draw_text(&it.name, Rect::new(r.x + 10.0, r.y, r.w - 36.0, r.h), 11.0, 500, Color::WHITE, Align::Left, false);
                self.hits.push(HitRegion { rect: Rect::new(r.x, r.y, r.w - 26.0, r.h), id: format!("stash:open:{}", it.path), tooltip: Some(it.path.clone()) });
                let xr = Rect::new(r.x + r.w - 24.0, r.y + 7.0, 20.0, 20.0);
                p.draw_text("×", xr, 12.5, 600, Color::INK3, Align::Center, false);
                self.hits.push(HitRegion { rect: xr, id: format!("stash:del:{}", it.id), tooltip: None });
            }
        }

        // Inline To-dos preview
        let todos = state.db.list_todos().unwrap_or_default();
        let ty = 358.0;
        p.draw_text("To-dos", Rect::new(18.0, ty, 120.0, 16.0), 10.5, 600, Color::INK3, Align::Left, false);
        let tr_all = Rect::new(w - 86.0, ty - 2.0, 70.0, 20.0);
        p.draw_text("All →", tr_all, 10.5, 500, accent, Align::Right, false);
        self.hits.push(HitRegion { rect: tr_all, id: "open:todos".into(), tooltip: None });
        for (i, td) in todos.iter().filter(|t| !t.done).take(2).enumerate() {
            let r = Rect::new(16.0, ty + 20.0 + i as f32 * 30.0, w - 32.0, 26.0);
            p.fill_rounded(r, 9.0, Color::CARD);
            p.stroke_rounded(Rect::new(r.x + 8.0, r.y + 6.0, 14.0, 14.0), 7.0, Color::INK3, 1.2);
            p.draw_text(&td.text, Rect::new(r.x + 28.0, r.y, r.w - 36.0, r.h), 11.0, 500, Color::WHITE, Align::Left, false);
            self.hits.push(HitRegion { rect: r, id: format!("todo:tog:{}", td.id), tooltip: Some("Mark done".into()) });
        }

        // Quick widget launcher strip (Stopwatch, Pomodoro, Weather, Notes, Units, Currency, Picker, Bin)
        let wy = 438.0;
        let icons = [
            ("⏱", "open:stopwatch", "Stopwatch"),
            ("🍅", "open:pomodoro", "Pomodoro"),
            ("🌤", "open:weather", "Weather"),
            ("✎", "open:notes", "Notes"),
            ("⇄", "open:units", "Units"),
            ("$", "open:currency", "Currency"),
            ("◉", "open:picker", "Colour picker"),
            ("🗑", "open:recycle", "Recycle Bin"),
        ];
        let iw = (w - 32.0 - 7.0 * 6.0) / 8.0;
        for (i, (sym, oid, tip)) in icons.iter().enumerate() {
            let hov = self.hover_id.as_deref() == Some(*oid);
            let base_r = Rect::new(16.0 + i as f32 * (iw + 6.0), wy, iw, 28.0);
            let draw_r = if hov {
                Rect::new(base_r.x - 1.5, base_r.y - 2.5, base_r.w + 3.0, base_r.h + 3.0)
            } else {
                base_r
            };
            if hov {
                p.fill_rounded(Rect::new(draw_r.x - 1.5, draw_r.y - 1.5, draw_r.w + 3.0, draw_r.h + 3.0), 11.5, accent.with_alpha(0.22));
                p.fill_rounded(draw_r, 10.0, Color::rgba(255, 255, 255, 0.16));
                p.stroke_rounded(draw_r, 10.0, Color::rgba(255, 255, 255, 0.42), 1.0);
                p.line(draw_r.x + 8.0, draw_r.y + 1.0, draw_r.x + draw_r.w - 8.0, draw_r.y + 1.0, Color::rgba(255, 255, 255, 0.65), 1.0);
            } else {
                p.fill_rounded(draw_r, 9.0, Color::CARD);
            }
            p.draw_text(sym, draw_r, if hov { 13.5 } else { 12.0 }, 600, Color::WHITE, Align::Center, false);
            self.hits.push(HitRegion { rect: base_r, id: (*oid).into(), tooltip: Some((*tip).into()) });
        }

        // Bottom footer: Quit + Open Settings
        let qr = Rect::new(16.0, h - 48.0, 120.0, 32.0);
        p.fill_rounded(qr, 16.0, Color::rgba(244, 63, 94, 0.18));
        p.draw_text("Quit Tishrīn", qr, 11.5, 500, Color::ROSE, Align::Center, false);
        self.hits.push(HitRegion { rect: qr, id: "sys:quit".into(), tooltip: None });

        let rr = Rect::new(w - 178.0, h - 48.0, 162.0, 32.0);
        p.fill_rounded(rr, 16.0, accent.with_alpha(0.22));
        p.draw_text("Open Settings →", rr, 11.5, 500, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: rr, id: "open:settings".into(), tooltip: None });
    }

    fn draw_search(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32, accent: Color) {
        let (apps, pins, cfg) = {
            let d = state.data.lock().unwrap();
            (d.installed_apps.clone(), d.pinned_apps.clone(), d.config.clone())
        };

        // Pure live rf-glass refraction (matches Home, Quick Controls, and the top bar!)

        // Top search bar: crisp magnifier, blinking caret, subtle mic (Win+H), and esc keycap
        p.icon_search(28.0, 29.0, 16.0, if self.search_query.is_empty() { Color::INK2 } else { accent });
        let mic_r = Rect::new(w - 80.0, 17.0, 24.0, 24.0);
        if self.hover_id.as_deref() == Some("sr:mic") {
            p.fill_circle(mic_r.x + 12.0, mic_r.y + 12.0, 12.0, Color::rgba(255, 255, 255, 0.12));
        }
        p.icon_mic(mic_r.x + 12.0, mic_r.y + 12.0, 14.0, Color::INK2);
        self.hits.push(HitRegion { rect: mic_r, id: "sr:mic".into(), tooltip: Some("Voice typing (Win+H)".into()) });

        let esc_r = Rect::new(w - 50.0, 18.0, 34.0, 22.0);
        p.fill_rounded(esc_r, 6.0, if self.hover_id.as_deref() == Some("sr:close") { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.09) });
        p.draw_text("esc", esc_r, 10.0, 500, Color::INK2, Align::Center, false);
        self.hits.push(HitRegion { rect: esc_r, id: "sr:close".into(), tooltip: Some("Close".into()) });

        let disp = if self.search_query.is_empty() {
            "Search apps, files, and settings"
        } else {
            &self.search_query
        };
        let q_col = if self.search_query.is_empty() { Color::INK3 } else { Color::WHITE };
        p.draw_text(disp, Rect::new(48.0, 8.0, w - 138.0, 42.0), 15.0, 500, q_col, Align::Left, false);

        if !self.search_query.is_empty() {
            let tw = p.gfx.measure_text(&self.search_query, 15.0, 500);
            let blink = (chrono::Utc::now().timestamp_millis() / 520) % 2 == 0;
            if blink {
                p.fill_rounded(Rect::new((48.0 + tw + 2.0).min(w - 92.0), 19.0, 1.8, 20.0), 1.0, accent);
            }
        }

        if self.search_query.trim().is_empty() {
            // Empty state (1:1 Oriel 00:19.333): evenly balanced real-icon Pinned row + crisp icon power bar
            p.draw_text("Pinned", Rect::new(22.0, 62.0, 120.0, 16.0), 10.5, 500, Color::INK3, Align::Left, false);
            p.draw_text("All apps", Rect::new(w - 110.0, 62.0, 88.0, 16.0), 10.5, 500, Color::INK3, Align::Right, false);

            let shown_pins: Vec<_> = pins.iter().take(5).collect();
            let count = shown_pins.len().max(1) as f32;
            let slot_w = (w - 40.0) / count;
            for (i, app) in shown_pins.iter().enumerate() {
                let tx = 20.0 + i as f32 * slot_w;
                let tw = slot_w.min(96.0);
                let tr = Rect::new(tx + (slot_w - tw) / 2.0, 82.0, tw, 76.0);
                let hit_id = format!("sr:app:{}", app.path);
                let hov = self.hover_id.as_deref() == Some(hit_id.as_str());
                if hov {
                    p.fill_rounded(tr, 12.0, Color::rgba(255, 255, 255, 0.08));
                }
                let icon_box = Rect::new(tr.x + (tr.w - 40.0) / 2.0, tr.y + 8.0, 40.0, 40.0);
                let mut drew_icon = false;
                if let Some(url) = crate::bar::get_icon_nonblocking(state, &app.path) {
                    if let Some(bmp) = self.surface.get_or_load_data_url(&format!("sico:{}", app.path), &url) {
                        p.draw_bitmap_rounded(&bmp, icon_box, 9.0);
                        drew_icon = true;
                    }
                }
                if !drew_icon {
                    p.fill_rounded(icon_box, 10.0, Color::rgba(255, 255, 255, 0.10));
                    let ch = app.name.chars().next().unwrap_or('A').to_uppercase().to_string();
                    p.draw_text(&ch, icon_box, 16.0, 700, Color::WHITE, Align::Center, false);
                }
                p.draw_text(&app.name, Rect::new(tr.x + 2.0, tr.y + 54.0, tr.w - 4.0, 16.0), 10.5, 500, Color::INK2, Align::Center, false);
                self.hits.push(HitRegion { rect: tr, id: hit_id, tooltip: Some(app.name.clone()) });
            }

            // Bottom user & clean vector power icon bar (zero clunky text boxes!)
            p.line(18.0, h - 46.0, w - 18.0, h - 46.0, Color::rgba(255, 255, 255, 0.08), 1.0);
            p.fill_circle(31.0, h - 23.0, 11.5, accent.with_alpha(0.22));
            let mark = crate::mascot::MascotAnim::new();
            mark.draw(p, Rect::new(21.0, h - 30.0, 20.0, 14.0), accent, false, false);
            p.draw_text(&cfg.user_name, Rect::new(50.0, h - 33.0, 160.0, 20.0), 12.0, 500, Color::WHITE, Align::Left, false);

            let footer_btns = [("pw:lock", "Lock"), ("open:settings", "Settings")];
            let mut px = w - 20.0 - (70.0 + 82.0 + 8.0);
            for (fid, flbl) in footer_btns {
                let bw = if fid == "open:settings" { 82.0 } else { 70.0 };
                let pr = Rect::new(px, h - 35.0, bw, 24.0);
                let hov = self.hover_id.as_deref() == Some(fid);
                p.fill_rounded(pr, 8.0, if hov { Color::rgba(255, 255, 255, 0.14) } else { Color::rgba(255, 255, 255, 0.06) });
                if fid == "pw:lock" {
                    p.icon_lock(pr.x + 15.0, pr.y + 12.0, 12.0, Color::INK2);
                } else {
                    p.icon_gear(pr.x + 15.0, pr.y + 12.0, 12.0, Color::INK2);
                }
                p.draw_text(flbl, Rect::new(pr.x + 24.0, pr.y, pr.w - 28.0, pr.h), 10.5, 500, Color::WHITE, Align::Center, false);
                self.hits.push(HitRegion { rect: pr, id: fid.into(), tooltip: None });
                px += bw + 8.0;
            }
            return;
        }

        // Active typing results (1:1 Oriel 00:20.667: vivid amber math + borderless clean rows + REAL icons!)
        let results = search::engine::run_search(&self.search_query, &apps);
        let mut ry = 62.0;
        for (i, res) in results.iter().take(7).enumerate() {
            let is_math = res.kind == "math";
            let rh = if is_math { 58.0 } else { 44.0 };
            let r = Rect::new(14.0, ry, w - 28.0, rh);
            let sel = i == self.search_selected;
            let hit_id = format!("sr:{}:{}", res.kind, res.payload);
            let hov = self.hover_id.as_deref() == Some(hit_id.as_str());

            if sel || hov {
                p.fill_rounded(r, 12.0, Color::rgba(255, 255, 255, if is_math { 0.06 } else { 0.08 }));
            }

            if is_math {
                let ir = Rect::new(r.x + 10.0, r.y + 10.0, 38.0, 38.0);
                p.fill_rounded(ir, 10.0, Color::rgba(146, 64, 14, 0.34));
                p.draw_text("=", ir, 21.0, 700, Color::rgb(251, 191, 36), Align::Center, false);
                p.draw_text(&res.title, Rect::new(r.x + 58.0, r.y + 7.0, r.w - 140.0, 26.0), 20.0, 700, Color::rgb(251, 146, 60), Align::Left, false);
                p.draw_text(&res.subtitle, Rect::new(r.x + 58.0, r.y + 34.0, r.w - 140.0, 16.0), 10.5, 400, Color::INK3, Align::Left, false);
                p.draw_text("Copy ↵", Rect::new(r.x + r.w - 76.0, r.y + 16.0, 62.0, 24.0), 11.0, 500, Color::INK2, Align::Right, false);
            } else {
                let ir = Rect::new(r.x + 10.0, r.y + 7.0, 30.0, 30.0);
                let mut drew = false;
                if res.kind == "app" {
                    if let Some(url) = crate::bar::get_icon_nonblocking(state, &res.payload) {
                        if let Some(bmp) = self.surface.get_or_load_data_url(&format!("sico:{}", res.payload), &url) {
                            p.draw_bitmap_rounded(&bmp, ir, 7.0);
                            drew = true;
                        }
                    }
                }
                if !drew {
                    let (badge_bg, glyph, fg) = match res.kind.as_str() {
                        "command" => (accent.with_alpha(0.24), "›", accent),
                        "setting" => (Color::rgba(99, 102, 241, 0.24), "⚙", Color::rgb(165, 180, 252)),
                        "web" => (Color::rgba(255, 255, 255, 0.08), "⌕", Color::WHITE),
                        _ => (Color::rgba(255, 255, 255, 0.10), "A", Color::WHITE),
                    };
                    p.fill_rounded(ir, 8.0, badge_bg);
                    p.draw_text(glyph, ir, 15.0, 600, fg, Align::Center, false);
                }
                p.draw_text(&res.title, Rect::new(r.x + 50.0, r.y + 5.0, r.w - 140.0, 20.0), 13.0, 600, Color::WHITE, Align::Left, false);
                p.draw_text(&res.subtitle, Rect::new(r.x + 50.0, r.y + 23.0, r.w - 140.0, 15.0), 10.5, 400, Color::INK3, Align::Left, false);
                if sel {
                    p.draw_text("↵", Rect::new(r.x + r.w - 30.0, r.y, 18.0, r.h), 13.0, 600, Color::INK2, Align::Center, false);
                }
            }

            self.hits.push(HitRegion { rect: r, id: hit_id, tooltip: None });
            ry += rh + 4.0;
        }

        // Subtle keyboard hints line
        p.draw_text("↑↓ move   ↵ choose", Rect::new(22.0, h - 24.0, w - 44.0, 16.0), 10.0, 400, Color::INK3, Align::Left, false);
    }

    fn draw_wallpaper(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32, accent: Color) {
        let (tab, wh, hist, note, sort, loading, has_more) = {
            let d = state.data.lock().unwrap();
            (
                d.wallpaper_tab,
                d.wallhaven_items.clone(),
                d.history_items.clone(),
                d.status_note.clone(),
                d.wallhaven_sort.clone(),
                d.wallhaven_loading,
                d.wallhaven_has_more,
            )
        };
        p.draw_text("Wallpaper", Rect::new(18.0, 14.0, 110.0, 22.0), 15.0, 600, Color::WHITE, Align::Left, false);

        // Live Wallhaven sort chips (Top · New · Random) when on Wallhaven tab
        if tab == 0 {
            for (i, (key, lbl)) in [("toplist", "Top"), ("date_added", "New"), ("random", "Random")].iter().enumerate() {
                let sr = Rect::new(112.0 + i as f32 * 64.0, 13.0, 58.0, 24.0);
                let active = sort == *key;
                p.fill_rounded(sr, 12.0, if active { accent.with_alpha(0.28) } else { Color::CARD });
                if active {
                    p.stroke_rounded(sr, 12.0, accent.with_alpha(0.75), 1.0);
                }
                p.draw_text(lbl, sr, 10.5, 600, if active { Color::WHITE } else { Color::INK2 }, Align::Center, false);
                self.hits.push(HitRegion { rect: sr, id: format!("wps:{key}"), tooltip: None });
            }
        }

        for (i, lbl) in ["Wallhaven", "History"].iter().enumerate() {
            let tr = Rect::new(w - 178.0 + i as f32 * 82.0, 12.0, 76.0, 26.0);
            p.fill_rounded(tr, 13.0, if tab == i { accent } else { Color::CARD });
            p.draw_text(lbl, tr, 11.0, 600, if tab == i { Color::rgb(17, 18, 22) } else { Color::INK2 }, Align::Center, false);
            self.hits.push(HitRegion { rect: tr, id: format!("wpt:{i}"), tooltip: None });
        }

        let items = if tab == 0 { &wh } else { &hist };
        let cols = 3usize;
        let gap = 10.0;
        let tw = (w - 36.0 - gap * 2.0 - 8.0) / cols as f32;
        let th = 98.0;
        let view_top = 52.0;
        let view_h = h - 92.0;
        let total_rows = (items.len() + cols - 1) / cols;
        let more_footer = if tab == 0 && (has_more || loading) { 46.0 } else { 0.0 };
        let content_h = if total_rows == 0 {
            0.0
        } else {
            total_rows as f32 * (th + gap) - gap + more_footer
        };
        self.wp_max_scroll = (content_h - view_h).max(0.0);
        self.wp_scroll_y = self.wp_scroll_y.clamp(0.0, self.wp_max_scroll);

        let clip_r = Rect::new(14.0, view_top, w - 28.0, view_h);
        p.push_clip(clip_r);
        for (i, item) in items.iter().enumerate() {
            let col = (i % cols) as f32;
            let row = (i / cols) as f32;
            let ry = view_top + row * (th + gap) - self.wp_scroll_y;
            if ry + th < view_top - 4.0 || ry > view_top + view_h + 4.0 {
                continue;
            }
            let r = Rect::new(18.0 + col * (tw + gap), ry, tw, th);
            let hit_id = format!("wp:{}|{}", item.id, item.full_url);
            let hov = self.hover_id.as_deref() == Some(hit_id.as_str());
            p.fill_rounded(r, 12.0, Color::CARD);
            if item.thumb_url.starts_with("data:") {
                if let Some(bmp) = self.surface.get_or_load_data_url(&format!("wp:{}", item.id), &item.thumb_url) {
                    p.draw_bitmap_rounded(&bmp, r, 12.0);
                    if hov {
                        p.fill_rounded(Rect::new(r.x, r.y + r.h - 24.0, r.w, 24.0), 8.0, Color::rgba(0, 0, 0, 0.62));
                        p.draw_text(&item.title, Rect::new(r.x + 8.0, r.y + r.h - 24.0, r.w - 16.0, 24.0), 9.5, 500, Color::WHITE, Align::Center, false);
                    }
                }
            } else {
                p.draw_text("Loading preview…", r, 10.0, 500, Color::INK3, Align::Center, false);
            }
            p.stroke_rounded(
                r,
                12.0,
                if hov { accent.with_alpha(0.95) } else { Color::rgba(255, 255, 255, 0.16) },
                if hov { 2.0 } else { 1.0 },
            );
            let hy0 = r.y.max(view_top);
            let hy1 = (r.y + r.h).min(view_top + view_h);
            if hy1 > hy0 {
                self.hits.push(HitRegion {
                    rect: Rect::new(r.x, hy0, r.w, hy1 - hy0),
                    id: hit_id,
                    tooltip: Some(item.title.clone()),
                });
            }
        }

        // Inline Load More button at bottom of grid
        if tab == 0 && (has_more || loading) && total_rows > 0 {
            let btn_y = view_top + total_rows as f32 * (th + gap) - self.wp_scroll_y;
            if btn_y + 34.0 >= view_top && btn_y <= view_top + view_h {
                let br = Rect::new(w / 2.0 - 82.0, btn_y + 2.0, 164.0, 32.0);
                p.fill_rounded(br, 16.0, if loading { Color::CARD } else { accent.with_alpha(0.24) });
                p.stroke_rounded(br, 16.0, accent.with_alpha(0.55), 1.0);
                p.draw_text(
                    if loading { "Loading more…" } else { "Load more (+24)" },
                    br,
                    11.5,
                    600,
                    Color::WHITE,
                    Align::Center,
                    false,
                );
                if !loading {
                    let hy0 = br.y.max(view_top);
                    let hy1 = (br.y + br.h).min(view_top + view_h);
                    if hy1 > hy0 {
                        self.hits.push(HitRegion {
                            rect: Rect::new(br.x, hy0, br.w, hy1 - hy0),
                            id: "wp:more".into(),
                            tooltip: Some("Fetch next page from Wallhaven".into()),
                        });
                    }
                }
            }
        }
        p.pop_clip();

        // Slim liquid scrollbar thumb when scrollable
        if self.wp_max_scroll > 1.0 {
            let track_x = w - 12.0;
            let track_h = view_h;
            p.fill_rounded(Rect::new(track_x, view_top, 4.0, track_h), 2.0, Color::rgba(255, 255, 255, 0.10));
            let thumb_h = (track_h * (view_h / content_h)).clamp(28.0, track_h);
            let frac = (self.wp_scroll_y / self.wp_max_scroll).clamp(0.0, 1.0);
            let thumb_y = view_top + frac * (track_h - thumb_h);
            p.fill_rounded(Rect::new(track_x, thumb_y, 4.0, thumb_h), 2.0, accent.with_alpha(0.72));
        }

        p.draw_text(&note, Rect::new(18.0, h - 34.0, w - 150.0, 20.0), 11.0, 400, Color::INK3, Align::Left, false);
        if tab == 0 && has_more && !loading {
            let mr = Rect::new(w - 118.0, h - 36.0, 100.0, 24.0);
            p.fill_rounded(mr, 12.0, Color::CARD_HOVER);
            p.draw_text("Load more", mr, 10.5, 600, accent, Align::Center, false);
            self.hits.push(HitRegion { rect: mr, id: "wp:more".into(), tooltip: None });
        }
    }

    fn draw_settings(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32, accent: Color) {
        let cfg = state.data.lock().unwrap().config.clone();
        if let Some(bmp) = self.surface.get_or_load_bytes("m:idle", MASCOT_IDLE) {
            p.draw_bitmap(&bmp, Rect::new(18.0, 17.0, 28.0, 16.0));
        }
        p.draw_text("Tishrīn Settings", Rect::new(54.0, 14.0, 160.0, 24.0), 15.0, 600, Color::WHITE, Align::Left, false);
        for (i, lbl) in ["General", "Quick", "Widgets", "About"].iter().enumerate() {
            let tr = Rect::new(w - 310.0 + i as f32 * 74.0, 13.0, 68.0, 26.0);
            p.fill_rounded(tr, 13.0, if self.settings_tab == i { accent } else { Color::CARD });
            p.draw_text(lbl, tr, 11.0, 600, if self.settings_tab == i { Color::rgb(17, 18, 22) } else { Color::INK2 }, Align::Center, false);
            self.hits.push(HitRegion { rect: tr, id: format!("stab:{i}"), tooltip: None });
        }

        let mut cy = 58.0;
        match self.settings_tab {
            0 => {
                for (lbl, on, id) in [
                    ("Hide Windows 11 taskbar", cfg.hide_windows_taskbar, "cfg:hide_tb"),
                    ("Intercept Win key for Search", cfg.intercept_win_key, "cfg:win_key"),
                    ("Intercept Alt+Tab switcher", cfg.intercept_alt_tab, "cfg:alt_tab"),
                    ("Animated Tishrīn mascot", cfg.mascot_enabled, "cfg:mascot"),
                    ("Synced song lyrics (LRCLIB)", cfg.lyrics_enabled, "cfg:lyrics"),
                    ("24-hour clock", cfg.time_format_24h, "cfg:24h"),
                    ("Auto-check for updates", cfg.auto_update, "cfg:auto_upd"),
                    ("Use Tishrīn Files (rustyfiles)", cfg.use_tishrin_files, "cfg:tishrin_files"),
                ] {
                    self.draw_toggle_row(p, Rect::new(18.0, cy, w - 36.0, 44.0), lbl, on, accent, id);
                    cy += 51.0;
                }
                let fs = state.data.lock().unwrap().files_status.clone();
                if let crate::files_mgr::FilesStatus::Error(ref e) = fs {
                    p.draw_text(e, Rect::new(18.0, h - 72.0, w - 36.0, 18.0), 10.5, 500, Color::ROSE, Align::Left, false);
                }
                let qr = Rect::new(18.0, h - 48.0, 180.0, 32.0);
                p.fill_rounded(qr, 16.0, Color::CARD);
                p.draw_text("Restore Windows Taskbar", qr, 11.5, 500, Color::WHITE, Align::Center, false);
                self.hits.push(HitRegion { rect: qr, id: "sys:restore".into(), tooltip: None });

                // Tishrīn Files install / open button right next to Restore Taskbar
                let fr = Rect::new(w - 222.0, h - 48.0, 204.0, 32.0);
                let (flbl, fid, fbg) = match &fs {
                    crate::files_mgr::FilesStatus::Ready => (
                        "Open Tishrīn Files ↗".to_string(),
                        "files:open",
                        accent.with_alpha(0.28),
                    ),
                    crate::files_mgr::FilesStatus::Downloading { pct } => (
                        format!("Installing Files… {pct}%"),
                        "files:busy",
                        Color::CARD,
                    ),
                    crate::files_mgr::FilesStatus::Extracting => (
                        "Extracting Files…".to_string(),
                        "files:busy",
                        Color::CARD,
                    ),
                    _ => (
                        "Install Tishrīn Files".to_string(),
                        "files:install",
                        accent.with_alpha(0.22),
                    ),
                };
                p.fill_rounded(fr, 16.0, fbg);
                p.stroke_rounded(fr, 16.0, accent.with_alpha(0.50), 1.0);
                p.draw_text(&flbl, fr, 11.5, 600, Color::WHITE, Align::Center, false);
                if fid != "files:busy" {
                    self.hits.push(HitRegion {
                        rect: fr,
                        id: fid.into(),
                        tooltip: Some("MIT rustyfiles companion file manager".into()),
                    });
                }
            }
            1 => {
                let bri_sup = system::controls::is_brightness_supported();
                let bat_sup = state.data.lock().unwrap().controls.as_ref().and_then(|c| c.battery_percent).is_some();
                p.draw_text(
                    &format!("Detected: Brightness {} · Battery {}", if bri_sup { "supported" } else { "not supported" }, if bat_sup { "present" } else { "none (desktop)" }),
                    Rect::new(18.0, cy, w - 36.0, 22.0),
                    11.0,
                    400,
                    Color::INK2,
                    Align::Left,
                    false,
                );
                cy += 32.0;
                for (lbl, on, id) in [
                    ("Wi-Fi radio toggle tile", cfg.qc_show_wifi, "cfg:qc_wifi"),
                    ("Bluetooth radio toggle tile", cfg.qc_show_bluetooth, "cfg:qc_bt"),
                    ("Volume slider", cfg.qc_show_volume, "cfg:qc_vol"),
                ] {
                    self.draw_toggle_row(p, Rect::new(18.0, cy, w - 36.0, 44.0), lbl, on, accent, id);
                    cy += 52.0;
                }
            }
            2 => {
                let items = [
                    ("memory", "Memory", "left"),
                    ("cpu", "Processor", "left"),
                    ("gpu", "Graphics %", "left"),
                    ("net", "Network", "left"),
                    ("disk", "Storage", "left"),
                    ("temp", "Temperature", "left"),
                    ("weather", "Weather 7d/AQI", "left"),
                    ("ai_usage", "AI Usage", "right"),
                    ("wallpaper", "Wallpaper", "right"),
                    ("desktop", "Show desktop", "right"),
                    ("osk", "Touch Keyboard", "right"),
                    ("keyboard", "Language", "right"),
                    ("clocks", "World clock", "right"),
                    ("stopwatch", "Stopwatch", "right"),
                    ("pomodoro", "Pomodoro", "right"),
                    ("countdown", "Countdowns", "right"),
                    ("todos", "To-dos", "right"),
                    ("notes", "Notes", "right"),
                    ("recycle", "Recycle Bin", "right"),
                    ("devices", "Device batteries", "right"),
                    ("units", "Unit converter", "right"),
                    ("currency", "Currency", "right"),
                    ("picker", "Colour picker", "right"),
                    ("progress", "Day/Year progress", "right"),
                    ("headlines", "Headlines (RSS)", "right"),
                    ("markets", "Crypto prices", "right"),
                    ("github", "GitHub activity", "right"),
                    ("connectors", "API Connectors", "right"),
                ];
                let rows = ((items.len() + 1) / 2) as f32;
                let view_h = h - cy - 18.0;
                let total_h = rows * 48.0;
                let max_scroll = (total_h - view_h).max(0.0);
                let scroll = {
                    let mut d = state.data.lock().unwrap();
                    d.widgets_ui.widgets_max_scroll = max_scroll;
                    d.widgets_ui.widgets_scroll = d.widgets_ui.widgets_scroll.clamp(0.0, max_scroll);
                    d.widgets_ui.widgets_scroll
                };
                let clip_r = Rect::new(14.0, cy, w - 28.0, view_h);
                p.push_clip(clip_r);
                let cw = (w - 46.0) / 2.0;
                for (i, (id, lbl, side)) in items.iter().enumerate() {
                    let col = (i % 2) as f32;
                    let row = (i / 2) as f32;
                    let ry = cy + row * 48.0 - scroll;
                    if ry + 42.0 < cy || ry > cy + view_h {
                        continue;
                    }
                    let pinned = if *side == "left" {
                        cfg.left_widgets.iter().any(|x| x == id || (*id == "disk" && x == "storage"))
                    } else {
                        cfg.right_widgets.iter().any(|x| x == id || (*id == "clocks" && x == "world_clock"))
                    };
                    let r = Rect::new(18.0 + col * (cw + 10.0), ry, cw, 40.0);
                    p.fill_rounded(r, 12.0, Color::CARD);
                    p.draw_text(lbl, Rect::new(r.x + 12.0, r.y, cw - 88.0, r.h), 11.5, 500, Color::WHITE, Align::Left, false);
                    let pr = Rect::new(r.x + r.w - 70.0, r.y + 8.0, 60.0, 24.0);
                    p.fill_rounded(pr, 12.0, if pinned { accent } else { Color::rgba(255, 255, 255, 0.1) });
                    p.draw_text(if pinned { "Pinned" } else { "Pin" }, pr, 10.5, 600, if pinned { Color::rgb(17, 18, 22) } else { Color::WHITE }, Align::Center, false);
                    if ry >= cy - 4.0 && ry + 40.0 <= cy + view_h + 4.0 {
                        self.hits.push(HitRegion { rect: pr, id: format!("pin:{side}:{id}"), tooltip: None });
                    }
                }
                p.pop_clip();
            }
            _ => {
                let upd = state.data.lock().unwrap().update_status.clone();
                p.draw_text(
                    &format!("Tishrīn Native v{}", crate::updater::APP_VERSION),
                    Rect::new(18.0, cy + 8.0, w - 36.0, 28.0),
                    20.0,
                    600,
                    Color::WHITE,
                    Align::Left,
                    false,
                );
                p.draw_text("Pure Rust · Win32 + Direct2D + DirectWrite", Rect::new(18.0, cy + 38.0, w - 36.0, 20.0), 12.5, 500, accent, Align::Left, false);
                p.draw_text("Zero WebView2 · Zero Chromium · Instant launch · Under 50 MB RAM.", Rect::new(18.0, cy + 62.0, w - 36.0, 22.0), 11.5, 400, Color::INK2, Align::Left, false);

                // Auto-Updater Card
                let card = Rect::new(18.0, cy + 100.0, w - 36.0, 118.0);
                p.fill_rounded(card, 16.0, Color::CARD);
                p.stroke_rounded(card, 16.0, Color::rgba(255, 255, 255, 0.10), 1.0);
                p.draw_text("Updates", Rect::new(card.x + 16.0, card.y + 12.0, 120.0, 20.0), 13.0, 600, Color::WHITE, Align::Left, false);

                let (status_txt, status_col) = match &upd {
                    crate::updater::UpdateStatus::Idle => ("Ready to check GitHub Releases".to_string(), Color::INK2),
                    crate::updater::UpdateStatus::Checking => ("Checking for updates…".to_string(), accent),
                    crate::updater::UpdateStatus::UpToDate => (format!("You're up to date (v{})", crate::updater::APP_VERSION), Color::EMERALD),
                    crate::updater::UpdateStatus::Available(info) => {
                        let mb = if info.size_bytes > 0 { format!(" · {:.1} MB", info.size_bytes as f64 / 1_048_576.0) } else { String::new() };
                        (format!("New version {} available{mb}", info.tag), Color::SKY)
                    }
                    crate::updater::UpdateStatus::Downloading { info, pct, downloaded_bytes } => {
                        let mb_done = *downloaded_bytes as f64 / 1_048_576.0;
                        let mb_tot = if info.size_bytes > 0 {
                            format!(" / {:.1} MB", info.size_bytes as f64 / 1_048_576.0)
                        } else {
                            String::new()
                        };
                        (format!("Downloading {}… {pct}% ({mb_done:.1} MB{mb_tot})", info.tag), accent)
                    }
                    crate::updater::UpdateStatus::Installing => ("Installing & restarting…".to_string(), Color::EMERALD),
                    crate::updater::UpdateStatus::Error(e) => (e.clone(), Color::ROSE),
                };
                p.draw_text(&status_txt, Rect::new(card.x + 16.0, card.y + 36.0, card.w - 32.0, 22.0), 11.5, 500, status_col, Align::Left, false);

                if let crate::updater::UpdateStatus::Downloading { pct, .. } = &upd {
                    let bar_r = Rect::new(card.x + 16.0, card.y + 62.0, card.w - 32.0, 6.0);
                    p.fill_rounded(bar_r, 3.0, Color::rgba(255, 255, 255, 0.12));
                    let fw = (bar_r.w * (*pct as f32 / 100.0)).max(6.0);
                    p.fill_rounded(Rect::new(bar_r.x, bar_r.y, fw, bar_r.h), 3.0, Color::SKY);
                }

                let btn_y = card.y + 74.0;
                let busy = matches!(
                    upd,
                    crate::updater::UpdateStatus::Checking
                        | crate::updater::UpdateStatus::Downloading { .. }
                        | crate::updater::UpdateStatus::Installing
                );
                let chk_r = Rect::new(card.x + 16.0, btn_y, 142.0, 32.0);
                p.fill_rounded(chk_r, 16.0, if busy { Color::CARD } else { Color::CARD_HOVER });
                p.draw_text(
                    if matches!(upd, crate::updater::UpdateStatus::Checking) {
                        "Checking…"
                    } else {
                        "Check for updates"
                    },
                    chk_r,
                    11.5,
                    600,
                    if busy { Color::INK3 } else { Color::WHITE },
                    Align::Center,
                    false,
                );
                if !busy {
                    self.hits.push(HitRegion { rect: chk_r, id: "upd:check".into(), tooltip: None });
                }

                if let crate::updater::UpdateStatus::Available(info) = &upd {
                    let ins_r = Rect::new(card.x + 168.0, btn_y, 144.0, 32.0);
                    p.fill_rounded(ins_r, 16.0, Color::SKY);
                    p.draw_text("Install & restart", ins_r, 11.5, 700, Color::rgb(12, 16, 24), Align::Center, false);
                    self.hits.push(HitRegion { rect: ins_r, id: "upd:install".into(), tooltip: Some("Download and restart".into()) });

                    let lnk_r = Rect::new(card.x + 322.0, btn_y, 110.0, 32.0);
                    p.fill_rounded(lnk_r, 16.0, Color::CARD);
                    p.draw_text("Notes ↗", lnk_r, 11.0, 500, Color::INK2, Align::Center, false);
                    self.hits.push(HitRegion { rect: lnk_r, id: format!("upd:open:{}", info.page_url), tooltip: None });
                }

                let repo_r = Rect::new(18.0, h - 48.0, 176.0, 32.0);
                p.fill_rounded(repo_r, 16.0, Color::CARD);
                p.draw_text("Open GitHub Releases ↗", repo_r, 11.0, 500, Color::INK2, Align::Center, false);
                self.hits.push(HitRegion {
                    rect: repo_r,
                    id: "upd:open:https://github.com/thegamern94-art/tishrin/releases".into(),
                    tooltip: None,
                });
            }
        }
    }

    fn draw_toggle_row(&mut self, p: &mut Painter, r: Rect, label: &str, on: bool, accent: Color, id: &str) {
        p.fill_rounded(r, 12.0, Color::CARD);
        p.draw_text(label, Rect::new(r.x + 14.0, r.y, r.w - 78.0, r.h), 12.5, 500, Color::WHITE, Align::Left, false);
        let tr = Rect::new(r.x + r.w - 54.0, r.y + 11.0, 40.0, 22.0);
        p.fill_rounded(tr, 11.0, if on { accent } else { Color::rgba(255, 255, 255, 0.16) });
        let kx = if on { tr.x + 29.0 } else { tr.x + 11.0 };
        p.fill_circle(kx, tr.y + 11.0, 8.0, Color::WHITE);
        self.hits.push(HitRegion { rect: r, id: id.into(), tooltip: None });
    }

    fn draw_calendar(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32, accent: Color) {
        use chrono::{Datelike, NaiveDate};
        let now = chrono::Local::now();
        let today = now.date_naive();
        let events = state.db.list_events().unwrap_or_default();

        // Left column: full Month Calendar grid
        let lw = 248.0;
        p.draw_text(&now.format("%B %Y").to_string(), Rect::new(18.0, 14.0, lw, 24.0), 16.0, 700, Color::WHITE, Align::Left, false);
        let dows = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
        let cw = lw / 7.0;
        for (i, d) in dows.iter().enumerate() {
            p.draw_text(d, Rect::new(18.0 + i as f32 * cw, 46.0, cw, 18.0), 10.0, 600, Color::INK3, Align::Center, false);
        }
        let first = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
        let start_col = first.weekday().num_days_from_monday() as i32;
        let days_in_month = match today.month() {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ => if today.year() % 4 == 0 && (today.year() % 100 != 0 || today.year() % 400 == 0) { 29 } else { 28 },
        };
        for day in 1..=days_in_month {
            let slot = start_col + day - 1;
            let col = (slot % 7) as f32;
            let row = (slot / 7) as f32;
            let cell = Rect::new(18.0 + col * cw, 68.0 + row * 36.0, cw - 2.0, 32.0);
            let is_today = day as u32 == today.day();
            let date_s = format!("{:04}-{:02}-{:02}", today.year(), today.month(), day);
            let has_ev = events.iter().any(|e| e.date == date_s);
            if is_today {
                p.fill_rounded(Rect::new(cell.x + 3.0, cell.y + 2.0, cell.w - 6.0, 26.0), 13.0, accent);
            }
            p.draw_text(
                &day.to_string(),
                Rect::new(cell.x, cell.y, cell.w, 28.0),
                11.5,
                if is_today { 700 } else { 500 },
                if is_today { Color::rgb(16, 17, 22) } else { Color::WHITE },
                Align::Center,
                false,
            );
            if has_ev && !is_today {
                p.fill_circle(cell.x + cell.w * 0.5, cell.y + 27.0, 2.2, accent);
            }
        }

        // Right column: Natural-language quick-add + Upcoming schedule
        let rx = 282.0;
        let rw = w - rx - 18.0;
        p.draw_text("Upcoming", Rect::new(rx, 16.0, rw, 22.0), 13.5, 600, Color::WHITE, Align::Left, false);

        let ib = Rect::new(rx, 44.0, rw, 32.0);
        p.fill_rounded(ib, 11.0, Color::rgba(255, 255, 255, 0.08));
        p.stroke_rounded(ib, 11.0, accent.with_alpha(0.45), 1.0);
        let disp = if self.cal_input.is_empty() {
            "Gym Fri 7am, Enter…"
        } else {
            &self.cal_input
        };
        p.draw_text(
            disp,
            Rect::new(ib.x + 10.0, ib.y, ib.w - 20.0, ib.h),
            11.0,
            500,
            if self.cal_input.is_empty() { Color::INK3 } else { Color::WHITE },
            Align::Left,
            false,
        );

        let mut ey = 86.0;
        if events.is_empty() {
            p.draw_text("No upcoming events.", Rect::new(rx, ey + 14.0, rw, 22.0), 11.5, 400, Color::INK3, Align::Left, false);
        } else {
            for ev in events.iter().take(6) {
                let r = Rect::new(rx, ey, rw, 42.0);
                p.fill_rounded(r, 11.0, Color::CARD);
                p.fill_circle(r.x + 11.0, r.y + 21.0, 3.0, accent);
                p.draw_text(&ev.title, Rect::new(r.x + 20.0, r.y + 4.0, r.w - 44.0, 18.0), 11.5, 600, Color::WHITE, Align::Left, false);
                let sub = if ev.time.is_empty() { ev.date.clone() } else { format!("{} · {}", ev.date, ev.time) };
                p.draw_text(&sub, Rect::new(r.x + 20.0, r.y + 22.0, r.w - 44.0, 16.0), 9.5, 400, Color::INK3, Align::Left, false);
                let xr = Rect::new(r.x + r.w - 24.0, r.y + 11.0, 20.0, 20.0);
                p.draw_text("×", xr, 12.5, 600, Color::INK3, Align::Center, false);
                self.hits.push(HitRegion { rect: xr, id: format!("cal:del:{}", ev.id), tooltip: None });
                ey += 48.0;
                if ey > h - 22.0 { break; }
            }
        }
    }

    fn draw_alerts(&mut self, p: &mut Painter, state: &Arc<AppState>, w: f32, h: f32) {
        let (accent, cfg, dnd) = {
            let d = state.data.lock().unwrap();
            let acc = Color::from_hex(&d.theme.accent, 1.0);
            let dnd = d.controls.as_ref().map(|c| c.dnd).unwrap_or(false);
            (acc, d.config.clone(), dnd)
        };
        let all_list = state.db.list_notifications().unwrap_or_default();
        let is_muted = |app: &str| cfg.muted_notification_apps.iter().any(|m| m.eq_ignore_ascii_case(app));

        // Header row
        p.draw_text("Notifications", Rect::new(18.0, 14.0, 140.0, 26.0), 16.0, 600, Color::WHITE, Align::Left, false);
        let cnt_txt = all_list.len().to_string();
        let cnt_r = Rect::new(124.0, 18.0, 26.0, 18.0);
        p.fill_rounded(cnt_r, 9.0, Color::rgba(255, 255, 255, 0.08));
        p.draw_text(&cnt_txt, cnt_r, 10.0, 600, Color::INK2, Align::Center, false);

        // Right header controls: DND, Test, Clear all
        let clear_r = Rect::new(w - 82.0, 15.0, 64.0, 24.0);
        p.fill_rounded(clear_r, 12.0, if self.hover_id.as_deref() == Some("notif:clear") { Color::rgba(244, 63, 94, 0.28) } else { Color::rgba(255, 255, 255, 0.07) });
        p.draw_text("Clear all", clear_r, 10.5, 500, if all_list.is_empty() { Color::INK3 } else { Color::WHITE }, Align::Center, false);
        if !all_list.is_empty() {
            self.hits.push(HitRegion { rect: clear_r, id: "notif:clear".into(), tooltip: Some("Clear history & Windows Action Center".into()) });
        }

        let test_r = Rect::new(w - 134.0, 15.0, 46.0, 24.0);
        p.fill_rounded(test_r, 12.0, if self.hover_id.as_deref() == Some("notif:test") { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.07) });
        p.draw_text("Test", test_r, 10.5, 500, Color::INK2, Align::Center, false);
        self.hits.push(HitRegion { rect: test_r, id: "notif:test".into(), tooltip: Some("Send a test pill toast".into()) });

        let dnd_r = Rect::new(w - 190.0, 15.0, 50.0, 24.0);
        p.fill_rounded(dnd_r, 12.0, if dnd { accent.with_alpha(0.92) } else if self.hover_id.as_deref() == Some("qca:dnd") { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.07) });
        p.draw_text("DND", dnd_r, 10.5, 600, if dnd { Color::rgb(12, 13, 18) } else { Color::INK2 }, Align::Center, false);
        self.hits.push(HitRegion { rect: dnd_r, id: "qca:dnd".into(), tooltip: Some("Silence live toast popups".into()) });

        // Controls strip: Popups On/Off, Toast duration, Filter tabs
        let mut cy = 48.0;
        let pop_r = Rect::new(18.0, cy, 86.0, 24.0);
        p.fill_rounded(pop_r, 12.0, if cfg.show_toast_popups { Color::rgba(52, 211, 153, 0.16) } else { Color::rgba(255, 255, 255, 0.06) });
        p.fill_circle(pop_r.x + 11.0, pop_r.y + 12.0, 3.0, if cfg.show_toast_popups { Color::EMERALD } else { Color::INK3 });
        p.draw_text(if cfg.show_toast_popups { "Popups on" } else { "Popups off" }, Rect::new(pop_r.x + 18.0, pop_r.y, pop_r.w - 22.0, pop_r.h), 10.0, 500, if cfg.show_toast_popups { Color::WHITE } else { Color::INK3 }, Align::Left, false);
        self.hits.push(HitRegion { rect: pop_r, id: "notif:popups".into(), tooltip: Some("Toggle center pill popups".into()) });

        let dur_r = Rect::new(110.0, cy, 52.0, 24.0);
        p.fill_rounded(dur_r, 12.0, if self.hover_id.as_deref() == Some("notif:dur") { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.07) });
        p.draw_text(&format!("{}s", cfg.toast_duration_secs), dur_r, 10.0, 600, Color::WHITE, Align::Center, false);
        self.hits.push(HitRegion { rect: dur_r, id: "notif:dur".into(), tooltip: Some("Cycle toast duration (3s / 5s / 8s / 12s)".into()) });

        // Filter pills on right: All | Active | Muted
        let filters = [(0u8, "All"), (1u8, "Active"), (2u8, "Muted")];
        let mut fx = w - 18.0 - (48.0 * 3.0 + 8.0);
        for (idx, lbl) in filters {
            let fr = Rect::new(fx, cy, 48.0, 24.0);
            let on = self.alerts_filter == idx;
            p.fill_rounded(fr, 12.0, if on { Color::WHITE } else { Color::rgba(255, 255, 255, 0.06) });
            p.draw_text(lbl, fr, 10.0, if on { 600 } else { 500 }, if on { Color::rgb(12, 13, 18) } else { Color::INK2 }, Align::Center, false);
            self.hits.push(HitRegion { rect: fr, id: format!("notif:flt:{idx}"), tooltip: None });
            fx += 52.0;
        }
        cy += 34.0;

        // Honest Windows Notification Access banner when not allowed
        let access = crate::notify::listener::notification_access_status();
        if access != "allowed" {
            let br = Rect::new(18.0, cy, w - 36.0, 38.0);
            p.fill_rounded(br, 10.0, Color::rgba(245, 158, 11, 0.14));
            p.stroke_rounded(br, 10.0, Color::rgba(245, 158, 11, 0.40), 1.0);
            p.draw_text("Windows access needed to mirror app alerts", Rect::new(br.x + 12.0, br.y + 4.0, br.w - 102.0, 30.0), 10.5, 500, Color::rgb(253, 224, 71), Align::Left, false);
            let gr = Rect::new(br.x + br.w - 86.0, br.y + 7.0, 76.0, 24.0);
            p.fill_rounded(gr, 8.0, Color::rgba(245, 158, 11, 0.90));
            p.draw_text("Settings →", gr, 10.0, 600, Color::rgb(12, 13, 18), Align::Center, false);
            self.hits.push(HitRegion { rect: gr, id: "notif:win_settings".into(), tooltip: Some("Open Windows Notification Settings".into()) });
            cy += 48.0;
        }

        p.line(18.0, cy, w - 18.0, cy, Color::rgba(255, 255, 255, 0.08), 1.0);
        cy += 10.0;

        let filtered: Vec<_> = all_list
            .into_iter()
            .filter(|n| match self.alerts_filter {
                1 => !is_muted(&n.app_name),
                2 => is_muted(&n.app_name),
                _ => true,
            })
            .collect();

        let view_h = (h - cy - 34.0).max(60.0);
        let card_h = 78.0;
        let gap = 8.0;
        let content_h = filtered.len() as f32 * (card_h + gap);
        self.alerts_max_scroll = (content_h - view_h).max(0.0);
        self.alerts_scroll_y = self.alerts_scroll_y.clamp(0.0, self.alerts_max_scroll);

        if filtered.is_empty() {
            let msg = match self.alerts_filter {
                2 => "No muted notifications.",
                1 => "No active notifications.",
                _ => "You're all caught up.\nClick Test above to preview a pill toast.",
            };
            p.draw_text(msg, Rect::new(28.0, cy + 40.0, w - 56.0, 56.0), 12.0, 400, Color::INK3, Align::Center, true);
        } else {
            let now_ms = chrono::Utc::now().timestamp_millis();
            let clip_r = Rect::new(14.0, cy, w - 28.0, view_h);
            p.push_clip(clip_r);
            for (i, n) in filtered.iter().enumerate() {
                let ry = cy + i as f32 * (card_h + gap) - self.alerts_scroll_y;
                if ry + card_h < cy - 4.0 || ry > cy + view_h + 4.0 {
                    continue;
                }
                let muted = is_muted(&n.app_name);
                let r = Rect::new(18.0, ry, w - 36.0, card_h);
                p.fill_rounded(r, 12.0, if muted { Color::rgba(255, 255, 255, 0.03) } else { Color::rgba(255, 255, 255, 0.06) });
                p.stroke_rounded(r, 12.0, Color::rgba(255, 255, 255, 0.07), 1.0);

                // App badge + name + relative time
                let age_s = ((now_ms - n.timestamp_ms).max(0) / 1000) as u64;
                let age = if age_s < 60 {
                    "Just now".into()
                } else if age_s < 3600 {
                    format!("{}m ago", age_s / 60)
                } else if age_s < 86400 {
                    format!("{}h ago", age_s / 3600)
                } else {
                    format!("{}d ago", age_s / 86400)
                };
                p.fill_circle(r.x + 15.0, r.y + 15.0, 4.0, if muted { Color::INK3 } else { accent });
                let app_lbl = if muted { format!("{} · Muted", n.app_name) } else { n.app_name.clone() };
                p.draw_text(&app_lbl, Rect::new(r.x + 25.0, r.y + 6.0, 170.0, 16.0), 10.0, 600, if muted { Color::INK3 } else { Color::INK2 }, Align::Left, false);
                p.draw_text(&age, Rect::new(r.x + r.w - 104.0, r.y + 6.0, 74.0, 16.0), 9.5, 400, Color::INK3, Align::Right, false);

                // Dismiss single X button
                let xr = Rect::new(r.x + r.w - 26.0, r.y + 6.0, 18.0, 18.0);
                let x_id = format!("notif:del:{}", n.id);
                if self.hover_id.as_deref() == Some(x_id.as_str()) {
                    p.fill_circle(xr.x + 9.0, xr.y + 9.0, 9.0, Color::rgba(255, 255, 255, 0.16));
                }
                p.icon_close(xr.x + 9.0, xr.y + 9.0, 7.5, Color::INK2);
                self.hits.push(HitRegion { rect: xr, id: x_id, tooltip: Some("Dismiss".into()) });

                // Title & body
                p.draw_text(&n.title, Rect::new(r.x + 12.0, r.y + 24.0, r.w - 24.0, 18.0), 12.0, 600, if muted { Color::INK2 } else { Color::WHITE }, Align::Left, false);
                p.draw_text(&n.body, Rect::new(r.x + 12.0, r.y + 42.0, r.w - 140.0, 28.0), 10.5, 400, Color::INK3, Align::Left, true);

                // Bottom-right quick action pills: Mute/Unmute & Copy
                let copy_r = Rect::new(r.x + r.w - 58.0, r.y + r.h - 26.0, 48.0, 20.0);
                let copy_id = format!("notif:copy:{}", n.id);
                p.fill_rounded(copy_r, 6.0, if self.hover_id.as_deref() == Some(copy_id.as_str()) { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.08) });
                p.draw_text("Copy", copy_r, 9.5, 500, Color::INK2, Align::Center, false);
                self.hits.push(HitRegion { rect: copy_r, id: copy_id, tooltip: None });

                let mute_r = Rect::new(r.x + r.w - 122.0, r.y + r.h - 26.0, 58.0, 20.0);
                let mute_id = format!("notif:mute:{}", n.app_name);
                p.fill_rounded(mute_r, 6.0, if muted { accent.with_alpha(0.24) } else if self.hover_id.as_deref() == Some(mute_id.as_str()) { Color::CARD_HOVER } else { Color::rgba(255, 255, 255, 0.08) });
                p.draw_text(if muted { "Unmute" } else { "Mute app" }, mute_r, 9.5, 500, if muted { accent } else { Color::INK2 }, Align::Center, false);
                self.hits.push(HitRegion { rect: mute_r, id: mute_id, tooltip: Some("Toggle popup mute for this app".into()) });
            }
            p.pop_clip();

            // Subtle scrollbar indicator
            if self.alerts_max_scroll > 1.0 {
                let tx = w - 9.0;
                p.fill_rounded(Rect::new(tx, cy, 3.0, view_h), 1.5, Color::rgba(255, 255, 255, 0.08));
                let th = (view_h * (view_h / content_h)).clamp(24.0, view_h);
                let ty = cy + (self.alerts_scroll_y / self.alerts_max_scroll) * (view_h - th);
                p.fill_rounded(Rect::new(tx, ty, 3.0, th), 1.5, accent.with_alpha(0.75));
            }
        }

        // Footer status / muted apps summary
        let foot = if cfg.muted_notification_apps.is_empty() {
            "Scroll for history · Dismiss syncs with Windows".into()
        } else {
            format!("Muted: {}", cfg.muted_notification_apps.join(", "))
        };
        p.draw_text(&foot, Rect::new(18.0, h - 26.0, w - 118.0, 16.0), 10.0, 400, Color::INK3, Align::Left, false);
        let ws_r = Rect::new(w - 94.0, h - 28.0, 76.0, 20.0);
        p.draw_text("Win settings →", ws_r, 10.0, 500, Color::INK2, Align::Right, false);
        self.hits.push(HitRegion { rect: ws_r, id: "notif:win_settings".into(), tooltip: None });
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<String> {
        for h in self.hits.iter().rev() {
            if h.rect.contains(x, y) {
                return Some(h.id.clone());
            }
        }
        None
    }

    pub fn handle_click(&mut self, id: &str, click_x: f32, state: &Arc<AppState>) -> bool {
        match id {
            "ai:refresh" => state.refresh_ai_usage(),
            "open:settings" => self.open(PanelKind::Settings, self.anchor_cx, state),
            "open:search" => self.open(PanelKind::Search, self.anchor_cx, state),
            "open:wallpaper" => self.open(PanelKind::Wallpaper, self.anchor_cx, state),
            "open:quick" => self.open(PanelKind::QuickControls, self.anchor_cx, state),
            "open:alerts" => self.open(PanelKind::Alerts, self.anchor_cx, state),
            "notif:clear" => {
                let _ = state.db.clear_notifications();
                state.data.lock().unwrap().toast = None;
                std::thread::spawn(crate::notify::listener::clear_all_windows_notifications);
                self.alerts_scroll_y = 0.0;
            }
            "notif:test" => {
                let now_ms = chrono::Utc::now().timestamp_millis();
                let item = crate::models::NotificationItem {
                    id: format!("test:{now_ms}"),
                    app_name: "Tishrīn".into(),
                    title: "Notification test".into(),
                    body: "Pill popups & dismiss controls are working.".into(),
                    timestamp_ms: now_ms,
                    otp_code: None,
                    otp_expires_ms: None,
                };
                let _ = state.db.record_notification(&item);
                let mut d = state.data.lock().unwrap();
                let dur_ms = d.config.toast_duration_secs.clamp(2, 30) * 1000;
                d.toast = Some((item, now_ms as u64 + dur_ms));
            }
            "notif:popups" => {
                let mut d = state.data.lock().unwrap();
                d.config.show_toast_popups = !d.config.show_toast_popups;
                if !d.config.show_toast_popups {
                    d.toast = None;
                }
                let _ = crate::config::save_config(&d.config);
            }
            "notif:dur" => {
                let mut d = state.data.lock().unwrap();
                d.config.toast_duration_secs = match d.config.toast_duration_secs {
                    0..=3 => 5,
                    4..=5 => 8,
                    6..=8 => 12,
                    _ => 3,
                };
                let _ = crate::config::save_config(&d.config);
            }
            "notif:win_settings" => {
                let _ = win32::tray::launch_target("ms-settings:notifications");
            }
            s if s.starts_with("notif:flt:") => {
                self.alerts_filter = s[10..].parse().unwrap_or(0);
                self.alerts_scroll_y = 0.0;
            }
            s if s.starts_with("notif:del:") => {
                let id = s[10..].to_string();
                let _ = state.db.delete_notification(&id);
                std::thread::spawn(move || crate::notify::listener::remove_windows_notification(&id));
            }
            s if s.starts_with("notif:copy:") => {
                let id = &s[11..];
                if let Some(n) = state.db.list_notifications().unwrap_or_default().into_iter().find(|x| x.id == id) {
                    let txt = if n.body.is_empty() { n.title } else { format!("{} — {}", n.title, n.body) };
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(txt);
                    }
                }
            }
            s if s.starts_with("notif:mute:") => {
                let app = s[11..].to_string();
                let mut d = state.data.lock().unwrap();
                if let Some(pos) = d.config.muted_notification_apps.iter().position(|m| m.eq_ignore_ascii_case(&app)) {
                    d.config.muted_notification_apps.remove(pos);
                } else {
                    d.config.muted_notification_apps.push(app);
                }
                let _ = crate::config::save_config(&d.config);
            }
            "open:todos" => self.open(PanelKind::Todos, self.anchor_cx, state),
            "open:stopwatch" => self.open(PanelKind::Stopwatch, self.anchor_cx, state),
            "open:pomodoro" => self.open(PanelKind::Pomodoro, self.anchor_cx, state),
            "open:weather" => self.open(PanelKind::Weather, self.anchor_cx, state),
            "open:notes" => self.open(PanelKind::Notes, self.anchor_cx, state),
            "open:units" => self.open(PanelKind::Units, self.anchor_cx, state),
            "open:currency" => self.open(PanelKind::Currency, self.anchor_cx, state),
            "open:picker" => self.open(PanelKind::ColorPicker, self.anchor_cx, state),
            "open:recycle" => self.open(PanelKind::RecycleBin, self.anchor_cx, state),
            s if s.starts_with("stash:open:") => {
                let _ = win32::tray::launch_target(&s[11..]);
                return true;
            }
            s if s.starts_with("stash:del:") => {
                let _ = state.db.remove_stash(&s[10..]);
            }
            s if s.starts_with("cal:del:") => {
                let _ = state.db.delete_event(&s[8..]);
            }
            "hl:refresh" => state.refresh_headlines(),
            s if s.starts_with("hl:src:") => {
                if let Ok(idx) = s[7..].parse::<usize>() {
                    state.data.lock().unwrap().extra.rss_source = idx.min(2);
                    state.refresh_headlines();
                }
            }
            "mk:refresh" => state.refresh_markets(),
            "gh:load" => {
                let u = {
                    let d = state.data.lock().unwrap();
                    if !d.extra.github_input.trim().is_empty() {
                        d.extra.github_input.clone()
                    } else {
                        d.config.github_username.clone()
                    }
                };
                state.refresh_github(u);
            }
            s if s.starts_with("conn:sel:") => {
                if let Ok(idx) = s[9..].parse::<usize>() {
                    let prov = {
                        let mut d = state.data.lock().unwrap();
                        d.extra.connector_idx = idx.min(crate::widgets_extra::CONNECTORS.len() - 1);
                        d.extra.connector_key_input.clear();
                        crate::widgets_extra::CONNECTORS[d.extra.connector_idx].0.to_string()
                    };
                    state.refresh_connector(prov);
                }
            }
            "conn:save" => {
                let (prov, key) = {
                    let mut d = state.data.lock().unwrap();
                    let p = crate::widgets_extra::CONNECTORS[d.extra.connector_idx].0.to_string();
                    let k = d.extra.connector_key_input.trim().to_string();
                    if !k.is_empty() {
                        d.config.api_keys.insert(p.clone(), k.clone());
                        d.extra.connector_key_input.clear();
                    }
                    (p, k)
                };
                if !key.is_empty() {
                    state.save_config();
                }
                state.refresh_connector(prov);
            }
            s if s.starts_with("url:") => {
                let _ = win32::tray::launch_target(&s[4..]);
                return true;
            }
            "open:bt_settings" => {
                let _ = win32::tray::launch_target("ms-settings:bluetooth");
                return true;
            }
            "sw:toggle" => {
                state.data.lock().unwrap().widgets_ui.sw_running ^= true;
            }
            "sw:lap" => {
                let mut d = state.data.lock().unwrap();
                let el = d.widgets_ui.sw_elapsed;
                if el > 0.0 {
                    d.widgets_ui.sw_laps.push(el);
                }
            }
            "sw:reset" => {
                let mut d = state.data.lock().unwrap();
                d.widgets_ui.sw_running = false;
                d.widgets_ui.sw_elapsed = 0.0;
                d.widgets_ui.sw_laps.clear();
            }
            "pomo:toggle" => {
                state.data.lock().unwrap().widgets_ui.pomo_running ^= true;
            }
            "pomo:skip" => {
                let mut d = state.data.lock().unwrap();
                let ws = &mut d.widgets_ui;
                if !ws.pomo_in_break {
                    ws.pomo_in_break = true;
                    let long = ws.pomo_round % 4 == 0;
                    ws.pomo_remaining = (if long { ws.pomo_break_mins * 3 } else { ws.pomo_break_mins } * 60) as f64;
                } else {
                    ws.pomo_in_break = false;
                    ws.pomo_round += 1;
                    ws.pomo_remaining = (ws.pomo_work_mins * 60) as f64;
                }
            }
            "pomo:reset" => {
                let mut d = state.data.lock().unwrap();
                let ws = &mut d.widgets_ui;
                ws.pomo_running = false;
                ws.pomo_in_break = false;
                ws.pomo_round = 1;
                ws.pomo_remaining = (ws.pomo_work_mins * 60) as f64;
            }
            s if s.starts_with("pomo:preset:") => {
                let parts: Vec<&str> = s.split(':').collect();
                if parts.len() == 4 {
                    if let (Ok(wk), Ok(br)) = (parts[2].parse::<u64>(), parts[3].parse::<u64>()) {
                        let mut d = state.data.lock().unwrap();
                        let ws = &mut d.widgets_ui;
                        ws.pomo_work_mins = wk;
                        ws.pomo_break_mins = br;
                        ws.pomo_running = false;
                        ws.pomo_in_break = false;
                        ws.pomo_remaining = (wk * 60) as f64;
                    }
                }
            }
            s if s.starts_with("cd:del:") => {
                let id = &s[7..];
                let mut d = state.data.lock().unwrap();
                d.widgets_ui.countdowns.retain(|c| c.id != id);
                crate::widgets_ui::save_countdowns(&d.widgets_ui.countdowns);
            }
            s if s.starts_with("todo:tog:") => {
                let _ = state.db.toggle_todo(&s[9..]);
            }
            s if s.starts_with("todo:del:") => {
                let _ = state.db.delete_todo(&s[9..]);
            }
            s if s.starts_with("note:copy:") => {
                let nid = &s[10..];
                if let Ok(list) = state.db.list_notes() {
                    if let Some(n) = list.into_iter().find(|n| n.id == nid) {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(n.text);
                        }
                    }
                }
            }
            s if s.starts_with("note:del:") => {
                let _ = state.db.delete_note(&s[9..]);
            }
            "rb:open" => {
                let _ = std::process::Command::new("explorer.exe").arg("shell:RecycleBinFolder").spawn();
                return true;
            }
            "rb:empty" => {
                crate::widgets_ui::empty_recycle_bin();
                state.data.lock().unwrap().widgets_ui.recycle = crate::widgets_ui::query_recycle_bin();
            }
            s if s.starts_with("unit:cat:") => {
                if let Ok(idx) = s[9..].parse::<usize>() {
                    state.data.lock().unwrap().widgets_ui.unit_cat = idx;
                }
            }
            s if s.starts_with("cur:from:") => {
                if let Ok(idx) = s[9..].parse::<usize>() {
                    state.data.lock().unwrap().widgets_ui.cur_from = idx;
                }
            }
            "pick:toggle" => {
                let mut d = state.data.lock().unwrap();
                let ws = &mut d.widgets_ui;
                if ws.picker_live {
                    ws.picker_live = false;
                    let (r, g, b) = ws.picker_rgb;
                    ws.picker_history.push((r, g, b));
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(format!("#{r:02X}{g:02X}{b:02X}"));
                    }
                } else {
                    ws.picker_live = true;
                }
            }
            "pick:copy" => {
                let (r, g, b) = state.data.lock().unwrap().widgets_ui.picker_rgb;
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(format!("#{r:02X}{g:02X}{b:02X}"));
                }
            }
            s if s.starts_with("pick:hex:") => {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(&s[9..]);
                }
            }
            "med:toggle" => {
                let _ = media::smtc::media_control("toggle");
            }
            "tm:10" => {
                state.data.lock().unwrap().timer = Some(ActiveTimer {
                    total_secs: 600,
                    remaining_secs: 600,
                    label: "Timer".into(),
                    running: true,
                });
                state.notify_redraw();
                return true;
            }
            "tm:25" => {
                state.data.lock().unwrap().timer = Some(ActiveTimer {
                    total_secs: 1500,
                    remaining_secs: 1500,
                    label: "Focus".into(),
                    running: true,
                });
                state.notify_redraw();
                return true;
            }
            "t:toggle" => {
                if let Some(ref mut tm) = state.data.lock().unwrap().timer {
                    tm.running = !tm.running;
                }
            }
            "t:stop" => {
                state.data.lock().unwrap().timer = None;
            }
            "qc:dark" => {
                let cur = state.data.lock().unwrap().controls.as_ref().map(|c| c.dark_mode).unwrap_or(true);
                let _ = system::controls::set_dark_mode(!cur);
                state.refresh_controls();
            }
            "qc:wifi" => {
                let st = state.clone();
                state.rt.spawn_blocking(move || {
                    let _ = system::controls::toggle_radio("wifi");
                    st.refresh_controls();
                });
            }
            "qc:bt" => {
                let st = state.clone();
                state.rt.spawn_blocking(move || {
                    let _ = system::controls::toggle_radio("bluetooth");
                    st.refresh_controls();
                });
            }
            "qc:vol" => {
                if let Some(h) = self.hits.iter().find(|h| h.id == "qc:vol") {
                    let pct = (((click_x - h.rect.x) / h.rect.w) * 100.0).round().clamp(0.0, 100.0) as u8;
                    let _ = system::controls::set_volume(pct);
                    if let Some(ref mut c) = state.data.lock().unwrap().controls {
                        c.volume = pct;
                        c.muted = pct == 0;
                    }
                    self.dragging_vol = true;
                }
            }
            "qc:bri" => {
                if let Some(h) = self.hits.iter().find(|h| h.id == "qc:bri") {
                    let pct = (((click_x - h.rect.x) / h.rect.w) * 100.0).round().clamp(0.0, 100.0) as u8;
                    let _ = system::controls::set_brightness(pct);
                    if let Some(ref mut c) = state.data.lock().unwrap().controls {
                        c.brightness = Some(pct);
                    }
                    self.dragging_bri = true;
                }
            }
            "qca:mic" => {
                let _ = system::controls::toggle_mic_mute();
                state.refresh_controls();
            }
            "qca:snip" => {
                let _ = win32::tray::power_action("snip");
                return true;
            }
            "qca:night" => {
                let _ = system::controls::toggle_night_light();
                state.refresh_controls();
            }
            "qca:output" => {
                state.refresh_controls();
                self.open(PanelKind::AudioOutputs, self.anchor_cx, state);
            }
            "qca:lock" => {
                let _ = win32::tray::power_action("lock");
            }
            "qca:awake" => {
                let cur = state.data.lock().unwrap().controls.as_ref().map(|c| c.keep_awake).unwrap_or(false);
                system::controls::set_keep_awake(!cur);
                state.refresh_controls();
            }
            "qca:dnd" => {
                let cur = state.data.lock().unwrap().controls.as_ref().map(|c| c.dnd).unwrap_or(false);
                system::controls::set_dnd(!cur);
                state.refresh_controls();
            }
            "qca:sleep" => {
                let _ = win32::tray::power_action("sleep");
                return true;
            }
            "act:wifi_settings" => {
                let _ = win32::tray::power_action("wifi_settings");
            }
            "act:bt_settings" => {
                let _ = win32::tray::power_action("bt_settings");
            }
            "act:storage" => {
                let _ = win32::tray::launch_target("ms-settings:storagesense");
            }
            s if s.starts_with("out:") => {
                let _ = system::controls::set_audio_output(&s[4..]);
                state.refresh_controls();
                self.open(PanelKind::QuickControls, self.anchor_cx, state);
            }
            s if s.starts_with("snap:") => {
                let _ = win32::windows::snap_last_window(&s[5..]);
                return true;
            }
            s if s.starts_with("stab:") => {
                self.settings_tab = s[5..].parse().unwrap_or(0);
            }
            s if s.starts_with("wps:") => {
                let sort = s[4..].to_string();
                self.wp_scroll_y = 0.0;
                state.set_wallhaven_sort(sort);
            }
            "wp:more" => {
                state.load_more_wallhaven();
            }
            s if s.starts_with("wpt:") => {
                let t = s[4..].parse().unwrap_or(0);
                self.wp_scroll_y = 0.0;
                state.data.lock().unwrap().wallpaper_tab = t;
                if t == 0 {
                    state.load_wallhaven(String::new(), "Top".into());
                } else {
                    state.load_wallpaper_history();
                }
            }
            s if s.starts_with("wp:") => {
                if let Some((wid, url)) = s[3..].split_once('|') {
                    state.apply_wallpaper(wid.into(), url.into());
                }
            }
            "cfg:hide_tb" => {
                let hide = {
                    let mut d = state.data.lock().unwrap();
                    d.config.hide_windows_taskbar = !d.config.hide_windows_taskbar;
                    d.config.hide_windows_taskbar
                };
                if hide {
                    win32::taskbar::hide_windows_taskbar();
                    let pos = state.data.lock().unwrap().config.bar_position.clone();
                    win32::taskbar::reclaim_work_area(&pos, BAR_HEIGHT);
                } else {
                    win32::taskbar::restore_windows_taskbar();
                }
                state.save_config();
            }
            "cfg:win_key" => {
                let (w, a) = {
                    let mut d = state.data.lock().unwrap();
                    d.config.intercept_win_key = !d.config.intercept_win_key;
                    (d.config.intercept_win_key, d.config.intercept_alt_tab)
                };
                crate::hotkeys::update_flags(w, a);
                state.save_config();
            }
            "cfg:alt_tab" => {
                let (w, a) = {
                    let mut d = state.data.lock().unwrap();
                    d.config.intercept_alt_tab = !d.config.intercept_alt_tab;
                    (d.config.intercept_win_key, d.config.intercept_alt_tab)
                };
                crate::hotkeys::update_flags(w, a);
                state.save_config();
            }
            "cfg:mascot" => {
                state.data.lock().unwrap().config.mascot_enabled ^= true;
                state.save_config();
            }
            "cfg:lyrics" => {
                state.data.lock().unwrap().config.lyrics_enabled ^= true;
                state.save_config();
            }
            "cfg:24h" => {
                state.data.lock().unwrap().config.time_format_24h ^= true;
                state.save_config();
            }
            "cfg:auto_upd" => {
                state.data.lock().unwrap().config.auto_update ^= true;
                state.save_config();
            }
            "cfg:tishrin_files" => {
                let want_on = {
                    let mut d = state.data.lock().unwrap();
                    d.config.use_tishrin_files ^= true;
                    d.config.use_tishrin_files
                };
                state.save_config();
                // Automatically download & install rustyfiles the first time a user flips it on
                if want_on && crate::files_mgr::find_tishrin_files_exe().is_none() {
                    state.install_tishrin_files();
                }
            }
            "files:install" => {
                state.install_tishrin_files();
            }
            "files:open" => {
                crate::files_mgr::open_files(true, None);
                return true;
            }
            "upd:check" => {
                state.check_for_updates(true);
            }
            "upd:install" => {
                state.install_update();
            }
            s if s.starts_with("upd:open:") => {
                let url = &s[9..];
                let _ = win32::tray::launch_target(url);
            }
            "cfg:qc_wifi" => {
                state.data.lock().unwrap().config.qc_show_wifi ^= true;
                state.save_config();
            }
            "cfg:qc_bt" => {
                state.data.lock().unwrap().config.qc_show_bluetooth ^= true;
                state.save_config();
            }
            "cfg:qc_vol" => {
                state.data.lock().unwrap().config.qc_show_volume ^= true;
                state.save_config();
            }
            s if s.starts_with("pin:") => {
                let mut parts = s.split(':');
                let _ = parts.next();
                let side = parts.next().unwrap_or("left");
                let wid = parts.next().unwrap_or("");
                let mut d = state.data.lock().unwrap();
                let list = if side == "left" { &mut d.config.left_widgets } else { &mut d.config.right_widgets };
                let aliases: Vec<&str> = match wid {
                    "disk" => vec!["disk", "storage"],
                    "clocks" => vec!["clocks", "world_clock"],
                    x => vec![x],
                };
                if list.iter().any(|x| aliases.contains(&x.as_str())) {
                    list.retain(|x| !aliases.contains(&x.as_str()));
                } else {
                    list.push(wid.into());
                }
                drop(d);
                state.save_config();
            }
            "sr:close" => return true,
            "sr:mic" => {
                // Trigger native Windows 11 voice typing (Win+H)
                unsafe {
                    use windows::Win32::UI::Input::KeyboardAndMouse::{keybd_event, KEYEVENTF_KEYUP, VK_LWIN};
                    keybd_event(VK_LWIN.0 as u8, 0, Default::default(), 0);
                    keybd_event(b'H', 0, Default::default(), 0);
                    keybd_event(b'H', 0, KEYEVENTF_KEYUP, 0);
                    keybd_event(VK_LWIN.0 as u8, 0, KEYEVENTF_KEYUP, 0);
                }
            }
            s if s.starts_with("pw:") => {
                let _ = win32::tray::power_action(&s[3..]);
                return true;
            }
            s if s.starts_with("sr:") => {
                let rest = &s[3..];
                if let Some((_kind, payload)) = rest.split_once(':') {
                    self.execute_search_payload(payload, state);
                }
                return true;
            }
            "sys:restore" => win32::taskbar::restore_windows_taskbar(),
            "sys:quit" => {
                win32::taskbar::restore_windows_taskbar();
                std::process::exit(0);
            }
            _ => {}
        }
        state.notify_redraw();
        false
    }

    pub fn execute_search_payload(&mut self, payload: &str, state: &Arc<AppState>) {
        if let Some(rest) = payload.strip_prefix("action:") {
            if let Some(t) = rest.strip_prefix("timer:") {
                if let Ok(secs) = t.parse::<u64>() {
                    state.data.lock().unwrap().timer = Some(ActiveTimer {
                        total_secs: secs,
                        remaining_secs: secs,
                        label: if secs >= 1500 { "Focus".into() } else { "Timer".into() },
                        running: true,
                    });
                    state.notify_redraw();
                    return;
                }
            } else if let Some(val) = rest.strip_prefix("copy:") {
                if let Ok(mut cb) = arboard::Clipboard::new() {
                    let _ = cb.set_text(val);
                }
                return;
            } else if let Some(app) = rest.strip_prefix("app:") {
                if app == "explorer" {
                    let use_tf = state.data.lock().unwrap().config.use_tishrin_files;
                    crate::files_mgr::open_files(use_tf, None);
                }
                return;
            } else if let Some(pw) = rest.strip_prefix("power:") {
                let _ = win32::tray::power_action(pw);
                return;
            }
        }
        if payload.eq_ignore_ascii_case("explorer.exe") || payload.eq_ignore_ascii_case("explorer") {
            let use_tf = state.data.lock().unwrap().config.use_tishrin_files;
            crate::files_mgr::open_files(use_tf, None);
            return;
        }
        let _ = win32::tray::launch_target(payload);
    }

    pub fn on_drag(&self, x: f32, state: &Arc<AppState>) {
        if self.dragging_vol {
            if let Some(h) = self.hits.iter().find(|h| h.id == "qc:vol") {
                let pct = (((x - h.rect.x) / h.rect.w) * 100.0).round().clamp(0.0, 100.0) as u8;
                let _ = system::controls::set_volume(pct);
                if let Some(ref mut c) = state.data.lock().unwrap().controls {
                    c.volume = pct;
                    c.muted = pct == 0;
                }
                state.notify_redraw();
            }
        } else if self.dragging_bri {
            if let Some(h) = self.hits.iter().find(|h| h.id == "qc:bri") {
                let pct = (((x - h.rect.x) / h.rect.w) * 100.0).round().clamp(0.0, 100.0) as u8;
                let _ = system::controls::set_brightness(pct);
                if let Some(ref mut c) = state.data.lock().unwrap().controls {
                    c.brightness = Some(pct);
                }
                state.notify_redraw();
            }
        }
    }
}

fn snapshot_ws(state: &Arc<AppState>) -> crate::widgets_ui::WidgetsUiState {
    state.data.lock().unwrap().widgets_ui.clone()
}

/// Natural-language quick calendar parser: e.g. "Gym Fri 7am", "Standup today 09:30", "Call 2026-12-28 14:00".
pub fn parse_nl_event(raw: &str) -> Option<crate::models::CalendarEvent> {
    use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let today = Local::now().date_naive();
    let mut date = today;
    let mut time = String::new();
    let mut title_parts: Vec<&str> = Vec::new();
    for tok in s.split_whitespace() {
        let low = tok.to_lowercase();
        if low == "today" {
            date = today;
        } else if low == "tomorrow" || low == "tmr" {
            date = today + Duration::days(1);
        } else if let Ok(d) = NaiveDate::parse_from_str(tok, "%Y-%m-%d") {
            date = d;
        } else if let Some(wd) = match low.as_str() {
            "mon" | "monday" => Some(Weekday::Mon),
            "tue" | "tuesday" => Some(Weekday::Tue),
            "wed" | "wednesday" => Some(Weekday::Wed),
            "thu" | "thursday" => Some(Weekday::Thu),
            "fri" | "friday" => Some(Weekday::Fri),
            "sat" | "saturday" => Some(Weekday::Sat),
            "sun" | "sunday" => Some(Weekday::Sun),
            _ => None,
        } {
            let cur = today.weekday().num_days_from_monday() as i64;
            let tgt = wd.num_days_from_monday() as i64;
            let diff = if tgt >= cur { tgt - cur } else { 7 - (cur - tgt) };
            date = today + Duration::days(diff);
        } else if let Some(t) = parse_time_token(&low) {
            time = t;
        } else {
            title_parts.push(tok);
        }
    }
    let title = if title_parts.is_empty() { s.to_string() } else { title_parts.join(" ") };
    Some(crate::models::CalendarEvent {
        id: uuid::Uuid::new_v4().to_string(),
        title,
        date: date.format("%Y-%m-%d").to_string(),
        time,
        source: "local".into(),
        color: Some("#c9623c".into()),
        notes: None,
    })
}

fn parse_time_token(tok: &str) -> Option<String> {
    if let Some((hh, mm)) = tok.split_once(':') {
        let h: u32 = hh.parse().ok()?;
        let m_clean: String = mm.chars().take_while(|c| c.is_ascii_digit()).collect();
        let m: u32 = m_clean.parse().ok()?;
        let is_pm = tok.ends_with("pm");
        let is_am = tok.ends_with("am");
        let h24 = if is_pm && h < 12 { h + 12 } else if is_am && h == 12 { 0 } else { h };
        if h24 < 24 && m < 60 {
            return Some(format!("{h24:02}:{m:02}"));
        }
    } else if tok.ends_with("am") || tok.ends_with("pm") {
        let is_pm = tok.ends_with("pm");
        let h: u32 = tok[..tok.len() - 2].parse().ok()?;
        if (1..=12).contains(&h) {
            let h24 = if is_pm && h < 12 { h + 12 } else if !is_pm && h == 12 { 0 } else { h };
            return Some(format!("{h24:02}:00"));
        }
    }
    None
}
