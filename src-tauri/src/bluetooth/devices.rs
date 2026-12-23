use crate::models::BluetoothDevice;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Reads paired/connected Bluetooth devices via Windows PnP (with graceful empty fallback).
pub fn list_bluetooth_devices() -> Vec<BluetoothDevice> {
    #[cfg(windows)]
    {
        let script = r#"Get-PnpDevice -Class Bluetooth -Status OK -ErrorAction SilentlyContinue | Select-Object -First 8 InstanceId, FriendlyName | ConvertTo-Json -Compress"#;
        let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            return Vec::new();
        };
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if text.is_empty() {
            return Vec::new();
        }
        let val: Result<serde_json::Value, _> = serde_json::from_str(&text);
        let Ok(v) = val else { return Vec::new() };
        let items: Vec<serde_json::Value> = if let Some(arr) = v.as_array() {
            arr.clone()
        } else {
            vec![v]
        };
        let mut out_devices = Vec::new();
        for item in items {
            let name = item["FriendlyName"].as_str().unwrap_or("").trim().to_string();
            let id = item["InstanceId"].as_str().unwrap_or("").to_string();
            let low = name.to_lowercase();
            if name.is_empty()
                || low.contains("enumerator")
                || low.contains("adapter")
                || low.contains("transport")
                || low.contains("service")
                || low.contains("avrcp")
                || low.contains("generic")
                || low.contains("protocol")
            {
                continue;
            }
            let is_audio = low.contains("airpods")
                || low.contains("buds")
                || low.contains("headphone")
                || low.contains("headset")
                || low.contains("wh-")
                || low.contains("wf-")
                || low.contains("bose")
                || low.contains("beats")
                || low.contains("audio")
                || low.contains("speaker");
            out_devices.push(BluetoothDevice {
                id,
                name,
                category: if is_audio { "audio".into() } else { "device".into() },
                connected: true,
                battery_left: None,
                battery_right: None,
                battery_case: None,
                battery_single: None,
            });
        }
        out_devices
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}
