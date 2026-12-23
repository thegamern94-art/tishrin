use crate::models::LyricLine;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Deserialize)]
struct LrclibResponse {
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
}

static CACHE: OnceLock<Mutex<HashMap<String, Vec<LyricLine>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Vec<LyricLine>>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let re = Regex::new(r"^\[(\d{1,2}):(\d{2})(?:\.(\d{1,3}))?\]\s*(.*)$").unwrap();
    let mut lines = Vec::new();
    for raw in lrc.lines() {
        if let Some(caps) = re.captures(raw.trim()) {
            let mins: f64 = caps[1].parse().unwrap_or(0.0);
            let secs: f64 = caps[2].parse().unwrap_or(0.0);
            let frac_str = caps.get(3).map(|m| m.as_str()).unwrap_or("0");
            let frac = match frac_str.len() {
                1 => frac_str.parse::<f64>().unwrap_or(0.0) / 10.0,
                2 => frac_str.parse::<f64>().unwrap_or(0.0) / 100.0,
                3 => frac_str.parse::<f64>().unwrap_or(0.0) / 1000.0,
                _ => 0.0,
            };
            let text = caps[4].trim().to_string();
            if !text.is_empty() {
                lines.push(LyricLine {
                    time_secs: mins * 60.0 + secs + frac,
                    text,
                });
            }
        }
    }
    lines.sort_by(|a, b| a.time_secs.partial_cmp(&b.time_secs).unwrap_or(std::cmp::Ordering::Equal));
    lines
}

pub fn current_line(lines: &[LyricLine], position_secs: f64) -> Option<String> {
    let mut active: Option<&LyricLine> = None;
    for l in lines {
        if l.time_secs <= position_secs + 0.25 {
            active = Some(l);
        } else {
            break;
        }
    }
    active.map(|l| l.text.clone())
}

pub async fn fetch_synced_lyrics(title: &str, artist: &str) -> Vec<LyricLine> {
    if title.trim().is_empty() {
        return Vec::new();
    }
    let key = format!("{}::{}", title.trim().to_lowercase(), artist.trim().to_lowercase());
    if let Ok(map) = cache().lock() {
        if let Some(hit) = map.get(&key) {
            return hit.clone();
        }
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .user_agent("Tishrin/1.0 (https://github.com/tishrin)")
        .build()
    {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    let resp = client
        .get("https://lrclib.net/api/get")
        .query(&[("track_name", title), ("artist_name", artist)])
        .send()
        .await;

    let mut parsed = Vec::new();
    if let Ok(r) = resp {
        if r.status().is_success() {
            if let Ok(body) = r.json::<LrclibResponse>().await {
                if let Some(raw) = body.synced_lyrics {
                    parsed = parse_lrc(&raw);
                }
            }
        }
    }

    if let Ok(mut map) = cache().lock() {
        map.insert(key, parsed.clone());
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lrc_lines() {
        let raw = "[00:12.50] light along the floor\n[00:16.200] the kettle starts to sing\n[01:02.0] open up the window";
        let lines = parse_lrc(raw);
        assert_eq!(lines.len(), 3);
        assert!((lines[0].time_secs - 12.5).abs() < 0.01);
        assert_eq!(lines[1].text, "the kettle starts to sing");
        assert_eq!(current_line(&lines, 17.0).as_deref(), Some("the kettle starts to sing"));
        assert_eq!(current_line(&lines, 5.0), None);
    }
}
