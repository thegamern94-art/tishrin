use crate::gfx::{Align, Color, GfxContext, LayeredSurface, Painter, Rect};
use crate::models::BluetoothDevice;
use crate::state::{AppState, CONTROLLER_PS5, CONTROLLER_XBOX, EARBUDS_SOUNDCORE};
use std::sync::Arc;
use windows::Win32::Foundation::HWND;

pub const BT_POPUP_W: i32 = 384;
pub const BT_POPUP_H: i32 = 132;

pub struct BtPopupView {
    pub surface: LayeredSurface,
    pub visible: bool,
    pub device: Option<BluetoothDevice>,
    pub anim_t: f32,      // 0..1 entrance/exit curve
    pub hold_secs: f32,   // seconds remaining while fully open
    pub float_t: f32,     // continuous float phase for earbuds
    pub closing: bool,
}

impl BtPopupView {
    pub fn new(gfx: &GfxContext) -> Result<Self, String> {
        Ok(Self {
            surface: LayeredSurface::new(gfx, BT_POPUP_W, BT_POPUP_H)?,
            visible: false,
            device: None,
            anim_t: 0.0,
            hold_secs: 0.0,
            float_t: 0.0,
            closing: false,
        })
    }

    pub fn show(&mut self, dev: BluetoothDevice) {
        self.device = Some(dev);
        self.visible = true;
        self.closing = false;
        self.anim_t = 0.0;
        self.hold_secs = 7.0;
    }

    pub fn dismiss(&mut self) {
        if self.visible && !self.closing {
            self.closing = true;
        }
    }

    /// Draws a crisp Apple/Oriel style capsule battery glyph and returns right X edge.
    fn draw_battery_chip(p: &Painter, x: f32, y: f32, pct: u8) -> f32 {
        let mut cx = x;
        // Horizontal capsule battery body (26x12) + right positive terminal nub
        let bw = 26.0;
        let bh = 12.0;
        let br = Rect::new(cx, y + 3.0, bw, bh);
        p.stroke_rounded(br, 4.0, Color::rgba(255, 255, 255, 0.45), 1.2);
        // Nub
        p.fill_rounded(Rect::new(cx + bw + 1.5, y + 6.5, 2.2, 5.0), 1.0, Color::rgba(255, 255, 255, 0.45));
        // Fill
        let inner_w = ((bw - 4.0) * (pct.min(100) as f32 / 100.0)).max(2.5);
        let fill_c = if pct <= 15 {
            Color::ROSE
        } else if pct <= 30 {
            Color::AMBER
        } else {
            Color::WHITE
        };
        p.fill_rounded(Rect::new(cx + 2.0, y + 5.0, inner_w, bh - 4.0), 2.5, fill_c);
        cx += bw + 9.0;
        cx
    }

    pub fn step_and_render(
        &mut self,
        hwnd: HWND,
        gfx: &mut GfxContext,
        state: &Arc<AppState>,
        sw: i32,
        sh: i32,
        dt: f32,
    ) -> bool {
        if !self.visible {
            return false;
        }
        let dt = dt.clamp(0.001, 0.05);
        self.float_t += dt;

        if !self.closing {
            self.anim_t = (self.anim_t + dt / 0.46).min(1.0);
            if self.anim_t >= 1.0 {
                self.hold_secs -= dt;
                if self.hold_secs <= 0.0 {
                    self.closing = true;
                }
            }
        } else {
            self.anim_t = (self.anim_t - dt / 0.30).max(0.0);
            if self.anim_t <= 0.0 {
                self.visible = false;
                self.device = None;
                return false;
            }
        }

        let Some(dev) = self.device.clone() else {
            self.visible = false;
            return false;
        };

        let inv = 1.0 - self.anim_t;
        let eased = 1.0 - inv * inv * inv;
        let alpha = (eased * 255.0).round() as u8;
        let bar_pos = state.data.lock().unwrap().config.bar_position.clone();
        let px = (sw - BT_POPUP_W) / 2;
        let base_y = if bar_pos == "bottom" {
            sh - BT_POPUP_H - 7
        } else {
            7
        };
        let py = base_y;
        let clip = if self.anim_t < 0.995 && !self.closing {
            let sw = 180.0_f32;
            let cur_w = sw + (BT_POPUP_W as f32 - sw) * eased;
            let cur_h = 36.0 + (BT_POPUP_H as f32 - 36.0) * eased;
            let x0 = ((BT_POPUP_W as f32 - cur_w) * 0.5).max(0.0);
            Some([x0, 0.0, x0 + cur_w, cur_h])
        } else {
            None
        };
        rf_glass::set_effects(
            hwnd.0 as isize,
            rf_glass::GlassEffects {
                opacity: 0.72 + 0.28 * eased,
                clip_rect: clip,
                ..Default::default()
            },
        );

        let (bd_key, bd_bytes) = {
            let d = state.data.lock().unwrap();
            (d.backdrop_key.clone(), d.backdrop_bytes.clone())
        };
        let backdrop = bd_bytes.and_then(|bytes| {
            let key = format!("bd:{bd_key}");
            self.surface.get_or_load_bytes(&key, &bytes).map(|bmp| crate::gfx::Backdrop {
                bmp,
                origin_x: px as f32,
                origin_y: base_y as f32,
                screen_w: sw as f32,
                screen_h: sh as f32,
                bmp_w: 480.0,
                bmp_h: 270.0,
            })
        });

        let w = BT_POPUP_W as f32;
        let h = BT_POPUP_H as f32;
        let r = Rect::new(0.0, 0.0, w, h);

        self.surface.begin();
        let live_glass = !matches!(
            rf_glass::state(hwnd.0 as isize),
            rf_glass::GlassState::Off | rf_glass::GlassState::Failed(_)
        );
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
            let is_ps5 = dev.category == "controller_ps5";
            let is_xbox = dev.category == "controller_xbox";
            let is_ctrl = is_ps5 || is_xbox;
            let (label_color, glow1, glow2, rim_color, asset_key, asset_bytes, draw_w, draw_h, draw_y) =
                if is_ps5 {
                    (
                        Color::rgb(96, 165, 250),
                        Color::rgba(59, 130, 246, 0.90),
                        Color::rgba(147, 197, 253, 0.65),
                        Color::rgba(120, 178, 255, 0.42),
                        "bt:dualsense_ps5",
                        CONTROLLER_PS5,
                        118.0,
                        98.0,
                        17.0,
                    )
                } else if is_xbox {
                    (
                        Color::rgb(74, 222, 128),
                        Color::rgba(34, 197, 94, 0.90),
                        Color::rgba(134, 239, 172, 0.55),
                        Color::rgba(74, 222, 128, 0.40),
                        "bt:xbox_ctrl",
                        CONTROLLER_XBOX,
                        116.0,
                        98.0,
                        17.0,
                    )
                } else {
                    (
                        Color::rgb(86, 180, 255),
                        Color::rgba(82, 178, 255, 0.85),
                        Color::rgba(255, 194, 118, 0.65),
                        Color::rgba(130, 195, 255, 0.34),
                        "bt:soundcore_r60i",
                        EARBUDS_SOUNDCORE,
                        126.0,
                        92.0,
                        20.0,
                    )
                };

            // Crystal-clear deep obsidian glass card with device-matched prism rim
            p.glass_panel(
                r,
                28.0,
                Color::rgba(10, 10, 13, 0.72),
                glow1,
                glow2,
            );
            p.stroke_rounded(
                Rect::new(0.75, 0.75, w - 1.5, h - 1.5),
                27.25,
                rim_color,
                1.1,
            );

            // Left: floating studio cutout (White Soundcore / PS5 DualSense / Xbox Controller)
            let bob = (self.float_t * 2.2).sin() * 2.4;
            if let Some(bmp) = self.surface.get_or_load_bytes(asset_key, asset_bytes) {
                p.draw_bitmap(&bmp, Rect::new(22.0, draw_y + bob, draw_w, draw_h));
            } else {
                p.icon_bt(82.0, h / 2.0, 26.0, label_color);
            }

            // Right: Connected label + Device name + Real battery bar(s)
            let tx = 158.0;
            p.draw_text(
                "Connected",
                Rect::new(tx, 26.0, w - tx - 20.0, 18.0),
                12.5,
                600,
                label_color,
                Align::Left,
                false,
            );
            p.draw_text(
                &dev.name,
                Rect::new(tx, 46.0, w - tx - 20.0, 26.0),
                18.0,
                700,
                Color::WHITE,
                Align::Left,
                false,
            );

            if dev.battery_left.is_some() || dev.battery_right.is_some() {
                let mut bx = tx;
                if let Some(bl) = dev.battery_left {
                    p.draw_text("L", Rect::new(bx, 78.0, 14.0, 18.0), 12.0, 500, Color::INK2, Align::Left, false);
                    bx = Self::draw_battery_chip(&p, bx + 14.0, 78.0, bl);
                    let s = format!("{bl}%");
                    p.draw_text(&s, Rect::new(bx, 78.0, 42.0, 18.0), 12.5, 600, Color::WHITE, Align::Left, false);
                    bx += 48.0;
                }
                if let Some(br) = dev.battery_right {
                    p.draw_text("R", Rect::new(bx, 78.0, 14.0, 18.0), 12.0, 500, Color::INK2, Align::Left, false);
                    bx = Self::draw_battery_chip(&p, bx + 14.0, 78.0, br);
                    let s = format!("{br}%");
                    p.draw_text(&s, Rect::new(bx, 78.0, 42.0, 18.0), 12.5, 600, Color::WHITE, Align::Left, false);
                }
                if let Some(bc) = dev.battery_case {
                    p.draw_text("Case", Rect::new(tx, 100.0, 34.0, 18.0), 12.0, 500, Color::INK2, Align::Left, false);
                    let cx2 = Self::draw_battery_chip(&p, tx + 36.0, 100.0, bc);
                    p.draw_text(&format!("{bc}%"), Rect::new(cx2, 100.0, 42.0, 18.0), 12.5, 600, Color::WHITE, Align::Left, false);
                }
            } else if let Some(bs) = dev.battery_single {
                p.draw_text("Battery", Rect::new(tx, 76.0, 48.0, 18.0), 12.0, 500, Color::INK2, Align::Left, false);
                let cx = Self::draw_battery_chip(&p, tx + 50.0, 76.0, bs);
                p.draw_text(
                    &format!("{bs}%"),
                    Rect::new(cx, 76.0, 48.0, 18.0),
                    13.0,
                    600,
                    Color::WHITE,
                    Align::Left,
                    false,
                );
                if !is_ctrl {
                    // Honest Case indicator (Windows HFP does not expose Soundcore case telemetry)
                    p.draw_text("Case", Rect::new(tx, 98.0, 48.0, 18.0), 11.5, 500, Color::INK3, Align::Left, false);
                    let br = Rect::new(tx + 50.0, 101.0, 26.0, 12.0);
                    p.stroke_rounded(br, 4.0, Color::rgba(255, 255, 255, 0.25), 1.1);
                    p.fill_rounded(Rect::new(br.x + 27.5, br.y + 3.5, 2.2, 5.0), 1.0, Color::rgba(255, 255, 255, 0.25));
                    p.draw_text("—", Rect::new(br.x + 35.0, 98.0, 140.0, 18.0), 11.5, 500, Color::INK3, Align::Left, false);
                }
            } else {
                p.draw_text(
                    if is_ctrl { "Ready to play" } else { "Audio output ready" },
                    Rect::new(tx, 80.0, w - tx - 20.0, 18.0),
                    12.0,
                    500,
                    Color::INK2,
                    Align::Left,
                    false,
                );
            }
        }

        self.surface.end_and_present(hwnd, px, py, alpha);
        rf_glass::set_effects(
            hwnd.0 as isize,
            rf_glass::GlassEffects {
                opacity: eased,
                ..Default::default()
            },
        );
        true
    }
}
