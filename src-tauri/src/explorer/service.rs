use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::Disks;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size_bytes: u64,
    pub modified_ms: i64,
    pub modified_label: String,
    pub extension: String,
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveInfo {
    pub name: String,
    pub mount_point: String,
    pub total_gb: f32,
    pub used_gb: f32,
    pub percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickPlace {
    pub id: String,
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerHomeInfo {
    pub places: Vec<QuickPlace>,
    pub drives: Vec<DriveInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplorerPreview {
    pub kind: String, // "image" | "text" | "binary" | "dir"
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_label: String,
    pub content: Option<String>,
    pub item_count: Option<usize>,
}

fn format_mtime(st: std::time::SystemTime) -> (i64, String) {
    let dt: DateTime<Local> = st.into();
    (dt.timestamp_millis(), dt.format("%Y-%m-%d %H:%M").to_string())
}

#[cfg(windows)]
fn is_hidden(path: &Path, meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    if (meta.file_attributes() & 0x2) != 0 {
        return true;
    }
    path.file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.starts_with('.'))
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn is_hidden(path: &Path, _meta: &fs::Metadata) -> bool {
    path.file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.starts_with('.'))
        .unwrap_or(false)
}

pub fn home_info() -> ExplorerHomeInfo {
    let mut places = Vec::new();
    let push_dir = |list: &mut Vec<QuickPlace>, id: &str, name: &str, p: Option<PathBuf>| {
        if let Some(dir) = p {
            if dir.exists() {
                list.push(QuickPlace {
                    id: id.into(),
                    name: name.into(),
                    path: dir.to_string_lossy().to_string(),
                });
            }
        }
    };
    push_dir(&mut places, "home", "Home", dirs::home_dir());
    push_dir(&mut places, "desktop", "Desktop", dirs::desktop_dir());
    push_dir(&mut places, "downloads", "Downloads", dirs::download_dir());
    push_dir(&mut places, "documents", "Documents", dirs::document_dir());
    push_dir(&mut places, "pictures", "Pictures", dirs::picture_dir());
    push_dir(&mut places, "music", "Music", dirs::audio_dir());
    push_dir(&mut places, "videos", "Videos", dirs::video_dir());

    let disks = Disks::new_with_refreshed_list();
    let mut drives = Vec::new();
    for d in disks.iter() {
        let total = d.total_space() as f32 / (1024.0 * 1024.0 * 1024.0);
        let avail = d.available_space() as f32 / (1024.0 * 1024.0 * 1024.0);
        let used = (total - avail).max(0.0);
        let mp = d.mount_point().to_string_lossy().to_string();
        let label = d.name().to_string_lossy().to_string();
        drives.push(DriveInfo {
            name: if label.trim().is_empty() {
                mp.trim_end_matches('\\').to_string()
            } else {
                format!("{label} ({})", mp.trim_end_matches('\\'))
            },
            mount_point: mp,
            total_gb: total.round(),
            used_gb: used.round(),
            percent: if total > 0.1 { (used / total * 100.0).clamp(0.0, 100.0) } else { 0.0 },
        });
    }

    ExplorerHomeInfo { places, drives }
}

pub fn list_dir(path: &str, show_hidden: bool) -> Result<Vec<ExplorerEntry>, String> {
    let dir = Path::new(path);
    if !dir.exists() || !dir.is_dir() {
        return Err(format!("Folder not found: {path}"));
    }
    let rd = fs::read_dir(dir).map_err(|e| e.to_string())?;
    let mut entries = Vec::new();

    for item in rd.filter_map(|e| e.ok()) {
        let p = item.path();
        let Ok(meta) = item.metadata() else { continue };
        let hidden = is_hidden(&p, &meta);
        if hidden && !show_hidden {
            continue;
        }
        let is_dir = meta.is_dir();
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            continue;
        }
        let (modified_ms, modified_label) = meta
            .modified()
            .map(format_mtime)
            .unwrap_or((0, String::new()));
        let extension = if is_dir {
            String::new()
        } else {
            p.extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase()
        };
        entries.push(ExplorerEntry {
            name,
            path: p.to_string_lossy().to_string(),
            is_dir,
            size_bytes: if is_dir { 0 } else { meta.len() },
            modified_ms,
            modified_label,
            extension,
            hidden,
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

pub fn search_dir(root: &str, query: &str, max_results: usize) -> Vec<ExplorerEntry> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut results = Vec::new();
    for entry in WalkDir::new(root).max_depth(5).into_iter().filter_map(|e| e.ok()) {
        if entry.depth() == 0 {
            continue;
        }
        let p = entry.path();
        let name = p
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        if !name.to_lowercase().contains(&q) {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let is_dir = meta.is_dir();
        let (modified_ms, modified_label) = meta
            .modified()
            .map(format_mtime)
            .unwrap_or((0, String::new()));
        results.push(ExplorerEntry {
            name,
            path: p.to_string_lossy().to_string(),
            is_dir,
            size_bytes: if is_dir { 0 } else { meta.len() },
            modified_ms,
            modified_label,
            extension: if is_dir {
                String::new()
            } else {
                p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase()
            },
            hidden: is_hidden(p, &meta),
        });
        if results.len() >= max_results {
            break;
        }
    }
    results
}

pub fn preview_file(path: &str) -> Result<ExplorerPreview, String> {
    let p = Path::new(path);
    let meta = fs::metadata(p).map_err(|e| e.to_string())?;
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string());
    let (_, modified_label) = meta.modified().map(format_mtime).unwrap_or((0, String::new()));

    if meta.is_dir() {
        let count = fs::read_dir(p).map(|rd| rd.count()).ok();
        return Ok(ExplorerPreview {
            kind: "dir".into(),
            name,
            path: path.into(),
            size_bytes: 0,
            modified_label,
            content: None,
            item_count: count,
        });
    }

    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
    let img_mime = match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "gif" => Some("image/gif"),
        "bmp" => Some("image/bmp"),
        _ => None,
    };
    if let Some(mime) = img_mime {
        if meta.len() <= 5 * 1024 * 1024 {
            if let Ok(bytes) = fs::read(p) {
                return Ok(ExplorerPreview {
                    kind: "image".into(),
                    name,
                    path: path.into(),
                    size_bytes: meta.len(),
                    modified_label,
                    content: Some(format!("data:{mime};base64,{}", B64.encode(&bytes))),
                    item_count: None,
                });
            }
        }
    }

    let text_exts = [
        "txt", "md", "rs", "ts", "tsx", "js", "jsx", "json", "toml", "yaml", "yml",
        "css", "html", "xml", "csv", "log", "py", "ps1", "bat", "sh", "ini", "cfg", "sql", "env",
    ];
    if text_exts.contains(&ext.as_str()) && meta.len() <= 2 * 1024 * 1024 {
        if let Ok(raw) = fs::read(p) {
            let slice = &raw[..raw.len().min(12_000)];
            if let Ok(txt) = std::str::from_utf8(slice) {
                return Ok(ExplorerPreview {
                    kind: "text".into(),
                    name,
                    path: path.into(),
                    size_bytes: meta.len(),
                    modified_label,
                    content: Some(txt.to_string()),
                    item_count: None,
                });
            }
        }
    }

    Ok(ExplorerPreview {
        kind: "binary".into(),
        name,
        path: path.into(),
        size_bytes: meta.len(),
        modified_label,
        content: None,
        item_count: None,
    })
}

pub fn create_folder(parent: &str, name: &str) -> Result<String, String> {
    let clean = name.trim();
    if clean.is_empty() || clean.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("Invalid folder name".into());
    }
    let target = Path::new(parent).join(clean);
    fs::create_dir(&target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

pub fn rename_entry(path: &str, new_name: &str) -> Result<String, String> {
    let clean = new_name.trim();
    if clean.is_empty() || clean.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        return Err("Invalid name".into());
    }
    let p = Path::new(path);
    let parent = p.parent().ok_or("No parent directory")?;
    let target = parent.join(clean);
    fs::rename(p, &target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

pub fn copy_entry(src: &str, dest_dir: &str) -> Result<String, String> {
    let src_p = Path::new(src);
    let name = src_p.file_name().ok_or("Invalid source path")?;
    let mut dest = Path::new(dest_dir).join(name);
    if dest.exists() {
        let stem = src_p.file_stem().and_then(|s| s.to_str()).unwrap_or("copy");
        let ext = src_p.extension().and_then(|s| s.to_str());
        let new_name = match ext {
            Some(e) => format!("{stem} - copy.{e}"),
            None => format!("{stem} - copy"),
        };
        dest = Path::new(dest_dir).join(new_name);
    }
    if src_p.is_dir() {
        copy_dir_recursive(src_p, &dest)?;
    } else {
        fs::copy(src_p, &dest).map_err(|e| e.to_string())?;
    }
    Ok(dest.to_string_lossy().to_string())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())?.filter_map(|e| e.ok()) {
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            fs::copy(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn move_entry(src: &str, dest_dir: &str) -> Result<String, String> {
    let src_p = Path::new(src);
    let name = src_p.file_name().ok_or("Invalid source path")?;
    let dest = Path::new(dest_dir).join(name);
    if fs::rename(src_p, &dest).is_ok() {
        return Ok(dest.to_string_lossy().to_string());
    }
    // Cross-drive fallback: copy then remove
    let out = copy_entry(src, dest_dir)?;
    if src_p.is_dir() {
        fs::remove_dir_all(src_p).map_err(|e| e.to_string())?;
    } else {
        fs::remove_file(src_p).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Moves a file or folder safely to the Windows Recycle Bin (FOF_ALLOWUNDO).
pub fn delete_to_trash(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    unsafe {
        use windows::core::PCWSTR;
        use windows::Win32::UI::Shell::{
            SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_SILENT, FO_DELETE,
            SHFILEOPSTRUCTW,
        };
        let mut wide: Vec<u16> = path.encode_utf16().collect();
        wide.push(0);
        wide.push(0); // double null-terminated
        let mut op = SHFILEOPSTRUCTW {
            wFunc: FO_DELETE,
            pFrom: PCWSTR(wide.as_ptr()),
            fFlags: (FOF_ALLOWUNDO.0 | FOF_NOCONFIRMATION.0 | FOF_SILENT.0) as u16,
            ..Default::default()
        };
        let rc = SHFileOperationW(&mut op);
        if rc != 0 {
            return Err(format!("Recycle Bin operation failed (code {rc})"));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err("Unsupported OS".into())
    }
}

pub fn open_terminal_at(path: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("wt.exe")
            .args(["-d", path])
            .creation_flags(0x08000000)
            .spawn()
            .or_else(|_| {
                std::process::Command::new("cmd")
                    .args(["/C", "start", "", "/D", path, "cmd.exe"])
                    .creation_flags(0x08000000)
                    .spawn()
            })
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_renames_and_lists_folder() {
        let tmp = std::env::temp_dir().join(format!("tishrin_exp_test_{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let created = create_folder(&tmp.to_string_lossy(), "alpha").unwrap();
        let renamed = rename_entry(&created, "beta").unwrap();
        let list = list_dir(&tmp.to_string_lossy(), false).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "beta");
        assert!(list[0].is_dir);
        let _ = fs::remove_dir_all(&tmp);
        let _ = renamed;
    }
}
