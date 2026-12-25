use crate::models::{InstalledApp, WindowInfo};
use crate::{system, win32};
use crate::gfx::{Align, Color, GfxContext, HitRegion, LayeredSurface, Painter, Rect};
use crate::state::{format_countdown, AppState, PanelKind};
use chrono::Timelike;
use std::sync::Arc;
use windows::Win32::Foundation::HWND;

pub const BAR_HEIGHT: i32 = 50;

pub struct BarView {
    pub surface: LayeredSurface,
    pub hits: Vec<HitRegion>,
    pub hover_id: Option<String>,
    pub anim_t: f32,
    pub dt: f32,
    pub pill_w: f32,
    pub pill_w_vel: f32,
    pub last_pill_text: String,
    pub old_pill_text: String,
    pub text_fade: f32,
    pub last_pill_mode: u8,
    pub state_flare: f32,
    pub marquee_t: f32,
    pub pill_animating: bool,
    pub mouse_x: f32,
    pub mouse_in_bar: bool,
    pub dock_wave_mix: f32,
    pub dock_scales: Vec<f32>,
    pub dock_w: f32,
    pub live_glass: bool,
    pub center_panel_open: bool,
    pub mascot: crate::mascot::MascotAnim,
}

#[derive(Clone)]
struct DockEntry {
    name: String,
    path: String,
    icon_url: Option<String>,
    hwnd: Option<u64>,
    running: bool,
}

impl BarView {
    pub fn new(gfx: &GfxContext, width: i32) -> Result<Self, String> {
        Ok(Self {
            surface: LayeredSurface::new(gfx, width, BAR_HEIGHT)?,
            hits: Vec::new(),
            hover_id: None,
            anim_t: 0.0,
            dt: 1.0 / 120.0,
            pill_w: 170.0,
            pill_w_vel: 0.0,
            last_pill_text: String::new(),
            old_pill_text: String::new(),
            text_fade: 1.0,
            last_pill_mode: 0,
            state_flare: 0.0,
            marquee_t: 0.0,
            pill_animating: false,
            mouse_x: -1000.0,
            mouse_in_bar: false,
            dock_wave_mix: 0.0,
            dock_scales: Vec::new(),
            dock_w: 200.0,
            live_glass: false,
            center_panel_open: false,
            mascot: crate::mascot::MascotAnim::new(),
        })
    }

    fn spring_pill_w(&mut self, target_w: f32) -> f32 {
        let dt = self.dt.clamp(0.001, 0.033);
        let disp = target_w - self.pill_w;
        // Silky, noticeable elastic Dynamic Island spring (zeta ~0.56: lush expansion + soft cushion)
        let accel = disp * 190.0 - self.pill_w_vel * 15.5;
        self.pill_w_vel += accel * dt;
        self.pill_w += self.pill_w_vel * dt;
        if disp.abs() < 0.25 && self.pill_w_vel.abs() < 0.8 {
            self.pill_w = target_w;
            self.pill_w_vel = 0.0;
            self.pill_animating = false;
        } else {
            self.pill_animating = true;
        }
        self.pill_w.max(64.0)
    }

    pub fn pulse_flare(&mut self) {
        self.state_flare = 1.0;
        self.pill_animating = true;
    }

    fn trigger_pill_mode(&mut self, mode: u8) {
        let dt = self.dt.clamp(0.001, 0.033);
        if mode != self.last_pill_mode {
            self.last_pill_mode = mode;
            self.state_flare = 1.0;
            self.pill_animating = true;
        } else if self.state_flare > 0.0 {
            self.state_flare = (self.state_flare - dt * 0.85).max(0.0);
            if self.state_flare > 0.01 {
                self.pill_animating = true;
            }
        }
    }

    fn draw_pill_flare(&self, p: &Painter, cr: Rect, accent: Color, accent2: Color) {
        if self.state_flare <= 0.01 {
            return;
        }
        let f = self.state_flare * self.state_flare; // smooth ease-out glow decay
        let rad = cr.h / 2.0;
        let outer = Rect::new(cr.x - 1.5, cr.y - 1.5, cr.w + 3.0, cr.h + 3.0);
        p.stroke_rounded(outer, rad + 1.5, accent.with_alpha(0.32 * f), 3.0);
        p.stroke_rounded(cr, rad, accent2.with_alpha(0.75 * f), 1.4);
    }

    fn draw_slot_text(
        &self,
        p: &mut Painter,
        clip_r: Rect,
        txt: &str,
        scroll: f32,
        pill_y: f32,
        pill_h: f32,
        size: f32,
        weight: u32,
        color: Color,
    ) {
        let t = self.text_fade.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        let eased = 1.0 - inv * inv * inv;
        let in_lift = (1.0 - eased) * 9.0;
        p.push_clip(clip_r);
        if t < 0.99 && !self.old_pill_text.is_empty() && self.old_pill_text != txt {
            let out_alpha = (1.0 - t) * (1.0 - t);
            let out_lift = -eased * 9.0;
            p.draw_text_unclipped(
                &self.old_pill_text,
                clip_r.x,
                pill_y + out_lift,
                pill_h,
                size,
                weight,
                color.with_alpha(color.a * out_alpha),
            );
        }
        p.draw_text_unclipped(
            txt,
            clip_r.x - scroll,
            pill_y + in_lift,
            pill_h,
            size,
            weight,
            color.with_alpha(color.a * eased),
        );
        p.pop_clip();
    }

    fn update_pill_text(&mut self, txt: &str) -> (f32, f32) {
        let dt = self.dt.clamp(0.001, 0.033);
        if txt != self.last_pill_text {
            self.old_pill_text = std::mem::replace(&mut self.last_pill_text, txt.to_string());
            self.text_fade = 0.0;
            self.marquee_t = 0.0;
            self.state_flare = self.state_flare.max(0.72);
            self.pill_animating = true;
        } else {
            self.marquee_t += dt;
            if self.text_fade < 1.0 {
                self.text_fade = (self.text_fade + dt * 3.8).min(1.0);
                self.pill_animating = true;
            }
        }
        let inv = 1.0 - self.text_fade;
        let eased = 1.0 - inv * inv * inv;
        (eased, (1.0 - eased) * 9.0)
    }

    /// Ping-pong marquee offset in pixels when text exceeds viewport width.
    fn marquee_offset(&self, full_w: f32, view_w: f32) -> f32 {
        let overflow = full_w - view_w;
        if overflow <= 2.0 {
            return 0.0;
        }
        let travel = overflow + 10.0;
        let pause = 1.1;
        let speed = 38.0; // px/sec — silky, comfortable to read
        let pan = (travel / speed).max(0.8);
        let cycle = (pause + pan) * 2.0;
        let t = self.marquee_t % cycle;
        if t < pause {
            0.0
        } else if t < pause + pan {
            let p = (t - pause) / pan;
            // Smooth cosine ease-in-out
            let e = 0.5 - 0.5 * (p * std::f32::consts::PI).cos();
            e * travel
        } else if t < pause + pan + pause {
            travel
        } else {
            let p = (t - (pause + pan + pause)) / pan;
            let e = 0.5 - 0.5 * (p * std::f32::consts::PI).cos();
            (1.0 - e) * travel
        }
    }

    pub fn render(
        &mut self,
        hwnd: HWND,
        gfx: &mut GfxContext,
        state: &Arc<AppState>,
        x: i32,
        y: i32,
        w: i32,
    ) {
        let _ = self.surface.resize(w, BAR_HEIGHT);
        self.hits.clear();

        let (
            cfg,
            pal,
            tel,
            media,
            ai,
            toast,
            timer,
            kbds,
            pins,
            wins,
            weather,
        ) = {
            let d = state.data.lock().unwrap();
            (
                d.config.clone(),
                d.theme.clone(),
                d.telemetry.clone(),
                d.media.clone(),
                d.ai_usage.clone(),
                d.toast.clone(),
                d.timer.clone(),
                d.kbd_layouts.clone(),
                d.pinned_apps.clone(),
                d.live_windows.clone(),
                d.weather.clone(),
            )
        };

        let base = Color::from_hex(&pal.base, 0.94);
        let accent = Color::from_hex(&pal.accent, 1.0);
        let accent2 = Color::from_hex(&pal.accent2, 1.0);
        let now = chrono::Local::now();
        let pill_h = 36.0;
        let pill_y = (BAR_HEIGHT as f32 - pill_h) / 2.0;
        let gap = 6.0;

        // Fetch any missing dock icons lazily (cached in state)
        let dock = build_dock(state, &pins, &wins);

        let (bd_key, bd_bytes) = {
            let d = state.data.lock().unwrap();
            (d.backdrop_key.clone(), d.backdrop_bytes.clone())
        };
        let sh = crate::win32::taskbar::primary_screen_size().1;
        let backdrop = bd_bytes.and_then(|bytes| {
            let key = format!("bd:{bd_key}");
            self.surface.get_or_load_bytes(&key, &bytes).map(|bmp| crate::gfx::Backdrop {
                bmp,
                origin_x: x as f32,
                origin_y: y as f32,
                screen_w: w as f32,
                screen_h: sh as f32,
                bmp_w: 480.0,
                bmp_h: 270.0,
            })
        });

        let pills_rc = std::rc::Rc::clone(&self.surface.pills);
        self.surface.begin();
        let rt: windows::Win32::Graphics::Direct2D::ID2D1RenderTarget =
            windows_core::Interface::cast(&self.surface.rt).expect("cast to ID2D1RenderTarget");
        {
            let mut p = Painter {
                rt: &rt,
                gfx,
                backdrop,
                live_glass: self.live_glass,
                pills: Some(pills_rc),
            };

            // ==================== LEFT PILLS ====================
            let mut lx = 12.0;
            for raw_id in &cfg.left_widgets {
                let id = normalize_id(raw_id);
                if id == "status" {
                    continue;
                }
                let pw = match id {
                    "memory" => {
                        let pct = tel.as_ref().map(|t| t.memory_percent.round() as u32).unwrap_or(0);
                        let gb = tel.as_ref().map(|t| t.memory_used_gb).unwrap_or(0.0);
                        let txt = format!("{pct}%  {gb:.1} GB");
                        let tw = p.gfx.measure_text(&txt, 11.5, 500);
                        let total = (28.0 + tw + 38.0).max(110.0);
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        let hov = self.hover_id.as_deref() == Some("w:memory");
                        p.glass_pill(r, base, accent, accent2, hov);
                        p.icon_ram(lx + 17.0, pill_y + pill_h / 2.0, 14.0, Color::INK2);
                        p.draw_text(&txt, Rect::new(lx + 29.0, pill_y, tw + 4.0, pill_h), 11.5, 500, Color::WHITE, Align::Left, false);
                        let bx = lx + 29.0 + tw + 8.0;
                        p.fill_rounded(Rect::new(bx, pill_y + 16.0, 24.0, 4.0), 2.0, Color::rgba(255, 255, 255, 0.16));
                        let fill_w = (24.0 * (pct.min(100) as f32 / 100.0)).max(2.0);
                        p.fill_rounded(Rect::new(bx, pill_y + 16.0, fill_w, 4.0), 2.0, accent);
                        self.hits.push(HitRegion { rect: r, id: "w:memory".into(), tooltip: Some("Memory".into()) });
                        total
                    }
                    "cpu" => {
                        let pct = tel.as_ref().map(|t| t.cpu_percent.round() as u32).unwrap_or(0);
                        let txt = format!("{pct}%");
                        let tw = p.gfx.measure_text(&txt, 11.5, 600);
                        let total = 28.0 + tw + 42.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        let hov = self.hover_id.as_deref() == Some("w:cpu");
                        p.glass_pill(r, base, accent, accent2, hov);
                        p.icon_cpu(lx + 17.0, pill_y + pill_h / 2.0, 14.0, Color::INK2);
                        p.draw_text(&txt, Rect::new(lx + 28.0, pill_y, tw + 4.0, pill_h), 11.5, 600, Color::WHITE, Align::Left, false);
                        let sx = lx + 28.0 + tw + 6.0;
                        if let Some(ref t) = tel {
                            p.area_chart(
                                Rect::new(sx, pill_y + 9.0, 28.0, 18.0),
                                &t.cpu_history,
                                100.0,
                                accent,
                                accent.with_alpha(0.18),
                                1.4,
                            );
                        }
                        self.hits.push(HitRegion { rect: r, id: "w:cpu".into(), tooltip: Some("Processor".into()) });
                        total
                    }
                    "gpu" => {
                        let gpct = tel.as_ref().and_then(|t| t.gpu_percent).map(|v| v.round() as u32);
                        let txt = gpct.map(|v| format!("{v}%")).unwrap_or_else(|| "—".into());
                        let tw = p.gfx.measure_text(&txt, 11.5, 600);
                        let total = 28.0 + tw + 34.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        let hov = self.hover_id.as_deref() == Some("w:gpu");
                        p.glass_pill(r, base, accent, accent2, hov);
                        p.stroke_circle(lx + 17.0, pill_y + pill_h / 2.0, 5.5, Color::INK2, 1.4);
                        p.fill_circle(lx + 17.0, pill_y + pill_h / 2.0, 2.0, Color::CYAN);
                        p.draw_text(&txt, Rect::new(lx + 28.0, pill_y, tw + 4.0, pill_h), 11.5, 600, Color::WHITE, Align::Left, false);
                        let bx = lx + 28.0 + tw + 6.0;
                        p.fill_rounded(Rect::new(bx, pill_y + 16.0, 20.0, 4.0), 2.0, Color::rgba(255, 255, 255, 0.16));
                        if let Some(v) = gpct {
                            p.fill_rounded(Rect::new(bx, pill_y + 16.0, (20.0 * (v.min(100) as f32 / 100.0)).max(2.0), 4.0), 2.0, Color::CYAN);
                        }
                        self.hits.push(HitRegion { rect: r, id: "w:gpu".into(), tooltip: Some("Graphics".into()) });
                        total
                    }
                    "net" => {
                        let rx = tel.as_ref().map(|t| t.net_rx_kbps).unwrap_or(0.0);
                        let txt = if rx >= 1024.0 {
                            format!("{:.1} MB/s", rx / 1024.0)
                        } else {
                            format!("{:.0} KB/s", rx)
                        };
                        let tw = p.gfx.measure_text(&txt, 11.5, 500);
                        let total = 30.0 + tw + 12.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        let hov = self.hover_id.as_deref() == Some("w:net");
                        p.glass_pill(r, base, accent, accent2, hov);
                        p.icon_net(lx + 17.0, pill_y + pill_h / 2.0, 14.0, Color::INK2);
                        p.draw_text(&txt, Rect::new(lx + 29.0, pill_y, tw + 4.0, pill_h), 11.5, 500, Color::WHITE, Align::Left, false);
                        self.hits.push(HitRegion { rect: r, id: "w:net".into(), tooltip: Some("Network".into()) });
                        total
                    }
                    "disk" => {
                        let pct = tel.as_ref().map(|t| t.disk_percent.round() as u32).unwrap_or(0);
                        let txt = format!("{pct}%");
                        let tw = p.gfx.measure_text(&txt, 11.5, 600);
                        let total = 30.0 + tw + 12.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        let hov = self.hover_id.as_deref() == Some("w:disk");
                        p.glass_pill(r, base, accent, accent2, hov);
                        p.icon_disk(lx + 17.0, pill_y + pill_h / 2.0, 14.0, Color::INK2);
                        p.draw_text(&txt, Rect::new(lx + 29.0, pill_y, tw + 4.0, pill_h), 11.5, 600, Color::WHITE, Align::Left, false);
                        self.hits.push(HitRegion { rect: r, id: "w:disk".into(), tooltip: Some("Storage".into()) });
                        total
                    }
                    "battery" => {
                        let Some(bp) = tel.as_ref().and_then(|t| t.battery_percent) else {
                            continue;
                        };
                        let txt = format!("{bp}%");
                        let tw = p.gfx.measure_text(&txt, 11.5, 600);
                        let total = 14.0 + tw + 14.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:quick"));
                        p.draw_text(&txt, r, 11.5, 600, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:quick".into(), tooltip: Some("Battery".into()) });
                        total
                    }
                    "temp" => {
                        let cpu_t = tel.as_ref().and_then(|t| t.cpu_temp_c);
                        let gpu_t = tel.as_ref().and_then(|t| t.gpu_temp_c);
                        let fmt_t = |c: f32| {
                            if cfg.temperature_unit == "F" {
                                format!("{}°", (c * 1.8 + 32.0).round() as i32)
                            } else {
                                format!("{}°", c.round() as i32)
                            }
                        };
                        let temp_col = |c: f32| {
                            if c >= 80.0 {
                                Color::ROSE
                            } else if c >= 65.0 {
                                Color::AMBER
                            } else {
                                Color::GOLD
                            }
                        };
                        let mut parts: Vec<(&str, String, Color)> = Vec::new();
                        if let Some(c) = cpu_t {
                            parts.push(("CPU", fmt_t(c), temp_col(c)));
                        }
                        if let Some(g) = gpu_t {
                            parts.push(("GPU", fmt_t(g), temp_col(g)));
                        }
                        let hovered = self.hover_id.as_deref() == Some("w:temp");
                        if parts.is_empty() {
                            let r = Rect::new(lx, pill_y, 44.0, pill_h);
                            p.glass_pill(r, base, accent, accent2, hovered);
                            p.draw_text("—", r, 11.5, 600, Color::GOLD, Align::Center, false);
                            self.hits.push(HitRegion { rect: r, id: "w:temp".into(), tooltip: Some("Temperature".into()) });
                            44.0
                        } else {
                            let dot_col = cpu_t.or(gpu_t).map(|c| {
                                if c >= 80.0 { Color::ROSE } else if c >= 65.0 { Color::rgb(251, 191, 36) } else { Color::rgb(249, 115, 22) }
                            }).unwrap_or(Color::rgb(249, 115, 22));
                            let mut total = 14.0 + 11.0; // left padding + status dot
                            let mut segs: Vec<(&str, f32, String, f32, Color)> = Vec::new();
                            for (i, (lbl, val, col)) in parts.into_iter().enumerate() {
                                if i > 0 {
                                    total += 12.0; // separator dot spacing
                                }
                                let lw = p.gfx.measure_text(lbl, 10.0, 500);
                                let vw = p.gfx.measure_text(&val, 11.5, 600);
                                total += lw + 4.0 + vw;
                                segs.push((lbl, lw, val, vw, col));
                            }
                            total += 14.0;
                            let r = Rect::new(lx, pill_y, total, pill_h);
                            p.glass_pill(r, base, accent, accent2, hovered);
                            p.fill_circle(r.x + 14.0, pill_y + pill_h / 2.0, 3.0, dot_col);
                            let mut cx = r.x + 24.0;
                            for (i, (lbl, lw, val, vw, col)) in segs.into_iter().enumerate() {
                                if i > 0 {
                                    p.fill_circle(cx + 6.0, pill_y + pill_h / 2.0, 1.5, Color::INK3);
                                    cx += 12.0;
                                }
                                p.draw_text(lbl, Rect::new(cx, pill_y, lw + 2.0, pill_h), 10.0, 500, Color::INK2, Align::Left, false);
                                cx += lw + 4.0;
                                p.draw_text(&val, Rect::new(cx, pill_y, vw + 2.0, pill_h), 11.5, 600, col, Align::Left, false);
                                cx += vw;
                            }
                            self.hits.push(HitRegion { rect: r, id: "w:temp".into(), tooltip: Some("CPU & GPU temperature".into()) });
                            total
                        }
                    }
                    "weather" => {
                        let txt = weather
                            .as_ref()
                            .map(|w| {
                                if cfg.temperature_unit == "F" {
                                    format!("{}°", w.temp_f)
                                } else {
                                    format!("{}°", w.temp_c)
                                }
                            })
                            .unwrap_or_else(|| "--°".into());
                        let tw = p.gfx.measure_text(&txt, 11.5, 500);
                        let total = 16.0 + tw + 14.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:home"));
                        p.draw_text(&txt, r, 11.5, 500, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:weather".into(), tooltip: Some("Weather forecast & AQI".into()) });
                        total
                    }
                    other => {
                        let label = other.replace('-', " ");
                        let tw = p.gfx.measure_text(&label, 11.5, 500);
                        let total = tw + 22.0;
                        let r = Rect::new(lx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, false);
                        p.draw_text(&label, r, 11.5, 500, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: format!("w:{other}"), tooltip: None });
                        total
                    }
                };
                lx += pw + gap;
            }

            // ==================== RIGHT PILLS (right-to-left) ====================
            let mut rx = w as f32 - 12.0;

            // Quick Controls button (far right)
            rx -= pill_h;
            let qc_rect = Rect::new(rx, pill_y, pill_h, pill_h);
            p.glass_pill(qc_rect, base, accent, accent2, self.hover_id.as_deref() == Some("p:quick"));
            p.icon_sliders(qc_rect.x + pill_h / 2.0, pill_y + pill_h / 2.0, 14.0, Color::INK2);
            self.hits.push(HitRegion { rect: qc_rect, id: "p:quick".into(), tooltip: Some("Quick Controls".into()) });
            rx -= gap;

            // Pinned right widgets (drawn right-to-left so config order matches visual left-to-right!)
            for raw_id in cfg.right_widgets.iter().rev() {
                let id = normalize_id(raw_id);
                let pw = match id {
                    "keyboard" => {
                        let active = kbds.iter().find(|k| k.is_active).or_else(|| kbds.first());
                        let code = active.map(|k| k.code.as_str()).unwrap_or("ENG");
                        let total = 44.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:kbd"));
                        p.draw_text(code, r, 11.5, 600, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "a:kbd".into(), tooltip: Some("Switch keyboard language".into()) });
                        total
                    }
                    "osk" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:osk"));
                        p.icon_keyboard(r.x + total / 2.0, pill_y + pill_h / 2.0, 15.0, Color::INK2);
                        self.hits.push(HitRegion { rect: r, id: "a:osk".into(), tooltip: Some("Touch Keyboard".into()) });
                        total
                    }
                    "desktop" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:desktop"));
                        p.icon_desktop(r.x + total / 2.0, pill_y + pill_h / 2.0, 14.0, Color::INK2);
                        self.hits.push(HitRegion { rect: r, id: "a:desktop".into(), tooltip: Some("Show desktop".into()) });
                        total
                    }
                    "night" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:night"));
                        p.draw_text("☾", r, 14.0, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "a:night".into(), tooltip: Some("Toggle Night light".into()) });
                        total
                    }
                    "awake" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:awake"));
                        p.draw_text("☕", r, 13.0, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "a:awake".into(), tooltip: Some("Keep awake".into()) });
                        total
                    }
                    "dnd" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:dnd"));
                        p.draw_text("🔕", r, 12.5, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "a:dnd".into(), tooltip: Some("Do not disturb".into()) });
                        total
                    }
                    "snip" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("a:snip"));
                        p.draw_text("✂", r, 13.0, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "a:snip".into(), tooltip: Some("Screenshot".into()) });
                        total
                    }
                    "wallpaper" => {
                        let total = pill_h;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:wallpaper"));
                        if let Some(ref thumb) = pal.wallpaper_thumb {
                            if let Some(bmp) = self.surface.get_or_load_data_url("wp:thumb", thumb) {
                                p.draw_bitmap_rounded(&bmp, Rect::new(r.x + 4.0, r.y + 4.0, 28.0, 28.0), 14.0);
                            }
                        } else {
                            p.fill_circle(r.x + 18.0, r.y + 18.0, 8.0, accent);
                        }
                        self.hits.push(HitRegion { rect: r, id: "p:wallpaper".into(), tooltip: Some("Wallpaper & Theme".into()) });
                        total
                    }
                    "ai_usage" | "ai" => {
                        let h_b = ai.as_ref().and_then(|a| a.buckets.iter().find(|b| b.label == "5h"));
                        let w_b = ai.as_ref().and_then(|a| a.buckets.iter().find(|b| b.label == "Weekly"));
                        let h_pct = h_b.map(|b| b.remaining_percent.round() as u32);
                        let w_pct = w_b.map(|b| b.remaining_percent.round() as u32);
                        let cd = format_countdown(h_b.and_then(|b| b.reset_time.as_deref()));
                        let h_txt = h_pct.map(|v| format!("{v}%")).unwrap_or_else(|| "AI".into());
                        let w_txt = w_pct.map(|v| format!("7d {v}%")).unwrap_or_default();
                        let hw = p.gfx.measure_text(&h_txt, 11.5, 600);
                        let cdw = if cd.is_empty() { 0.0 } else { p.gfx.measure_text(&cd, 11.0, 400) + 6.0 };
                        let ring_w = if w_pct.is_some() || h_pct.is_some() { 24.0 } else { 0.0 };
                        let ww = if w_txt.is_empty() { 0.0 } else { p.gfx.measure_text(&w_txt, 11.0, 400) + 6.0 };
                        let total = 30.0 + hw + cdw + ring_w + ww + 10.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("w:ai_usage"));

                        // Real app icon badge
                        let icon_r = Rect::new(r.x + 8.0, pill_y + 9.0, 18.0, 18.0);
                        p.fill_rounded(icon_r, 5.0, Color::rgba(255, 255, 255, 0.94));
                        if let Some(ref exe) = ai.as_ref().and_then(|a| a.app_exe_path.clone()) {
                            if let Some(url) = get_cached_icon(state, exe) {
                                if let Some(bmp) = self.surface.get_or_load_data_url(&format!("ic:{exe}"), &url) {
                                    p.draw_bitmap(&bmp, Rect::new(icon_r.x + 2.0, icon_r.y + 2.0, 14.0, 14.0));
                                }
                            }
                        } else {
                            p.fill_circle(icon_r.x + 9.0, icon_r.y + 9.0, 4.0, Color::BLUE);
                        }

                        let mut cx = icon_r.x + 24.0;
                        p.draw_text(&h_txt, Rect::new(cx, pill_y, hw + 4.0, pill_h), 11.5, 600, Color::WHITE, Align::Left, false);
                        cx += hw + 6.0;
                        if !cd.is_empty() {
                            p.draw_text(&cd, Rect::new(cx, pill_y, cdw, pill_h), 11.0, 400, Color::INK2, Align::Left, false);
                            cx += cdw;
                        }
                        if w_pct.is_some() || h_pct.is_some() {
                            let rc = cx + 8.0;
                            p.arc_ring(rc, pill_y + pill_h / 2.0, 7.2, w_pct.unwrap_or(0) as f32, 2.2, Color::rgba(255, 255, 255, 0.14), Color::BLUE);
                            p.arc_ring(rc, pill_y + pill_h / 2.0, 4.0, h_pct.unwrap_or(0) as f32, 2.0, Color::rgba(255, 255, 255, 0.10), Color::SKY);
                            cx += ring_w;
                        }
                        if !w_txt.is_empty() {
                            p.draw_text(&w_txt, Rect::new(cx, pill_y, ww, pill_h), 11.0, 400, Color::INK2, Align::Left, false);
                        }
                        self.hits.push(HitRegion { rect: r, id: "w:ai_usage".into(), tooltip: Some("AI Usage & Quota".into()) });
                        total
                    }
                    "clocks" => {
                        let tz_label = cfg
                            .world_clocks
                            .first()
                            .and_then(|z| z.split('/').last())
                            .unwrap_or("UTC")
                            .replace('_', " ");
                        let time_str = format_time_short(now, cfg.time_format_24h);
                        let txt = format!("{tz_label}  {time_str}");
                        let tw = p.gfx.measure_text(&txt, 11.5, 500);
                        let total = tw + 24.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, false);
                        p.draw_text(&txt, r, 11.5, 500, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:calendar".into(), tooltip: Some("World clocks".into()) });
                        total
                    }
                    "stopwatch" => {
                        let (run, el) = {
                            let d = state.data.lock().unwrap();
                            (d.widgets_ui.sw_running, d.widgets_ui.sw_elapsed)
                        };
                        let txt = if el > 0.0 || run {
                            crate::widgets_ui::format_stopwatch(el)
                        } else {
                            "⏱".into()
                        };
                        let tw = p.gfx.measure_text(&txt, 11.5, 600);
                        let total = (tw + 22.0).max(36.0);
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:stopwatch"));
                        p.draw_text(&txt, r, 11.5, 600, if run { accent } else { Color::WHITE }, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:stopwatch".into(), tooltip: Some("Stopwatch".into()) });
                        total
                    }
                    "pomodoro" => {
                        let (run, rem) = {
                            let d = state.data.lock().unwrap();
                            (d.widgets_ui.pomo_running, d.widgets_ui.pomo_remaining)
                        };
                        let txt = if run {
                            format!("🍅 {}", crate::widgets_ui::format_mmss(rem))
                        } else {
                            "🍅 25".into()
                        };
                        let tw = p.gfx.measure_text(&txt, 11.5, 600);
                        let total = (tw + 22.0).max(46.0);
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:pomodoro"));
                        p.draw_text(&txt, r, 11.5, 600, if run { accent } else { Color::WHITE }, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:pomodoro".into(), tooltip: Some("Pomodoro".into()) });
                        total
                    }
                    "countdown" => {
                        let txt = {
                            let d = state.data.lock().unwrap();
                            d.widgets_ui.countdowns.first().map(|c| {
                                let days = crate::widgets_ui::format_countdown_days(&c.date);
                                format!("{} {}d", c.label.chars().take(10).collect::<String>(), days)
                            }).unwrap_or_else(|| "Countdown".into())
                        };
                        let tw = p.gfx.measure_text(&txt, 11.5, 500);
                        let total = tw + 22.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:countdown"));
                        p.draw_text(&txt, r, 11.5, 500, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:countdown".into(), tooltip: Some("Countdowns".into()) });
                        total
                    }
                    "todos" => {
                        let open = state.db.list_todos().map(|v| v.iter().filter(|t| !t.done).count()).unwrap_or(0);
                        let txt = format!("✓ {open}");
                        let total = 54.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:todos"));
                        p.draw_text(&txt, r, 11.5, 600, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:todos".into(), tooltip: Some("To-dos".into()) });
                        total
                    }
                    "notes" => {
                        let total = 36.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:notes"));
                        p.draw_text("✎", r, 13.5, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:notes".into(), tooltip: Some("Quick Notes".into()) });
                        total
                    }
                    "recycle" => {
                        let items = state.data.lock().unwrap().widgets_ui.recycle.items;
                        let txt = format!("🗑 {items}");
                        let total = 54.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:recycle"));
                        p.draw_text(&txt, r, 11.5, 500, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:recycle".into(), tooltip: Some("Recycle Bin".into()) });
                        total
                    }
                    "devices" => {
                        let pct = state.data.lock().unwrap().bt_devices.iter().find_map(|b| b.battery_left.or(b.battery_right).or(b.battery_case));
                        let txt = pct.map(|p| format!("🎧 {p}%")).unwrap_or_else(|| "🎧".into());
                        let total = if pct.is_some() { 64.0 } else { 36.0 };
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:devices"));
                        p.draw_text(&txt, r, 11.5, 600, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:devices".into(), tooltip: Some("Device batteries".into()) });
                        total
                    }
                    "units" => {
                        let total = 36.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:units"));
                        p.draw_text("⇄", r, 13.5, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:units".into(), tooltip: Some("Unit converter".into()) });
                        total
                    }
                    "currency" => {
                        let total = 36.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:currency"));
                        p.draw_text("$", r, 13.5, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:currency".into(), tooltip: Some("Currency converter".into()) });
                        total
                    }
                    "picker" => {
                        let total = 36.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:picker"));
                        p.draw_text("◉", r, 13.5, 600, accent, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:picker".into(), tooltip: Some("Colour picker".into()) });
                        total
                    }
                    "progress" => {
                        let secs = now.hour() as f32 * 3600.0 + now.minute() as f32 * 60.0;
                        let pct = (secs / 86400.0 * 100.0).round() as u32;
                        let txt = format!("{pct}%");
                        let total = 56.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:progress"));
                        p.arc_ring(r.x + 14.0, pill_y + pill_h / 2.0, 5.0, pct as f32, 2.0, Color::rgba(255, 255, 255, 0.14), accent);
                        p.draw_text(&txt, Rect::new(r.x + 22.0, pill_y, 30.0, pill_h), 11.0, 600, Color::WHITE, Align::Left, false);
                        self.hits.push(HitRegion { rect: r, id: "p:progress".into(), tooltip: Some("Day / Month / Year progress".into()) });
                        total
                    }
                    "headlines" => {
                        let total = 36.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:headlines"));
                        p.draw_text("📰", r, 12.5, 600, Color::INK2, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:headlines".into(), tooltip: Some("Headlines (RSS)".into()) });
                        total
                    }
                    "markets" => {
                        let txt = {
                            let d = state.data.lock().unwrap();
                            d.extra.markets.first().map(|q| {
                                if q.price >= 1000.0 { format!("{} ${:.0}", q.symbol, q.price) } else { format!("{} ${:.2}", q.symbol, q.price) }
                            }).unwrap_or_else(|| "BTC".into())
                        };
                        let tw = p.gfx.measure_text(&txt, 11.0, 600);
                        let total = (tw + 20.0).max(46.0);
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:markets"));
                        p.draw_text(&txt, r, 11.0, 600, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:markets".into(), tooltip: Some("Crypto & Markets".into()) });
                        total
                    }
                    "github" => {
                        let txt = {
                            let d = state.data.lock().unwrap();
                            d.extra.github.as_ref().map(|g| format!("GH {}", g.commits_today)).unwrap_or_else(|| "GH".into())
                        };
                        let tw = p.gfx.measure_text(&txt, 11.0, 600);
                        let total = (tw + 20.0).max(42.0);
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:github"));
                        p.draw_text(&txt, r, 11.0, 600, Color::WHITE, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:github".into(), tooltip: Some("GitHub activity".into()) });
                        total
                    }
                    "connectors" => {
                        let total = 36.0;
                        rx -= total;
                        let r = Rect::new(rx, pill_y, total, pill_h);
                        p.glass_pill(r, base, accent, accent2, self.hover_id.as_deref() == Some("p:connectors"));
                        p.draw_text("⚡", r, 12.5, 600, accent, Align::Center, false);
                        self.hits.push(HitRegion { rect: r, id: "p:connectors".into(), tooltip: Some("API Connectors".into()) });
                        total
                    }
                    _ => {
                        continue;
                    }
                };
                let _ = pw;
                rx -= gap;
            }

            // Dock pill (Windows 11 Start + Apple/Oriel liquid magnification over pinned & live apps)
            let dock_count = dock.len().min(9);
            let dt = self.dt.clamp(0.001, 0.033);
            if self.dock_scales.len() != dock_count {
                self.dock_scales.resize(dock_count, 1.0);
            }
            // Estimate nominal dock bounds to detect hover smoothly across the entire dock pill
            let nominal_w = 10.0 + 30.0 + 11.0 + (dock_count as f32 * 32.0) + 10.0;
            let dock_right = rx;
            let in_dock = self.mouse_in_bar
                && self.mouse_x >= dock_right - self.dock_w.max(nominal_w) - 10.0
                && self.mouse_x <= dock_right + 10.0;
            let target_mix = if in_dock { 1.0 } else { 0.0 };
            self.dock_wave_mix += (target_mix - self.dock_wave_mix) * (dt * 14.0).min(1.0);

            // Compute smooth Gaussian magnification per icon (and start button)
            let approx_icons_left = dock_right - nominal_w + 48.0;
            let mut extra_w = 0.0_f32;
            let mut icon_targets = vec![1.0_f32; dock_count];
            for idx in 0..dock_count {
                let nominal_cx = approx_icons_left + idx as f32 * 32.0 + 15.0;
                let dist = (self.mouse_x - nominal_cx).abs();
                let wave = (-((dist * dist) / (2.0 * 44.0 * 44.0))).exp() * self.dock_wave_mix;
                let target_sc = 1.0 + wave * 0.34;
                self.dock_scales[idx] += (target_sc - self.dock_scales[idx]) * (dt * 18.0).min(1.0);
                icon_targets[idx] = self.dock_scales[idx];
                extra_w += (self.dock_scales[idx] - 1.0) * 32.0;
            }
            let target_dock_w = nominal_w + extra_w;
            if (self.dock_w - target_dock_w).abs() > 80.0 {
                self.dock_w = target_dock_w;
            } else {
                self.dock_w += (target_dock_w - self.dock_w) * (dt * 18.0).min(1.0);
            }
            rx -= self.dock_w;
            let dock_r = Rect::new(rx, pill_y, self.dock_w, pill_h);
            let cursor_opt = if self.mouse_in_bar { Some(self.mouse_x) } else { None };
            p.glass_pill_lit(dock_r, base, accent, accent2, self.dock_wave_mix, cursor_opt);

            // Start button with soft liquid hover magnification
            let start_cx = dock_r.x + 23.0;
            let start_dist = (self.mouse_x - start_cx).abs();
            let start_wave = (-((start_dist * start_dist) / (2.0 * 32.0 * 32.0))).exp() * self.dock_wave_mix;
            let start_r = Rect::new(dock_r.x + 9.0, pill_y + 4.0, 28.0, 28.0);
            if start_wave > 0.05 {
                p.fill_circle(
                    start_cx,
                    pill_y + pill_h / 2.0 - start_wave * 1.5,
                    12.5 + start_wave * 3.0,
                    Color::rgba(255, 255, 255, 0.14 * start_wave),
                );
            }
            p.icon_windows_logo(start_cx, pill_y + pill_h / 2.0 - start_wave * 1.5, 16.0 * (1.0 + start_wave * 0.22));
            self.hits.push(HitRegion { rect: start_r, id: "p:search".into(), tooltip: Some("Start & Search (Win)".into()) });

            // Separator
            p.line(dock_r.x + 42.0, pill_y + 10.0, dock_r.x + 42.0, pill_y + 26.0, Color::rgba(255, 255, 255, 0.20), 1.0);

            let mut ix = dock_r.x + 48.0;
            for (idx, item) in dock.iter().take(dock_count).enumerate() {
                let sc = icon_targets[idx];
                let slot_w = 32.0 * sc;
                let lift = (sc - 1.0) * 14.0;
                let cx = ix + slot_w / 2.0;
                let cy = pill_y + pill_h / 2.0 - lift * 0.45;
                let icon_sz = 20.0 * sc;
                let ir = Rect::new(ix, pill_y + 2.0, slot_w, pill_h - 4.0);
                let action_id = if let Some(h) = item.hwnd {
                    format!("win:{h}")
                } else {
                    format!("run:{}", item.path)
                };
                let hov_amt = ((sc - 1.0) / 0.34).clamp(0.0, 1.0);
                let is_hovered = self.hover_id.as_deref() == Some(action_id.as_str());
                if hov_amt > 0.06 || is_hovered {
                    let ga = hov_amt.max(if is_hovered { 0.85 } else { 0.0 });
                    p.fill_circle(cx, cy, (12.0 * sc).min(18.0), Color::rgba(255, 255, 255, 0.14 * ga));
                    p.stroke_circle(cx, cy, (12.0 * sc).min(18.0), accent.with_alpha(0.32 * ga), 0.9);
                }
                let icon_r = Rect::new(cx - icon_sz / 2.0, cy - icon_sz / 2.0, icon_sz, icon_sz);
                if let Some(ref url) = item.icon_url {
                    if let Some(bmp) = self.surface.get_or_load_data_url(&format!("ic:{}", item.path), url) {
                        p.draw_bitmap(&bmp, icon_r);
                    }
                } else {
                    p.fill_rounded(icon_r, 5.5 * sc, accent.with_alpha(0.82));
                    let ch = item.name.chars().next().unwrap_or('A').to_uppercase().to_string();
                    p.draw_text(&ch, icon_r, 11.0 * sc, 600, Color::WHITE, Align::Center, false);
                }
                if item.running {
                    let dot_r = 1.9 + hov_amt * 0.9;
                    p.fill_circle(cx, pill_y + pill_h - 3.2, dot_r, if hov_amt > 0.35 { Color::WHITE } else { accent });
                }
                self.hits.push(HitRegion {
                    rect: ir,
                    id: action_id,
                    tooltip: Some(item.name.clone()),
                });
                ix += slot_w;
            }

            // ==================== CENTER DYNAMIC PILL ====================
            let center_x = w as f32 / 2.0;
            if self.center_panel_open {
                // Search / Home / Alerts / Calendar sit flush in the top-center Dynamic Island slot!
            } else if let Some((ref note, exp_ms)) = toast {
                let core = if note.title.is_empty() {
                    note.body.clone()
                } else if note.body.is_empty() {
                    note.title.clone()
                } else {
                    format!("{} · {}", note.title, note.body)
                };
                let txt = if !note.app_name.is_empty()
                    && !core.to_lowercase().starts_with(&note.app_name.to_lowercase())
                {
                    format!("{}: {core}", note.app_name)
                } else {
                    core
                };
                let music_on = media.as_ref().map(|x| x.active && x.playing).unwrap_or(false);
                let eq_w = if music_on { 20.0 } else { 0.0 };
                self.trigger_pill_mode(2);
                let _ = self.update_pill_text(&txt);
                let full_tw = p.gfx.measure_text(&txt, 11.5, 500);
                let max_view = 300.0;
                let view_w = full_tw.min(max_view);
                let target_w = (view_w + 80.0 + eq_w).max(196.0);
                let cw = self.spring_pill_w(target_w);
                let cr = Rect::new(center_x - cw / 2.0, pill_y, cw, pill_h);
                p.glass_pill(cr, base, accent, accent2, false);
                self.draw_pill_flare(&p, cr, accent, accent2);

                // App avatar initial badge (Oriel 00:15.333 style!)
                let badge_col = {
                    let h: u32 = note.app_name.bytes().fold(0, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
                    let palette = [
                        Color::rgb(99, 102, 241),  // indigo (Discord)
                        Color::rgb(56, 189, 248),  // sky
                        Color::rgb(52, 211, 153),  // emerald
                        Color::rgb(249, 115, 22),  // orange
                        Color::rgb(168, 85, 247),  // violet
                    ];
                    palette[(h as usize) % palette.len()]
                };
                let av_r = Rect::new(cr.x + 7.0, pill_y + 7.0, 22.0, 22.0);
                p.fill_circle(av_r.x + 11.0, av_r.y + 11.0, 11.0, badge_col.with_alpha(0.32));
                p.stroke_circle(av_r.x + 11.0, av_r.y + 11.0, 11.0, badge_col.with_alpha(0.65), 1.0);
                let init = note.app_name.chars().next().or_else(|| note.title.chars().next()).unwrap_or('•').to_uppercase().to_string();
                p.draw_text(&init, av_r, 10.5, 700, Color::WHITE, Align::Center, false);

                // Text slot roll
                let clip_r = Rect::new(cr.x + 35.0, pill_y, (cw - 70.0 - eq_w).max(1.0), pill_h);
                let scroll = self.marquee_offset(full_tw, clip_r.w);
                self.draw_slot_text(&mut p, clip_r, &txt, scroll, pill_y, pill_h, 11.5, 500, Color::WHITE);

                // Simultaneous music equalizer hint (Oriel 00:15.333!)
                if music_on {
                    p.icon_eq(cr.x + cr.w - 42.0, pill_y + pill_h / 2.0, self.anim_t * 1.9, accent2);
                }

                // Subtle bottom expiry drain bar inside pill
                let now_ms = chrono::Utc::now().timestamp_millis() as u64;
                let dur_ms = cfg.toast_duration_secs.clamp(2, 30) * 1000;
                let rem_frac = (exp_ms.saturating_sub(now_ms) as f32 / dur_ms as f32).clamp(0.0, 1.0);
                if rem_frac > 0.02 {
                    let bar_w = (cr.w - 40.0).max(8.0);
                    p.fill_rounded(Rect::new(cr.x + 20.0, cr.y + cr.h - 2.5, bar_w * rem_frac, 1.5), 1.0, accent2.with_alpha(0.62));
                }

                let toast_id = if note.id.starts_with("upd:") {
                    "p:about"
                } else {
                    "p:alerts"
                };
                let body_r = Rect::new(cr.x, cr.y, (cr.w - 30.0).max(1.0), cr.h);
                self.hits.push(HitRegion { rect: body_r, id: toast_id.into(), tooltip: Some("Open Notifications".into()) });
                let xr = Rect::new(cr.x + cr.w - 28.0, pill_y + 7.0, 22.0, 22.0);
                let x_hov = self.hover_id.as_deref() == Some("toast:dismiss");
                p.fill_circle(xr.x + 11.0, xr.y + 11.0, 10.5, if x_hov { Color::rgba(255, 255, 255, 0.24) } else { Color::rgba(255, 255, 255, 0.12) });
                p.icon_close(xr.x + 11.0, xr.y + 11.0, 8.5, Color::WHITE);
                self.hits.push(HitRegion { rect: xr, id: "toast:dismiss".into(), tooltip: Some("Dismiss".into()) });
            } else if let Some(ref tm) = timer {
                let m = tm.remaining_secs / 60;
                let s = tm.remaining_secs % 60;
                let txt = format!("{}  {m:02}:{s:02}", tm.label);
                let music_on = media.as_ref().map(|x| x.active && x.playing).unwrap_or(false);
                let eq_w = if music_on { 20.0 } else { 0.0 };
                self.trigger_pill_mode(3);
                let _ = self.update_pill_text(&tm.label);
                let tw = p.gfx.measure_text(&txt, 12.0, 600);
                let cw = self.spring_pill_w((tw + 80.0 + eq_w).max(150.0));
                let cr = Rect::new(center_x - cw / 2.0, pill_y, cw, pill_h);
                p.glass_pill(cr, base, Color::AMBER, accent2, false);
                self.draw_pill_flare(&p, cr, Color::AMBER, accent2);
                let clip_r = Rect::new(cr.x + 14.0, pill_y, (cw - 74.0 - eq_w).max(1.0), pill_h);
                self.draw_slot_text(&mut p, clip_r, &txt, 0.0, pill_y, pill_h, 12.0, 600, Color::AMBER);
                if music_on {
                    p.icon_eq(cr.x + cr.w - 68.0, pill_y + pill_h / 2.0, self.anim_t * 1.9, accent2);
                }
                let pr = Rect::new(cr.x + cr.w - 54.0, pill_y + 7.0, 22.0, 22.0);
                p.fill_circle(pr.x + 11.0, pr.y + 11.0, 11.0, Color::rgba(255, 255, 255, 0.14));
                if tm.running {
                    p.icon_pause(pr.x + 11.0, pr.y + 11.0, 9.0, Color::WHITE);
                } else {
                    p.icon_play(pr.x + 11.0, pr.y + 11.0, 9.0, Color::WHITE);
                }
                self.hits.push(HitRegion { rect: pr, id: "t:toggle".into(), tooltip: Some("Pause/Resume".into()) });
                let xr = Rect::new(cr.x + cr.w - 28.0, pill_y + 7.0, 22.0, 22.0);
                p.fill_circle(xr.x + 11.0, xr.y + 11.0, 11.0, Color::rgba(244, 63, 94, 0.25));
                p.icon_close(xr.x + 11.0, xr.y + 11.0, 8.5, Color::ROSE);
                self.hits.push(HitRegion { rect: xr, id: "t:stop".into(), tooltip: Some("Stop".into()) });
                self.hits.push(HitRegion { rect: cr, id: "p:home".into(), tooltip: None });
            } else if let Some(ref m) = media.filter(|x| x.active && x.playing) {
                let txt = m
                    .lyric_line
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(&m.title);
                self.trigger_pill_mode(1);
                let _ = self.update_pill_text(txt);
                let full_tw = p.gfx.measure_text(txt, 11.5, 500);
                let max_view = 260.0;
                let view_w = full_tw.min(max_view);
                let cov_w = if m.cover_data_url.is_some() { 26.0 } else { 0.0 };
                let mw = if cfg.mascot_enabled { 36.0 } else { 0.0 };
                let hover_swell = if self.hover_id.as_deref() == Some("p:home") { 10.0 } else { 0.0 };
                let target_w = (12.0 + cov_w + mw + view_w + 34.0 + hover_swell).max(168.0);
                let cw = self.spring_pill_w(target_w);
                let cr = Rect::new(center_x - cw / 2.0, pill_y, cw, pill_h);
                p.glass_pill(cr, base, accent, accent2, self.hover_id.as_deref() == Some("p:home"));
                self.draw_pill_flare(&p, cr, accent, accent2);
                let mut cx = cr.x + 8.0;
                if let Some(ref cov) = m.cover_data_url {
                    let pulse = 0.22 + 0.10 * (self.anim_t * 3.6).sin().abs();
                    p.fill_circle(cx + 10.0, pill_y + pill_h / 2.0, 14.0, accent.with_alpha(pulse));
                    if let Some(bmp) = self.surface.get_or_load_data_url(&format!("cov:{}", m.title), cov) {
                        p.draw_bitmap_rounded(&bmp, Rect::new(cx, pill_y + 8.0, 20.0, 20.0), 5.0);
                    }
                    cx += 26.0;
                }
                if cfg.mascot_enabled {
                    let hovered = self.hover_id.as_deref() == Some("p:home");
                    let mr = Rect::new(cx, pill_y + 8.5, 28.0, 19.0);
                    self.mascot.step(self.dt, x as f32 + mr.x + mr.w * 0.5, y as f32 + mr.y + mr.h * 0.5, hovered, true, false);
                    self.mascot.draw(&p, mr, accent, false, true);
                    cx += 36.0;
                }
                let eq_x = cr.x + cr.w - 22.0;
                let avail_w = (eq_x - 10.0 - cx).max(1.0);
                let clip_r = Rect::new(cx, pill_y, avail_w, pill_h);
                let scroll = self.marquee_offset(full_tw, max_view.min(avail_w));
                self.draw_slot_text(&mut p, clip_r, txt, scroll, pill_y, pill_h, 11.5, 500, Color::WHITE);
                p.icon_eq(eq_x, pill_y + pill_h / 2.0, self.anim_t * 1.9, accent2);
                self.hits.push(HitRegion { rect: cr, id: "p:home".into(), tooltip: Some(m.title.clone()) });
            } else if let Some(ev_txt) = next_upcoming_meeting(&state.db, now) {
                self.trigger_pill_mode(4);
                let _ = self.update_pill_text(&ev_txt);
                let tw = p.gfx.measure_text(&ev_txt, 11.5, 600);
                let target_w = (tw + 38.0).clamp(150.0, 320.0);
                let cw = self.spring_pill_w(target_w);
                let cr = Rect::new(center_x - cw / 2.0, pill_y, cw, pill_h);
                p.glass_pill(cr, base, accent, accent2, self.hover_id.as_deref() == Some("p:calendar"));
                self.draw_pill_flare(&p, cr, accent, accent2);
                p.fill_circle(cr.x + 15.0, pill_y + pill_h / 2.0, 3.8, accent);
                let clip_r = Rect::new(cr.x + 25.0, pill_y, (cr.w - 34.0).max(1.0), pill_h);
                self.draw_slot_text(&mut p, clip_r, &ev_txt, 0.0, pill_y, pill_h, 11.5, 600, Color::WHITE);
                self.hits.push(HitRegion { rect: cr, id: "p:calendar".into(), tooltip: Some("Upcoming meeting".into()) });
            } else {
                // Resting pill with living, high-FPS animated Tishrīn mascot
                let date_str = now.format("%e %a").to_string().trim().to_string();
                let time_str = format_time_short(now, cfg.time_format_24h);
                let txt = format!("{date_str}  {time_str}");
                self.trigger_pill_mode(0);
                let _ = self.update_pill_text(&txt);
                let tw = p.gfx.measure_text(&txt, 12.0, 600);
                let mw = if cfg.mascot_enabled { 38.0 } else { 0.0 };
                let hover_swell = if self.hover_id.as_deref() == Some("p:home") { 10.0 } else { 0.0 };
                let target_w = 14.0 + mw + tw + 18.0 + hover_swell;
                let cw = self.spring_pill_w(target_w);
                let cr = Rect::new(center_x - cw / 2.0, pill_y, cw, pill_h);
                p.glass_pill(cr, base, accent, accent2, self.hover_id.as_deref() == Some("p:home"));
                self.draw_pill_flare(&p, cr, accent, accent2);
                let mut cx = cr.x + 12.0;
                if cfg.mascot_enabled {
                    let hr = now.hour();
                    let sleepy = hr >= 23 || hr < 6;
                    let hovered = self.hover_id.as_deref() == Some("p:home");
                    let mr = Rect::new(cx, pill_y + 6.5, 34.0, 23.0);
                    self.mascot.step(self.dt, x as f32 + mr.x + mr.w * 0.5, y as f32 + mr.y + mr.h * 0.5, hovered, false, sleepy);
                    self.mascot.draw(&p, mr, accent, sleepy, false);
                    cx += 38.0;
                }
                let clip_r = Rect::new(cx, pill_y, (cr.x + cr.w - 10.0 - cx).max(1.0), pill_h);
                self.draw_slot_text(&mut p, clip_r, &txt, 0.0, pill_y, pill_h, 12.0, 600, Color::WHITE);
                self.hits.push(HitRegion { rect: cr, id: "p:home".into(), tooltip: Some("Tishrīn Home".into()) });
            }
        }

        self.surface.end_and_present(hwnd, x, y, 255);
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<String> {
        // Reverse so buttons inside center pill (pause/stop) win over pill body
        for h in self.hits.iter().rev() {
            if h.rect.contains(x, y) {
                return Some(h.id.clone());
            }
        }
        None
    }

    pub fn hit_rect(&self, id: &str) -> Option<Rect> {
        self.hits.iter().find(|h| h.id == id).map(|h| h.rect)
    }
}

pub fn id_to_panel(id: &str) -> Option<PanelKind> {
    match id {
        "p:home" => Some(PanelKind::Home),
        "p:search" => Some(PanelKind::Search),
        "p:quick" => Some(PanelKind::QuickControls),
        "p:wallpaper" => Some(PanelKind::Wallpaper),
        "p:calendar" => Some(PanelKind::Calendar),
        "p:alerts" => Some(PanelKind::Alerts),
        "p:stopwatch" => Some(PanelKind::Stopwatch),
        "p:pomodoro" => Some(PanelKind::Pomodoro),
        "p:countdown" => Some(PanelKind::Countdown),
        "p:todos" => Some(PanelKind::Todos),
        "p:notes" => Some(PanelKind::Notes),
        "p:recycle" => Some(PanelKind::RecycleBin),
        "p:devices" => Some(PanelKind::DeviceBatteries),
        "p:weather" => Some(PanelKind::Weather),
        "p:units" => Some(PanelKind::Units),
        "p:currency" => Some(PanelKind::Currency),
        "p:picker" => Some(PanelKind::ColorPicker),
        "p:progress" => Some(PanelKind::Progress),
        "p:headlines" => Some(PanelKind::Headlines),
        "p:markets" => Some(PanelKind::Markets),
        "p:github" => Some(PanelKind::Github),
        "p:connectors" => Some(PanelKind::Connectors),
        "w:ai_usage" | "w:ai" => Some(PanelKind::AiUsage),
        "w:cpu" => Some(PanelKind::Cpu),
        "w:gpu" => Some(PanelKind::Gpu),
        "w:memory" => Some(PanelKind::Memory),
        "w:net" => Some(PanelKind::Network),
        "w:temp" => Some(PanelKind::Temp),
        "w:disk" => Some(PanelKind::Disk),
        _ => None,
    }
}

fn normalize_id(raw: &str) -> &str {
    match raw {
        "storage" => "disk",
        "world_clock" => "clocks",
        other => other,
    }
}

fn format_time_short(now: chrono::DateTime<chrono::Local>, use_24h: bool) -> String {
    if use_24h {
        now.format("%H:%M").to_string()
    } else {
        now.format("%l:%M %p").to_string().trim().to_string()
    }
}

pub fn get_cached_icon(state: &Arc<AppState>, target: &str) -> Option<String> {
    {
        let d = state.data.lock().unwrap();
        if let Some(cached) = d.icon_cache.get(target) {
            return cached.clone();
        }
    }
    let extracted = win32::icons::extract_app_icon_png(target);
    state
        .data
        .lock()
        .unwrap()
        .icon_cache
        .insert(target.to_string(), extracted.clone());
    extracted
}

/// Non-blocking icon lookup for zero-lag typing in Start Search.
/// Returns cached icon instantly or queues background Shell COM extraction.
pub fn get_icon_nonblocking(state: &Arc<AppState>, target: &str) -> Option<String> {
    {
        let mut d = state.data.lock().unwrap();
        if let Some(cached) = d.icon_cache.get(target) {
            return cached.clone();
        }
        // Reserve slot immediately so we never spawn duplicate extractor threads per frame.
        d.icon_cache.insert(target.to_string(), None);
    }
    let st = state.clone();
    let tgt = target.to_string();
    std::thread::spawn(move || {
        let extracted = win32::icons::extract_app_icon_png(&tgt);
        if extracted.is_some() {
            st.data.lock().unwrap().icon_cache.insert(tgt, extracted);
            st.notify_redraw();
        }
    });
    None
}

fn build_dock(
    state: &Arc<AppState>,
    pins: &[InstalledApp],
    wins: &[WindowInfo],
) -> Vec<DockEntry> {
    let norm = |s: &str| {
        s.to_lowercase()
            .replace(".exe", "")
            .replace(".lnk", "")
            .replace(' ', "")
    };
    let mut items = Vec::new();
    let mut matched = std::collections::HashSet::new();
    for pin in pins.iter().take(6) {
        let pn = norm(&pin.name);
        let found = wins.iter().find(|w| {
            let wn = norm(&w.app_name);
            let exe = norm(w.exe_path.split(['\\', '/']).last().unwrap_or(""));
            (pn.contains("explorer") && exe.contains("explorer"))
                || (pn.contains("edge") && exe == "msedge")
                || (pn.contains("discord") && exe == "discord")
                || (!pn.is_empty() && (wn == pn || exe == pn))
        });
        if let Some(w) = found {
            for lw in wins {
                if norm(&lw.exe_path.split(['\\', '/']).last().unwrap_or(""))
                    == norm(&w.exe_path.split(['\\', '/']).last().unwrap_or(""))
                {
                    matched.insert(lw.hwnd);
                }
            }
        }
        let icon_url = pin
            .icon_data_url
            .clone()
            .or_else(|| get_cached_icon(state, &pin.path));
        items.push(DockEntry {
            name: pin.name.clone(),
            path: pin.path.clone(),
            icon_url,
            hwnd: found.map(|w| w.hwnd),
            running: found.is_some(),
        });
    }
    let mut seen_exes = std::collections::HashSet::new();
    for w in wins {
        if matched.contains(&w.hwnd) {
            continue;
        }
        let key = norm(w.exe_path.split(['\\', '/']).last().unwrap_or(&w.app_name));
        if key.contains("tishrin") || key.is_empty() || !seen_exes.insert(key) {
            continue;
        }
        let icon_url = w
            .icon_data_url
            .clone()
            .or_else(|| get_cached_icon(state, &w.exe_path));
        items.push(DockEntry {
            name: if w.app_name == "ApplicationFrameHost" {
                w.title.clone()
            } else {
                w.app_name.clone()
            },
            path: w.exe_path.clone(),
            icon_url,
            hwnd: Some(w.hwnd),
            running: true,
        });
    }
    items
}

pub fn handle_direct_bar_action(state: &Arc<AppState>, id: &str) -> bool {
    match id {
        "a:desktop" => {
            let _ = win32::tray::power_action("desktop");
            true
        }
        "a:night" => {
            let _ = system::controls::toggle_night_light();
            state.refresh_controls();
            true
        }
        "a:awake" => {
            let cur = state.data.lock().unwrap().controls.as_ref().map(|c| c.keep_awake).unwrap_or(false);
            system::controls::set_keep_awake(!cur);
            state.refresh_controls();
            true
        }
        "a:dnd" => {
            let cur = state.data.lock().unwrap().controls.as_ref().map(|c| c.dnd).unwrap_or(false);
            system::controls::set_dnd(!cur);
            state.refresh_controls();
            true
        }
        "a:snip" => {
            let _ = win32::tray::power_action("snip");
            true
        }
        "a:osk" => {
            let _ = win32::tray::power_action("osk");
            true
        }
        "a:kbd" => {
            let list = system::controls::list_keyboard_layouts();
            if list.len() > 1 {
                let idx = list.iter().position(|k| k.is_active).unwrap_or(0);
                let next_hkl = list[(idx + 1) % list.len()].hkl;
                let _ = system::controls::set_keyboard_layout(next_hkl);
                let mut d = state.data.lock().unwrap();
                d.kbd_layouts = list
                    .into_iter()
                    .map(|mut k| {
                        k.is_active = k.hkl == next_hkl;
                        k
                    })
                    .collect();
                drop(d);
                state.notify_redraw();
            } else {
                let _ = win32::tray::launch_target("ms-settings:regionlanguage");
            }
            true
        }
        "toast:dismiss" => {
            state.data.lock().unwrap().toast = None;
            state.notify_redraw();
            true
        }
        "t:toggle" => {
            let mut d = state.data.lock().unwrap();
            if let Some(ref mut tm) = d.timer {
                tm.running = !tm.running;
            }
            drop(d);
            state.notify_redraw();
            true
        }
        "t:stop" => {
            state.data.lock().unwrap().timer = None;
            state.notify_redraw();
            true
        }
        s if s.starts_with("win:") => {
            if let Ok(h) = s[4..].parse::<u64>() {
                let _ = win32::windows::activate_window(h);
            }
            true
        }
        s if s.starts_with("run:") => {
            let target = &s[4..];
            if target.eq_ignore_ascii_case("explorer.exe") || target.eq_ignore_ascii_case("explorer") {
                let use_tf = state.data.lock().unwrap().config.use_tishrin_files;
                crate::files_mgr::open_files(use_tf, None);
            } else {
                let _ = win32::tray::launch_target(target);
            }
            true
        }
        _ => false,
    }
}

/// Returns a short label when a local calendar event starts within the next 30 minutes.
fn next_upcoming_meeting(db: &crate::db::Database, now: chrono::DateTime<chrono::Local>) -> Option<String> {
    let today_s = now.format("%Y-%m-%d").to_string();
    let cur_mins = now.hour() as i32 * 60 + now.minute() as i32;
    let events = db.list_events().ok()?;
    for ev in events {
        if ev.date != today_s || ev.time.is_empty() {
            continue;
        }
        let mut parts = ev.time.split(':');
        let (Some(hs), Some(ms)) = (parts.next(), parts.next()) else { continue };
        let (Ok(h), Ok(m)) = (hs.parse::<i32>(), ms.parse::<i32>()) else { continue };
        let ev_mins = h * 60 + m;
        let diff = ev_mins - cur_mins;
        if (0..=30).contains(&diff) {
            return Some(if diff == 0 {
                format!("{} · now", ev.title)
            } else {
                format!("{} · in {diff}m", ev.title)
            });
        }
    }
    None
}
