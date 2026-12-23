use crate::models::CalendarEvent;
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveTime, Weekday};
use regex::Regex;
use uuid::Uuid;

/// Parses natural language quick-add strings like:
/// "Dentist Friday 3pm", "Gym Fri 7am", "Standup tomorrow 9:30am", "Call Mom 14:30"
pub fn parse_natural_event(input: &str, default_date: Option<&str>) -> Option<CalendarEvent> {
    let mut text = input.trim().to_string();
    if text.is_empty() {
        return None;
    }
    let today = Local::now().date_naive();
    let mut date = default_date
        .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .unwrap_or(today);

    // Extract time (e.g. 3pm, 9:30am, 14:30, 7 am)
    let time_re = Regex::new(r"(?i)\b(\d{1,2})(?::(\d{2}))?\s*(am|pm)?\b").ok()?;
    let mut time_str = String::new();
    let mut matched_time_span = None;

    for m in time_re.captures_iter(&text) {
        let full = m.get(0)?;
        let hour_raw: u32 = m[1].parse().ok()?;
        let min_raw: u32 = m.get(2).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        let ampm = m.get(3).map(|x| x.as_str().to_lowercase());
        let is_clock = m.get(2).is_some() || ampm.is_some();
        if !is_clock || min_raw > 59 {
            continue;
        }
        let hour = match ampm.as_deref() {
            Some("pm") if hour_raw < 12 => hour_raw + 12,
            Some("am") if hour_raw == 12 => 0,
            _ if hour_raw <= 23 => hour_raw,
            _ => continue,
        };
        time_str = format!("{hour:02}:{min_raw:02}");
        matched_time_span = Some((full.start(), full.end()));
        break;
    }
    if let Some((s, e)) = matched_time_span {
        text.replace_range(s..e, " ");
    }

    // Extract relative day words
    let lower = text.to_lowercase();
    if let Some(idx) = lower.find("tomorrow") {
        date = today + Duration::days(1);
        text.replace_range(idx..idx + "tomorrow".len(), " ");
    } else if let Some(idx) = lower.find("today") {
        date = today;
        text.replace_range(idx..idx + "today".len(), " ");
    } else {
        let weekdays = [
            ("monday", Weekday::Mon),
            ("mon", Weekday::Mon),
            ("tuesday", Weekday::Tue),
            ("tue", Weekday::Tue),
            ("wednesday", Weekday::Wed),
            ("wed", Weekday::Wed),
            ("thursday", Weekday::Thu),
            ("thu", Weekday::Thu),
            ("friday", Weekday::Fri),
            ("fri", Weekday::Fri),
            ("saturday", Weekday::Sat),
            ("sat", Weekday::Sat),
            ("sunday", Weekday::Sun),
            ("sun", Weekday::Sun),
        ];
        for (name, wd) in weekdays {
            let re = Regex::new(&format!(r"(?i)\b(?:on\s+|next\s+)?{name}\b")).ok()?;
            if let Some(m) = re.find(&text) {
                let mut diff = (wd.num_days_from_monday() as i64)
                    - (today.weekday().num_days_from_monday() as i64);
                if diff <= 0 {
                    diff += 7;
                }
                date = today + Duration::days(diff);
                text.replace_range(m.start()..m.end(), " ");
                break;
            }
        }
    }

    // Strip trailing/leading "at" or punctuation
    let at_re = Regex::new(r"(?i)\s+\bat\s*$").ok()?;
    let title = at_re.replace_all(&text, "").to_string();
    let ws_re = Regex::new(r"\s+").ok()?;
    let title = ws_re.replace_all(title.trim(), " ").trim().to_string();
    if title.is_empty() {
        return None;
    }

    Some(CalendarEvent {
        id: Uuid::new_v4().to_string(),
        title,
        date: date.format("%Y-%m-%d").to_string(),
        time: time_str,
        source: "local".into(),
        color: Some("#c9623c".into()),
        notes: None,
    })
}

/// Returns the next event starting within the next 30 minutes (for the Dynamic Pill meeting state).
pub fn next_upcoming_meeting(events: &[CalendarEvent]) -> Option<(CalendarEvent, i64)> {
    let now = Local::now();
    let today_str = now.format("%Y-%m-%d").to_string();
    let mut best: Option<(CalendarEvent, i64)> = None;

    for ev in events {
        if ev.date != today_str || ev.time.is_empty() {
            continue;
        }
        let Ok(t) = NaiveTime::parse_from_str(&ev.time, "%H:%M") else {
            continue;
        };
        let dt = now.date_naive().and_time(t);
        let diff_mins = (dt - now.naive_local()).num_minutes();
        if (0..=30).contains(&diff_mins) {
            if best.as_ref().map(|(_, m)| diff_mins < *m).unwrap_or(true) {
                best = Some((ev.clone(), diff_mins));
            }
        }
    }
    best
}

/// Minimal ICS parser extracting VEVENT DTSTART/SUMMARY entries.
pub fn parse_ics_events(ics: &str, color: &str) -> Vec<CalendarEvent> {
    let mut events = Vec::new();
    let mut in_event = false;
    let mut summary = String::new();
    let mut date = String::new();
    let mut time = String::new();

    for raw in ics.lines() {
        let line = raw.trim();
        if line == "BEGIN:VEVENT" {
            in_event = true;
            summary.clear();
            date.clear();
            time.clear();
        } else if line == "END:VEVENT" && in_event {
            in_event = false;
            if !summary.is_empty() && !date.is_empty() {
                events.push(CalendarEvent {
                    id: format!("ics-{date}-{time}-{summary}"),
                    title: summary.clone(),
                    date: date.clone(),
                    time: time.clone(),
                    source: "ics".into(),
                    color: Some(color.to_string()),
                    notes: None,
                });
            }
        } else if in_event {
            if let Some(rest) = line.strip_prefix("SUMMARY:") {
                summary = rest.replace("\\,", ",").replace("\\n", " ").trim().to_string();
            } else if line.starts_with("DTSTART") {
                if let Some((_, val)) = line.split_once(':') {
                    let v = val.trim();
                    if v.len() >= 8 {
                        date = format!("{}-{}-{}", &v[0..4], &v[4..6], &v[6..8]);
                    }
                    if let Some(t_idx) = v.find('T') {
                        let tp = &v[t_idx + 1..];
                        if tp.len() >= 4 {
                            time = format!("{}:{}", &tp[0..2], &tp[2..4]);
                        }
                    }
                }
            }
        }
    }
    events
}

pub async fn fetch_ics_feed(url: &str, color: &str) -> Vec<CalendarEvent> {
    let Ok(client) = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
    else {
        return Vec::new();
    };
    let Ok(resp) = client.get(url).send().await else {
        return Vec::new();
    };
    let Ok(body) = resp.text().await else {
        return Vec::new();
    };
    parse_ics_events(&body, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_natural_event_time_and_day() {
        let ev = parse_natural_event("Dentist Friday 3pm", None).unwrap();
        assert_eq!(ev.title, "Dentist");
        assert_eq!(ev.time, "15:00");

        let ev2 = parse_natural_event("Gym Fri 7:30am", None).unwrap();
        assert_eq!(ev2.title, "Gym");
        assert_eq!(ev2.time, "07:30");
    }

    #[test]
    fn parses_ics_vevent() {
        let ics = "BEGIN:VCALENDAR\nBEGIN:VEVENT\nDTSTART:20261224T093000\nSUMMARY:Design review\nEND:VEVENT\nEND:VCALENDAR";
        let events = parse_ics_events(ics, "#5b8def");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].date, "2026-12-24");
        assert_eq!(events[0].time, "09:30");
        assert_eq!(events[0].title, "Design review");
    }
}
