use crate::models::{InstalledApp, SearchResult};
use regex::Regex;
use std::collections::HashSet;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn index_installed_apps() -> Vec<InstalledApp> {
    let mut apps = Vec::new();
    let mut seen = HashSet::new();

    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        roots.push(PathBuf::from(pd).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        roots.push(PathBuf::from(ad).join("Microsoft\\Windows\\Start Menu\\Programs"));
    }

    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root).max_depth(4).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
                let name = p
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let low = name.to_lowercase();
                if name.is_empty()
                    || low.contains("uninstall")
                    || low.contains("readme")
                    || low.contains("help")
                    || low.contains("license")
                    || seen.contains(&low)
                {
                    continue;
                }
                seen.insert(low);
                apps.push(InstalledApp {
                    id: p.to_string_lossy().to_string(),
                    name,
                    path: p.to_string_lossy().to_string(),
                    kind: "app".into(),
                    icon_data_url: None,
                });
            }
        }
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}

/// Evaluates basic arithmetic + percentage expressions cleanly ("18% of 240", "12 * (3 + 4)", "sqrt(144)").
pub fn evaluate_math(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Handle "X% of Y"
    let pct_re = Regex::new(r"(?i)^(-?\d+(?:\.\d+)?)\s*%\s*of\s*(-?\d+(?:\.\d+)?)$").ok()?;
    if let Some(c) = pct_re.captures(trimmed) {
        let pct: f64 = c[1].parse().ok()?;
        let val: f64 = c[2].parse().ok()?;
        return Some(format_num(pct / 100.0 * val));
    }

    // Normalize sqrt(...) and unicode operators
    let norm = trimmed
        .replace('×', "*")
        .replace('÷', "/")
        .replace('−', "-")
        .replace(',', "");
    let sqrt_re = Regex::new(r"(?i)sqrt\(\s*(-?\d+(?:\.\d+)?)\s*\)").ok()?;
    let norm = sqrt_re
        .replace_all(&norm, |c: &regex::Captures| {
            let v: f64 = c[1].parse().unwrap_or(0.0);
            if v >= 0.0 {
                format!("{}", v.sqrt())
            } else {
                "NaN".into()
            }
        })
        .to_string();

    // Reject plain numbers or queries without any math operator
    if !norm.chars().any(|c| matches!(c, '+' | '-' | '*' | '/' | '^' | '%')) {
        return None;
    }
    if !norm.chars().all(|c| c.is_ascii_digit() || " +-*/.^()%".contains(c)) {
        return None;
    }

    let mut parser = ExprParser::new(&norm);
    let val = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() || !val.is_finite() {
        return None;
    }
    Some(format_num(val))
}

fn format_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 && v.abs() < 1e15 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

struct ExprParser {
    chars: Vec<char>,
    pos: usize,
}

impl ExprParser {
    fn new(s: &str) -> Self {
        Self {
            chars: s.chars().collect(),
            pos: 0,
        }
    }
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    left += self.parse_term()?;
                }
                Some('-') => {
                    self.pos += 1;
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(left)
    }
    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_power()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    left *= self.parse_power()?;
                }
                Some('/') => {
                    self.pos += 1;
                    let r = self.parse_power()?;
                    if r.abs() < 1e-12 {
                        return None;
                    }
                    left /= r;
                }
                Some('%') => {
                    self.pos += 1;
                    let r = self.parse_power()?;
                    if r.abs() < 1e-12 {
                        return None;
                    }
                    left %= r;
                }
                _ => break,
            }
        }
        Some(left)
    }
    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        self.skip_ws();
        if self.peek() == Some('^') {
            self.pos += 1;
            let exp = self.parse_power()?;
            return Some(base.powf(exp));
        }
        Some(base)
    }
    fn parse_unary(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Some(-self.parse_unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_primary(),
        }
    }
    fn parse_primary(&mut self) -> Option<f64> {
        self.skip_ws();
        if self.peek() == Some('(') {
            self.pos += 1;
            let v = self.parse_expr()?;
            self.skip_ws();
            if self.peek() != Some(')') {
                return None;
            }
            self.pos += 1;
            return Some(v);
        }
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() || ch == '.' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return None;
        }
        let num_str: String = self.chars[start..self.pos].iter().collect();
        num_str.parse::<f64>().ok()
    }
}

pub fn parse_command(input: &str) -> Option<SearchResult> {
    let trimmed = input.trim();
    let low = trimmed.to_lowercase();

    // Timer: "timer 10", "timer 10 min", "timer 30s", "timer 1h"
    let timer_re = Regex::new(r"(?i)^(?:timer|t)\s+(\d+)\s*(s|sec|secs|second|seconds|m|min|mins|minute|minutes|h|hr|hrs|hour|hours)?$").ok()?;
    if let Some(c) = timer_re.captures(trimmed) {
        let amount: u64 = c[1].parse().ok()?;
        let unit = c.get(2).map(|m| m.as_str().to_lowercase()).unwrap_or_else(|| "min".into());
        let (secs, label) = if unit.starts_with('s') {
            (amount, format!("{amount} second"))
        } else if unit.starts_with('h') {
            (amount * 3600, format!("{amount} hour"))
        } else {
            (amount * 60, format!("{amount} minute"))
        };
        return Some(SearchResult {
            id: "cmd-timer".into(),
            kind: "command".into(),
            title: format!("Start a {label} timer"),
            subtitle: "Timer".into(),
            action_label: "Start".into(),
            payload: format!("timer:{secs}"),
            icon_data_url: None,
        });
    }

    // Focus: "focus 25"
    let focus_re = Regex::new(r"(?i)^focus(?:\s+(\d+))?(?:\s*(?:m|min|mins))?$").ok()?;
    if let Some(c) = focus_re.captures(trimmed) {
        let mins: u64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(25);
        return Some(SearchResult {
            id: "cmd-focus".into(),
            kind: "command".into(),
            title: format!("Start a {mins} minute focus session"),
            subtitle: "Pomodoro".into(),
            action_label: "Focus".into(),
            payload: format!("focus:{}", mins * 60),
            icon_data_url: None,
        });
    }

    let simple_cmds = [
        ("lock", "Lock PC", "System", "lock", "power:lock"),
        ("sleep", "Sleep PC", "System", "sleep", "power:sleep"),
        ("snip", "Take a screenshot", "Snipping Tool", "snip", "power:snip"),
        ("screenshot", "Take a screenshot", "Snipping Tool", "snip", "power:snip"),
        ("dark", "Switch to Dark mode", "Appearance", "dark", "theme:dark"),
        ("light", "Switch to Light mode", "Appearance", "light", "theme:light"),
        ("wallpaper", "Open Wallpaper picker", "Tishrīn", "open", "panel:wallpaper"),
        ("calendar", "Open Calendar", "Tishrīn", "open", "panel:calendar"),
        ("settings", "Open Tishrīn Settings", "Tishrīn", "open", "panel:settings"),
        ("explorer", "Open Tishrīn Explorer", "Tishrīn", "open", "app:explorer"),
        ("files", "Open Tishrīn Explorer", "Tishrīn", "open", "app:explorer"),
        ("quick", "Open Quick Controls", "Tishrīn", "open", "panel:quick_settings"),
        ("stash", "Open File Stash", "Tishrīn", "open", "panel:home"),
        ("desktop", "Show Desktop", "System", "toggle", "power:desktop"),
        ("trash", "Open Recycle Bin", "System", "open", "power:recycle_bin"),
    ];
    for (kw, title, sub, action, payload) in simple_cmds {
        if kw.starts_with(&low) && low.len() >= 2 {
            return Some(SearchResult {
                id: format!("cmd-{kw}"),
                kind: "command".into(),
                title: title.into(),
                subtitle: sub.into(),
                action_label: action.into(),
                payload: payload.into(),
                icon_data_url: None,
            });
        }
    }
    None
}

pub fn run_search(query: &str, apps: &[InstalledApp]) -> Vec<SearchResult> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    let mut results = Vec::new();

    if let Some(ans) = evaluate_math(q) {
        results.push(SearchResult {
            id: "math-0".into(),
            kind: "math".into(),
            title: ans.clone(),
            subtitle: format!("{q} ="),
            action_label: "Copy".into(),
            payload: ans,
            icon_data_url: None,
        });
    }

    if let Some(cmd) = parse_command(q) {
        results.push(cmd);
    }

    let ql = q.to_lowercase();
    let mut app_matches: Vec<(usize, &InstalledApp)> = apps
        .iter()
        .filter_map(|a| {
            let nl = a.name.to_lowercase();
            if nl.starts_with(&ql) {
                Some((0, a))
            } else if nl.contains(&ql) {
                Some((1, a))
            } else {
                None
            }
        })
        .collect();
    app_matches.sort_by_key(|(rank, a)| (*rank, a.name.len()));
    for (_, a) in app_matches.into_iter().take(6) {
        results.push(SearchResult {
            id: a.id.clone(),
            kind: "app".into(),
            title: a.name.clone(),
            subtitle: "Application".into(),
            action_label: "Open".into(),
            payload: a.path.clone(),
            icon_data_url: a.icon_data_url.clone(),
        });
    }

    // Settings quick links
    let settings = [
        ("Display settings", "ms-settings:display"),
        ("Sound settings", "ms-settings:sound"),
        ("Bluetooth settings", "ms-settings:bluetooth"),
        ("Wi-Fi settings", "ms-settings:network-wifi"),
        ("Windows Update", "ms-settings:windowsupdate"),
        ("Apps & features", "ms-settings:appsfeatures"),
    ];
    for (label, uri) in settings {
        if label.to_lowercase().contains(&ql) {
            results.push(SearchResult {
                id: format!("set-{uri}"),
                kind: "setting".into(),
                title: label.into(),
                subtitle: "Windows Settings".into(),
                action_label: "Open".into(),
                payload: uri.into(),
                icon_data_url: None,
            });
        }
    }

    // Always append web search fallback
    results.push(SearchResult {
        id: "web-google".into(),
        kind: "web".into(),
        title: format!("Search the web for \"{q}\""),
        subtitle: "Google".into(),
        action_label: "Search".into(),
        payload: format!("https://www.google.com/search?q={}", url_encode(q)),
        icon_data_url: None,
    });

    results
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_math_and_percentages() {
        assert_eq!(evaluate_math("18% of 240"), Some("43.2".into()));
        assert_eq!(evaluate_math("12 * (3 + 4)"), Some("84".into()));
        assert_eq!(evaluate_math("sqrt(144) + 8"), Some("20".into()));
        assert_eq!(evaluate_math("10 / 4"), Some("2.5".into()));
        assert_eq!(evaluate_math("spotify"), None);
    }

    #[test]
    fn parses_timer_and_focus_commands() {
        let t = parse_command("timer 10 min").unwrap();
        assert_eq!(t.payload, "timer:600");
        assert_eq!(t.title, "Start a 10 minute timer");

        let f = parse_command("focus 25").unwrap();
        assert_eq!(f.payload, "focus:1500");
    }
}
