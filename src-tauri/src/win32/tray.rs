use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn launch_target(target: &str) -> Result<(), String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("Empty target".into());
    }
    #[cfg(windows)]
    {
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("ms-")
        {
            Command::new("cmd")
                .args(["/C", "start", "", trimmed])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .map_err(|e| e.to_string())?;
            return Ok(());
        }
        // Try launching directly, fallback to cmd start for .lnk / PATH aliases
        if Command::new(trimmed).spawn().is_ok() {
            return Ok(());
        }
        Command::new("cmd")
            .args(["/C", "start", "", trimmed])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Err("Unsupported OS".into())
    }
}

pub fn power_action(action: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        match action {
            "lock" => {
                Command::new("rundll32.exe")
                    .args(["user32.dll,LockWorkStation"])
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "sleep" => {
                Command::new("rundll32.exe")
                    .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "restart" => {
                Command::new("shutdown")
                    .args(["/r", "/t", "0"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "shutdown" => {
                Command::new("shutdown")
                    .args(["/s", "/t", "0"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "snip" => {
                launch_target("ms-screenclip:")?;
            }
            "osk" => {
                #[cfg(windows)]
                {
                    let tabtip = r"C:\Program Files\Common Files\microsoft shared\ink\TabTip.exe";
                    if std::path::Path::new(tabtip).exists() {
                        // Spawn toggle off the UI thread so the 120 FPS bar never stalls waiting for TabTip COM startup.
                        std::thread::spawn(move || {
                            use windows::core::{GUID, HRESULT};
                            use windows::Win32::Foundation::HWND;
                            use windows::Win32::System::Com::{
                                CoCreateInstance, CoInitializeEx, CLSCTX_LOCAL_SERVER,
                                COINIT_APARTMENTTHREADED,
                            };
                            use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;

                            #[repr(C)]
                            struct ITipInvocationVtbl {
                                _iu: [usize; 3],
                                toggle: unsafe extern "system" fn(*mut std::ffi::c_void, HWND) -> HRESULT,
                            }
                            #[repr(C)]
                            struct RawTip {
                                vtbl: *const ITipInvocationVtbl,
                            }

                            const CLSID_UIHOST: GUID =
                                GUID::from_u128(0x4ce576fa_83dc_4f88_951c_9d0782b4e376);
                            const IID_TIP_INVOCATION: GUID =
                                GUID::from_u128(0x37c994e7_432b_4834_a2f7_dce1f13b834b);

                            unsafe {
                                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                                let mut invoked = false;
                                // First attempt works instantly when TabTip.exe is already registered.
                                for attempt in 0..14 {
                                    if let Ok(obj) = CoCreateInstance::<_, windows::core::IUnknown>(
                                        &CLSID_UIHOST,
                                        None,
                                        CLSCTX_LOCAL_SERVER,
                                    ) {
                                        let mut raw_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
                                        if windows::core::Interface::query(
                                            &obj,
                                            &IID_TIP_INVOCATION,
                                            &mut raw_ptr,
                                        )
                                        .is_ok()
                                            && !raw_ptr.is_null()
                                        {
                                            let tip = raw_ptr as *mut RawTip;
                                            let hr = ((*(*tip).vtbl).toggle)(raw_ptr, GetDesktopWindow());
                                            let rel: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32 =
                                                std::mem::transmute((*(*tip).vtbl)._iu[2]);
                                            rel(raw_ptr);
                                            if hr.is_ok() {
                                                invoked = true;
                                                break;
                                            }
                                        }
                                    }
                                    if attempt == 0 {
                                        let _ = Command::new(tabtip).spawn();
                                    }
                                    std::thread::sleep(std::time::Duration::from_millis(85));
                                }
                                // Final fallback: run TabTip.exe directly (never falls back to legacy osk.exe when TabTip exists).
                                if !invoked {
                                    let _ = Command::new(tabtip).spawn();
                                }
                            }
                        });
                    } else {
                        launch_target("osk.exe")?;
                    }
                }
            }
            "desktop" => {
                Command::new("powershell")
                    .args(["-NoProfile", "-Command", "(New-Object -ComObject Shell.Application).ToggleDesktop()"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            "audio_output" => {
                launch_target("ms-settings:sound")?;
            }
            "wifi_settings" => {
                launch_target("ms-settings:network-wifi")?;
            }
            "bt_settings" => {
                launch_target("ms-settings:bluetooth")?;
            }
            "night_light" => {
                launch_target("ms-settings:nightlight")?;
            }
            "display_settings" => {
                launch_target("ms-settings:display")?;
            }
            "recycle_bin" => {
                Command::new("explorer.exe")
                    .args(["shell:RecycleBinFolder"])
                    .spawn()
                    .map_err(|e| e.to_string())?;
            }
            _ => return Err(format!("Unknown action: {action}")),
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = action;
        Ok(())
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::core::w;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER,
            KEY_SET_VALUE, REG_SZ,
        };
        unsafe {
            let mut hkey = Default::default();
            let status = RegOpenKeyExW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
                Some(0),
                KEY_SET_VALUE,
                &mut hkey,
            );
            if status.is_err() {
                return Err("Could not open Run registry key".into());
            }
            if enabled {
                if let Ok(exe) = std::env::current_exe() {
                    let val = format!("\"{}\"", exe.to_string_lossy());
                    let wide: Vec<u16> = val.encode_utf16().chain(std::iter::once(0)).collect();
                    let bytes: &[u8] = std::slice::from_raw_parts(
                        wide.as_ptr() as *const u8,
                        wide.len() * 2,
                    );
                    let _ = RegSetValueExW(hkey, w!("Tishrin"), Some(0), REG_SZ, Some(bytes));
                }
            } else {
                let _ = RegDeleteValueW(hkey, w!("Tishrin"));
            }
            let _ = RegCloseKey(hkey);
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        Ok(())
    }
}
