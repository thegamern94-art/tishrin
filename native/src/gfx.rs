use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::collections::HashMap;
use std::f32::consts::PI;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED,
    D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED, D2D1_FIGURE_END_OPEN,
    D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_POINT_2F, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1Factory, ID2D1LinearGradientBrush,
    ID2D1RadialGradientBrush, ID2D1SolidColorBrush, ID2D1StrokeStyle, D2D1_ARC_SEGMENT,
    D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_BITMAP_PROPERTIES, D2D1_CAP_STYLE_ROUND, D2D1_ELLIPSE, D2D1_EXTEND_MODE_CLAMP,
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2, D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES,
    D2D1_LINE_JOIN_ROUND, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES, D2D1_RENDER_TARGET_PROPERTIES,
    D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT,
    D2D1_STROKE_STYLE_PROPERTIES, D2D1_SWEEP_DIRECTION_CLOCKWISE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat, IDWriteTextLayout,
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING,
    DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC,
};
use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};
use windows::Win32::Graphics::Gdi::{AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION};

#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a,
        }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, 1.0)
    }

    pub fn from_hex(s: &str, alpha: f32) -> Self {
        let h = s.trim().trim_start_matches('#');
        if h.len() >= 6 {
            let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(201);
            let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(98);
            let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(60);
            Self::rgba(r, g, b, alpha)
        } else {
            Self::rgba(201, 98, 60, alpha)
        }
    }

    pub fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn to_d2d(self) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            r: self.r,
            g: self.g,
            b: self.b,
            a: self.a,
        }
    }

    pub const WHITE: Self = Self::rgb(245, 245, 247);
    pub const INK2: Self = Self::rgba(243, 243, 244, 0.70);
    pub const INK3: Self = Self::rgba(243, 243, 244, 0.44);
    pub const CARD: Self = Self::rgba(255, 255, 255, 0.06);
    pub const CARD_HOVER: Self = Self::rgba(255, 255, 255, 0.11);
    pub const EMERALD: Self = Self::rgb(52, 211, 153);
    pub const AMBER: Self = Self::rgb(245, 158, 11);
    pub const ROSE: Self = Self::rgb(251, 113, 133);
    pub const BLUE: Self = Self::rgb(36, 136, 255);
    pub const SKY: Self = Self::rgb(126, 194, 255);
    pub const INDIGO: Self = Self::rgb(99, 102, 241);
    pub const GOLD: Self = Self::rgb(224, 184, 108);
    pub const ORANGE: Self = Self::rgb(224, 122, 71);
    pub const CYAN: Self = Self::rgb(56, 189, 248);
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
    pub fn to_d2d(&self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.w,
            bottom: self.y + self.h,
        }
    }
}

pub struct HitRegion {
    pub rect: Rect,
    pub id: String,
    #[allow(dead_code)]
    pub tooltip: Option<String>,
}

pub struct GfxContext {
    pub d2d: ID2D1Factory,
    pub dwrite: IDWriteFactory,
    pub round_stroke: ID2D1StrokeStyle,
    font_cache: HashMap<(u32, u32, bool), IDWriteTextFormat>,
}

impl GfxContext {
    pub fn new() -> Result<Self, String> {
        unsafe {
            let d2d: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)
                    .map_err(|e| format!("D2D1CreateFactory: {e}"))?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)
                .map_err(|e| format!("DWriteCreateFactory: {e}"))?;
            let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
                startCap: D2D1_CAP_STYLE_ROUND,
                endCap: D2D1_CAP_STYLE_ROUND,
                dashCap: D2D1_CAP_STYLE_ROUND,
                lineJoin: D2D1_LINE_JOIN_ROUND,
                ..Default::default()
            };
            let round_stroke = d2d
                .CreateStrokeStyle(&stroke_props, None)
                .map_err(|e| format!("CreateStrokeStyle: {e}"))?;
            Ok(Self {
                d2d,
                dwrite,
                round_stroke,
                font_cache: HashMap::new(),
            })
        }
    }

    pub fn text_format(&mut self, size: f32, weight: u32, wrap: bool) -> IDWriteTextFormat {
        let key = ((size * 10.0).round() as u32, weight, wrap);
        if let Some(f) = self.font_cache.get(&key) {
            return f.clone();
        }
        let w = match weight {
            700.. => DWRITE_FONT_WEIGHT_BOLD,
            600..=699 => DWRITE_FONT_WEIGHT_SEMI_BOLD,
            500..=599 => DWRITE_FONT_WEIGHT_MEDIUM,
            _ => DWRITE_FONT_WEIGHT_NORMAL,
        };
        let family: Vec<u16> = "Segoe UI\0".encode_utf16().collect();
        let locale: Vec<u16> = "en-US\0".encode_utf16().collect();
        unsafe {
            let fmt = self
                .dwrite
                .CreateTextFormat(
                    PCWSTR(family.as_ptr()),
                    None,
                    w,
                    DWRITE_FONT_STYLE_NORMAL,
                    DWRITE_FONT_STRETCH_NORMAL,
                    size,
                    PCWSTR(locale.as_ptr()),
                )
                .expect("CreateTextFormat");
            let _ = fmt.SetWordWrapping(if wrap {
                DWRITE_WORD_WRAPPING_WRAP
            } else {
                DWRITE_WORD_WRAPPING_NO_WRAP
            });
            if !wrap {
                let trimming = DWRITE_TRIMMING {
                    granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                    delimiter: 0,
                    delimiterCount: 0,
                };
                if let Ok(ellipsis) = self.dwrite.CreateEllipsisTrimmingSign(&fmt) {
                    let _ = fmt.SetTrimming(&trimming, Some(&ellipsis));
                }
            }
            self.font_cache.insert(key, fmt.clone());
            fmt
        }
    }

    pub fn measure_text(&mut self, text: &str, size: f32, weight: u32) -> f32 {
        let fmt = self.text_format(size, weight, false);
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            if let Ok(layout) = self.dwrite.CreateTextLayout(&wide, &fmt, 2000.0, 100.0) {
                let mut m = Default::default();
                if layout.GetMetrics(&mut m).is_ok() {
                    return m.widthIncludingTrailingWhitespace;
                }
            }
        }
        text.len() as f32 * size * 0.56
    }
}

pub struct LayeredSurface {
    pub rt: ID2D1DCRenderTarget,
    hdc: HDC,
    hbmp: HBITMAP,
    pub width: i32,
    pub height: i32,
    bitmaps: HashMap<String, ID2D1Bitmap>,
}

impl LayeredSurface {
    pub fn new(gfx: &GfxContext, width: i32, height: i32) -> Result<Self, String> {
        unsafe {
            let props = D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                usage: D2D1_RENDER_TARGET_USAGE_NONE,
                ..Default::default()
            };
            let rt = gfx
                .d2d
                .CreateDCRenderTarget(&props)
                .map_err(|e| format!("CreateDCRenderTarget: {e}"))?;
            let screen_dc = GetDC(None);
            let hdc = CreateCompatibleDC(screen_dc);
            let _ = ReleaseDC(None, screen_dc);
            let hbmp = create_dib(hdc, width.max(1), height.max(1))?;
            SelectObject(hdc, hbmp);
            Ok(Self {
                rt,
                hdc,
                hbmp,
                width: width.max(1),
                height: height.max(1),
                bitmaps: HashMap::new(),
            })
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) -> Result<(), String> {
        let w = width.max(1);
        let h = height.max(1);
        if self.width == w && self.height == h {
            return Ok(());
        }
        unsafe {
            let new_bmp = create_dib(self.hdc, w, h)?;
            let old = SelectObject(self.hdc, new_bmp);
            let _ = DeleteObject(old);
            self.hbmp = new_bmp;
            self.width = w;
            self.height = h;
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub fn clear_bitmap_cache(&mut self) {
        self.bitmaps.clear();
    }

    pub fn get_or_load_data_url(&mut self, key: &str, data_url: &str) -> Option<ID2D1Bitmap> {
        if let Some(b) = self.bitmaps.get(key) {
            return Some(b.clone());
        }
        let b64_part = data_url.split(',').nth(1)?;
        let bytes = B64.decode(b64_part).ok()?;
        let bmp = self.create_bitmap_from_image_bytes(&bytes)?;
        if self.bitmaps.len() > 96 {
            self.bitmaps.clear();
        }
        self.bitmaps.insert(key.to_string(), bmp.clone());
        Some(bmp)
    }

    pub fn get_or_load_bytes(&mut self, key: &str, bytes: &[u8]) -> Option<ID2D1Bitmap> {
        if let Some(b) = self.bitmaps.get(key) {
            return Some(b.clone());
        }
        let bmp = self.create_bitmap_from_image_bytes(bytes)?;
        self.bitmaps.insert(key.to_string(), bmp.clone());
        Some(bmp)
    }

    fn create_bitmap_from_image_bytes(&self, bytes: &[u8]) -> Option<ID2D1Bitmap> {
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let (w, h) = img.dimensions();
        if w == 0 || h == 0 {
            return None;
        }
        // Convert RGBA straight -> BGRA premultiplied for Direct2D
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for (i, px) in img.pixels().enumerate() {
            let a = px[3] as f32 / 255.0;
            bgra[i * 4] = (px[2] as f32 * a).round() as u8;
            bgra[i * 4 + 1] = (px[1] as f32 * a).round() as u8;
            bgra[i * 4 + 2] = (px[0] as f32 * a).round() as u8;
            bgra[i * 4 + 3] = px[3];
        }
        let props = D2D1_BITMAP_PROPERTIES {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
        };
        unsafe {
            self.rt
                .CreateBitmap(
                    D2D_SIZE_U { width: w, height: h },
                    Some(bgra.as_ptr() as *const _),
                    w * 4,
                    &props,
                )
                .ok()
        }
    }

    pub fn begin(&self) {
        let rc = RECT {
            left: 0,
            top: 0,
            right: self.width,
            bottom: self.height,
        };
        unsafe {
            let _ = self.rt.BindDC(self.hdc, &rc);
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }));
        }
    }

    pub fn present_only(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        x: i32,
        y: i32,
        alpha: u8,
    ) {
        unsafe {
            let dst = POINT { x, y };
            let src = POINT { x: 0, y: 0 };
            let sz = SIZE {
                cx: self.width,
                cy: self.height,
            };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: alpha,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let _ = UpdateLayeredWindow(
                hwnd,
                None,
                Some(&dst),
                Some(&sz),
                self.hdc,
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    }

    pub fn end_and_present(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        x: i32,
        y: i32,
        alpha: u8,
    ) {
        unsafe {
            let _ = self.rt.EndDraw(None, None);
        }
        self.present_only(hwnd, x, y, alpha);
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.hbmp);
            let _ = DeleteDC(self.hdc);
        }
    }
}

unsafe fn create_dib(hdc: HDC, w: i32, h: i32) -> Result<HBITMAP, String> {
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
    CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0)
        .map_err(|e| format!("CreateDIBSection: {e}"))
}

// High-level drawing helpers
#[derive(Clone)]
pub struct Backdrop {
    pub bmp: ID2D1Bitmap,
    pub origin_x: f32,
    pub origin_y: f32,
    pub screen_w: f32,
    pub screen_h: f32,
    pub bmp_w: f32,
    pub bmp_h: f32,
}

pub struct Painter<'a> {
    pub rt: &'a ID2D1DCRenderTarget,
    pub gfx: &'a mut GfxContext,
    pub backdrop: Option<Backdrop>,
}

impl<'a> Painter<'a> {
    pub fn brush(&self, c: Color) -> ID2D1SolidColorBrush {
        unsafe {
            self.rt
                .CreateSolidColorBrush(&c.to_d2d(), None)
                .expect("CreateSolidColorBrush")
        }
    }

    pub fn fill_rounded(&self, r: Rect, rad: f32, c: Color) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r.to_d2d(),
            radiusX: rad,
            radiusY: rad,
        };
        let b = self.brush(c);
        unsafe { self.rt.FillRoundedRectangle(&rr, &b) };
    }

    pub fn stroke_rounded(&self, r: Rect, rad: f32, c: Color, width: f32) {
        let rr = D2D1_ROUNDED_RECT {
            rect: r.to_d2d(),
            radiusX: rad,
            radiusY: rad,
        };
        let b = self.brush(c);
        unsafe { self.rt.DrawRoundedRectangle(&rr, &b, width, None) };
    }

    pub fn glass_pill(&self, r: Rect, base: Color, glow1: Color, glow2: Color, hovered: bool) {
        self.glass_pill_lit(r, base, glow1, glow2, if hovered { 1.0 } else { 0.0 }, None);
    }

    fn draw_backdrop_slice(&self, r: Rect, rad: f32) {
        let Some(ref bd) = self.backdrop else {
            return;
        };
        let sw = bd.screen_w.max(1.0);
        let sh = bd.screen_h.max(1.0);
        let sx = ((bd.origin_x + r.x) / sw * bd.bmp_w).clamp(0.0, bd.bmp_w - 1.0);
        let sy = ((bd.origin_y + r.y) / sh * bd.bmp_h).clamp(0.0, bd.bmp_h - 1.0);
        let sx2 = ((bd.origin_x + r.x + r.w) / sw * bd.bmp_w).clamp(sx + 1.0, bd.bmp_w);
        let sy2 = ((bd.origin_y + r.y + r.h) / sh * bd.bmp_h).clamp(sy + 1.0, bd.bmp_h);
        self.draw_bitmap_rounded_src(&bd.bmp, Rect::new(sx, sy, sx2 - sx, sy2 - sy), r, rad);
    }

    /// Apple Liquid Glass capsule with real frosted wallpaper refraction behind it,
    /// vivid dual-hue internal glow, top specular sheen, bottom bounce, Fresnel dual rim,
    /// and cursor-reactive spotlight.
    pub fn glass_pill_lit(
        &self,
        r: Rect,
        base: Color,
        glow1: Color,
        glow2: Color,
        hover_mix: f32,
        cursor_x: Option<f32>,
    ) {
        let rad = r.h / 2.0;
        let hm = hover_mix.clamp(0.0, 1.0);
        // Real Gaussian-blurred desktop wallpaper slice aligned to this pill's screen coordinates
        self.draw_backdrop_slice(r, rad);
        // Translucent frosted obsidian glass tint (rich contrast, zero sharp text bleed-through)
        self.fill_rounded(r, rad, base.with_alpha(0.68 + hm * 0.06));
        // Vivid dual-hue ambient glows
        self.draw_radial_glow(
            r,
            rad,
            r.x + r.w * 0.16,
            r.y + r.h * 0.55,
            r.w * 0.62,
            r.h * 1.65,
            glow1.with_alpha(0.28 + hm * 0.12),
        );
        self.draw_radial_glow(
            r,
            rad,
            r.x + r.w * 0.85,
            r.y + r.h * 0.45,
            r.w * 0.58,
            r.h * 1.55,
            glow2.with_alpha(0.24 + hm * 0.10),
        );
        // Top liquid specular highlight sheen
        self.draw_linear_sheen(
            r,
            rad,
            r.y,
            r.y + r.h * 0.52,
            Color::rgba(255, 255, 255, 0.18 + hm * 0.08),
            Color::rgba(255, 255, 255, 0.0),
        );
        // Bottom curved internal bounce glow
        self.draw_linear_sheen(
            r,
            rad,
            r.y + r.h * 0.72,
            r.y + r.h,
            Color::rgba(255, 255, 255, 0.0),
            Color::rgba(255, 255, 255, 0.08 + hm * 0.05),
        );
        // Cursor-reactive liquid spotlight gliding under the mouse
        if let Some(cx) = cursor_x {
            if cx >= r.x - 24.0 && cx <= r.x + r.w + 24.0 {
                self.draw_radial_glow(
                    r,
                    rad,
                    cx,
                    r.y + r.h * 0.35,
                    (r.h * 1.6).max(46.0),
                    r.h * 1.3,
                    Color::rgba(255, 255, 255, 0.24 * (0.4 + hm * 0.6)),
                );
            }
        }
        // Crisp Fresnel dual rim
        self.stroke_rounded(
            Rect::new(r.x + 0.5, r.y + 0.5, r.w - 1.0, r.h - 1.0),
            (rad - 0.5).max(1.0),
            Color::rgba(255, 255, 255, 0.22 + hm * 0.20),
            1.0,
        );
        self.stroke_rounded(
            Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3.0, r.h - 3.0),
            (rad - 1.5).max(1.0),
            Color::rgba(255, 255, 255, 0.07 + hm * 0.06),
            0.75,
        );
    }

    pub fn glass_panel(&self, r: Rect, rad: f32, base: Color, glow1: Color, glow2: Color) {
        // Real Gaussian-blurred desktop wallpaper slice aligned to this panel's screen coordinates
        self.draw_backdrop_slice(r, rad);
        // Rich obsidian frosted tint prevents sharp text from windows behind bleeding through
        self.fill_rounded(r, rad, base.with_alpha(0.76));
        self.draw_radial_glow(r, rad, r.x + r.w * 0.14, r.y + r.h * 0.18, r.w * 0.92, r.h * 0.58, glow1.with_alpha(0.32));
        self.draw_radial_glow(r, rad, r.x + r.w * 0.88, r.y + r.h * 0.82, r.w * 0.92, r.h * 0.62, glow2.with_alpha(0.24));
        // Top specular glass highlight fading into translucent obsidian
        self.draw_linear_sheen(
            r,
            rad,
            r.y,
            r.y + r.h * 0.22,
            Color::rgba(255, 255, 255, 0.12),
            Color::rgba(255, 255, 255, 0.0),
        );
        // Subtle inner bottom rim bounce
        self.draw_linear_sheen(
            r,
            rad,
            r.y + r.h * 0.84,
            r.y + r.h,
            Color::rgba(255, 255, 255, 0.0),
            glow1.with_alpha(0.10),
        );
        // Crisp Fresnel glass border
        self.stroke_rounded(
            Rect::new(r.x + 0.5, r.y + 0.5, r.w - 1.0, r.h - 1.0),
            rad - 0.5,
            Color::rgba(255, 255, 255, 0.22),
            1.0,
        );
        self.stroke_rounded(
            Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3.0, r.h - 3.0),
            rad - 1.5,
            Color::rgba(255, 255, 255, 0.07),
            0.75,
        );
    }

    fn draw_linear_sheen(&self, r: Rect, rad: f32, y0: f32, y1: f32, top_c: Color, bot_c: Color) {
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP { position: 0.0, color: top_c.to_d2d() },
                D2D1_GRADIENT_STOP { position: 1.0, color: bot_c.to_d2d() },
            ];
            let Ok(coll) = self
                .rt
                .CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            else {
                return;
            };
            let props = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES {
                startPoint: D2D_POINT_2F { x: r.x, y: y0 },
                endPoint: D2D_POINT_2F { x: r.x, y: y1.max(y0 + 1.0) },
            };
            let Ok(brush): Result<ID2D1LinearGradientBrush, _> =
                self.rt.CreateLinearGradientBrush(&props, None, &coll)
            else {
                return;
            };
            let rr = D2D1_ROUNDED_RECT {
                rect: r.to_d2d(),
                radiusX: rad,
                radiusY: rad,
            };
            self.rt.FillRoundedRectangle(&rr, &brush);
        }
    }

    fn draw_radial_glow(
        &self,
        r: Rect,
        rad: f32,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        color: Color,
    ) {
        unsafe {
            let stops = [
                D2D1_GRADIENT_STOP {
                    position: 0.0,
                    color: color.to_d2d(),
                },
                D2D1_GRADIENT_STOP {
                    position: 1.0,
                    color: color.with_alpha(0.0).to_d2d(),
                },
            ];
            let Ok(coll) = self
                .rt
                .CreateGradientStopCollection(&stops, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP)
            else {
                return;
            };
            let props = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES {
                center: D2D_POINT_2F { x: cx, y: cy },
                gradientOriginOffset: D2D_POINT_2F { x: 0.0, y: 0.0 },
                radiusX: rx.max(1.0),
                radiusY: ry.max(1.0),
            };
            let Ok(brush): Result<ID2D1RadialGradientBrush, _> =
                self.rt.CreateRadialGradientBrush(&props, None, &coll)
            else {
                return;
            };
            let rr = D2D1_ROUNDED_RECT {
                rect: r.to_d2d(),
                radiusX: rad,
                radiusY: rad,
            };
            self.rt.FillRoundedRectangle(&rr, &brush);
        }
    }

    pub fn fill_circle(&self, cx: f32, cy: f32, r: f32, c: Color) {
        let el = D2D1_ELLIPSE {
            point: D2D_POINT_2F { x: cx, y: cy },
            radiusX: r,
            radiusY: r,
        };
        let b = self.brush(c);
        unsafe { self.rt.FillEllipse(&el, &b) };
    }

    pub fn stroke_circle(&self, cx: f32, cy: f32, r: f32, c: Color, width: f32) {
        let el = D2D1_ELLIPSE {
            point: D2D_POINT_2F { x: cx, y: cy },
            radiusX: r,
            radiusY: r,
        };
        let b = self.brush(c);
        unsafe { self.rt.DrawEllipse(&el, &b, width, None) };
    }

    pub fn arc_ring(&self, cx: f32, cy: f32, r: f32, pct: f32, stroke: f32, track: Color, fill: Color) {
        self.stroke_circle(cx, cy, r, track, stroke);
        let p = pct.clamp(0.0, 100.0);
        if p <= 0.5 {
            return;
        }
        if p >= 99.6 {
            self.stroke_circle(cx, cy, r, fill, stroke);
            return;
        }
        let start = -PI / 2.0;
        let sweep = (p / 100.0) * 2.0 * PI;
        let end = start + sweep;
        let p0 = D2D_POINT_2F {
            x: cx + r * start.cos(),
            y: cy + r * start.sin(),
        };
        let p1 = D2D_POINT_2F {
            x: cx + r * end.cos(),
            y: cy + r * end.sin(),
        };
        unsafe {
            let Ok(geom) = self.gfx.d2d.CreatePathGeometry() else {
                return;
            };
            let Ok(sink) = geom.Open() else {
                return;
            };
            sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
            sink.AddArc(&D2D1_ARC_SEGMENT {
                point: p1,
                size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                    width: r,
                    height: r,
                },
                rotationAngle: 0.0,
                sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                arcSize: if sweep > PI {
                    D2D1_ARC_SIZE_LARGE
                } else {
                    D2D1_ARC_SIZE_SMALL
                },
            });
            sink.EndFigure(D2D1_FIGURE_END_OPEN);
            let _ = sink.Close();
            let b = self.brush(fill);
            self.rt.DrawGeometry(&geom, &b, stroke, &self.gfx.round_stroke);
        }
    }

    pub fn line(&self, x0: f32, y0: f32, x1: f32, y1: f32, c: Color, width: f32) {
        let b = self.brush(c);
        unsafe {
            self.rt.DrawLine(
                D2D_POINT_2F { x: x0, y: y0 },
                D2D_POINT_2F { x: x1, y: y1 },
                &b,
                width,
                &self.gfx.round_stroke,
            );
        }
    }

    pub fn area_chart(&self, r: Rect, data: &[f32], max_val: f32, line_c: Color, fill_c: Color, stroke: f32) {
        let pts: Vec<f32> = if data.len() >= 2 {
            data.to_vec()
        } else {
            vec![0.0, *data.first().unwrap_or(&0.0)]
        };
        let mv = max_val.max(1.0);
        let coords: Vec<D2D_POINT_2F> = pts
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let x = r.x + (i as f32 / (pts.len() - 1).max(1) as f32) * r.w;
                let y = r.y + r.h - (v.clamp(0.0, mv) / mv) * (r.h - 4.0) - 2.0;
                D2D_POINT_2F { x, y }
            })
            .collect();
        unsafe {
            if fill_c.a > 0.001 {
                if let Ok(geom) = self.gfx.d2d.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(
                            D2D_POINT_2F { x: r.x, y: r.y + r.h },
                            D2D1_FIGURE_BEGIN_FILLED,
                        );
                        for pt in &coords {
                            sink.AddLine(*pt);
                        }
                        sink.AddLine(D2D_POINT_2F {
                            x: r.x + r.w,
                            y: r.y + r.h,
                        });
                        sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                        let _ = sink.Close();
                        let fb = self.brush(fill_c);
                        self.rt.FillGeometry(&geom, &fb, None);
                    }
                }
            }
            if let Ok(geom) = self.gfx.d2d.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    sink.BeginFigure(coords[0], D2D1_FIGURE_BEGIN_HOLLOW);
                    for pt in &coords[1..] {
                        sink.AddLine(*pt);
                    }
                    sink.EndFigure(D2D1_FIGURE_END_OPEN);
                    let _ = sink.Close();
                    let lb = self.brush(line_c);
                    self.rt.DrawGeometry(&geom, &lb, stroke, &self.gfx.round_stroke);
                }
            }
        }
    }

    pub fn push_clip(&self, r: Rect) {
        unsafe {
            self.rt.PushAxisAlignedClip(
                &r.to_d2d(),
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
    }

    pub fn pop_clip(&self) {
        unsafe {
            self.rt.PopAxisAlignedClip();
        }
    }

    pub fn draw_text_unclipped(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        h: f32,
        size: f32,
        weight: u32,
        c: Color,
    ) {
        let fmt = self.gfx.text_format(size, weight, false);
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout): Result<IDWriteTextLayout, _> =
                self.gfx.dwrite.CreateTextLayout(&wide, &fmt, 4096.0, h.max(1.0))
            else {
                return;
            };
            let _ = layout.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_LEADING);
            let _ = layout.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let b = self.brush(c);
            self.rt.DrawTextLayout(
                D2D_POINT_2F { x, y },
                &layout,
                &b,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_NONE,
            );
        }
    }

    pub fn draw_text(
        &mut self,
        text: &str,
        r: Rect,
        size: f32,
        weight: u32,
        c: Color,
        align: Align,
        wrap: bool,
    ) {
        let fmt = self.gfx.text_format(size, weight, wrap);
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let Ok(layout): Result<IDWriteTextLayout, _> =
                self.gfx.dwrite.CreateTextLayout(&wide, &fmt, r.w.max(1.0), r.h.max(1.0))
            else {
                return;
            };
            let _ = layout.SetTextAlignment(match align {
                Align::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                Align::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                Align::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            });
            let _ = layout.SetParagraphAlignment(if wrap {
                DWRITE_PARAGRAPH_ALIGNMENT_NEAR
            } else {
                DWRITE_PARAGRAPH_ALIGNMENT_CENTER
            });
            let b = self.brush(c);
            self.rt.DrawTextLayout(
                D2D_POINT_2F { x: r.x, y: r.y },
                &layout,
                &b,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }

    pub fn draw_bitmap(&self, bmp: &ID2D1Bitmap, r: Rect) {
        unsafe {
            self.rt.DrawBitmap(
                bmp,
                Some(&r.to_d2d()),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                None,
            );
        }
    }

    pub fn draw_bitmap_rounded_src(&self, bmp: &ID2D1Bitmap, src: Rect, dst: Rect, rad: f32) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: dst.to_d2d(),
                radiusX: rad,
                radiusY: rad,
            };
            let src_d2d = src.to_d2d();
            if let Ok(geom) = self.gfx.d2d.CreateRoundedRectangleGeometry(&rr) {
                if let Ok(layer) = self.rt.CreateLayer(None) {
                    let mask: windows::Win32::Graphics::Direct2D::ID2D1Geometry =
                        windows::core::Interface::cast(&geom).unwrap();
                    let params = windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS {
                        contentBounds: dst.to_d2d(),
                        geometricMask: std::mem::ManuallyDrop::new(Some(mask)),
                        maskAntialiasMode: windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                        opacity: 1.0,
                        opacityBrush: std::mem::ManuallyDrop::new(None),
                        layerOptions: windows::Win32::Graphics::Direct2D::D2D1_LAYER_OPTIONS_NONE,
                    };
                    self.rt.PushLayer(&params, &layer);
                    self.rt.DrawBitmap(
                        bmp,
                        Some(&dst.to_d2d()),
                        1.0,
                        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                        Some(&src_d2d),
                    );
                    self.rt.PopLayer();
                    std::mem::ManuallyDrop::into_inner(params.geometricMask);
                    return;
                }
            }
            self.rt.DrawBitmap(
                bmp,
                Some(&dst.to_d2d()),
                1.0,
                D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                Some(&src_d2d),
            );
        }
    }

    pub fn draw_bitmap_rounded(&self, bmp: &ID2D1Bitmap, r: Rect, rad: f32) {
        unsafe {
            let rr = D2D1_ROUNDED_RECT {
                rect: r.to_d2d(),
                radiusX: rad,
                radiusY: rad,
            };
            if let Ok(geom) = self.gfx.d2d.CreateRoundedRectangleGeometry(&rr) {
                if let Ok(layer) = self.rt.CreateLayer(None) {
                    let mask: windows::Win32::Graphics::Direct2D::ID2D1Geometry =
                        windows::core::Interface::cast(&geom).unwrap();
                    let params = windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS {
                        contentBounds: r.to_d2d(),
                        geometricMask: std::mem::ManuallyDrop::new(Some(mask)),
                        maskAntialiasMode: windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                        maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                        opacity: 1.0,
                        opacityBrush: std::mem::ManuallyDrop::new(None),
                        layerOptions: windows::Win32::Graphics::Direct2D::D2D1_LAYER_OPTIONS_NONE,
                    };
                    self.rt.PushLayer(&params, &layer);
                    self.draw_bitmap(bmp, r);
                    self.rt.PopLayer();
                    std::mem::ManuallyDrop::into_inner(params.geometricMask);
                    return;
                }
            }
            self.draw_bitmap(bmp, r);
        }
    }

    // --- Crisp built-in vector icons (zero font dependency!) ---

    pub fn icon_windows_logo(&self, cx: f32, cy: f32, size: f32) {
        let gap = size * 0.1;
        let sq = (size - gap) / 2.0;
        let x0 = cx - size / 2.0;
        let y0 = cy - size / 2.0;
        let c1 = Color::rgb(64, 180, 255);
        let c2 = Color::rgb(30, 144, 255);
        let c3 = Color::rgb(12, 118, 224);
        let c4 = Color::rgb(0, 102, 204);
        self.fill_rounded(Rect::new(x0, y0, sq, sq), 1.5, c1);
        self.fill_rounded(Rect::new(x0 + sq + gap, y0, sq, sq), 1.5, c2);
        self.fill_rounded(Rect::new(x0, y0 + sq + gap, sq, sq), 1.5, c3);
        self.fill_rounded(Rect::new(x0 + sq + gap, y0 + sq + gap, sq, sq), 1.5, c4);
    }

    pub fn icon_sliders(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let h = s * 0.5;
        let y_top = cy - s * 0.30;
        let y_bot = cy + s * 0.30;
        for (y, kx) in [(y_top, cx + s * 0.16), (cy, cx - s * 0.18), (y_bot, cx + s * 0.08)] {
            self.line(cx - h, y, cx + h, y, c, 1.4);
            self.fill_circle(kx, y, 2.0, c);
        }
    }

    pub fn icon_cpu(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let b = s * 0.58;
        self.stroke_rounded(Rect::new(cx - b / 2.0, cy - b / 2.0, b, b), 2.0, c, 1.3);
        self.fill_rounded(Rect::new(cx - b * 0.22, cy - b * 0.22, b * 0.44, b * 0.44), 1.0, c);
        for d in [-b * 0.2, b * 0.2] {
            self.line(cx + d, cy - s * 0.48, cx + d, cy - b / 2.0, c, 1.2);
            self.line(cx + d, cy + b / 2.0, cx + d, cy + s * 0.48, c, 1.2);
            self.line(cx - s * 0.48, cy + d, cx - b / 2.0, cy + d, c, 1.2);
            self.line(cx + b / 2.0, cy + d, cx + s * 0.48, cy + d, c, 1.2);
        }
    }

    pub fn icon_ram(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let w = s * 0.92;
        let h = s * 0.56;
        self.stroke_rounded(Rect::new(cx - w / 2.0, cy - h / 2.0, w, h), 1.8, c, 1.3);
        for i in [-0.26, 0.0, 0.26] {
            self.fill_rounded(Rect::new(cx + w * i - 1.2, cy - h * 0.22, 2.4, h * 0.44), 0.6, c);
            self.line(cx + w * i, cy + h / 2.0, cx + w * i, cy + h / 2.0 + 2.0, c, 1.2);
        }
    }

    pub fn icon_disk(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let w = s * 0.88;
        let h = s * 0.62;
        self.stroke_rounded(Rect::new(cx - w / 2.0, cy - h / 2.0, w, h), 2.0, c, 1.3);
        self.line(cx - w / 2.0, cy + 0.5, cx + w / 2.0, cy + 0.5, c, 1.2);
        self.fill_circle(cx + w * 0.26, cy + h * 0.22, 1.2, c);
    }

    pub fn icon_net(&self, cx: f32, cy: f32, s: f32, c: Color) {
        for (dx, dy) in [(-s * 0.20, -s * 0.05), (s * 0.20, s * 0.05)] {
            self.line(cx + dx, cy - s * 0.34, cx + dx, cy + s * 0.34, c, 1.35);
            if dy < 0.0 {
                self.line(cx + dx - 2.3, cy - s * 0.16, cx + dx, cy - s * 0.36, c, 1.3);
                self.line(cx + dx + 2.3, cy - s * 0.16, cx + dx, cy - s * 0.36, c, 1.3);
            } else {
                self.line(cx + dx - 2.3, cy + s * 0.16, cx + dx, cy + s * 0.36, c, 1.3);
                self.line(cx + dx + 2.3, cy + s * 0.16, cx + dx, cy + s * 0.36, c, 1.3);
            }
        }
    }

    pub fn icon_desktop(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let w = s * 0.86;
        let h = s * 0.62;
        self.stroke_rounded(Rect::new(cx - w / 2.0, cy - h / 2.0 - 1.0, w, h), 1.6, c, 1.3);
        self.line(cx - w * 0.26, cy + h / 2.0 + 1.8, cx + w * 0.26, cy + h / 2.0 + 1.8, c, 1.3);
    }

    pub fn icon_keyboard(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let w = s * 0.94;
        let h = s * 0.62;
        self.stroke_rounded(Rect::new(cx - w / 2.0, cy - h / 2.0, w, h), 2.0, c, 1.3);
        for row_y in [cy - h * 0.16, cy + h * 0.04] {
            for col in [-0.30, -0.10, 0.10, 0.30] {
                self.fill_circle(cx + w * col, row_y, 0.9, c);
            }
        }
        self.line(cx - w * 0.22, cy + h * 0.20, cx + w * 0.22, cy + h * 0.20, c, 1.2);
    }

    pub fn icon_pause(&self, cx: f32, cy: f32, s: f32, c: Color) {
        self.fill_rounded(Rect::new(cx - s * 0.28, cy - s * 0.34, s * 0.2, s * 0.68), 0.8, c);
        self.fill_rounded(Rect::new(cx + s * 0.08, cy - s * 0.34, s * 0.2, s * 0.68), 0.8, c);
    }

    pub fn icon_play(&self, cx: f32, cy: f32, s: f32, c: Color) {
        unsafe {
            if let Ok(geom) = self.gfx.d2d.CreatePathGeometry() {
                if let Ok(sink) = geom.Open() {
                    let x0 = cx - s * 0.24;
                    let x1 = cx + s * 0.34;
                    let h = s * 0.36;
                    sink.BeginFigure(D2D_POINT_2F { x: x0, y: cy - h }, D2D1_FIGURE_BEGIN_FILLED);
                    sink.AddLine(D2D_POINT_2F { x: x1, y: cy });
                    sink.AddLine(D2D_POINT_2F { x: x0, y: cy + h });
                    sink.EndFigure(D2D1_FIGURE_END_CLOSED);
                    let _ = sink.Close();
                    let b = self.brush(c);
                    self.rt.FillGeometry(&geom, &b, None);
                }
            }
        }
    }

    pub fn icon_close(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let r = s * 0.3;
        self.line(cx - r, cy - r, cx + r, cy + r, c, 1.5);
        self.line(cx + r, cy - r, cx - r, cy + r, c, 1.5);
    }

    pub fn icon_eq(&self, x: f32, cy: f32, t: f32, c: Color) {
        for i in 0..3 {
            let phase = (t * 4.5 + i as f32 * 1.3).sin().abs();
            let h = 4.0 + phase * 8.0;
            self.fill_rounded(Rect::new(x + i as f32 * 4.0, cy - h / 2.0, 2.4, h), 1.2, c);
        }
    }

    pub fn icon_search(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let r = s * 0.28;
        self.stroke_circle(cx - r * 0.25, cy - r * 0.25, r, c, 1.5);
        self.line(cx + r * 0.45, cy + r * 0.45, cx + s * 0.42, cy + s * 0.42, c, 1.5);
    }

    pub fn icon_wifi(&self, cx: f32, cy: f32, s: f32, c: Color) {
        self.fill_circle(cx, cy + s * 0.28, 1.5, c);
        for rad in [s * 0.22, s * 0.42] {
            let p0 = D2D_POINT_2F {
                x: cx - rad * 0.72,
                y: cy + s * 0.28 - rad * 0.7,
            };
            let p1 = D2D_POINT_2F {
                x: cx + rad * 0.72,
                y: cy + s * 0.28 - rad * 0.7,
            };
            unsafe {
                if let Ok(geom) = self.gfx.d2d.CreatePathGeometry() {
                    if let Ok(sink) = geom.Open() {
                        sink.BeginFigure(p0, D2D1_FIGURE_BEGIN_HOLLOW);
                        sink.AddArc(&D2D1_ARC_SEGMENT {
                            point: p1,
                            size: windows::Win32::Graphics::Direct2D::Common::D2D_SIZE_F {
                                width: rad,
                                height: rad,
                            },
                            rotationAngle: 0.0,
                            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                            arcSize: D2D1_ARC_SIZE_SMALL,
                        });
                        sink.EndFigure(D2D1_FIGURE_END_OPEN);
                        let _ = sink.Close();
                        let b = self.brush(c);
                        self.rt.DrawGeometry(&geom, &b, 1.5, &self.gfx.round_stroke);
                    }
                }
            }
        }
    }

    pub fn icon_bt(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let h = s * 0.40;
        let w = s * 0.22;
        self.line(cx, cy - h, cx, cy + h, c, 1.4);
        self.line(cx, cy - h, cx + w, cy - h * 0.4, c, 1.4);
        self.line(cx + w, cy - h * 0.4, cx - w, cy + h * 0.4, c, 1.4);
        self.line(cx, cy + h, cx + w, cy + h * 0.4, c, 1.4);
        self.line(cx + w, cy + h * 0.4, cx - w, cy - h * 0.4, c, 1.4);
    }

    pub fn icon_chevron_right(&self, cx: f32, cy: f32, s: f32, c: Color) {
        let r = s * 0.24;
        self.line(cx - r * 0.5, cy - r, cx + r * 0.6, cy, c, 1.4);
        self.line(cx + r * 0.6, cy, cx - r * 0.5, cy + r, c, 1.4);
    }

    pub fn icon_gear(&self, cx: f32, cy: f32, s: f32, c: Color) {
        self.stroke_circle(cx, cy, s * 0.24, c, 1.5);
        self.stroke_circle(cx, cy, s * 0.10, c, 1.2);
        for i in 0..8 {
            let a = (i as f32) * PI / 4.0;
            self.line(
                cx + a.cos() * s * 0.26,
                cy + a.sin() * s * 0.26,
                cx + a.cos() * s * 0.40,
                cy + a.sin() * s * 0.40,
                c,
                1.5,
            );
        }
    }
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Center,
    Right,
}
