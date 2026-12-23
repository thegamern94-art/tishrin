use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::collections::HashMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static ICON_CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Option<String>>> {
    ICON_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Resolve common short executable aliases like "wt.exe", "code", "msedge.exe", "notepad.exe"
/// into full filesystem paths so SHGetFileInfoW always finds the real native Windows icon.
pub fn resolve_icon_target(target: &str) -> PathBuf {
    let trimmed = target.trim();
    let direct = Path::new(trimmed);
    if direct.exists() {
        return direct.to_path_buf();
    }

    let low = trimmed.to_lowercase();
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let prog_files = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    let prog_x86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());

    let candidates: Vec<PathBuf> = match low.as_str() {
        "explorer.exe" | "explorer" => vec![PathBuf::from(format!(r"{sys_root}\explorer.exe"))],
        "notepad.exe" | "notepad" => vec![
            PathBuf::from(format!(r"{sys_root}\System32\notepad.exe")),
            PathBuf::from(format!(r"{sys_root}\notepad.exe")),
        ],
        "msedge.exe" | "msedge" | "edge" => vec![
            PathBuf::from(format!(r"{prog_x86}\Microsoft\Edge\Application\msedge.exe")),
            PathBuf::from(format!(r"{prog_files}\Microsoft\Edge\Application\msedge.exe")),
        ],
        "code" | "code.exe" | "vscode" => vec![
            PathBuf::from(format!(r"{local_app}\Programs\Microsoft VS Code\Code.exe")),
            PathBuf::from(format!(r"{prog_files}\Microsoft VS Code\Code.exe")),
        ],
        "wt.exe" | "wt" | "terminal" => vec![
            PathBuf::from(format!(r"{local_app}\Microsoft\WindowsApps\wt.exe")),
            PathBuf::from(format!(r"{sys_root}\System32\cmd.exe")),
        ],
        "spotify.exe" | "spotify" => vec![
            PathBuf::from(format!(r"{local_app}\Microsoft\WindowsApps\Spotify.exe")),
            PathBuf::from(format!(r"{}\Spotify\Spotify.exe", std::env::var("APPDATA").unwrap_or_default())),
        ],
        "discord.exe" | "discord" => vec![
            PathBuf::from(format!(r"{local_app}\Discord\Update.exe")),
        ],
        "chrome.exe" | "chrome" => vec![
            PathBuf::from(format!(r"{prog_files}\Google\Chrome\Application\chrome.exe")),
            PathBuf::from(format!(r"{prog_x86}\Google\Chrome\Application\chrome.exe")),
        ],
        _ => Vec::new(),
    };

    for c in candidates {
        if c.exists() {
            return c;
        }
    }

    // Search PATH
    if let Ok(path_env) = std::env::var("PATH") {
        let with_exe = if low.ends_with(".exe") {
            trimmed.to_string()
        } else {
            format!("{trimmed}.exe")
        };
        for dir in std::env::split_paths(&path_env) {
            let p = dir.join(trimmed);
            if p.exists() {
                return p;
            }
            let pe = dir.join(&with_exe);
            if pe.exists() {
                return pe;
            }
        }
    }

    PathBuf::from(trimmed)
}

#[cfg(windows)]
pub fn extract_app_icon_png(target: &str) -> Option<String> {
    let key = target.trim().to_lowercase();
    if let Ok(map) = cache().lock() {
        if let Some(hit) = map.get(&key) {
            return hit.clone();
        }
    }

    // Special case: Windows Terminal (wt.exe) is an AppX alias with no classic Win32 icon resource
    let icon_url = if key == "wt.exe" || key == "wt" || key == "terminal" {
        extract_windows_terminal_icon().or_else(|| {
            let resolved = resolve_icon_target("powershell.exe");
            extract_win32_icon(&resolved)
        })
    } else {
        let resolved = resolve_icon_target(target);
        extract_win32_icon(&resolved).or_else(|| find_start_menu_shortcut_icon(&key))
    };

    if let Ok(mut map) = cache().lock() {
        map.insert(key, icon_url.clone());
    }
    icon_url
}

#[cfg(windows)]
fn extract_windows_terminal_icon() -> Option<String> {
    use std::os::windows::process::CommandExt;
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "(Get-AppxPackage Microsoft.WindowsTerminal -ErrorAction SilentlyContinue).InstallLocation",
        ])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    let loc = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if loc.is_empty() {
        return None;
    }
    let candidates = [
        format!(r"{loc}\Images\Square44x44Logo.targetsize-48.png"),
        format!(r"{loc}\Images\Square44x44Logo.targetsize-48_altform-unplated.png"),
        format!(r"{loc}\Images\Square44x44Logo.png"),
        format!(r"{loc}\Images\StoreLogo.png"),
    ];
    for c in candidates {
        if Path::new(&c).exists() {
            if let Ok(bytes) = std::fs::read(&c) {
                return Some(format!("data:image/png;base64,{}", B64.encode(bytes)));
            }
        }
    }
    None
}

#[cfg(windows)]
fn find_start_menu_shortcut_icon(key: &str) -> Option<String> {
    let needle = key.trim_end_matches(".exe").trim();
    if needle.len() < 2 {
        return None;
    }
    let mut roots = Vec::new();
    if let Ok(ad) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(ad).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    if let Ok(pd) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(pd).join(r"Microsoft\Windows\Start Menu\Programs"));
    }
    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(root).max_depth(4).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
                let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
                if stem == needle || stem.contains(needle) {
                    if let Some(ic) = extract_win32_icon(p) {
                        return Some(ic);
                    }
                }
            }
        }
    }
    None
}

#[cfg(not(windows))]
pub fn extract_app_icon_png(_target: &str) -> Option<String> {
    None
}

#[cfg(windows)]
fn extract_win32_icon(path: &Path) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO};

    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let mut shfi = SHFILEINFOW::default();
        let res = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut shfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if res == 0 || shfi.hIcon.is_invalid() {
            return None;
        }
        let hicon = shfi.hIcon;

        let mut ii = ICONINFO::default();
        if GetIconInfo(hicon, &mut ii).is_err() {
            let _ = DestroyIcon(hicon);
            return None;
        }

        let mut bm = BITMAP::default();
        let got = GetObjectW(
            ii.hbmColor,
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut _ as *mut _),
        );
        let result = if got > 0 && bm.bmWidth > 0 && bm.bmHeight > 0 {
            let w = bm.bmWidth;
            let h = bm.bmHeight;
            let mut bmi = BITMAPINFO {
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
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            let dc = GetDC(None);
            let lines = GetDIBits(
                dc,
                ii.hbmColor,
                0,
                h as u32,
                Some(pixels.as_mut_ptr() as *mut _),
                &mut bmi,
                DIB_RGB_COLORS,
            );
            ReleaseDC(None, dc);

            if lines > 0 {
                let has_alpha = pixels.chunks_exact(4).any(|p| p[3] != 0);
                // If icon lacks embedded alpha channel, read monochrome mask bitmap
                if !has_alpha && !ii.hbmMask.is_invalid() {
                    let mut mask_pixels = vec![0u8; (w * h * 4) as usize];
                    let dc2 = GetDC(None);
                    let _ = GetDIBits(
                        dc2,
                        ii.hbmMask,
                        0,
                        h as u32,
                        Some(mask_pixels.as_mut_ptr() as *mut _),
                        &mut bmi,
                        DIB_RGB_COLORS,
                    );
                    ReleaseDC(None, dc2);
                    for i in 0..(w * h) as usize {
                        let mask_r = mask_pixels[i * 4];
                        pixels[i * 4 + 3] = if mask_r > 128 { 0 } else { 255 };
                    }
                }
                // BGRA -> RGBA
                for px in pixels.chunks_exact_mut(4) {
                    px.swap(0, 2);
                }
                if let Some(img) = image::RgbaImage::from_raw(w as u32, h as u32, pixels) {
                    let mut png = Cursor::new(Vec::new());
                    if img.write_to(&mut png, image::ImageFormat::Png).is_ok() {
                        Some(format!("data:image/png;base64,{}", B64.encode(png.into_inner())))
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        if !ii.hbmColor.is_invalid() {
            let _ = DeleteObject(ii.hbmColor);
        }
        if !ii.hbmMask.is_invalid() {
            let _ = DeleteObject(ii.hbmMask);
        }
        let _ = DestroyIcon(hicon);
        result
    }
}
