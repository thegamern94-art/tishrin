use crate::models::{AiUsageBucket, AiUsageSnapshot};
use crate::win32::windows::list_windows;
use std::collections::HashMap;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn detect_open_ai_app() -> Option<String> {
    let wins = list_windows(false);
    let targets = [
        ("antigravity", "Antigravity"),
        ("cursor", "Cursor"),
        ("claude", "Claude"),
        ("codex", "Codex"),
        ("chatgpt", "ChatGPT"),
        ("opencode", "OpenCode"),
        ("windsurf", "Windsurf"),
        ("ollama", "Ollama"),
    ];
    for w in wins {
        let hay = format!("{} {} {}", w.app_name, w.title, w.exe_path).to_lowercase();
        for (needle, label) in targets {
            if hay.contains(needle) {
                return Some(label.to_string());
            }
        }
    }
    None
}

fn find_agy_bin() -> Option<String> {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = std::path::PathBuf::from(local).join("agy").join("bin").join("agy.exe");
        if p.exists() {
            return Some(p.to_string_lossy().to_string());
        }
    }
    Some("agy".into())
}

pub fn parse_agy_usage_json(raw: &str) -> Option<(Vec<AiUsageBucket>, String)> {
    let val: serde_json::Value = serde_json::from_str(raw.trim()).ok()?;
    if val.get("status").and_then(|s| s.as_str()) != Some("SUCCESS") {
        return None;
    }
    let groups = val.pointer("/command/data/groups")?.as_array()?;
    let mut buckets = Vec::new();
    let mut group_name = String::from("Antigravity");
    for g in groups {
        if let Some(n) = g.get("name").and_then(|x| x.as_str()) {
            group_name = n.to_string();
        }
        if let Some(arr) = g.get("buckets").and_then(|x| x.as_array()) {
            for b in arr {
                let frac = b.get("remaining_fraction").and_then(|x| x.as_f64())?;
                let pct = (frac * 100.0).clamp(0.0, 100.0) as f32;
                let window = b.get("window").and_then(|x| x.as_str()).unwrap_or("");
                let name = b
                    .get("name")
                    .and_then(|x| x.as_str())
                    .unwrap_or(window)
                    .to_string();
                let label = match window {
                    "5h" => "5h".into(),
                    "weekly" => "Weekly".into(),
                    "daily" => "Daily".into(),
                    other if !other.is_empty() => other.to_string(),
                    _ => name.clone(),
                };
                buckets.push(AiUsageBucket {
                    label,
                    name,
                    remaining_percent: pct,
                    reset_time: b.get("reset_time").and_then(|x| x.as_str()).map(|s| s.to_string()),
                    description: b.get("description").and_then(|x| x.as_str()).map(|s| s.to_string()),
                });
            }
        }
    }
    if buckets.is_empty() {
        return None;
    }
    Some((buckets, group_name))
}

fn fetch_antigravity_usage() -> Result<(Vec<AiUsageBucket>, String), String> {
    let bin = find_agy_bin().ok_or_else(|| "agy CLI not found".to_string())?;
    let mut cmd = Command::new(bin);
    cmd.args(["-p", "/usage", "--output-format", "json", "--print-timeout", "8s"]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd.output().map_err(|e| format!("Failed running agy: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    parse_agy_usage_json(&stdout).ok_or_else(|| "No usage buckets returned by agy /usage".into())
}

pub async fn fetch_ai_usage(api_keys: &HashMap<String, String>) -> AiUsageSnapshot {
    let active_ai_app = detect_open_ai_app();
    let updated_at = chrono::Local::now().format("%H:%M").to_string();

    // 1. Official Antigravity CLI (`/usage`) — zero tokens burned, exact live 5h & weekly plan limits
    let agy_res = tokio::task::spawn_blocking(fetch_antigravity_usage).await;
    if let Ok(Ok((buckets, group_name))) = agy_res {
        let primary = buckets
            .iter()
            .find(|b| b.label == "5h")
            .or_else(|| buckets.first());
        let secondary = buckets.iter().find(|b| b.label == "Weekly");
        let rem = primary.map(|b| b.remaining_percent);
        let headline = match primary {
            Some(b) => format!("{}% {}", b.remaining_percent.round() as u32, b.label),
            None => "Antigravity".into(),
        };
        let sublabel = match secondary {
            Some(b) => format!("{}% wk · {}", b.remaining_percent.round() as u32, group_name),
            None => group_name.clone(),
        };
        return AiUsageSnapshot {
            provider: "antigravity".into(),
            app_name: active_ai_app.clone().unwrap_or_else(|| "Antigravity".into()),
            active_ai_app,
            headline,
            sublabel,
            remaining_percent: rem,
            buckets,
            source: "agy /usage".into(),
            updated_at,
            error: None,
        };
    }

    // 2. Fallback: DeepSeek live API balance if configured in Settings -> Connectors
    if let Some(key) = api_keys.get("deepseek").filter(|k| !k.trim().is_empty()) {
        let data = super::connectors::fetch_connector_data("deepseek", key).await;
        if data.ok {
            return AiUsageSnapshot {
                provider: "deepseek".into(),
                app_name: "DeepSeek".into(),
                active_ai_app,
                headline: data.headline,
                sublabel: data.subtitle,
                remaining_percent: None,
                buckets: Vec::new(),
                source: "DeepSeek API".into(),
                updated_at,
                error: None,
            };
        }
    }

    AiUsageSnapshot {
        provider: "none".into(),
        app_name: active_ai_app.clone().unwrap_or_else(|| "AI Usage".into()),
        active_ai_app,
        headline: "Not linked".into(),
        sublabel: "Sign in with agy CLI or add an API key".into(),
        remaining_percent: None,
        buckets: Vec::new(),
        source: "none".into(),
        updated_at,
        error: Some("Run `agy` to sign in, or add a DeepSeek key in Settings → Connectors.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_agy_usage_json() {
        let sample = r#"{"conversation_id":"","status":"SUCCESS","response":"...","duration_seconds":0,"num_turns":0,"usage":{"input_tokens":0,"output_tokens":0,"thinking_tokens":0,"cache_read_tokens":0,"total_tokens":0},"command":{"name":"usage","data":{"description":"...","groups":[{"name":"Gemini Models","buckets":[{"id":"gemini-weekly","name":"Weekly Limit Remaining","description":"Resets in 3 days","window":"weekly","remaining_fraction":0.2897,"reset_time":"2026-12-27T08:46:52Z"},{"id":"gemini-5h","name":"Five Hour Limit Remaining","description":"Resets in 2 hours","window":"5h","remaining_fraction":0.2419,"reset_time":"2026-12-23T20:54:14Z"}]}]}}}"#;
        let (buckets, group) = parse_agy_usage_json(sample).unwrap();
        assert_eq!(group, "Gemini Models");
        assert_eq!(buckets.len(), 2);
        assert_eq!(buckets[0].label, "Weekly");
        assert!((buckets[0].remaining_percent - 28.97).abs() < 0.2);
        assert_eq!(buckets[1].label, "5h");
        assert!((buckets[1].remaining_percent - 24.19).abs() < 0.2);
    }
}
