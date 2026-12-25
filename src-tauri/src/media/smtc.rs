use crate::models::MediaState;

#[cfg(windows)]
pub fn get_media_state() -> MediaState {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus,
    };
    use windows::Storage::Streams::{DataReader, InputStreamOptions};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    // Ensure COM/WinRT apartment is initialized on worker threads (e.g. Tokio spawn_blocking).
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    let empty = MediaState {
        active: false,
        title: String::new(),
        artist: String::new(),
        album: String::new(),
        app_name: String::new(),
        playing: false,
        position_secs: 0.0,
        duration_secs: 0.0,
        cover_data_url: None,
        lyric_line: None,
        lyrics: Vec::new(),
    };

    let Ok(op) = GlobalSystemMediaTransportControlsSessionManager::RequestAsync() else {
        return empty;
    };
    let Ok(manager) = op.join() else {
        return empty;
    };

    // Prefer a currently playing session over a paused "current" session (e.g. idle tab vs active music).
    let session = {
        let mut chosen = manager.GetCurrentSession().ok();
        let is_playing = |s: &windows::Media::Control::GlobalSystemMediaTransportControlsSession| {
            s.GetPlaybackInfo()
                .ok()
                .and_then(|i| i.PlaybackStatus().ok())
                .map(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
                .unwrap_or(false)
        };
        if !chosen.as_ref().map(is_playing).unwrap_or(false) {
            if let Ok(all) = manager.GetSessions() {
                let count = all.Size().unwrap_or(0);
                for i in 0..count {
                    if let Ok(cand) = all.GetAt(i) {
                        if is_playing(&cand) {
                            chosen = Some(cand);
                            break;
                        }
                    }
                }
            }
        }
        match chosen {
            Some(s) => s,
            None => return empty,
        }
    };

    let app_name = session
        .SourceAppUserModelId()
        .map(|s| {
            let raw = s.to_string();
            raw.split('.').next().unwrap_or(&raw).to_string()
        })
        .unwrap_or_default();

    let props = session
        .TryGetMediaPropertiesAsync()
        .ok()
        .and_then(|p| p.join().ok());

    let (title, artist, album, cover_data_url) = if let Some(p) = props {
        let title = p.Title().map(|s| s.to_string()).unwrap_or_default();
        let artist = p.Artist().map(|s| s.to_string()).unwrap_or_default();
        let album = p.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();
        let cover = p.Thumbnail().ok().and_then(|thumb| {
            let stream = thumb.OpenReadAsync().ok()?.join().ok()?;
            let size = stream.Size().ok()? as usize;
            if size == 0 || size > 4 * 1024 * 1024 {
                return None;
            }
            let reader = DataReader::CreateDataReader(&stream).ok()?;
            reader.SetInputStreamOptions(InputStreamOptions::ReadAhead).ok()?;
            let loaded = reader.LoadAsync(size as u32).ok()?.join().ok()? as usize;
            let mut buf = vec![0u8; loaded];
            reader.ReadBytes(&mut buf).ok()?;
            let mime = if buf.starts_with(&[0x89, 0x50, 0x4E, 0x47]) {
                "image/png"
            } else {
                "image/jpeg"
            };
            Some(format!("data:{mime};base64,{}", B64.encode(&buf)))
        });
        (title, artist, album, cover)
    } else {
        (String::new(), String::new(), String::new(), None)
    };

    let playing = session
        .GetPlaybackInfo()
        .ok()
        .and_then(|i| i.PlaybackStatus().ok())
        .map(|s| s == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);

    let (position_secs, duration_secs) = session
        .GetTimelineProperties()
        .ok()
        .map(|tl| {
            let mut pos = tl.Position().map(|d| d.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            let end = tl.EndTime().map(|d| d.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            // Extrapolate live playback position using LastUpdatedTime when playing
            if playing {
                if let Ok(updated) = tl.LastUpdatedTime() {
                    // WinRT DateTime UniversalTime = 100ns ticks since 1601-01-01 UTC
                    let now_unix = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs_f64())
                        .unwrap_or(0.0);
                    let updated_unix = (updated.UniversalTime as f64 / 10_000_000.0) - 11_644_473_600.0;
                    if updated_unix > 1_600_000_000.0 && now_unix >= updated_unix {
                        let delta = (now_unix - updated_unix).clamp(0.0, 600.0);
                        pos += delta;
                    }
                }
            }
            if end > 0.0 {
                pos = pos.min(end);
            }
            (pos.max(0.0), end.max(0.0))
        })
        .unwrap_or((0.0, 0.0));

    MediaState {
        active: !title.is_empty(),
        title,
        artist,
        album,
        app_name,
        playing,
        position_secs,
        duration_secs,
        cover_data_url,
        lyric_line: None,
        lyrics: Vec::new(),
    }
}

#[cfg(not(windows))]
pub fn get_media_state() -> MediaState {
    MediaState {
        active: false,
        title: String::new(),
        artist: String::new(),
        album: String::new(),
        app_name: String::new(),
        playing: false,
        position_secs: 0.0,
        duration_secs: 0.0,
        cover_data_url: None,
        lyric_line: None,
        lyrics: Vec::new(),
    }
}

pub fn media_control(action: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|e| e.to_string())?;
        let session = manager.GetCurrentSession().map_err(|e| e.to_string())?;
        match action {
            "toggle" => {
                let _ = session.TryTogglePlayPauseAsync().and_then(|o| o.join());
            }
            "play" => {
                let _ = session.TryPlayAsync().and_then(|o| o.join());
            }
            "pause" => {
                let _ = session.TryPauseAsync().and_then(|o| o.join());
            }
            "next" => {
                let _ = session.TrySkipNextAsync().and_then(|o| o.join());
            }
            "prev" => {
                let _ = session.TrySkipPreviousAsync().and_then(|o| o.join());
            }
            _ => return Err(format!("Unknown media action: {action}")),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = action;
    }
    Ok(())
}

pub fn media_seek(seconds: f64) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager;
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
            .map_err(|e| e.to_string())?
            .join()
            .map_err(|e| e.to_string())?;
        let session = manager.GetCurrentSession().map_err(|e| e.to_string())?;
        let ticks = (seconds.max(0.0) * 10_000_000.0) as i64;
        let _ = session.TryChangePlaybackPositionAsync(ticks).and_then(|o| o.join());
    }
    #[cfg(not(windows))]
    {
        let _ = seconds;
    }
    Ok(())
}
