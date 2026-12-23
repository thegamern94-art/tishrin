use crate::models::{AiUsageBucket, AiUsageSnapshot};
use crate::win32::windows::list_windows;
use chrono::{DateTime, Local, Utc};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn detect_open_ai_app() -> (Option<String>, Option<String>) {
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
                let exe = if !w.exe_path.trim().is_empty() { Some(w.exe_path) } else { None };
                return (Some(label.to_string()), exe);
            }
        }
    }
    (None, None)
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

#[derive(Default, Debug, Clone)]
pub struct LocalTokenStats {
    pub sessions_today: u32,
    pub tokens_in: u64,
    pub tokens_cached: u64,
    pub tokens_out: u64,
    pub last_model: Option<String>,
}

/// Sums exact token fields logged in Antigravity's local transcript.jsonl files for today.
pub fn scan_antigravity_tokens_today() -> LocalTokenStats {
    let mut stats = LocalTokenStats::default();
    let Some(home) = dirs::home_dir() else {
        return stats;
    };
    let brain = home.join(".gemini").join("antigravity").join("brain");
    let Ok(entries) = std::fs::read_dir(&brain) else {
        return stats;
    };
    let today = Local::now().date_naive();

    for entry in entries.flatten() {
        let tpath = entry.path().join(".system_generated").join("logs").join("transcript.jsonl");
        if !tpath.is_file() {
            continue;
        }
        // Quick mtime filter so we don't open old conversations
        if let Ok(meta) = std::fs::metadata(&tpath) {
            if let Ok(mod_t) = meta.modified() {
                let dt: DateTime<Local> = mod_t.into();
                if dt.date_naive() < today {
                    continue;
                }
            }
        }
        if accumulate_transcript_tokens(&tpath, today, &mut stats) {
            stats.sessions_today += 1;
        }
    }
    stats
}

fn accumulate_transcript_tokens(
    path: &Path,
    today: chrono::NaiveDate,
    stats: &mut LocalTokenStats,
) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return false;
    };
    let reader = BufReader::new(file);
    let mut touched_today = false;
    for line in reader.lines().map_while(Result::ok) {
        if !line.contains("\"input_tokens\"")
            && !line.contains("\"output_tokens\"")
            && !line.contains("\"cache_read_tokens\"")
        {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if let Some(ts) = v.get("created_at").and_then(|x| x.as_str()) {
            if let Ok(dt) = DateTime::parse_from_rfc3339(ts) {
                if dt.with_timezone(&Local).date_naive() != today {
                    continue;
                }
            }
        }
        let tin = v.get("input_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
        let tcache = v.get("cache_read_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
        let tout = v.get("output_tokens").and_then(|x| x.as_u64()).unwrap_or(0);
        if tin > 0 || tcache > 0 || tout > 0 {
            touched_today = true;
            stats.tokens_in += tin;
            stats.tokens_cached += tcache;
            stats.tokens_out += tout;
            if let Some(m) = v.get("model").and_then(|x| x.as_str()) {
                if !m.trim().is_empty() {
                    stats.last_model = Some(m.to_string());
                }
            }
        }
    }
    touched_today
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
    let (active_ai_app, app_exe_path) = detect_open_ai_app();
    let updated_at = Local::now().format("%H:%M").to_string();

    // Scan local Antigravity token logs & official `agy /usage` concurrently
    let tokens_task = tokio::task::spawn_blocking(scan_antigravity_tokens_today);
    let agy_task = tokio::task::spawn_blocking(fetch_antigravity_usage);
    let local_stats = tokens_task.await.unwrap_or_default();
    let tokens_total = local_stats.tokens_in + local_stats.tokens_cached + local_stats.tokens_out;

    if let Ok(Ok((buckets, group_name))) = agy_task.await {
        let primary = buckets
            .iter()
            .find(|b| b.label == "5h")
            .or_else(|| buckets.first());
        let secondary = buckets.iter().find(|b| b.label == "Weekly");
        let rem = primary.map(|b| b.remaining_percent);
        let headline = match primary {
            Some(b) => format!("{}%", b.remaining_percent.round() as u32),
            None => "AI".into(),
        };
        let sublabel = match secondary {
            Some(b) => format!("{}% wk · {}", b.remaining_percent.round() as u32, group_name),
            None => group_name.clone(),
        };
        let _ = Utc::now();
        return AiUsageSnapshot {
            provider: "antigravity".into(),
            app_name: active_ai_app.clone().unwrap_or_else(|| "Antigravity".into()),
            app_exe_path,
            active_ai_app,
            model_name: local_stats.last_model,
            headline,
            sublabel,
            remaining_percent: rem,
            buckets,
            sessions_today: local_stats.sessions_today,
            tokens_total,
            tokens_in: local_stats.tokens_in,
            tokens_cached: local_stats.tokens_cached,
            tokens_out: local_stats.tokens_out,
            source: "agy /usage".into(),
            updated_at,
            error: None,
        };
    }

    // Fallback: DeepSeek live API balance if configured in Settings -> Connectors
    if let Some(key) = api_keys.get("deepseek").filter(|k| !k.trim().is_empty()) {
        let data = super::connectors::fetch_connector_data("deepseek", key).await;
        if data.ok {
            return AiUsageSnapshot {
                provider: "deepseek".into(),
                app_name: "DeepSeek".into(),
                app_exe_path,
                active_ai_app,
                model_name: None,
                headline: data.headline,
                sublabel: data.subtitle,
                remaining_percent: None,
                buckets: Vec::new(),
                sessions_today: local_stats.sessions_today,
                tokens_total,
                tokens_in: local_stats.tokens_in,
                tokens_cached: local_stats.tokens_cached,
                tokens_out: local_stats.tokens_out,
                source: "DeepSeek API".into(),
                updated_at,
                error: None,
            };
        }
    }

    AiUsageSnapshot {
        provider: "none".into(),
        app_name: active_ai_app.clone().unwrap_or_else(|| "AI Usage".into()),
        app_exe_path,
        active_ai_app,
        model_name: local_stats.last_model,
        headline: "Not linked".into(),
        sublabel: "Sign in with agy CLI or add an API key".into(),
        remaining_percent: None,
        buckets: Vec::new(),
        sessions_today: local_stats.sessions_today,
        tokens_total,
        tokens_in: local_stats.tokens_in,
        tokens_cached: local_stats.tokens_cached,
        tokens_out: local_stats.tokens_out,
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

    #[test]
    fn scans_local_token_counts_from_transcript() {
        let tmp = std::env::temp_dir().join(format!("tishrin_tok_test_{}.jsonl", uuid::Uuid::new_v4()));
        let now_rfc = Local::now().to_rfc3339();
        let line1 = format!(r#"{{"created_at":"{now_rfc}","model":"gemini-4-neon","input_tokens":1200,"cache_read_tokens":5000,"output_tokens":300}}"#);
        let line2 = format!(r#"{{"created_at":"{now_rfc}","input_tokens":800,"cache_read_tokens":0,"output_tokens":150}}"#);
        std::fs::write(&tmp, format!("{line1}\n{line2}\n")).unwrap();
        let mut stats = LocalTokenStats::default();
        let touched = accumulate_transcript_tokens(&tmp, Local::now().date_naive(), &mut stats);
        let _ = std::fs::remove_file(&tmp);
        assert!(touched);
        assert_eq!(stats.tokens_in, 2000);
        assert_eq!(stats.tokens_cached, 5000);
        assert_eq!(stats.tokens_out, 450);
        assert_eq!(stats.last_model.as_deref(), Some("gemini-4-neon"));
    }
}
