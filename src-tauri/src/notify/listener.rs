use crate::models::NotificationItem;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

static SEEN_IDS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
static PRIMED: AtomicBool = AtomicBool::new(false);

fn seen() -> &'static Mutex<HashSet<String>> {
    SEEN_IDS.get_or_init(|| Mutex::new(HashSet::new()))
}

#[cfg(windows)]
pub fn poll_windows_notifications() -> Vec<NotificationItem> {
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
        .and_then(|op| op.join().ok())
        .unwrap_or(UserNotificationListenerAccessStatus::Unspecified);
    if access != UserNotificationListenerAccessStatus::Allowed {
        return Vec::new();
    }

    let Ok(op) = listener.GetNotificationsAsync(NotificationKinds::Toast) else {
        return Vec::new();
    };
    let Ok(list) = op.join() else {
        return Vec::new();
    };

    let is_priming = !PRIMED.swap(true, Ordering::SeqCst);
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
        if is_priming {
            // Seed existing Action Center items silently on launch so old alerts never spam the notch!
            continue;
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
        fresh.push(NotificationItem {
            id,
            app_name,
            title,
            body,
            timestamp_ms: now,
            otp_code: None,
            otp_expires_ms: None,
        });
    }
    fresh
}

#[cfg(windows)]
pub fn notification_access_status() -> &'static str {
    use windows::UI::Notifications::Management::{
        UserNotificationListener, UserNotificationListenerAccessStatus,
    };
    let Ok(listener) = UserNotificationListener::Current() else {
        return "unavailable";
    };
    match listener.GetAccessStatus() {
        Ok(UserNotificationListenerAccessStatus::Allowed) => "allowed",
        Ok(UserNotificationListenerAccessStatus::Denied) => "denied",
        Ok(UserNotificationListenerAccessStatus::Unspecified) => "unspecified",
        _ => "unavailable",
    }
}

#[cfg(not(windows))]
pub fn notification_access_status() -> &'static str {
    "unavailable"
}

#[cfg(windows)]
pub fn remove_windows_notification(id: &str) {
    use windows::UI::Notifications::Management::UserNotificationListener;
    let Ok(num_id) = id.parse::<u32>() else { return };
    if let Ok(listener) = UserNotificationListener::Current() {
        let _ = listener.RemoveNotification(num_id);
    }
}

#[cfg(not(windows))]
pub fn remove_windows_notification(_id: &str) {}

#[cfg(windows)]
pub fn clear_all_windows_notifications() {
    use windows::UI::Notifications::Management::UserNotificationListener;
    if let Ok(listener) = UserNotificationListener::Current() {
        let _ = listener.ClearNotifications();
    }
}

#[cfg(not(windows))]
pub fn clear_all_windows_notifications() {}

#[cfg(not(windows))]
pub fn poll_windows_notifications() -> Vec<NotificationItem> {
    Vec::new()
}
