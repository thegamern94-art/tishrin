use crate::models::BluetoothDevice;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

/// Reads connected Bluetooth devices (with real PnP connected flag + Hands-Free AG battery %) via Windows PnP.
pub fn list_bluetooth_devices() -> Vec<BluetoothDevice> {
    #[cfg(windows)]
    {
        let script = r#"
$bt = @(Get-PnpDevice -Class Bluetooth -Status OK -ErrorAction SilentlyContinue | Where-Object {
  $_.FriendlyName -and $_.FriendlyName -notmatch 'Enumerator|Adapter|Transport|Service|AVRCP|Generic|Protocol|Wireless Bluetooth'
})
$hid = @(Get-PnpDevice -Class HIDClass -Status OK -ErrorAction SilentlyContinue | Where-Object {
  $id = $_.InstanceId
  $fn = $_.FriendlyName
  $id -match '^USB\\VID_054C&PID_(0CE6|0DF2|09CC)' -or
  $id -match '^USB\\VID_045E&PID_(0B12|0B13|02FD|02EA|02E0|028E)'
} | Where-Object {
  $_.FriendlyName -notmatch 'Synthetic|Virtual|Bus|Receiver|Root|ViGEm|Adapter'
})
$ep = @(Get-PnpDevice -Class AudioEndpoint -Status OK -ErrorAction SilentlyContinue)
$hfp = @(Get-PnpDevice -Class System -Status OK -ErrorAction SilentlyContinue | Where-Object { $_.FriendlyName -match 'Hands-Free AG|Hands-Free' })
$res = @()
foreach ($d in $bt) {
  $n = $d.FriendlyName
  $conn = (Get-PnpDeviceProperty -InstanceId $d.InstanceId -KeyName '{83DA6326-97A6-4088-9453-A1923F573B29} 15' -ErrorAction SilentlyContinue).Data
  if ($conn -ne $true) {
    $epMatch = $ep | Where-Object { $_.FriendlyName -like "*$n*" } | Select-Object -First 1
    if ($epMatch) {
      $epConn = (Get-PnpDeviceProperty -InstanceId $epMatch.InstanceId -KeyName '{83DA6326-97A6-4088-9453-A1923F573B29} 15' -ErrorAction SilentlyContinue).Data
      if ($epConn -eq $true) { $conn = $true }
    }
  }
  if ($conn -ne $true) { continue }
  $bat = (Get-PnpDeviceProperty -InstanceId $d.InstanceId -KeyName '{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2' -ErrorAction SilentlyContinue).Data
  if ($null -eq $bat) {
    $m = $hfp | Where-Object { $_.FriendlyName -like "*$n*" } | Select-Object -First 1
    if ($m) {
      $bat = (Get-PnpDeviceProperty -InstanceId $m.InstanceId -KeyName '{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2' -ErrorAction SilentlyContinue).Data
    }
  }
  $res += [PSCustomObject]@{ id = $d.InstanceId; name = $n; battery = $bat; kind = 'bt' }
}
foreach ($c in $hid) {
  $n = $c.FriendlyName
  if (-not $n) { $n = 'Game Controller' }
  $id = $c.InstanceId
  if ($id -match 'VID_054C&PID_0DF2') { $n = 'DualSense Edge' }
  elseif ($id -match 'VID_054C&PID_0CE6') { $n = 'DualSense Wireless Controller' }
  elseif ($id -match 'VID_054C&PID_09CC') { $n = 'DUALSHOCK 4' }
  elseif ($id -match 'VID_045E&PID_0B1') { $n = 'Xbox Wireless Controller' }
  elseif ($id -match 'VID_045E&PID_02') { $n = 'Xbox Controller' }
  $bat = (Get-PnpDeviceProperty -InstanceId $id -KeyName '{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2' -ErrorAction SilentlyContinue).Data
  $res += [PSCustomObject]@{ id = $id; name = $n; battery = $bat; kind = 'hid' }
}
if ($res.Count -gt 0) { $res | ConvertTo-Json -Compress }
"#;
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
        let mut seen = std::collections::HashSet::new();
        let mut out_devices = Vec::new();
        for item in items {
            let name = item["name"].as_str().unwrap_or("").trim().to_string();
            let id = item["id"].as_str().unwrap_or("").to_string();
            let low = name.to_lowercase();
            if name.is_empty()
                || low.contains("enumerator")
                || low.contains("adapter")
                || low.contains("transport")
                || low.contains("service")
                || low.contains("avrcp")
                || low.contains("generic")
                || low.contains("protocol")
                || low.contains("synthetic")
                || low.contains("virtual")
                || low.contains("gamepad bus")
                || id.to_ascii_lowercase().starts_with("swd\\")
                || !seen.insert(low.clone())
            {
                continue;
            }
            let battery_single = item["battery"]
                .as_u64()
                .and_then(|b| if b <= 100 { Some(b as u8) } else { None });
            let id_low = id.to_lowercase();
            let is_ps5 = low.contains("dualsense")
                || low.contains("dualshock")
                || low.contains("playstation")
                || low.contains("ps5")
                || id_low.contains("vid_054c")
                || low == "wireless controller";
            let is_xbox = low.contains("xbox")
                || id_low.contains("vid_045e&pid_0b1")
                || id_low.contains("vid_045e&pid_02");
            let is_audio = !is_ps5
                && !is_xbox
                && (low.contains("soundcore")
                    || low.contains("r60i")
                    || low.contains("liberty")
                    || low.contains("anker")
                    || low.contains("airpods")
                    || low.contains("earbud")
                    || low.contains("buds")
                    || low.contains("headphone")
                    || low.contains("headset")
                    || low.contains("wh-")
                    || low.contains("wf-")
                    || low.contains("bose")
                    || low.contains("beats")
                    || low.contains("sony")
                    || low.contains("jbl")
                    || low.contains("sennheiser")
                    || low.contains("audio")
                    || low.contains("speaker"));
            let category = if is_ps5 {
                "controller_ps5"
            } else if is_xbox {
                "controller_xbox"
            } else if is_audio {
                "audio"
            } else {
                "device"
            };
            out_devices.push(BluetoothDevice {
                id,
                name,
                category: category.into(),
                connected: true,
                battery_left: None,
                battery_right: None,
                battery_case: None,
                battery_single,
            });
        }
        out_devices
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}
