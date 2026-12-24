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
    Downloading(UpdateInfo),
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

fn parse_semver(raw: &str) -> ((u64, u64, u64), Option<String>) {
    let s = raw.trim().trim_start_matches(['v', 'V']);
    let (core, pre) = match s.split_once('-') {
        Some((c, p)) => (c, Some(p.to_string())),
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
        (Some(lp), Some(cp)) => lp > cp,
        (None, None) => false,
    }
}

pub async fn check_latest_release() -> Result<Option<UpdateInfo>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .user_agent(format!("Tishrin/{APP_VERSION}"))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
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

pub async fn download_update_binary(info: &UpdateInfo) -> Result<PathBuf, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .user_agent(format!("Tishrin/{APP_VERSION}"))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(&info.download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Download HTTP {}", resp.status().as_u16()));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Download interrupted: {e}"))?;
    // Sanity check: valid Windows PE executable ("MZ") and > 500 KB
    if bytes.len() < 500_000 || !bytes.starts_with(b"MZ") {
        return Err("Downloaded file is not a valid Windows executable".into());
    }
    let pending = crate::config::app_data_dir().join("update-pending.exe");
    std::fs::write(&pending, &bytes).map_err(|e| format!("Write failed: {e}"))?;
    Ok(pending)
}

/// Spawns a detached PowerShell swapper that waits for this PID to exit, replaces the
/// running executable safely (with `.bak` rollback), and relaunches the new version.
pub fn spawn_self_replace_and_relaunch(pending_path: &std::path::Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;

        let cur_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let pid = std::process::id();
        let src = pending_path.to_string_lossy().replace('\'', "''");
        let dst = cur_exe.to_string_lossy().replace('\'', "''");
        let bak = format!("{dst}.bak");

        let script = format!(
            "Wait-Process -Id {pid} -Timeout 15 -ErrorAction SilentlyContinue; \
             Start-Sleep -Milliseconds 450; \
             try {{ \
               if (Test-Path '{dst}') {{ Copy-Item -Force '{dst}' '{bak}' -ErrorAction SilentlyContinue }} \
               Move-Item -Force '{src}' '{dst}'; \
               Start-Process '{dst}'; \
             }} catch {{ \
               if (Test-Path '{bak}') {{ Copy-Item -Force '{bak}' '{dst}' -ErrorAction SilentlyContinue; Start-Process '{dst}'; }} \
             }}"
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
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
        assert!(is_newer_version("v2.0.1-alpha", "2.0.0-alpha"));
        assert!(is_newer_version("v2.0.0-beta", "2.0.0-alpha"));
        assert!(is_newer_version("v2.1.0", "2.0.5"));
        assert!(!is_newer_version("v2.0.0-alpha", "2.0.0-alpha"));
        assert!(!is_newer_version("v1.9.9", "2.0.0-alpha"));
        assert!(!is_newer_version("v2.0.0-alpha", "2.0.0"));
    }
}
