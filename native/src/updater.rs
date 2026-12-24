use serde::Deserialize;
use std::path::PathBuf;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "thegamern94-art/tishrin";
const ASSET_NAME: &str = "tishrin-native.exe";

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub tag: String,
    pub download_url: String,
    pub page_url: String,
    #[allow(dead_code)]
    pub notes: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(UpdateInfo),
    Downloading {
        info: UpdateInfo,
        pct: u8,
        downloaded_bytes: u64,
    },
    Installing,
    Error(String),
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

fn parse_semver(raw: &str) -> ((u64, u64, u64), Option<(String, u64)>) {
    let s = raw.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match s.split_once('-') {
        Some((c, p)) => {
            let (label, num) = match p.split_once('.') {
                Some((l, n)) => (l.to_lowercase(), n.parse::<u64>().unwrap_or(0)),
                None => (p.to_lowercase(), 0),
            };
            (c, Some((label, num)))
        }
        None => (s, None),
    };
    let mut parts = core.split('.');
    let major = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    ((major, minor, patch), pre)
}

pub fn is_newer_version(latest_tag: &str, current: &str) -> bool {
    let (l_core, l_pre) = parse_semver(latest_tag);
    let (c_core, c_pre) = parse_semver(current);
    if l_core != c_core {
        return l_core > c_core;
    }
    match (l_pre, c_pre) {
        (None, Some(_)) => true,  // stable > pre-release
        (Some(_), None) => false, // pre-release < stable
        (Some((ll, ln)), Some((cl, cn))) => {
            if ll != cl {
                ll > cl
            } else {
                ln > cn
            }
        }
        (None, None) => false,
    }
}

pub async fn check_latest_release() -> Result<Option<UpdateInfo>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent(format!("Tishrin/{APP_VERSION}"))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if resp.status().as_u16() == 403 {
        return Err("GitHub rate limit reached — try again shortly".into());
    }
    if !resp.status().is_success() {
        return Err(format!("GitHub returned HTTP {}", resp.status().as_u16()));
    }
    let rel: GhRelease = resp
        .json()
        .await
        .map_err(|e| format!("Invalid release data: {e}"))?;
    if !is_newer_version(&rel.tag_name, APP_VERSION) {
        return Ok(None);
    }
    let Some(asset) = rel
        .assets
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case(ASSET_NAME))
    else {
        return Err(format!("Release {} has no {ASSET_NAME} asset", rel.tag_name));
    };
    Ok(Some(UpdateInfo {
        tag: rel.tag_name,
        download_url: asset.browser_download_url,
        page_url: rel.html_url,
        notes: rel.body.unwrap_or_default(),
        size_bytes: asset.size,
    }))
}

pub async fn download_update_binary<F>(info: &UpdateInfo, mut on_progress: F) -> Result<PathBuf, String>
where
    F: FnMut(u8, u64),
{
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(180))
        .user_agent(format!("Tishrin/{APP_VERSION}"))
        .build()
        .map_err(|e| e.to_string())?;
    let mut resp = client
        .get(&info.download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download HTTP {}", resp.status().as_u16()));
    }

    let total = resp.content_length().unwrap_or(info.size_bytes);
    let mut buf: Vec<u8> = if total > 0 && total < 100_000_000 {
        Vec::with_capacity(total as usize)
    } else {
        Vec::new()
    };
    let mut last_pct: u8 = 0;

    while let Some(chunk) = resp
        .chunk()
        .await
        .map_err(|e| format!("Download interrupted: {e}"))?
    {
        buf.extend_from_slice(&chunk);
        let pct = if total > 0 {
            ((buf.len() as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8
        } else {
            0
        };
        if pct >= last_pct.saturating_add(2) || pct == 100 {
            last_pct = pct;
            on_progress(pct, buf.len() as u64);
        }
    }

    // Sanity check: valid Windows PE executable ("MZ") and > 500 KB
    if buf.len() < 500_000 || !buf.starts_with(b"MZ") {
        return Err("Downloaded file is not a valid Windows executable".into());
    }
    let pending = crate::config::app_data_dir().join("update-pending.exe");
    std::fs::write(&pending, &buf).map_err(|e| format!("Write failed: {e}"))?;
    on_progress(100, buf.len() as u64);
    Ok(pending)
}

/// Writes a persistent updater script to `%APPDATA%\Tishrin\apply-update.ps1` and launches it
/// cleanly (no conflicting `CREATE_NO_WINDOW | DETACHED_PROCESS` flags!) with:
/// - full wait + retry loop (avoids AV/file-lock race)
/// - cross-drive safe Copy+Remove (works even if Tishrīn lives on D:/Desktop!)
/// - `.bak` rollback if copy fails
/// - persistent `%APPDATA%\Tishrin\update.log`
pub fn spawn_self_replace_and_relaunch(pending_path: &std::path::Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

        let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let pid = std::process::id();
        let data_dir = crate::config::app_data_dir();
        let script_path = data_dir.join("apply-update.ps1");
        let log_path = data_dir.join("update.log");

        let src = pending_path.to_string_lossy().replace('\'', "''");
        let dst = cur_exe.to_string_lossy().replace('\'', "''");
        let bak = format!("{dst}.bak");
        let log = log_path.to_string_lossy().replace('\'', "''");
        let work_dir = cur_exe
            .parent()
            .map(|p| p.to_string_lossy().replace('\'', "''"))
            .unwrap_or_default();

        let script = format!(
            "$ErrorActionPreference = 'Stop'\r\n\
             function Log($m) {{ Add-Content -Path '{log}' -Value ((Get-Date -Format 's') + ' ' + $m) -ErrorAction SilentlyContinue }}\r\n\
             Log \"Starting update pid={pid} src='{src}' dst='{dst}'\"\r\n\
             try {{ Wait-Process -Id {pid} -Timeout 15 -ErrorAction SilentlyContinue }} catch {{}}\r\n\
             Start-Sleep -Milliseconds 500\r\n\
             $ok = $false\r\n\
             for ($i = 0; $i -lt 12; $i++) {{\r\n\
               try {{\r\n\
                 if (Test-Path '{dst}') {{ Copy-Item -Force -Path '{dst}' -Destination '{bak}' -ErrorAction SilentlyContinue }}\r\n\
                 Copy-Item -Force -Path '{src}' -Destination '{dst}'\r\n\
                 Remove-Item -Force -Path '{src}' -ErrorAction SilentlyContinue\r\n\
                 $ok = $true\r\n\
                 break\r\n\
               }} catch {{\r\n\
                 Log \"Retry $i failed: $_\"\r\n\
                 Start-Sleep -Milliseconds 450\r\n\
               }}\r\n\
             }}\r\n\
             if (-not $ok) {{\r\n\
               Log 'Update failed after retries — restoring backup'\r\n\
               if (Test-Path '{bak}') {{ Copy-Item -Force -Path '{bak}' -Destination '{dst}' -ErrorAction SilentlyContinue }}\r\n\
             }} else {{\r\n\
               Log 'Update copied cleanly — relaunching'\r\n\
             }}\r\n\
             if (Test-Path '{work_dir}') {{\r\n\
               Start-Process -FilePath '{dst}' -WorkingDirectory '{work_dir}'\r\n\
             }} else {{\r\n\
               Start-Process -FilePath '{dst}'\r\n\
             }}\r\n\
             Log 'Relaunched'\r\n"
        );
        std::fs::write(&script_path, script)
            .map_err(|e| format!("Could not write update script: {e}"))?;

        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script_path.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP)
            .spawn()
            .map_err(|e| format!("Could not launch updater: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = pending_path;
        Err("Auto-update restart is supported on Windows only".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_and_prerelease_correctly() {
        assert!(is_newer_version("v2.0.0", "2.0.0-alpha"));
        assert!(is_newer_version("v2.0.0-beta.1", "2.0.0-alpha"));
        assert!(is_newer_version("v2.0.0-beta.2", "2.0.0-beta.1"));
        assert!(is_newer_version("v2.0.0-beta.10", "2.0.0-beta.2"));
        assert!(is_newer_version("v2.0.1-alpha", "2.0.0-alpha"));
        assert!(is_newer_version("v2.1.0", "2.0.5"));
        assert!(!is_newer_version("v2.0.0-alpha", "2.0.0-alpha"));
        assert!(!is_newer_version("v2.0.0-beta.2", "2.0.0-beta.2"));
        assert!(!is_newer_version("v1.9.9", "2.0.0-alpha"));
        assert!(!is_newer_version("v2.0.0-alpha", "2.0.0"));
    }
}
