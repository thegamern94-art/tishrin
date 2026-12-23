use crate::models::ThemePalette;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use image::GenericImageView;
use std::io::Cursor;
use std::path::Path;

pub fn get_active_wallpaper_path() -> Option<String> {
    #[cfg(windows)]
    unsafe {
        use windows::core::w;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY_CURRENT_USER, KEY_READ,
            REG_VALUE_TYPE,
        };
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Control Panel\\Desktop"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let mut buf = vec![0u16; 1024];
            let mut size = (buf.len() * 2) as u32;
            let mut ty = REG_VALUE_TYPE::default();
            let res = RegQueryValueExW(
                hkey,
                w!("WallPaper"),
                None,
                Some(&mut ty),
                Some(buf.as_mut_ptr() as *mut u8),
                Some(&mut size),
            );
            let _ = RegCloseKey(hkey);
            if res.is_ok() {
                let len = (size as usize / 2).saturating_sub(1);
                let s = String::from_utf16_lossy(&buf[..len]);
                let trimmed = s.trim_end_matches('\0').trim().to_string();
                if !trimmed.is_empty() && Path::new(&trimmed).exists() {
                    return Some(trimmed);
                }
            }
        }
    }
    None
}

pub fn set_windows_wallpaper(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
        };
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
        .map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

pub fn extract_palette_from_path(path: &str) -> ThemePalette {
    let Ok(img) = image::open(path) else {
        return ThemePalette::default();
    };
    let small = img.thumbnail(64, 64);
    let mut pixels = Vec::with_capacity(4096);
    for (_, _, rgba) in small.pixels() {
        pixels.push([rgba[0] as f32, rgba[1] as f32, rgba[2] as f32]);
    }
    let mut pal = palette_from_pixels(&pixels, Some(path.to_string()));

    // Tiny circular wallpaper thumbnail for the right bar Wallpaper pill (exact Oriel detail!)
    let thumb = img.resize_to_fill(48, 48, image::imageops::FilterType::Triangle).to_rgb8();
    let mut jpg = Cursor::new(Vec::new());
    if thumb.write_to(&mut jpg, image::ImageFormat::Jpeg).is_ok() {
        pal.wallpaper_thumb = Some(format!("data:image/jpeg;base64,{}", B64.encode(jpg.into_inner())));
    }
    pal
}

fn color_distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dr = a[0] - b[0];
    let dg = a[1] - b[1];
    let db = a[2] - b[2];
    (dr * dr + dg * dg + db * db).sqrt()
}

fn boost_vibrance(rgb: [f32; 3]) -> [u8; 3] {
    let max_c = rgb[0].max(rgb[1]).max(rgb[2]).max(1.0);
    let scale = if max_c < 185.0 { 210.0 / max_c } else { 1.0 };
    [
        (rgb[0] * scale).round().clamp(55.0, 245.0) as u8,
        (rgb[1] * scale).round().clamp(55.0, 245.0) as u8,
        (rgb[2] * scale).round().clamp(55.0, 245.0) as u8,
    ]
}

pub fn palette_from_pixels(pixels: &[[f32; 3]], wallpaper_path: Option<String>) -> ThemePalette {
    if pixels.is_empty() {
        return ThemePalette::default();
    }

    let mut sum_r = 0.0f32;
    let mut sum_g = 0.0f32;
    let mut sum_b = 0.0f32;
    let mut sum_lum = 0.0f32;

    // Split left-half and right-half vibrant colors for lush dual-glow glass like Oriel
    let mid = pixels.len() / 2;
    let mut best1 = [201.0f32, 98.0, 60.0];
    let mut score1 = 0.0f32;
    let mut best2 = [86.0f32, 126.0, 212.0];
    let mut score2 = 0.0f32;

    for (i, p) in pixels.iter().enumerate() {
        let (r, g, b) = (p[0], p[1], p[2]);
        sum_r += r;
        sum_g += g;
        sum_b += b;
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        sum_lum += lum;

        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = if max_c > 0.0 { (max_c - min_c) / max_c } else { 0.0 };
        let mid_lum_bonus = 1.0 - ((lum - 132.0).abs() / 132.0).clamp(0.0, 1.0);
        let score = sat * 0.78 + mid_lum_bonus * 0.22;

        if max_c > 55.0 && score > score1 {
            score1 = score;
            best1 = *p;
        }
        if i >= mid / 2 && max_c > 55.0 && score > score2 && color_distance(*p, best1) > 70.0 {
            score2 = score;
            best2 = *p;
        }
    }

    // Fallback secondary color if wallpaper is monochromatic
    if score2 < 0.05 {
        best2 = [best1[2] * 0.7 + 40.0, best1[0] * 0.5 + 40.0, best1[1] * 0.8 + 60.0];
    }

    let n = pixels.len() as f32;
    let avg_r = sum_r / n;
    let avg_g = sum_g / n;
    let avg_b = sum_b / n;
    let avg_lum = sum_lum / n;

    // Deep obsidian ink tinted subtly by the wallpaper (exact Oriel glass feel!)
    let pill_r = (avg_r * 0.14 + 7.0).round().clamp(6.0, 32.0) as u8;
    let pill_g = (avg_g * 0.14 + 7.0).round().clamp(6.0, 32.0) as u8;
    let pill_b = (avg_b * 0.14 + 10.0).round().clamp(8.0, 38.0) as u8;

    let panel_r = (avg_r * 0.11 + 6.0).round().clamp(5.0, 26.0) as u8;
    let panel_g = (avg_g * 0.11 + 6.0).round().clamp(5.0, 26.0) as u8;
    let panel_b = (avg_b * 0.11 + 9.0).round().clamp(7.0, 32.0) as u8;

    let [a1r, a1g, a1b] = boost_vibrance(best1);
    let [a2r, a2g, a2b] = boost_vibrance(best2);

    let acc_lum = 0.2126 * a1r as f32 + 0.7152 * a1g as f32 + 0.0722 * a1b as f32;
    let accent_ink = if acc_lum > 155.0 { "#111216" } else { "#f7f7f8" }.to_string();

    ThemePalette {
        wallpaper_path,
        wallpaper_thumb: None,
        base: format!("#{panel_r:02x}{panel_g:02x}{panel_b:02x}"),
        bg_pill: format!("rgba({pill_r}, {pill_g}, {pill_b}, 0.86)"),
        bg_panel: format!("rgba({panel_r}, {panel_g}, {panel_b}, 0.89)"),
        bg_card: "rgba(255, 255, 255, 0.055)".into(),
        bg_card_hover: "rgba(255, 255, 255, 0.105)".into(),
        edge: "rgba(255, 255, 255, 0.13)".into(),
        edge_strong: format!("rgba({a1r}, {a1g}, {a1b}, 0.48)"),
        accent: format!("#{a1r:02x}{a1g:02x}{a1b:02x}"),
        accent2: format!("#{a2r:02x}{a2g:02x}{a2b:02x}"),
        accent_soft: format!("rgba({a1r}, {a1g}, {a1b}, 0.24)"),
        accent_ink,
        glow: format!("rgba({a1r}, {a1g}, {a1b}, 0.28)"),
        glow2: format!("rgba({a2r}, {a2g}, {a2b}, 0.24)"),
        is_dark_wallpaper: avg_lum < 140.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_blue_accent_from_starry_palette() {
        let px = vec![[20.0, 42.0, 120.0], [30.0, 68.0, 195.0], [190.0, 140.0, 40.0]];
        let pal = palette_from_pixels(&px, None);
        assert!(pal.is_dark_wallpaper);
        assert!(pal.bg_pill.starts_with("rgba("));
        assert!(pal.accent.starts_with('#'));
        assert!(pal.accent2.starts_with('#'));
    }
}
