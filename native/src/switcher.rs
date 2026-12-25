use crate::models::WindowInfo;
use crate::win32;
use crate::gfx::{Align, Color, GfxContext, LayeredSurface, Painter, Rect};
use crate::state::AppState;
use std::sync::Arc;
use windows::Win32::Foundation::HWND;

pub struct SwitcherView {
    pub surface: LayeredSurface,
    pub visible: bool,
    pub windows: Vec<WindowInfo>,
    pub selected: usize,
}

impl SwitcherView {
    pub fn new(gfx: &GfxContext) -> Result<Self, String> {
        Ok(Self {
            surface: LayeredSurface::new(gfx, 840, 180)?,
            visible: false,
            windows: Vec::new(),
            selected: 0,
        })
    }

    pub fn open_or_cycle(&mut self, _state: &Arc<AppState>) {
        if !self.visible {
            self.windows = win32::windows::list_windows(false)
                .into_iter()
                .filter(|w| !w.app_name.to_lowercase().contains("tishrin"))
                .take(8)
                .collect();
            self.selected = if self.windows.len() > 1 { 1 } else { 0 };
            self.visible = !self.windows.is_empty();
        } else if !self.windows.is_empty() {
            self.selected = (self.selected + 1) % self.windows.len();
        }
    }

    pub fn confirm(&mut self) {
        if let Some(w) = self.windows.get(self.selected) {
            let _ = win32::windows::activate_window(w.hwnd);
        }
        self.visible = false;
    }

    pub fn render(&mut self, hwnd: HWND, gfx: &mut GfxContext, state: &Arc<AppState>, sw: i32, sh: i32) {
        let count = self.windows.len().max(1);
        let card_w = 132.0;
        let card_h = 104.0;
        let gap = 10.0;
        let pad = 16.0;
        let total_w = (pad * 2.0 + count as f32 * card_w + (count - 1) as f32 * gap).min(sw as f32 - 40.0);
        let total_h = card_h + pad * 2.0;
        let _ = self.surface.resize(total_w as i32, total_h as i32);

        let pal = state.data.lock().unwrap().theme.clone();
        let base = Color::from_hex(&pal.base, 0.96);
        let accent = Color::from_hex(&pal.accent, 1.0);
        let accent2 = Color::from_hex(&pal.accent2, 1.0);

        let (bd_key, bd_bytes) = {
            let d = state.data.lock().unwrap();
            (d.backdrop_key.clone(), d.backdrop_bytes.clone())
        };
        let backdrop = bd_bytes.and_then(|bytes| {
            let key = format!("bd:{bd_key}");
            self.surface.get_or_load_bytes(&key, &bytes).map(|bmp| crate::gfx::Backdrop {
                bmp,
                origin_x: (sw as f32 - total_w) / 2.0,
                origin_y: (sh as f32 - total_h) / 2.0,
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
            p.glass_panel(Rect::new(0.0, 0.0, total_w, total_h), 22.0, base, accent, accent2);
            for (i, w) in self.windows.iter().enumerate() {
                let cx = pad + i as f32 * (card_w + gap);
                let cr = Rect::new(cx, pad, card_w, card_h);
                let sel = i == self.selected;
                p.fill_rounded(
                    cr,
                    14.0,
                    if sel { accent.with_alpha(0.24) } else { Color::CARD },
                );
                if sel {
                    p.stroke_rounded(cr, 14.0, accent.with_alpha(0.85), 1.5);
                }
                if let Some(url) = win32::icons::extract_app_icon_png(&w.exe_path) {
                    if let Some(bmp) = self.surface.get_or_load_data_url(&format!("sw:{}", w.exe_path), &url) {
                        p.draw_bitmap(&bmp, Rect::new(cx + card_w / 2.0 - 18.0, pad + 18.0, 36.0, 36.0));
                    }
                }
                p.draw_text(
                    &w.app_name,
                    Rect::new(cx + 8.0, pad + 62.0, card_w - 16.0, 18.0),
                    11.5,
                    600,
                    Color::WHITE,
                    Align::Center,
                    false,
                );
                p.draw_text(
                    &format!("{}", i + 1),
                    Rect::new(cx + 8.0, pad + 6.0, 18.0, 16.0),
                    10.0,
                    600,
                    Color::INK3,
                    Align::Left,
                    false,
                );
            }
        }
        let x = (sw - total_w as i32) / 2;
        let y = (sh - total_h as i32) / 2;
        self.surface.end_and_present(hwnd, x, y, 255);
    }
}
