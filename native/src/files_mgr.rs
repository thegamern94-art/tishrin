use serde::Deserialize;
use std::path::PathBuf;

const RF_REPO: &str = "gelenmedya/rustyfiles";

#[derive(Clone, Debug)]
pub enum FilesStatus {
    Idle,
    Downloading { pct: u8 },
    Extracting,
    Ready,
    Error(String),
}

#[derive(Deserialize)]
struct GhRelease {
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

pub fn files_dir() -> PathBuf {
    let dir = crate::config::app_data_dir().join("files");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn find_tishrin_files_exe() -> Option<PathBuf> {
    // 1. Check alongside tishrin-native.exe
    if let Ok(cur) = std::env::current_exe() {
        if let Some(parent) = cur.parent() {
            for name in ["tishrin-files.exe", "rustyfiles.exe"] {
                let p = parent.join(name);
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    // 2. Check %APPDATA%\Tishrin\files (top-level or 1 folder deep from zip)
    let dir = files_dir();
    for name in ["tishrin-files.exe", "rustyfiles.exe"] {
        let p = dir.join(name);
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                for name in ["tishrin-files.exe", "rustyfiles.exe"] {
                    let cand = p.join(name);
                    if cand.exists() {
                        return Some(cand);
                    }
                }
            }
        }
    }
    None
}

pub fn open_files(use_tishrin_files: bool, path_arg: Option<&str>) {
    if use_tishrin_files {
        if let Some(exe) = find_tishrin_files_exe() {
            let mut cmd = std::process::Command::new(&exe);
            if let Some(arg) = path_arg {
                cmd.arg(arg);
            }
            if cmd.spawn().is_ok() {
                return;
            }
        }
    }
    // Fallback / default: normal Windows Explorer
    let mut cmd = std::process::Command::new("explorer.exe");
    if let Some(arg) = path_arg {
        cmd.arg(arg);
    }
    let _ = cmd.spawn();
}

pub async fn download_and_install_files<F>(mut on_progress: F) -> Result<PathBuf, String>
where
    F: FnMut(FilesStatus),
{
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(240))
        .user_agent("Tishrin/2.0")
        .build()
        .map_err(|e| e.to_string())?;

    let rel_url = format!("https://api.github.com/repos/{RF_REPO}/releases/latest");
    let resp = client
        .get(&rel_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub HTTP {}", resp.status().as_u16()));
    }
    let rel: GhRelease = resp
        .json()
        .await
        .map_err(|e| format!("Invalid release metadata: {e}"))?;
    let Some(asset) = rel
        .assets
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case("rustyfiles-win-Portable.zip"))
    else {
        return Err("Could not find rustyfiles-win-Portable.zip in latest release".into());
    };

    let mut dl = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;
    if !dl.status().is_success() {
        return Err(format!("Download HTTP {}", dl.status().as_u16()));
    }
    let total = dl.content_length().unwrap_or(asset.size);
    let mut buf: Vec<u8> = if total > 0 && total < 200_000_000 {
        Vec::with_capacity(total as usize)
    } else {
        Vec::new()
    };
    let mut last_pct: u8 = 0;
    on_progress(FilesStatus::Downloading { pct: 0 });
    while let Some(chunk) = dl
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
        if pct >= last_pct.saturating_add(3) || pct == 100 {
            last_pct = pct;
            on_progress(FilesStatus::Downloading { pct });
        }
    }
    // Sanity check: zip magic "PK" and > 5 MB
    if buf.len() < 5_000_000 || !buf.starts_with(b"PK") {
        return Err("Downloaded archive is invalid or incomplete".into());
    }

    let zip_path = crate::config::app_data_dir().join("files-portable.zip");
    std::fs::write(&zip_path, &buf).map_err(|e| format!("Write failed: {e}"))?;
    drop(buf);

    on_progress(FilesStatus::Extracting);
    let dest = files_dir();
    let zip_s = zip_path.to_string_lossy().replace('\'', "''");
    let dst_s = dest.to_string_lossy().replace('\'', "''");

    let status = tokio::task::spawn_blocking(move || {
        #[cfg(windows)]
        use std::os::windows::process::CommandExt;
        #[cfg(windows)]
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = format!(
            "Expand-Archive -LiteralPath '{zip_s}' -DestinationPath '{dst_s}' -Force"
        );
        let mut cmd = std::process::Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", &script]);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.status()
    })
    .await
    .map_err(|e| format!("Extract task error: {e}"))?
    .map_err(|e| format!("Extract failed: {e}"))?;

    let _ = std::fs::remove_file(&zip_path);
    if !status.success() {
        return Err("Archive extraction failed".into());
    }
    find_tishrin_files_exe().ok_or_else(|| "rustyfiles.exe not found after extraction".into())
}
