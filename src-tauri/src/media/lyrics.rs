use crate::models::LyricLine;
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Deserialize)]
struct LrclibItem {
    #[serde(rename = "syncedLyrics")]
    synced_lyrics: Option<String>,
}

static CACHE: OnceLock<Mutex<HashMap<String, Vec<LyricLine>>>> = OnceLock::new();

fn cache() -> &'static Mutex<HashMap<String, Vec<LyricLine>>> {
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Cleans YouTube/Spotify/browser clutter like "(Official Video)", "[Lyrics]", "feat. X", "- Topic".
pub fn clean_track_meta(raw: &str) -> String {
    let re_parens = Regex::new(r"(?i)\s*[\(\[](?:official|music video|lyric|lyrics|audio|hd|4k|remaster|visualizer|live|mv|explicit|clean|feat\.|ft\.)[^\)\]]*[\)\]]").unwrap();
    let re_feat = Regex::new(r"(?i)\s+(?:feat\.|ft\.|featuring)\s+.*$").unwrap();
    let re_topic = Regex::new(r"(?i)\s*-\s*topic$").unwrap();
    let re_pipe = Regex::new(r"\s*\|.*$").unwrap();
    let s = re_parens.replace_all(raw, "");
    let s = re_feat.replace_all(&s, "");
    let s = re_topic.replace_all(&s, "");
    let s = re_pipe.replace_all(&s, "");
    s.trim().to_string()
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
        if l.time_secs <= position_secs + 0.35 {
            active = Some(l);
        } else {
            break;
        }
    }
    active.map(|l| l.text.clone())
}

pub async fn fetch_synced_lyrics(title: &str, artist: &str) -> Vec<LyricLine> {
    let clean_t = clean_track_meta(title);
    let clean_a = clean_track_meta(artist);
    if clean_t.is_empty() {
        return Vec::new();
    }

    // Handle YouTube-style "Artist - Song Title" when artist is a channel name
    let (search_artist, search_title) = if let Some((left, right)) = clean_t.split_once(" - ") {
        if !left.trim().is_empty() && !right.trim().is_empty() {
            (left.trim().to_string(), right.trim().to_string())
        } else {
            (clean_a.clone(), clean_t.clone())
        }
    } else {
        (clean_a.clone(), clean_t.clone())
    };

    let key = format!("{}::{}", search_title.to_lowercase(), search_artist.to_lowercase());
    if let Ok(map) = cache().lock() {
        if let Some(hit) = map.get(&key) {
            return hit.clone();
        }
    }

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent("Tishrin/1.0 (https://github.com/tishrin)")
        .build()
    {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    // 1. Exact lookup via /api/get
    if !search_artist.is_empty() {
        if let Ok(r) = client
            .get("https://lrclib.net/api/get")
            .query(&[("track_name", &search_title), ("artist_name", &search_artist)])
            .send()
            .await
        {
            if r.status().is_success() {
                if let Ok(body) = r.json::<LrclibItem>().await {
                    if let Some(raw) = body.synced_lyrics {
                        let parsed = parse_lrc(&raw);
                        if !parsed.is_empty() {
                            if let Ok(mut map) = cache().lock() {
                                map.insert(key, parsed.clone());
                            }
                            return parsed;
                        }
                    }
                }
            }
        }
    }

    // 2. Fuzzy fallback via /api/search?q=<title> <artist> then <title> alone
    let queries = if !search_artist.is_empty() {
        vec![format!("{search_title} {search_artist}"), search_title.clone()]
    } else {
        vec![search_title.clone()]
    };

    for q in queries {
        let Ok(r) = client
            .get("https://lrclib.net/api/search")
            .query(&[("q", q)])
            .send()
            .await
        else {
            continue;
        };
        if !r.status().is_success() {
            continue;
        }
        let Ok(items) = r.json::<Vec<LrclibItem>>().await else {
            continue;
        };
        for item in items {
            if let Some(raw) = item.synced_lyrics {
                let parsed = parse_lrc(&raw);
                if !parsed.is_empty() {
                    if let Ok(mut map) = cache().lock() {
                        map.insert(key, parsed.clone());
                    }
                    return parsed;
                }
            }
        }
    }

    // Cache only real misses briefly — never permanently poison cache on transient errors
    Vec::new()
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

    #[test]
    fn cleans_youtube_and_spotify_title_clutter() {
        assert_eq!(clean_track_meta("Blinding Lights (Official Video)"), "Blinding Lights");
        assert_eq!(clean_track_meta("Starboy [Lyrics] feat. Daft Punk"), "Starboy");
        assert_eq!(clean_track_meta("The Weeknd - Topic"), "The Weeknd");
    }
}
