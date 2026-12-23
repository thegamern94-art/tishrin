use crate::models::SystemControlsState;
use crate::system::telemetry::read_battery;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

static DND_STATE: AtomicBool = AtomicBool::new(false);
static KEEP_AWAKE_STATE: AtomicBool = AtomicBool::new(false);
static MIC_MUTED_STATE: AtomicBool = AtomicBool::new(false);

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

pub fn get_brightness() -> Option<u8> {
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
            0,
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
            0,
            KEY_SET_VALUE,
            &mut hkey,
        )
        .ok()
        .map_err(|_| "Could not open Personalize registry key".to_string())?;
        let val: u32 = if dark { 0 } else { 1 };
        let bytes = val.to_le_bytes();
        let _ = RegSetValueExW(hkey, w!("AppsUseLightTheme"), 0, REG_DWORD, Some(&bytes));
        let _ = RegSetValueExW(hkey, w!("SystemUsesLightTheme"), 0, REG_DWORD, Some(&bytes));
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
    SystemControlsState {
        volume,
        muted,
        mic_muted: MIC_MUTED_STATE.load(Ordering::SeqCst),
        brightness,
        brightness_supported: brightness.is_some(),
        wifi_enabled: local_ip != "Offline",
        bluetooth_enabled: true,
        night_light: false,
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
