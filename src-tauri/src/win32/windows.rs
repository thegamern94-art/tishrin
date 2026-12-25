use crate::models::WindowInfo;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::io::Cursor;

#[cfg(windows)]
use windows_core::BOOL;
#[cfg(windows)]
use windows::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
        Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
            GetDIBits, GetMonitorInfoW, MonitorFromWindow, ReleaseDC, SelectObject, BITMAPINFO,
            BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST,
            SRCCOPY,
        },
    },
    System::Threading::{
        GetCurrentProcessId, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect,
        GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow,
        IsWindowVisible, IsZoomed, PostMessageW, SetForegroundWindow, ShowWindow, GWL_EXSTYLE,
        GWL_STYLE, PW_RENDERFULLCONTENT, SW_MINIMIZE, SW_RESTORE, WM_CLOSE, WS_CAPTION,
        WS_EX_TOOLWINDOW,
    },
};

#[cfg(windows)]
extern "system" {
    fn PrintWindow(hwnd: HWND, hdc_blt: windows::Win32::Graphics::Gdi::HDC, n_flags: u32) -> windows_core::BOOL;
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
        let mem_dc = CreateCompatibleDC(Some(screen_dc));
        let bmp = CreateCompatibleBitmap(screen_dc, w, h);
        let old = SelectObject(mem_dc, bmp.into());

        let printed = PrintWindow(hwnd, mem_dc, PW_RENDERFULLCONTENT).as_bool();
        if !printed {
            let win_dc = GetDC(Some(hwnd));
            let _ = BitBlt(mem_dc, 0, 0, w, h, Some(win_dc), 0, 0, SRCCOPY);
            ReleaseDC(Some(hwnd), win_dc);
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
        let _ = DeleteObject(bmp.into());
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
        PostMessageW(Some(hwnd), WM_CLOSE, windows::Win32::Foundation::WPARAM(0), LPARAM(0)).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
        Ok(())
    }
}

pub fn minimize_window(hwnd_raw: u64) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut _);
        if !IsWindow(Some(hwnd)).as_bool() {
            return Err("Invalid window handle".into());
        }
        let _ = ShowWindow(hwnd, SW_MINIMIZE);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = hwnd_raw;
        Ok(())
    }
}

/// True when the foreground window is a real fullscreen app: it covers its whole
/// monitor, belongs to another process, is not a shell/desktop window, is not
/// merely maximized, and has no visible caption/frame.
pub fn foreground_is_fullscreen() -> bool {
    #[cfg(windows)]
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_invalid() {
            return false;
        }
        if !IsWindowVisible(fg).as_bool() || IsIconic(fg).as_bool() {
            return false;
        }
        let mut pid = 0u32;
        let _ = GetWindowThreadProcessId(fg, Some(&mut pid));
        if pid == 0 || pid == GetCurrentProcessId() {
            return false;
        }
        let mut class_buf = [0u16; 64];
        let n = GetClassNameW(fg, &mut class_buf);
        let class = String::from_utf16_lossy(&class_buf[..n.max(0) as usize]).to_lowercase();
        if matches!(
            class.as_str(),
            "shell_traywnd"
                | "shell_secondarytraywnd"
                | "progman"
                | "workerw"
                | "notifyiconoverflowwindow"
                | "toplevelwindowforoverflowxamlisland"
        ) {
            return false;
        }
        let mut wr = RECT::default();
        if GetWindowRect(fg, &mut wr).is_err() {
            return false;
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
        let mr = mi.rcMonitor;
        let covers_monitor = wr.left <= mr.left + 2
            && wr.top <= mr.top + 2
            && wr.right >= mr.right - 2
            && wr.bottom >= mr.bottom - 2;
        if !covers_monitor {
            return false;
        }
        // A maximized normal window can also cover the monitor on some setups;
        // a true fullscreen app is not "zoomed" and has no caption/frame.
        if IsZoomed(fg).as_bool() {
            return false;
        }
        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        (style & WS_CAPTION.0) == 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Snaps the most recently active non-Tishrin window to a layout zone inside the current WorkArea.
pub fn snap_last_window(zone: &str) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, SystemParametersInfoW, HWND_TOP, SPI_GETWORKAREA, SW_MAXIMIZE,
            SW_RESTORE, SWP_SHOWWINDOW,
        };
        let wins = list_windows(false);
        let target_info = wins
            .into_iter()
            .find(|w| !w.title.to_lowercase().starts_with("tishrin"))
            .ok_or_else(|| "No window to snap".to_string())?;
        let hwnd = HWND(target_info.hwnd as *mut _);

        let mut wa = RECT::default();
        let _ = SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut wa as *mut _ as *mut _),
            windows::Win32::UI::WindowsAndMessaging::SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
        let wx = wa.left;
        let wy = wa.top;
        let ww = (wa.right - wa.left).max(640);
        let wh = (wa.bottom - wa.top).max(480);

        if zone == "maximize" {
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            let _ = SetForegroundWindow(hwnd);
            return Ok(());
        }

        let _ = ShowWindow(hwnd, SW_RESTORE);
        let (x, y, w, h) = match zone {
            "left" => (wx, wy, ww / 2, wh),
            "right" => (wx + ww / 2, wy, ww / 2, wh),
            "top" => (wx, wy, ww, wh / 2),
            "bottom" => (wx, wy + wh / 2, ww, wh / 2),
            "left-third" => (wx, wy, ww / 3, wh),
            "right-twothirds" => (wx + ww / 3, wy, (ww * 2) / 3, wh),
            "center" => (wx + ww / 8, wy + wh / 12, (ww * 3) / 4, (wh * 5) / 6),
            _ => return Err(format!("Unknown layout zone: {zone}")),
        };
        let _ = SetWindowPos(hwnd, Some(HWND_TOP), x, y, w, h, SWP_SHOWWINDOW);
        let _ = SetForegroundWindow(hwnd);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = zone;
        Ok(())
    }
}
