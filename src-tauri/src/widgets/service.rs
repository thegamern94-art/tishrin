use crate::config::app_data_dir;
use crate::models::{GithubSummary, HeadlineItem, MarketQuote, WallpaperEntry};
use regex::Regex;
use std::fs;
use std::path::PathBuf;

pub fn curated_wallpapers() -> Vec<WallpaperEntry> {
    vec![
        WallpaperEntry {
            id: "starry-night".into(),
            title: "The Starry Night".into(),
            artist: "Vincent van Gogh".into(),
            category: "Top".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/e/ea/Van_Gogh_-_Starry_Night_-_Google_Art_Project.jpg/640px-Van_Gogh_-_Starry_Night_-_Google_Art_Project.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/e/ea/Van_Gogh_-_Starry_Night_-_Google_Art_Project.jpg/2560px-Van_Gogh_-_Starry_Night_-_Google_Art_Project.jpg".into(),
        },
        WallpaperEntry {
            id: "great-wave".into(),
            title: "The Great Wave off Kanagawa".into(),
            artist: "Katsushika Hokusai".into(),
            category: "Ocean".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/a/a5/Tsunami_by_hokusai_19th_century.jpg/640px-Tsunami_by_hokusai_19th_century.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/a/a5/Tsunami_by_hokusai_19th_century.jpg/2560px-Tsunami_by_hokusai_19th_century.jpg".into(),
        },
        WallpaperEntry {
            id: "cafe-terrace".into(),
            title: "Café Terrace at Night".into(),
            artist: "Vincent van Gogh".into(),
            category: "City".into(),
            kind: "painting".into(),
            resolution: "2560×1440".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/09/Van_Gogh_-_Terrasse_des_Caf%C3%A9s_an_der_Place_du_Forum_in_Arles_am_Abend1.jpeg/640px-Van_Gogh_-_Terrasse_des_Caf%C3%A9s_an_der_Place_du_Forum_in_Arles_am_Abend1.jpeg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/0/09/Van_Gogh_-_Terrasse_des_Caf%C3%A9s_an_der_Place_du_Forum_in_Arles_am_Abend1.jpeg/1920px-Van_Gogh_-_Terrasse_des_Caf%C3%A9s_an_der_Place_du_Forum_in_Arles_am_Abend1.jpeg".into(),
        },
        WallpaperEntry {
            id: "fine-wind".into(),
            title: "Fine Wind, Clear Morning".into(),
            artist: "Katsushika Hokusai".into(),
            category: "Mountain".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/5/57/Red_Fuji_southern_wind_clear_morning.jpg/640px-Red_Fuji_southern_wind_clear_morning.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/5/57/Red_Fuji_southern_wind_clear_morning.jpg/2560px-Red_Fuji_southern_wind_clear_morning.jpg".into(),
        },
        WallpaperEntry {
            id: "water-lilies".into(),
            title: "Water Lilies".into(),
            artist: "Claude Monet".into(),
            category: "Nature".into(),
            kind: "painting".into(),
            resolution: "2560×1440".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/a/aa/Claude_Monet_-_Water_Lilies_-_1906%2C_Ryerson.jpg/640px-Claude_Monet_-_Water_Lilies_-_1906%2C_Ryerson.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/a/aa/Claude_Monet_-_Water_Lilies_-_1906%2C_Ryerson.jpg/2560px-Claude_Monet_-_Water_Lilies_-_1906%2C_Ryerson.jpg".into(),
        },
        WallpaperEntry {
            id: "the-kiss".into(),
            title: "The Kiss".into(),
            artist: "Gustav Klimt".into(),
            category: "Top".into(),
            kind: "painting".into(),
            resolution: "2560×1440".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/4/40/The_Kiss_-_Gustav_Klimt_-_Google_Cultural_Institute.jpg/640px-The_Kiss_-_Gustav_Klimt_-_Google_Cultural_Institute.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/4/40/The_Kiss_-_Gustav_Klimt_-_Google_Cultural_Institute.jpg/1920px-The_Kiss_-_Gustav_Klimt_-_Google_Cultural_Institute.jpg".into(),
        },
        WallpaperEntry {
            id: "rhone".into(),
            title: "Starry Night Over the Rhône".into(),
            artist: "Vincent van Gogh".into(),
            category: "Space".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/9/94/Starry_Night_Over_the_Rhone.jpg/640px-Starry_Night_Over_the_Rhone.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/9/94/Starry_Night_Over_the_Rhone.jpg/2560px-Starry_Night_Over_the_Rhone.jpg".into(),
        },
        WallpaperEntry {
            id: "almond-blossom".into(),
            title: "Almond Blossom".into(),
            artist: "Vincent van Gogh".into(),
            category: "Nature".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/6/68/Vincent_van_Gogh_-_Almond_blossom_-_Google_Art_Project.jpg/640px-Vincent_van_Gogh_-_Almond_blossom_-_Google_Art_Project.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/6/68/Vincent_van_Gogh_-_Almond_blossom_-_Google_Art_Project.jpg/2560px-Vincent_van_Gogh_-_Almond_blossom_-_Google_Art_Project.jpg".into(),
        },
        WallpaperEntry {
            id: "oxbow".into(),
            title: "The Oxbow".into(),
            artist: "Thomas Cole".into(),
            category: "Forest".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/b/b8/Cole_Thomas_The_Oxbow_%28The_Connecticut_River_near_Northampton_1836%29.jpg/640px-Cole_Thomas_The_Oxbow_%28The_Connecticut_River_near_Northampton_1836%29.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/b/b8/Cole_Thomas_The_Oxbow_%28The_Connecticut_River_near_Northampton_1836%29.jpg/2560px-Cole_Thomas_The_Oxbow_%28The_Connecticut_River_near_Northampton_1836%29.jpg".into(),
        },
        WallpaperEntry {
            id: "wanderer".into(),
            title: "Wanderer above the Sea of Fog".into(),
            artist: "Caspar David Friedrich".into(),
            category: "Mountain".into(),
            kind: "painting".into(),
            resolution: "2560×1440".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/b/b9/Caspar_David_Friedrich_-_Wanderer_above_the_sea_of_fog.jpg/640px-Caspar_David_Friedrich_-_Wanderer_above_the_sea_of_fog.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/b/b9/Caspar_David_Friedrich_-_Wanderer_above_the_sea_of_fog.jpg/1920px-Caspar_David_Friedrich_-_Wanderer_above_the_sea_of_fog.jpg".into(),
        },
        WallpaperEntry {
            id: "sunflowers".into(),
            title: "Sunflowers".into(),
            artist: "Vincent van Gogh".into(),
            category: "Nature".into(),
            kind: "painting".into(),
            resolution: "2560×1440".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/4/46/Vincent_Willem_van_Gogh_127.jpg/640px-Vincent_Willem_van_Gogh_127.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/4/46/Vincent_Willem_van_Gogh_127.jpg/1920px-Vincent_Willem_van_Gogh_127.jpg".into(),
        },
        WallpaperEntry {
            id: "impression-sunrise".into(),
            title: "Impression, Sunrise".into(),
            artist: "Claude Monet".into(),
            category: "Ocean".into(),
            kind: "painting".into(),
            resolution: "3840×2160".into(),
            thumb_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/Monet_-_Impression%2C_Sunrise.jpg/640px-Monet_-_Impression%2C_Sunrise.jpg".into(),
            full_url: "https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/Monet_-_Impression%2C_Sunrise.jpg/2560px-Monet_-_Impression%2C_Sunrise.jpg".into(),
        },
    ]
}

pub async fn search_wallhaven(
    query: &str,
    category: &str,
    sorting: &str,
    page: u32,
) -> Result<Vec<WallpaperEntry>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent("Tishrin/1.0 (https://github.com/tishrin)")
        .build()
        .map_err(|e| e.to_string())?;

    let q_clean = query.trim();
    let effective_q = if !q_clean.is_empty() {
        q_clean.to_string()
    } else {
        match category {
            "All" | "Top" | "New" => String::new(),
            other => other.to_lowercase(),
        }
    };

    let effective_sort = match sorting {
        "random" => "random",
        "new" | "date_added" => "date_added",
        "favorites" => "favorites",
        _ => match category {
            "New" => "date_added",
            _ => "toplist",
        },
    };

    // Wallhaven categories bitmask: General (1) | Anime (1) | People (0) = 110 (or 100 for general)
    let cats = if category.eq_ignore_ascii_case("Anime") {
        "010"
    } else {
        "100"
    };

    let mut params: Vec<(&str, String)> = vec![
        ("categories", cats.into()),
        ("purity", "100".into()), // SFW only
        ("sorting", effective_sort.into()),
        ("atleast", "1920x1080".into()),
        ("ratios", "landscape".into()),
        ("page", page.max(1).to_string()),
    ];
    if effective_sort == "toplist" {
        params.push(("topRange", "1M".into()));
    }
    if !effective_q.is_empty() {
        params.push(("q", effective_q));
    }

    let resp = client
        .get("https://wallhaven.cc/api/v1/search")
        .query(&params)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("Wallhaven returned HTTP {}", resp.status()));
    }

    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let Some(data) = json.get("data").and_then(|v| v.as_array()) else {
        return Ok(Vec::new());
    };

    let entries = data
        .iter()
        .filter_map(|item| {
            let id = item.get("id")?.as_str()?;
            let full_url = item.get("path")?.as_str()?;
            let thumb_url = item
                .get("thumbs")
                .and_then(|t| t.get("large").or_else(|| t.get("original")))
                .and_then(|u| u.as_str())
                .unwrap_or(full_url);
            let res = item
                .get("resolution")
                .and_then(|r| r.as_str())
                .unwrap_or("1920×1080")
                .replace('x', "×");
            let cat_label = item
                .get("category")
                .and_then(|c| c.as_str())
                .unwrap_or("Wallhaven");
            Some(WallpaperEntry {
                id: format!("wh-{id}"),
                title: format!("Wallhaven #{id}"),
                artist: cat_label.to_string(),
                category: if category == "All" { "Top".into() } else { category.into() },
                kind: "wallhaven".into(),
                resolution: res,
                thumb_url: thumb_url.to_string(),
                full_url: full_url.to_string(),
            })
        })
        .collect();

    Ok(entries)
}

pub async fn download_wallpaper(id: &str, url: &str) -> Result<PathBuf, String> {
    let dir = app_data_dir().join("wallpapers");
    let _ = fs::create_dir_all(&dir);
    let safe_id: String = id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let ext = if url.to_lowercase().ends_with(".png") {
        "png"
    } else {
        "jpg"
    };
    let dest = dir.join(format!("{safe_id}.{ext}"));
    if dest.exists() && dest.metadata().map(|m| m.len()).unwrap_or(0) > 10_000 {
        return Ok(dest);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Tishrin/1.0 (https://github.com/tishrin)")
        .build()
        .map_err(|e| e.to_string())?;
    let bytes = client
        .get(url)
        .send()
        .await
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() < 1000 {
        return Err("Wallpaper download returned invalid image".into());
    }
    fs::write(&dest, &bytes).map_err(|e| e.to_string())?;
    Ok(dest)
}

pub fn rss_source_url(source: &str, custom_url: &str) -> String {
    match source {
        "bbc" => "https://feeds.bbci.co.uk/news/world/rss.xml".into(),
        "guardian" => "https://www.theguardian.com/world/rss".into(),
        "verge" => "https://www.theverge.com/rss/index.xml".into(),
        "ars" => "https://feeds.arstechnica.com/arstechnica/index".into(),
        "nasa" => "https://www.nasa.gov/rss/dyn/breaking_news.rss".into(),
        "hn" => "https://hnrss.org/frontpage".into(),
        "custom" if !custom_url.trim().is_empty() => custom_url.trim().to_string(),
        _ => "https://hnrss.org/frontpage".into(),
    }
}

pub fn parse_rss_items(xml: &str, source_label: &str) -> Vec<HeadlineItem> {
    let mut items = Vec::new();
    let item_re = Regex::new(r"(?is)<(?:item|entry)\b[^>]*>(.*?)</(?:item|entry)>").unwrap();
    let title_re = Regex::new(r"(?is)<title[^>]*>(?:<!\[CDATA\[)?(.*?)(?:\]\]>)?</title>").unwrap();
    let link_re = Regex::new(r#"(?is)<link[^>]*href="([^"]+)"|<link[^>]*>(.*?)</link>"#).unwrap();
    let date_re = Regex::new(r"(?is)<(?:pubDate|updated)[^>]*>(.*?)</(?:pubDate|updated)>").unwrap();

    for cap in item_re.captures_iter(xml).take(10) {
        let block = &cap[1];
        let title = title_re
            .captures(block)
            .map(|c| decode_xml(&c[1]).trim().to_string())
            .unwrap_or_default();
        let url = link_re
            .captures(block)
            .and_then(|c| c.get(1).or_else(|| c.get(2)))
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        let published = date_re
            .captures(block)
            .map(|c| c[1].trim().chars().take(16).collect::<String>())
            .unwrap_or_default();
        if !title.is_empty() {
            items.push(HeadlineItem {
                title,
                url,
                source: source_label.to_string(),
                published,
            });
        }
    }
    items
}

fn decode_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

pub async fn fetch_headlines(source: &str, custom_url: &str) -> Vec<HeadlineItem> {
    let url = rss_source_url(source, custom_url);
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(7))
        .user_agent("Tishrin/1.0")
        .build()
    else {
        return Vec::new();
    };
    let Ok(resp) = client.get(&url).send().await else {
        return Vec::new();
    };
    let Ok(body) = resp.text().await else {
        return Vec::new();
    };
    parse_rss_items(&body, source)
}

pub async fn fetch_github_summary(username: &str, token: Option<&str>) -> GithubSummary {
    if username.trim().is_empty() {
        return GithubSummary {
            username: String::new(),
            commits_today: 0,
            recent_days: vec![0, 0, 0, 0, 0, 0, 0],
            open_notifications: 0,
            status: "Set GitHub username in Settings".into(),
        };
    }
    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(7))
        .user_agent("Tishrin/1.0")
        .build()
    {
        Ok(c) => c,
        Err(_) => {
            return GithubSummary {
                username: username.into(),
                commits_today: 0,
                recent_days: vec![0; 7],
                open_notifications: 0,
                status: "Offline".into(),
            }
        }
    };

    let mut req = client.get(format!("https://api.github.com/users/{username}/events/public"));
    if let Some(tok) = token {
        if !tok.trim().is_empty() {
            req = req.bearer_auth(tok.trim());
        }
    }

    let today = chrono::Utc::now().date_naive();
    let mut days = vec![0u32; 7];
    let mut commits_today = 0u32;
    if let Ok(resp) = req.send().await {
        if let Ok(events) = resp.json::<Vec<serde_json::Value>>().await {
            for ev in events {
                if ev["type"].as_str() == Some("PushEvent") {
                    let count = ev["payload"]["commits"]
                        .as_array()
                        .map(|a| a.len() as u32)
                        .unwrap_or(1);
                    if let Some(ts) = ev["created_at"].as_str() {
                        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(ts) {
                            let diff = (today - dt.date_naive()).num_days();
                            if (0..7).contains(&diff) {
                                days[(6 - diff) as usize] += count;
                                if diff == 0 {
                                    commits_today += count;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    GithubSummary {
        username: username.into(),
        commits_today,
        recent_days: days,
        open_notifications: 0,
        status: "ok".into(),
    }
}

pub async fn fetch_crypto_quotes() -> Vec<MarketQuote> {
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(7))
        .user_agent("Tishrin/1.0")
        .build()
    else {
        return Vec::new();
    };
    let Ok(resp) = client
        .get("https://api.coingecko.com/api/v3/simple/price")
        .query(&[
            ("ids", "bitcoin,ethereum,solana"),
            ("vs_currencies", "usd"),
            ("include_24hr_change", "true"),
        ])
        .send()
        .await
    else {
        return Vec::new();
    };
    let Ok(v) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };
    let defs = [
        ("bitcoin", "BTC", "Bitcoin"),
        ("ethereum", "ETH", "Ethereum"),
        ("solana", "SOL", "Solana"),
    ];
    defs.iter()
        .filter_map(|(id, sym, name)| {
            let block = v.get(*id)?;
            Some(MarketQuote {
                symbol: (*sym).into(),
                name: (*name).into(),
                price: block.get("usd")?.as_f64()?,
                change_pct: block.get("usd_24h_change").and_then(|x| x.as_f64()).unwrap_or(0.0),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rss_headlines() {
        let xml = r#"<rss><channel><item><title><![CDATA[Hello &amp; World]]></title><link>https://example.com/1</link><pubDate>Tue, 23 Dec 2026</pubDate></item></channel></rss>"#;
        let items = parse_rss_items(xml, "hn");
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Hello & World");
        assert_eq!(items[0].url, "https://example.com/1");
    }
}
