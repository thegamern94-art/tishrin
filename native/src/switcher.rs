use crate::models::WindowInfo;
use crate::win32;
use crate::gfx::{Align, Color, GfxContext, HitRegion, LayeredSurface, Painter, Rect};
use crate::state::AppState;
use std::sync::Arc;
use windows::Win32::Foundation::HWND;

pub struct SwitcherView {
    pub surface: LayeredSurface,
    pub visible: bool,
    pub windows: Vec<WindowInfo>,
    pub selected: usize,
    pub filter: String,
    pub hits: Vec<HitRegion>,
}

impl SwitcherView {
    pub fn new(gfx: &GfxContext) -> Result<Self, String> {
        Ok(Self {
            surface: LayeredSurface::new(gfx, 900, 260)?,
            visible: false,
            windows: Vec::new(),
            selected: 0,
            filter: String::new(),
            hits: Vec::new(),
        })
    }

    pub fn filtered(&self) -> Vec<WindowInfo> {
        let q = self.filter.trim().to_lowercase();
        if q.is_empty() {
            return self.windows.clone();
        }
        self.windows
            .iter()
            .filter(|w| {
                w.app_name.to_lowercase().contains(&q) || w.title.to_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }

    pub fn open_or_cycle(&mut self, _state: &Arc<AppState>) {
        if !self.visible {
            self.filter.clear();
            self.windows = win32::windows::list_windows(true)
                .into_iter()
                .filter(|w| !w.app_name.to_lowercase().contains("tishrin"))
                .take(9)
                .collect();
            self.selected = if self.windows.len() > 1 { 1 } else { 0 };
            self.visible = !self.windows.is_empty();
        } else {
            let list = self.filtered();
            if !list.is_empty() {
                self.selected = (self.selected + 1) % list.len();
            }
        }
    }

    pub fn close_selected(&mut self) {
        let list = self.filtered();
        if let Some(w) = list.get(self.selected) {
            let hwnd = w.hwnd;
            let _ = win32::windows::close_window(hwnd);
            self.windows.retain(|x| x.hwnd != hwnd);
            let new_len = self.filtered().len();
            if new_len == 0 {
                self.visible = false;
            } else if self.selected >= new_len {
                self.selected = new_len - 1;
            }
        }
    }

    pub fn close_hwnd(&mut self, hwnd: u64) {
        let _ = win32::windows::close_window(hwnd);
        self.windows.retain(|x| x.hwnd != hwnd);
        let new_len = self.filtered().len();
        if new_len == 0 {
            self.visible = false;
        } else if self.selected >= new_len {
            self.selected = new_len - 1;
        }
    }

    pub fn confirm(&mut self) {
        let list = self.filtered();
        if let Some(w) = list.get(self.selected) {
            let _ = win32::windows::activate_window(w.hwnd);
        }
        self.visible = false;
    }

    pub fn on_click(&mut self, x: f32, y: f32) -> bool {
        for h in self.hits.iter().rev() {
            if h.rect.contains(x, y) {
                if let Some(rest) = h.id.strip_prefix("x:") {
                    if let Ok(hwnd) = rest.parse::<u64>() {
                        self.close_hwnd(hwnd);
                        return !self.visible;
                    }
                } else if let Some(rest) = h.id.strip_prefix("sel:") {
                    if let Ok(idx) = rest.parse::<usize>() {
                        self.selected = idx;
                        self.confirm();
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn render(&mut self, hwnd: HWND, gfx: &mut GfxContext, state: &Arc<AppState>, sw: i32, sh: i32) {
        let list = self.filtered();
        let count = list.len().max(1);
        let cols = count.min(5);
        let rows = (count + cols - 1) / cols;
        let card_w = 186.0;
        let card_h = 148.0;
        let gap = 12.0;
        let pad = 18.0;
        let header_h = 46.0;
        let footer_h = 26.0;
        let total_w = (pad * 2.0 + cols as f32 * card_w + (cols - 1) as f32 * gap).min(sw as f32 - 48.0);
        let total_h = (header_h + pad + rows as f32 * card_h + (rows - 1) as f32 * gap + footer_h + 10.0)
            .min(sh as f32 - 80.0);
        let _ = self.surface.resize(total_w as i32, total_h as i32);
        self.hits.clear();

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

            // Live type-to-filter box
            let fb = Rect::new(pad, 14.0, total_w - pad * 2.0, 32.0);
            p.fill_rounded(fb, 12.0, Color::rgba(255, 255, 255, 0.08));
            p.stroke_rounded(fb, 12.0, accent.with_alpha(0.40), 1.0);
            p.icon_search(fb.x + 16.0, fb.y + 16.0, 13.0, Color::INK2);
            let ftxt = if self.filter.is_empty() {
                "Type to find a window…"
            } else {
                &self.filter
            };
            p.draw_text(
                ftxt,
                Rect::new(fb.x + 32.0, fb.y, fb.w - 44.0, fb.h),
                12.0,
                500,
                if self.filter.is_empty() { Color::INK3 } else { Color::WHITE },
                Align::Left,
                false,
            );

            if list.is_empty() {
                p.draw_text(
                    "No matching windows",
                    Rect::new(pad, header_h + 44.0, total_w - pad * 2.0, 28.0),
                    13.0,
                    500,
                    Color::INK3,
                    Align::Center,
                    false,
                );
            } else {
                for (i, w) in list.iter().enumerate() {
                    let col = (i % cols) as f32;
                    let row = (i / cols) as f32;
                    let cx = pad + col * (card_w + gap);
                    let cy = header_h + 10.0 + row * (card_h + gap);
                    let cr = Rect::new(cx, cy, card_w, card_h);
                    let sel = i == self.selected;
                    p.fill_rounded(
                        cr,
                        14.0,
                        if sel { accent.with_alpha(0.20) } else { Color::CARD },
                    );
                    if sel {
                        p.stroke_rounded(cr, 14.0, accent.with_alpha(0.90), 1.8);
                    } else {
                        p.stroke_rounded(cr, 14.0, Color::rgba(255, 255, 255, 0.08), 1.0);
                    }

                    // Live window preview thumbnail!
                    let th_r = Rect::new(cx + 8.0, cy + 30.0, card_w - 16.0, 86.0);
                    if let Some(ref thumb) = w.preview_data_url {
                        if let Some(bmp) = self.surface.get_or_load_data_url(&format!("swt:{}:{}", w.hwnd, thumb.len()), thumb) {
                            p.draw_bitmap_rounded(&bmp, th_r, 8.0);
                        } else {
                            p.fill_rounded(th_r, 8.0, Color::rgba(0, 0, 0, 0.25));
                        }
                    } else {
                        p.fill_rounded(th_r, 8.0, Color::rgba(0, 0, 0, 0.25));
                        if let Some(url) = win32::icons::extract_app_icon_png(&w.exe_path) {
                            if let Some(bmp) = self.surface.get_or_load_data_url(&format!("sw:{}", w.exe_path), &url) {
                                p.draw_bitmap(&bmp, Rect::new(th_r.x + th_r.w / 2.0 - 18.0, th_r.y + th_r.h / 2.0 - 18.0, 36.0, 36.0));
                            }
                        }
                    }

                    // Header row: icon + app name + close X
                    if let Some(url) = win32::icons::extract_app_icon_png(&w.exe_path) {
                        if let Some(bmp) = self.surface.get_or_load_data_url(&format!("sw:{}", w.exe_path), &url) {
                            p.draw_bitmap(&bmp, Rect::new(cx + 9.0, cy + 7.0, 16.0, 16.0));
                        }
                    }
                    p.draw_text(
                        &w.app_name,
                        Rect::new(cx + 30.0, cy + 5.0, card_w - 60.0, 20.0),
                        11.0,
                        600,
                        Color::WHITE,
                        Align::Left,
                        false,
                    );
                    let xr = Rect::new(cx + card_w - 26.0, cy + 5.0, 20.0, 20.0);
                    p.draw_text("×", xr, 13.0, 600, Color::INK3, Align::Center, false);
                    self.hits.push(HitRegion { rect: xr, id: format!("x:{}", w.hwnd), tooltip: Some("Close window".into()) });

                    // Title + index
                    p.draw_text(
                        &w.title,
                        Rect::new(cx + 10.0, cy + 121.0, card_w - 38.0, 18.0),
                        10.5,
                        400,
                        Color::INK2,
                        Align::Left,
                        false,
                    );
                    p.draw_text(
                        &format!("{}", i + 1),
                        Rect::new(cx + card_w - 26.0, cy + 121.0, 18.0, 18.0),
                        10.0,
                        600,
                        if sel { accent } else { Color::INK3 },
                        Align::Right,
                        false,
                    );
                    self.hits.push(HitRegion { rect: cr, id: format!("sel:{i}"), tooltip: None });
                }
            }

            // Shortcut hint footer
            p.draw_text(
                "Tab next  ·  1–9 jump  ·  Del close  ·  Esc cancel",
                Rect::new(pad, total_h - footer_h, total_w - pad * 2.0, footer_h - 4.0),
                10.5,
                500,
                Color::INK3,
                Align::Center,
                false,
            );
        }
        let x = (sw - total_w as i32) / 2;
        let y = (sh - total_h as i32) / 2;
        self.surface.end_and_present(hwnd, x, y, 255);
    }
}
