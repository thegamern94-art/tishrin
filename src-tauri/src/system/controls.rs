use crate::models::{AudioOutputDevice, KeyboardLayoutInfo, SystemControlsState};
use crate::system::telemetry::read_battery;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

static DND_STATE: AtomicBool = AtomicBool::new(false);
static KEEP_AWAKE_STATE: AtomicBool = AtomicBool::new(false);
static MIC_MUTED_STATE: AtomicBool = AtomicBool::new(false);
static BRIGHTNESS_SUPPORTED: OnceLock<bool> = OnceLock::new();

pub fn is_brightness_supported() -> bool {
    *BRIGHTNESS_SUPPORTED.get_or_init(|| query_wmi_brightness().is_some())
}

pub fn get_volume_and_mute() -> (u8, bool) {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
            MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let enumerator: Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL);
        if let Ok(en) = enumerator {
            if let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                if let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                    let level = ep.GetMasterVolumeLevelScalar().unwrap_or(0.5);
                    let muted = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                    return ((level * 100.0).round().clamp(0.0, 100.0) as u8, muted);
                }
            }
        }
    }
    (50, false)
}

pub fn set_volume(percent: u8) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
            MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .map_err(|e| e.to_string())?;
        let dev = en
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|e| e.to_string())?;
        let ep: IAudioEndpointVolume = dev
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| e.to_string())?;
        let scalar = (percent.min(100) as f32) / 100.0;
        ep.SetMasterVolumeLevelScalar(scalar, std::ptr::null())
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = percent;
    }
    Ok(())
}

pub fn set_mute(muted: bool) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
            MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .map_err(|e| e.to_string())?;
        let dev = en
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .map_err(|e| e.to_string())?;
        let ep: IAudioEndpointVolume = dev
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| e.to_string())?;
        ep.SetMute(muted, std::ptr::null())
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = muted;
    }
    Ok(())
}

pub fn toggle_mic_mute() -> Result<bool, String> {
    let next = !MIC_MUTED_STATE.load(Ordering::SeqCst);
    MIC_MUTED_STATE.store(next, Ordering::SeqCst);
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Media::Audio::{
            eCapture, eCommunications, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
            MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(en) = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL) {
            if let Ok(dev) = en.GetDefaultAudioEndpoint(eCapture, eCommunications) {
                if let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                    let _ = ep.SetMute(next, std::ptr::null());
                }
            }
        }
    }
    Ok(next)
}

fn query_wmi_brightness() -> Option<u8> {
    #[cfg(windows)]
    {
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness -ErrorAction SilentlyContinue).CurrentBrightness",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .ok()?;
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        s.lines().next()?.trim().parse::<u8>().ok().map(|v| v.min(100))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

pub fn get_brightness() -> Option<u8> {
    if !is_brightness_supported() {
        return None;
    }
    query_wmi_brightness()
}

pub fn set_brightness(percent: u8) -> Result<(), String> {
    #[cfg(windows)]
    {
        let p = percent.min(100);
        let script = format!(
            "Invoke-CimMethod -InputObject (Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods) -MethodName WmiSetBrightness -Arguments @{{Timeout=1;Brightness={p}}} | Out-Null"
        );
        Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = percent;
    }
    Ok(())
}

pub fn get_dark_mode() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows::core::w;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY_CURRENT_USER, KEY_READ, REG_VALUE_TYPE,
        };
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let mut val: u32 = 0;
            let mut size = std::mem::size_of::<u32>() as u32;
            let mut ty = REG_VALUE_TYPE::default();
            let res = RegQueryValueExW(
                hkey,
                w!("AppsUseLightTheme"),
                None,
                Some(&mut ty),
                Some(&mut val as *mut _ as *mut u8),
                Some(&mut size),
            );
            let _ = RegCloseKey(hkey);
            if res.is_ok() {
                return val == 0;
            }
        }
    }
    true
}

pub fn set_dark_mode(dark: bool) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::core::w;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_DWORD,
        };
        let mut hkey = Default::default();
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            Some(0),
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|_| "Could not open Personalize registry key".to_string())?;
        let val: u32 = if dark { 0 } else { 1 };
        let bytes = val.to_le_bytes();
        let _ = RegSetValueExW(hkey, w!("AppsUseLightTheme"), Some(0), REG_DWORD, Some(&bytes));
        let _ = RegSetValueExW(hkey, w!("SystemUsesLightTheme"), Some(0), REG_DWORD, Some(&bytes));
        let _ = RegCloseKey(hkey);
    }
    #[cfg(not(windows))]
    {
        let _ = dark;
    }
    Ok(())
}

pub fn set_keep_awake(enabled: bool) {
    KEEP_AWAKE_STATE.store(enabled, Ordering::SeqCst);
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Power::{
            SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
        };
        if enabled {
            SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
        } else {
            SetThreadExecutionState(ES_CONTINUOUS);
        }
    }
}

pub fn set_dnd(enabled: bool) {
    DND_STATE.store(enabled, Ordering::SeqCst);
}

#[cfg(windows)]
fn get_radio_states() -> (Option<bool>, Option<bool>) {
    use windows::Devices::Radios::{Radio, RadioKind, RadioState};
    let mut wifi = None;
    let mut bt = None;
    if let Ok(op) = Radio::GetRadiosAsync() {
        if let Ok(list) = op.join() {
            if let Ok(len) = list.Size() {
                for i in 0..len {
                    if let Ok(radio) = list.GetAt(i) {
                        let kind = radio.Kind().ok();
                        let state = radio.State().ok().map(|s| s == RadioState::On);
                        match kind {
                            Some(RadioKind::WiFi) => wifi = state,
                            Some(RadioKind::Bluetooth) => bt = state,
                            _ => {}
                        }
                    }
                }
            }
        }
    }
    (wifi, bt)
}

#[cfg(not(windows))]
fn get_radio_states() -> (Option<bool>, Option<bool>) {
    (None, None)
}

pub fn toggle_radio(kind_name: &str) -> Result<bool, String> {
    #[cfg(windows)]
    {
        use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
        let target_kind = match kind_name {
            "wifi" => RadioKind::WiFi,
            "bluetooth" => RadioKind::Bluetooth,
            other => return Err(format!("Unknown radio kind: {other}")),
        };
        if let Ok(req) = Radio::RequestAccessAsync() {
            if let Ok(status) = req.join() {
                if status != RadioAccessStatus::Allowed {
                    return Err("Windows denied radio access permission".into());
                }
            }
        }
        let op = Radio::GetRadiosAsync().map_err(|e| e.to_string())?;
        let list = op.join().map_err(|e| e.to_string())?;
        let len = list.Size().map_err(|e| e.to_string())?;
        for i in 0..len {
            let radio = list.GetAt(i).map_err(|e| e.to_string())?;
            if radio.Kind().ok() == Some(target_kind) {
                let is_on = radio.State().map(|s| s == RadioState::On).unwrap_or(false);
                let next_state = if is_on { RadioState::Off } else { RadioState::On };
                let set_op = radio.SetStateAsync(next_state).map_err(|e| e.to_string())?;
                let res = set_op.join().map_err(|e| e.to_string())?;
                if res != RadioAccessStatus::Allowed {
                    return Err(format!("Could not toggle {kind_name}: {res:?}"));
                }
                return Ok(!is_on);
            }
        }
        Err(format!("No {kind_name} adapter found on this PC"))
    }
    #[cfg(not(windows))]
    {
        let _ = kind_name;
        Err("Unsupported OS".into())
    }
}

const NIGHT_LIGHT_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate";

fn night_light_is_on(data: &[u8]) -> bool {
    data.len() >= 25 && data[23] == 0x10 && data[24] == 0x00
}

fn toggle_night_light_bytes(data: &[u8]) -> Option<(Vec<u8>, bool)> {
    if data.len() < 30 {
        return None;
    }
    let currently_on = night_light_is_on(data);
    let mut out = if currently_on {
        // ON -> OFF: byte 18 -> 0x13 and remove [0x10, 0x00] at 23..25
        let mut v = Vec::with_capacity(data.len().saturating_sub(2));
        v.extend_from_slice(&data[..23]);
        v.extend_from_slice(&data[25..]);
        if v.len() > 18 {
            v[18] = 0x13;
        }
        v
    } else {
        // OFF -> ON: byte 18 -> 0x15 and insert [0x10, 0x00] at 23
        let mut v = Vec::with_capacity(data.len() + 2);
        v.extend_from_slice(&data[..23]);
        v.push(0x10);
        v.push(0x00);
        v.extend_from_slice(&data[23..]);
        if v.len() > 18 {
            v[18] = 0x15;
        }
        v
    };
    // Bump CloudStore timestamp bytes at 10..15 so Windows picks up the change immediately
    for i in 10..15 {
        if i < out.len() && out[i] != 0xFF {
            out[i] = out[i].wrapping_add(1);
            break;
        }
    }
    Some((out, !currently_on))
}

pub fn get_night_light() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows::core::HSTRING;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY_CURRENT_USER, KEY_READ,
            REG_VALUE_TYPE,
        };
        let subkey = HSTRING::from(NIGHT_LIGHT_KEY);
        let value = HSTRING::from("Data");
        let mut hkey = Default::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, Some(0), KEY_READ, &mut hkey).is_ok() {
            let mut size: u32 = 0;
            let mut ty = REG_VALUE_TYPE::default();
            if RegQueryValueExW(hkey, &value, None, Some(&mut ty), None, Some(&mut size)).is_ok()
                && size > 0
            {
                let mut buf = vec![0u8; size as usize];
                let ok = RegQueryValueExW(
                    hkey,
                    &value,
                    None,
                    Some(&mut ty),
                    Some(buf.as_mut_ptr()),
                    Some(&mut size),
                )
                .is_ok();
                let _ = RegCloseKey(hkey);
                if ok {
                    return night_light_is_on(&buf[..size as usize]);
                }
            } else {
                let _ = RegCloseKey(hkey);
            }
        }
    }
    false
}

pub fn toggle_night_light() -> Result<bool, String> {
    #[cfg(windows)]
    unsafe {
        use windows::core::HSTRING;
        use windows::Win32::System::Registry::{
            RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY_CURRENT_USER,
            KEY_READ, KEY_SET_VALUE, REG_BINARY, REG_VALUE_TYPE,
        };
        let subkey = HSTRING::from(NIGHT_LIGHT_KEY);
        let value = HSTRING::from("Data");
        let mut hkey = Default::default();
        RegOpenKeyExW(HKEY_CURRENT_USER, &subkey, Some(0), KEY_READ | KEY_SET_VALUE, &mut hkey)
            .ok()
            .map_err(|_| "Could not open Windows Night Light registry key".to_string())?;
        let mut size: u32 = 0;
        let mut ty = REG_VALUE_TYPE::default();
        let q = RegQueryValueExW(hkey, &value, None, Some(&mut ty), None, Some(&mut size));
        if q.is_err() || size == 0 {
            let _ = RegCloseKey(hkey);
            return Err("Night Light state not initialized on this PC".into());
        }
        let mut buf = vec![0u8; size as usize];
        let q2 = RegQueryValueExW(
            hkey,
            &value,
            None,
            Some(&mut ty),
            Some(buf.as_mut_ptr()),
            Some(&mut size),
        );
        if q2.is_err() {
            let _ = RegCloseKey(hkey);
            return Err("Failed reading Night Light state".into());
        }
        let Some((next_bytes, next_on)) = toggle_night_light_bytes(&buf[..size as usize]) else {
            let _ = RegCloseKey(hkey);
            return Err("Unexpected Night Light state format".into());
        };
        let s = RegSetValueExW(hkey, &value, Some(0), REG_BINARY, Some(&next_bytes));
        let _ = RegCloseKey(hkey);
        if s.is_err() {
            return Err("Failed writing Night Light state".into());
        }
        Ok(next_on)
    }
    #[cfg(not(windows))]
    {
        Err("Unsupported OS".into())
    }
}

#[cfg(windows)]
fn read_mmdevice_name(device_id: &str) -> String {
    use windows::core::HSTRING;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY_LOCAL_MACHINE, KEY_READ, REG_VALUE_TYPE,
    };
    let Some(guid) = device_id.split('.').last() else {
        return device_id.to_string();
    };
    let path = format!(
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\{guid}\Properties"
    );
    let read_str = |hkey, val_name: &str| -> Option<String> {
        unsafe {
            let vname = HSTRING::from(val_name);
            let mut size: u32 = 0;
            let mut ty = REG_VALUE_TYPE::default();
            if RegQueryValueExW(hkey, &vname, None, Some(&mut ty), None, Some(&mut size)).is_ok()
                && size >= 2
            {
                let mut buf = vec![0u16; (size as usize + 1) / 2];
                if RegQueryValueExW(
                    hkey,
                    &vname,
                    None,
                    Some(&mut ty),
                    Some(buf.as_mut_ptr() as *mut u8),
                    Some(&mut size),
                )
                .is_ok()
                {
                    let len = (size as usize / 2).min(buf.len());
                    let s = String::from_utf16_lossy(&buf[..len])
                        .trim_end_matches('\0')
                        .trim()
                        .to_string();
                    if !s.is_empty() {
                        return Some(s);
                    }
                }
            }
            None
        }
    };
    unsafe {
        let mut hkey = Default::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(path),
            Some(0),
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let desc = read_str(hkey, "{a45c254e-df1c-4efd-8020-67d146a850e0},2");
            let iface = read_str(hkey, "{b3f8fa53-0004-438e-9003-51a46e139bfc},6");
            let _ = RegCloseKey(hkey);
            return match (desc, iface) {
                (Some(d), Some(i)) if !d.eq_ignore_ascii_case(&i) => format!("{d} ({i})"),
                (Some(d), _) => d,
                (None, Some(i)) => i,
                _ => guid.to_string(),
            };
        }
    }
    guid.to_string()
}

pub fn list_audio_outputs() -> Vec<AudioOutputDevice> {
    let mut out = Vec::new();
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Media::Audio::{
            eMultimedia, eRender, DEVICE_STATE_ACTIVE, IMMDeviceEnumerator, MMDeviceEnumerator,
        };
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED,
        };
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let Ok(en) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return out;
        };
        let default_id = en
            .GetDefaultAudioEndpoint(eRender, eMultimedia)
            .ok()
            .and_then(|d| d.GetId().ok())
            .map(|pw| {
                let s = pw.to_string().unwrap_or_default();
                CoTaskMemFree(Some(pw.0 as *const _));
                s
            })
            .unwrap_or_default();

        if let Ok(coll) = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) {
            let count = coll.GetCount().unwrap_or(0);
            for i in 0..count {
                if let Ok(dev) = coll.Item(i) {
                    if let Ok(pw) = dev.GetId() {
                        let id = pw.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(pw.0 as *const _));
                        let name = read_mmdevice_name(&id);
                        out.push(AudioOutputDevice {
                            is_default: id == default_id,
                            id,
                            name,
                        });
                    }
                }
            }
        }
    }
    out
}

pub fn set_audio_output(device_id: &str) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::core::{GUID, HRESULT, HSTRING, PCWSTR};
        use windows::Win32::Media::Audio::{eCommunications, eConsole, eMultimedia, ERole};
        use windows::Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
        };

        #[repr(C)]
        struct IPolicyConfigVtbl {
            query_interface: usize,
            add_ref: usize,
            release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32,
            _slots_3_to_12: [usize; 10],
            set_default_endpoint:
                unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, ERole) -> HRESULT,
        }
        #[repr(C)]
        struct RawPolicyConfig {
            vtbl: *const IPolicyConfigVtbl,
        }

        const CLSID_POLICY_CONFIG_CLIENT: GUID =
            GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
        const IID_IPOLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);

        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let obj: windows::core::IUnknown =
            CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
                .map_err(|e| e.to_string())?;
        let mut raw_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        let hr = windows::core::Interface::query(&obj, &IID_IPOLICY_CONFIG, &mut raw_ptr);
        if hr.is_err() || raw_ptr.is_null() {
            return Err("Could not query IPolicyConfig interface".into());
        }
        let pc = raw_ptr as *mut RawPolicyConfig;
        let id_w = HSTRING::from(device_id);
        for role in [eConsole, eMultimedia, eCommunications] {
            let res = ((*(*pc).vtbl).set_default_endpoint)(raw_ptr, PCWSTR(id_w.as_ptr()), role);
            if res.is_err() {
                ((*(*pc).vtbl).release)(raw_ptr);
                return Err(format!("Failed setting audio output (HRESULT {:?})", res));
            }
        }
        ((*(*pc).vtbl).release)(raw_ptr);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = device_id;
        Err("Unsupported OS".into())
    }
}

pub fn list_keyboard_layouts() -> Vec<KeyboardLayoutInfo> {
    let mut out = Vec::new();
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutList, HKL};
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
        let fg = GetForegroundWindow();
        let tid = GetWindowThreadProcessId(fg, None);
        let active = GetKeyboardLayout(tid);
        let count = GetKeyboardLayoutList(None);
        if count > 0 {
            let mut list = vec![HKL::default(); count as usize];
            let filled = GetKeyboardLayoutList(Some(&mut list)) as usize;
            for hkl in list.into_iter().take(filled) {
                let raw = hkl.0 as usize as u64;
                let lang_id = (raw & 0xFFFF) as u16;
                let (code, name) = match lang_id & 0x03FF {
                    0x09 => ("ENG", "English"),
                    0x0C => ("FRA", "French"),
                    0x01 => ("ARA", "Arabic"),
                    0x07 => ("DEU", "German"),
                    0x0A => ("SPA", "Spanish"),
                    0x10 => ("ITA", "Italian"),
                    0x16 => ("POR", "Portuguese"),
                    0x19 => ("RUS", "Russian"),
                    0x11 => ("JPN", "Japanese"),
                    0x12 => ("KOR", "Korean"),
                    0x04 => ("ZHO", "Chinese"),
                    0x1F => ("TUR", "Turkish"),
                    _ => ("KBD", "Keyboard"),
                };
                out.push(KeyboardLayoutInfo {
                    hkl: raw,
                    code: code.to_string(),
                    name: name.to_string(),
                    is_active: hkl.0 == active.0,
                });
            }
        }
    }
    out
}

pub fn set_keyboard_layout(hkl: u64) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::Foundation::{LPARAM, WPARAM};
        use windows::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, PostMessageW, WM_INPUTLANGCHANGEREQUEST,
        };
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            let _ = PostMessageW(
                Some(fg),
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(hkl as isize),
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = hkl;
    }
    Ok(())
}

pub fn get_local_ip() -> String {
    for target in ["1.1.1.1:53", "8.8.8.8:53", "208.67.222.222:53"] {
        if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(target).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    let ip = addr.ip().to_string();
                    if !ip.starts_with("127.") && ip != "0.0.0.0" {
                        return ip;
                    }
                }
            }
        }
    }
    // Fallback: check TCP reachability for systems behind strict UDP firewalls/VPNs
    if std::net::TcpStream::connect_timeout(
        &"1.1.1.1:443".parse().unwrap(),
        std::time::Duration::from_millis(600),
    )
    .is_ok()
    {
        return "Connected".into();
    }
    "Offline".into()
}

pub fn controls_state() -> SystemControlsState {
    let (volume, muted) = get_volume_and_mute();
    let brightness = get_brightness();
    let (battery_percent, battery_charging, battery_minutes_left, power_saver) = read_battery();
    let local_ip = get_local_ip();
    let (wifi_radio, bt_radio) = get_radio_states();
    SystemControlsState {
        volume,
        muted,
        mic_muted: MIC_MUTED_STATE.load(Ordering::SeqCst),
        brightness,
        brightness_supported: brightness.is_some(),
        wifi_enabled: wifi_radio.unwrap_or(local_ip != "Offline"),
        bluetooth_enabled: bt_radio.unwrap_or(false),
        night_light: get_night_light(),
        dark_mode: get_dark_mode(),
        battery_percent,
        battery_charging,
        battery_minutes_left,
        power_saver,
        dnd: DND_STATE.load(Ordering::SeqCst),
        keep_awake: KEEP_AWAKE_STATE.load(Ordering::SeqCst),
        local_ip,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_night_light_cloudstore_bytes_roundtrip() {
        let off: Vec<u8> = vec![
            0x43, 0x42, 0x01, 0x00, 0x0A, 0x02, 0x01, 0x00, 0x2A, 0x06, 0x8B, 0x97, 0xCC, 0xD7,
            0x06, 0x2A, 0x2B, 0x0E, 0x13, 0x43, 0x42, 0x01, 0x00, 0xD0, 0x0A, 0x02, 0xC6, 0x14,
            0xDB, 0x9C, 0xBF, 0x80, 0xB0, 0xB2, 0xCF, 0xEE, 0x01, 0x00, 0x00, 0x00, 0x00,
        ];
        assert!(!night_light_is_on(&off));
        let (on, is_on) = toggle_night_light_bytes(&off).unwrap();
        assert!(is_on);
        assert_eq!(on.len(), off.len() + 2);
        assert_eq!(on[18], 0x15);
        assert_eq!(&on[23..25], &[0x10, 0x00]);
        assert!(night_light_is_on(&on));

        let (back_off, is_on2) = toggle_night_light_bytes(&on).unwrap();
        assert!(!is_on2);
        assert_eq!(back_off.len(), off.len());
        assert_eq!(back_off[18], 0x13);
        assert!(!night_light_is_on(&back_off));
    }
}
