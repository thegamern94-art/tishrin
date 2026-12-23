use crate::models::ThemePalette;
use image::GenericImageView;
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
    palette_from_pixels(&pixels, Some(path.to_string()))
}

pub fn palette_from_pixels(pixels: &[[f32; 3]], wallpaper_path: Option<String>) -> ThemePalette {
    if pixels.is_empty() {
        return ThemePalette::default();
    }

    // Average color for dark translucent glass tint
    let mut sum_r = 0.0f32;
    let mut sum_g = 0.0f32;
    let mut sum_b = 0.0f32;
    let mut sum_lum = 0.0f32;

    // Pick highest-scoring vibrant pixel centroid for accent
    let mut best_sat_r = 201.0f32;
    let mut best_sat_g = 98.0f32;
    let mut best_sat_b = 60.0f32;
    let mut best_score = 0.0f32;

    for p in pixels {
        let (r, g, b) = (p[0], p[1], p[2]);
        sum_r += r;
        sum_g += g;
        sum_b += b;
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        sum_lum += lum;

        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = if max_c > 0.0 { (max_c - min_c) / max_c } else { 0.0 };
        let mid_lum_bonus = 1.0 - ((lum - 135.0).abs() / 135.0).clamp(0.0, 1.0);
        let score = sat * 0.75 + mid_lum_bonus * 0.25;
        if max_c > 60.0 && score > best_score {
            best_score = score;
            best_sat_r = r;
            best_sat_g = g;
            best_sat_b = b;
        }
    }

    let n = pixels.len() as f32;
    let avg_r = sum_r / n;
    let avg_g = sum_g / n;
    let avg_b = sum_b / n;
    let avg_lum = sum_lum / n;

    // Deepen base tint while preserving hue identity (like Oriel under Starry Night / Sunflowers)
    let pill_r = (avg_r * 0.22 + 10.0).round().clamp(8.0, 52.0) as u8;
    let pill_g = (avg_g * 0.22 + 10.0).round().clamp(8.0, 52.0) as u8;
    let pill_b = (avg_b * 0.22 + 10.0).round().clamp(8.0, 58.0) as u8;

    let panel_r = (avg_r * 0.17 + 8.0).round().clamp(7.0, 44.0) as u8;
    let panel_g = (avg_g * 0.17 + 8.0).round().clamp(7.0, 44.0) as u8;
    let panel_b = (avg_b * 0.17 + 8.0).round().clamp(7.0, 50.0) as u8;

    // Keep accent bright enough for dark glass readability
    let acc_scale = {
        let max_a = best_sat_r.max(best_sat_g).max(best_sat_b).max(1.0);
        if max_a < 180.0 {
            205.0 / max_a
        } else {
            1.0
        }
    };
    let acc_r = (best_sat_r * acc_scale).round().clamp(60.0, 245.0) as u8;
    let acc_g = (best_sat_g * acc_scale).round().clamp(60.0, 245.0) as u8;
    let acc_b = (best_sat_b * acc_scale).round().clamp(60.0, 245.0) as u8;

    let acc_lum = 0.2126 * acc_r as f32 + 0.7152 * acc_g as f32 + 0.0722 * acc_b as f32;
    let accent_ink = if acc_lum > 155.0 { "#141414" } else { "#f7f7f8" }.to_string();

    ThemePalette {
        wallpaper_path,
        base: format!("#{:02x}{:02x}{:02x}", panel_r, panel_g, panel_b),
        bg_pill: format!("rgba({pill_r}, {pill_g}, {pill_b}, 0.78)"),
        bg_panel: format!("rgba({panel_r}, {panel_g}, {panel_b}, 0.86)"),
        bg_card: "rgba(255, 255, 255, 0.07)".into(),
        bg_card_hover: "rgba(255, 255, 255, 0.12)".into(),
        edge: "rgba(255, 255, 255, 0.12)".into(),
        edge_strong: format!("rgba({acc_r}, {acc_g}, {acc_b}, 0.42)"),
        accent: format!("#{:02x}{:02x}{:02x}", acc_r, acc_g, acc_b),
        accent_soft: format!("rgba({acc_r}, {acc_g}, {acc_b}, 0.22)"),
        accent_ink,
        glow: format!("rgba({acc_r}, {acc_g}, {acc_b}, 0.20)"),
        is_dark_wallpaper: avg_lum < 140.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_blue_accent_from_starry_palette() {
        let px = vec![[20.0, 42.0, 120.0], [30.0, 68.0, 195.0], [18.0, 32.0, 90.0]];
        let pal = palette_from_pixels(&px, None);
        assert!(pal.is_dark_wallpaper);
        assert!(pal.bg_pill.starts_with("rgba("));
        assert!(pal.accent.starts_with('#'));
    }
}
