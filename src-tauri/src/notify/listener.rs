use crate::models::NotificationItem;
use regex::Regex;
use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

static SEEN_IDS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

fn seen() -> &'static Mutex<HashSet<String>> {
    SEEN_IDS.get_or_init(|| Mutex::new(HashSet::new()))
}

/// Extracts a 4–8 digit verification / OTP code from notification text
/// strictly locally on-device when paired with auth keywords.
pub fn extract_otp(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let has_keyword = [
        "code",
        "otp",
        "verify",
        "verification",
        "passcode",
        "pin",
        "sign-in",
        "sign in",
        "login",
        "log in",
        "one-time",
        "2fa",
        "auth",
    ]
    .iter()
    .any(|kw| lower.contains(kw));
    if !has_keyword {
        return None;
    }

    // Matches spaced 6-digit codes like "482 913" or "482-913" or contiguous 4..8 digits
    let re_spaced = Regex::new(r"\b(\d{3})[\s\-](\d{3})\b").ok()?;
    if let Some(c) = re_spaced.captures(text) {
        return Some(format!("{} {}", &c[1], &c[2]));
    }
    let re_digits = Regex::new(r"\b(\d{4,8})\b").ok()?;
    for c in re_digits.captures_iter(text) {
        let candidate = &c[1];
        // Ignore obvious years like 2024..2035 unless 6+ digits
        if candidate.len() == 4 {
            if let Ok(year) = candidate.parse::<u32>() {
                if (1990..=2035).contains(&year) {
                    continue;
                }
            }
        }
        if candidate.len() == 6 {
            return Some(format!("{} {}", &candidate[..3], &candidate[3..]));
        }
        return Some(candidate.to_string());
    }
    None
}

#[cfg(windows)]
pub fn poll_windows_notifications(otp_enabled: bool) -> Vec<NotificationItem> {
    use windows::UI::Notifications::{
        KnownNotificationBindings, NotificationKinds, Management::UserNotificationListener,
        Management::UserNotificationListenerAccessStatus,
    };

    let Ok(listener) = UserNotificationListener::Current() else {
        return Vec::new();
    };
    let access = listener
        .RequestAccessAsync()
        .ok()
        .and_then(|op| op.get().ok())
        .unwrap_or(UserNotificationListenerAccessStatus::Unspecified);
    if access != UserNotificationListenerAccessStatus::Allowed {
        return Vec::new();
    }

    let Ok(op) = listener.GetNotificationsAsync(NotificationKinds::Toast) else {
        return Vec::new();
    };
    let Ok(list) = op.get() else {
        return Vec::new();
    };

    let mut fresh = Vec::new();
    let count = list.Size().unwrap_or(0);
    for i in 0..count {
        let Ok(n) = list.GetAt(i) else { continue };
        let id = n.Id().map(|v| v.to_string()).unwrap_or_default();
        if id.is_empty() {
            continue;
        }
        {
            let mut s = seen().lock().unwrap();
            if s.contains(&id) {
                continue;
            }
            s.insert(id.clone());
        }
        let app_name = n
            .AppInfo()
            .ok()
            .and_then(|a| a.DisplayInfo().ok())
            .and_then(|d| d.DisplayName().ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "Windows".into());

        let mut title = String::new();
        let mut body = String::new();
        if let Ok(notif) = n.Notification() {
            if let Ok(visual) = notif.Visual() {
                if let Ok(binding) = visual.GetBinding(&KnownNotificationBindings::ToastGeneric().unwrap()) {
                    if let Ok(texts) = binding.GetTextElements() {
                        if let Ok(t0) = texts.GetAt(0) {
                            title = t0.Text().map(|s| s.to_string()).unwrap_or_default();
                        }
                        if texts.Size().unwrap_or(0) > 1 {
                            if let Ok(t1) = texts.GetAt(1) {
                                body = t1.Text().map(|s| s.to_string()).unwrap_or_default();
                            }
                        }
                    }
                }
            }
        }
        if title.is_empty() && body.is_empty() {
            continue;
        }
        let now = chrono::Utc::now().timestamp_millis();
        let combined = format!("{title} {body}");
        let otp_code = if otp_enabled { extract_otp(&combined) } else { None };
        let otp_expires_ms = otp_code.as_ref().map(|_| now + 120_000);
        fresh.push(NotificationItem {
            id,
            app_name,
            title,
            body,
            timestamp_ms: now,
            otp_code,
            otp_expires_ms,
        });
    }
    fresh
}

#[cfg(not(windows))]
pub fn poll_windows_notifications(_otp_enabled: bool) -> Vec<NotificationItem> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_six_digit_otp_with_keyword() {
        assert_eq!(extract_otp("Your GitHub login code is 482913"), Some("482 913".into()));
        assert_eq!(extract_otp("Verification code: 123-456 expires in 5 min"), Some("123 456".into()));
        assert_eq!(extract_otp("Use 7788 to verify your phone"), Some("7788".into()));
    }

    #[test]
    fn ignores_non_otp_messages_and_years() {
        assert_eq!(extract_otp("Still on for seven? I booked the table"), None);
        assert_eq!(extract_otp("Verify your attendance for 2026 summit"), None);
    }
}
