use crate::models::WindowInfo;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::io::Cursor;

#[cfg(windows)]
use windows::Win32::{
    Foundation::{BOOL, HWND, LPARAM, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
            GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS, SRCCOPY,
        },
    },
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowLongW, GetWindowRect, GetWindowTextLengthW,
        GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW,
        SetForegroundWindow, ShowWindow, GWL_EXSTYLE, PW_RENDERFULLCONTENT, SW_RESTORE,
        WM_CLOSE, WS_EX_TOOLWINDOW,
    },
};

#[cfg(windows)]
extern "system" {
    fn PrintWindow(hwnd: HWND, hdc_blt: windows::Win32::Graphics::Gdi::HDC, n_flags: u32) -> BOOL;
}

#[cfg(windows)]
struct EnumCtx {
    fg: HWND,
    windows: Vec<WindowInfo>,
    include_previews: bool,
}

#[cfg(windows)]
fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let written = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..written as usize])
    }
}

#[cfg(windows)]
fn get_process_exe(hwnd: HWND) -> (String, String) {
    unsafe {
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return (String::new(), "App".into());
        }
        let handle = match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(h) => h,
            Err(_) => return (String::new(), "App".into()),
        };
        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(handle);
        if !ok {
            return (String::new(), "App".into());
        }
        let exe = String::from_utf16_lossy(&buf[..size as usize]);
        let app = std::path::Path::new(&exe)
            .file_stem()
            .map(|s| pretty_app_name(&s.to_string_lossy()))
            .unwrap_or_else(|| "App".into());
        (exe, app)
    }
}

fn pretty_app_name(stem: &str) -> String {
    match stem.to_lowercase().as_str() {
        "code" => "Visual Studio Code".into(),
        "msedge" => "Microsoft Edge".into(),
        "windowsterminal" => "Terminal".into(),
        "explorer" => "File Explorer".into(),
        "chrome" => "Google Chrome".into(),
        "firefox" => "Firefox".into(),
        "spotify" => "Spotify".into(),
        "discord" => "Discord".into(),
        "notepad" => "Notepad".into(),
        "pwsh" | "powershell" => "PowerShell".into(),
        _ => {
            let mut chars = stem.chars();
            match chars.next() {
                None => "App".into(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        }
    }
}

#[cfg(windows)]
fn is_cloaked(hwnd: HWND) -> bool {
    unsafe {
        let mut cloaked: u32 = 0;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut _ as *mut _,
            std::mem::size_of::<u32>() as u32,
        );
        cloaked != 0
    }
}

#[cfg(windows)]
fn capture_thumbnail(hwnd: HWND, max_w: u32, max_h: u32) -> Option<String> {
    unsafe {
        if IsIconic(hwnd).as_bool() {
            return None;
        }
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        let w = (rect.right - rect.left).max(0);
        let h = (rect.bottom - rect.top).max(0);
        if w < 32 || h < 32 || w > 8000 || h > 8000 {
            return None;
        }

        let screen_dc = GetDC(None);
        let mem_dc = CreateCompatibleDC(screen_dc);
        let bmp = CreateCompatibleBitmap(screen_dc, w, h);
        let old = SelectObject(mem_dc, bmp);

        let printed = PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT).as_bool();
        if !printed {
            let win_dc = GetDC(hwnd);
            let _ = BitBlt(mem_dc, 0, 0, w, h, win_dc, 0, 0, SRCCOPY);
            ReleaseDC(hwnd, win_dc);
        }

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
        let lines = GetDIBits(
            mem_dc,
            bmp,
            0,
            h as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(mem_dc, old);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem_dc);
        ReleaseDC(None, screen_dc);

        if lines == 0 {
            return None;
        }

        // BGRA -> RGBA
        for px in pixels.chunks_exact_mut(4) {
            px.swap(0, 2);
            px[3] = 255;
        }

        let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels)?;
        let resized = image::DynamicImage::ImageRgba8(img).thumbnail(max_w, max_h);
        let rgb = resized.to_rgb8();
        let mut jpg = Cursor::new(Vec::new());
        rgb.write_to(&mut jpg, image::ImageFormat::Jpeg).ok()?;
        Some(format!("data:image/jpeg;base64,{}", B64.encode(jpg.into_inner())))
    }
}

#[cfg(windows)]
unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let ctx = &mut *(lparam.0 as *mut EnumCtx);
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if (ex_style & WS_EX_TOOLWINDOW.0) != 0 {
        return BOOL(1);
    }
    if is_cloaked(hwnd) {
        return BOOL(1);
    }
    let title = get_window_title(hwnd);
    if title.trim().is_empty() {
        return BOOL(1);
    }
    let low_title = title.to_lowercase();
    if low_title.starts_with("tishrin ") || low_title == "program manager" || low_title == "windows input experience" {
        return BOOL(1);
    }
    let (exe_path, app_name) = get_process_exe(hwnd);
    let minimized = IsIconic(hwnd).as_bool();
    let preview_data_url = if ctx.include_previews && !minimized {
        capture_thumbnail(hwnd, 420, 260)
    } else {
        None
    };

    ctx.windows.push(WindowInfo {
        hwnd: hwnd.0 as u64,
        title,
        app_name,
        exe_path,
        minimized,
        active: hwnd == ctx.fg,
        icon_data_url: None,
        preview_data_url,
    });
    BOOL(1)
}

pub fn list_windows(include_previews: bool) -> Vec<WindowInfo> {
    #[cfg(windows)]
    unsafe {
        let mut ctx = EnumCtx {
            fg: GetForegroundWindow(),
            windows: Vec::new(),
            include_previews,
        };
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut _ as isize));
        ctx.windows
    }
    #[cfg(not(windows))]
    {
        let _ = include_previews;
        Vec::new()
    }
}

pub fn activate_window(hwnd_raw: u64) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
        Ok(())
    }
}

pub fn close_window(hwnd_raw: u64) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        PostMessageW(hwnd, WM_CLOSE, None, None).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
        Ok(())
    }
}
