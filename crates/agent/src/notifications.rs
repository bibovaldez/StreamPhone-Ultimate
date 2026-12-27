//! Desktop notifications capture, categorization, filtering, and feed store
//! (`system.notifications`).

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::spawn_blocking;
use tokio::time::sleep;

use crate::protocol::{Action, DesktopNotification, NotificationFeed};
use crate::App;

pub const SYSTEM_NOTIFICATIONS: &str = "system.notifications";
pub const MAX_ITEMS: usize = 50;
const MAX_KNOWN_IDS: usize = 500;

/// Classifies an application into `("messaging" | "mail" | "app", friendly_name)`.
pub fn classify_app(app_id: &str, display_name: &str) -> (&'static str, String) {
    let combined = format!(
        "{} {}",
        app_id.to_ascii_lowercase(),
        display_name.to_ascii_lowercase()
    );

    let friendly = |fallback: &str| -> String {
        let trimmed = display_name.trim();
        if trimmed.is_empty() {
            fallback.to_owned()
        } else {
            trimmed.to_owned()
        }
    };

    if combined.contains("msteams") || combined.contains("teams") {
        return ("messaging", "Teams".to_owned());
    }
    if combined.contains("slack") {
        return ("messaging", "Slack".to_owned());
    }
    if combined.contains("discord") {
        return ("messaging", "Discord".to_owned());
    }
    if combined.contains("messenger") {
        return ("messaging", "Messenger".to_owned());
    }
    if combined.contains("whatsapp") {
        return ("messaging", "WhatsApp".to_owned());
    }
    if combined.contains("telegram") {
        return ("messaging", "Telegram".to_owned());
    }
    if combined.contains("signal") {
        return ("messaging", "Signal".to_owned());
    }
    if combined.contains("zoom") {
        return ("messaging", "Zoom".to_owned());
    }
    if combined.contains("skype") {
        return ("messaging", "Skype".to_owned());
    }
    if combined.contains("google chat")
        || combined.contains("google.chat")
        || combined.contains("android.messages")
        || combined.contains("google messages")
        || app_id.to_ascii_lowercase().contains("messages")
        || display_name.eq_ignore_ascii_case("messages")
    {
        return ("messaging", friendly("Messages"));
    }

    if combined.contains("outlook") || combined.contains("microsoft.olk") || app_id.eq_ignore_ascii_case("olk.exe") {
        return ("mail", "Outlook".to_owned());
    }
    if combined.contains("thunderbird") {
        return ("mail", "Thunderbird".to_owned());
    }
    if combined.contains("windowscommunicationsapps") || display_name.eq_ignore_ascii_case("mail") {
        return ("mail", "Mail".to_owned());
    }

    let fallback_name = if !display_name.trim().is_empty() {
        display_name.trim().to_owned()
    } else {
        let tail = app_id.rsplit(['\\', '/', '!', '.']).next().unwrap_or(app_id);
        let clean = tail
            .strip_suffix(".exe")
            .or_else(|| tail.strip_suffix(".EXE"))
            .unwrap_or(tail)
            .trim();
        if clean.is_empty() {
            "App".to_owned()
        } else {
            clean.to_owned()
        }
    };

    ("app", fallback_name)
}

fn unescape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';') {
            let entity = &after[..semi];
            let replaced = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16)
                        .ok()
                        .and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => {
                    entity[1..].parse::<u32>().ok().and_then(char::from_u32)
                }
                _ => None,
            };
            if let Some(ch) = replaced {
                out.push(ch);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Extracts `(title, body)` from a Windows toast XML payload.
pub fn parse_toast_xml(xml: &str) -> Option<(String, String)> {
    if xml.trim().is_empty() {
        return None;
    }

    let lower = xml.to_ascii_lowercase();
    let mut lines: Vec<String> = Vec::new();
    let mut cursor = 0usize;

    while let Some(rel_start) = lower[cursor..].find("<text") {
        let tag_start = cursor + rel_start;
        let after_tag = tag_start + 5;
        let next_ch = lower.as_bytes().get(after_tag).copied();
        if !matches!(next_ch, Some(b'>' | b' ' | b'\t' | b'\r' | b'\n' | b'/')) {
            cursor = after_tag;
            continue;
        }
        let Some(rel_gt) = lower[after_tag..].find('>') else {
            break;
        };
        let open_end = after_tag + rel_gt;
        if xml.as_bytes()[open_end.saturating_sub(1)] == b'/' {
            // Self-closing `<text .../>`
            cursor = open_end + 1;
            continue;
        }
        let content_start = open_end + 1;
        let Some(rel_close) = lower[content_start..].find("</text>") else {
            break;
        };
        let content_end = content_start + rel_close;
        let raw = &xml[content_start..content_end];
        let trimmed = raw.trim();
        let inner = trimmed
            .strip_prefix("<![CDATA[")
            .and_then(|s| s.strip_suffix("]]>"))
            .unwrap_or(trimmed);
        let decoded = unescape_xml(inner).trim().to_owned();
        if !decoded.is_empty() {
            lines.push(decoded);
        }
        cursor = content_end + "</text>".len();
    }

    if lines.is_empty() {
        return None;
    }

    let title = lines.remove(0);
    let body = lines.join("\n");
    Some((title, body))
}

#[derive(Default)]
struct Inner {
    items: Vec<DesktopNotification>,
    seen_ids: HashSet<String>,
    dismissed_ids: HashSet<String>,
    dismissed_order: VecDeque<String>,
    listener_status: String,
    latest_seq: u64,
    dnd_active: bool,
    next_push_id: u64,
}

impl Inner {
    fn record_dismissed(&mut self, id: String) {
        if id.starts_with("push:") {
            return;
        }
        if self.dismissed_ids.insert(id.clone()) {
            self.dismissed_order.push_back(id);
            while self.dismissed_ids.len() > MAX_KNOWN_IDS {
                if let Some(oldest) = self.dismissed_order.pop_front() {
                    self.dismissed_ids.remove(&oldest);
                } else {
                    break;
                }
            }
        }
    }
}

pub struct Notifications {
    inner: Mutex<Inner>,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            inner: Mutex::new(Inner {
                listener_status: "unavailable".to_owned(),
                ..Inner::default()
            }),
        }
    }
}

impl Notifications {
    /// Merges newly polled OS notifications into the store, skipping already
    /// seen or dismissed IDs and incrementing `latest_seq` only when genuinely
    /// new unread items arrive.
    pub fn ingest(&self, incoming: Vec<DesktopNotification>, status: &str, dnd_active: bool) {
        let mut inner = self.inner.lock().unwrap();
        inner.listener_status = status.to_owned();
        inner.dnd_active = dnd_active;

        let mut new_unread = false;
        for item in incoming {
            if inner.dismissed_ids.contains(&item.id) || inner.seen_ids.contains(&item.id) {
                continue;
            }
            if !item.read {
                new_unread = true;
            }
            inner.seen_ids.insert(item.id.clone());
            inner.items.push(item);
        }

        inner.items.sort_by(|a, b| b.ts.cmp(&a.ts));
        inner.items.truncate(MAX_ITEMS);

        if inner.seen_ids.len() > MAX_KNOWN_IDS {
            let active: HashSet<String> = inner.items.iter().map(|n| n.id.clone()).collect();
            inner.seen_ids.retain(|id| active.contains(id));
        }

        if new_unread {
            inner.latest_seq = inner.latest_seq.saturating_add(1);
        }
    }

    /// Adds a manual notification pushed via `POST /api/notify` and publishes
    /// the updated `NotificationFeed` immediately.
    pub fn push_manual(&self, app: &App, title: String, body: String, ts: u64) {
        {
            let mut inner = self.inner.lock().unwrap();
            inner.next_push_id = inner.next_push_id.saturating_add(1);
            let id = format!("push:{}", inner.next_push_id);
            inner.seen_ids.insert(id.clone());
            inner.items.insert(
                0,
                DesktopNotification {
                    id,
                    app: "StreamPhone".to_owned(),
                    app_id: "streamphone".to_owned(),
                    category: "app".to_owned(),
                    title,
                    body,
                    ts,
                    read: false,
                    source: "push".to_owned(),
                },
            );
            inner.items.sort_by(|a, b| b.ts.cmp(&a.ts));
            inner.items.truncate(MAX_ITEMS);
            inner.latest_seq = inner.latest_seq.saturating_add(1);
        }
        self.publish(app);
    }

    pub fn feed(&self) -> NotificationFeed {
        let inner = self.inner.lock().unwrap();
        let unread_count = inner.items.iter().filter(|n| !n.read).count();
        NotificationFeed {
            items: inner.items.clone(),
            unread_count,
            listener_status: inner.listener_status.clone(),
            latest_seq: inner.latest_seq,
            dnd_active: inner.dnd_active,
        }
    }

    pub fn publish(&self, app: &App) {
        app.hub.publish(SYSTEM_NOTIFICATIONS, &self.feed());
    }

    /// Handles `notify.*` actions and publishes the updated feed immediately.
    pub fn handle(&self, app: &App, action: &Action) -> Option<Result<(), String>> {
        match action {
            Action::NotifyDismiss { id } => {
                let id_owned = id.clone();
                {
                    let mut inner = self.inner.lock().unwrap();
                    inner.items.retain(|n| n.id != *id);
                    inner.record_dismissed(id_owned.clone());
                }
                if id_owned.starts_with("win:") {
                    if let Ok(handle) = tokio::runtime::Handle::try_current() {
                        handle.spawn_blocking(move || {
                            let _ = crate::platform::dismiss_notification(&id_owned);
                        });
                    }
                }
                self.publish(app);
                Some(Ok(()))
            }
            Action::NotifyMarkRead { id } => {
                {
                    let mut inner = self.inner.lock().unwrap();
                    match id {
                        Some(target) => {
                            if let Some(item) = inner.items.iter_mut().find(|n| n.id == *target) {
                                item.read = true;
                            }
                        }
                        None => {
                            for item in &mut inner.items {
                                item.read = true;
                            }
                        }
                    }
                }
                self.publish(app);
                Some(Ok(()))
            }
            Action::NotifyClear => {
                let win_ids: Vec<String> = {
                    let mut inner = self.inner.lock().unwrap();
                    let mut ids = Vec::new();
                    let drained: Vec<DesktopNotification> = inner.items.drain(..).collect();
                    for item in drained {
                        if item.id.starts_with("win:") {
                            ids.push(item.id.clone());
                        }
                        inner.record_dismissed(item.id);
                    }
                    ids
                };
                if !win_ids.is_empty() {
                    if let Ok(handle) = tokio::runtime::Handle::try_current() {
                        handle.spawn_blocking(move || {
                            for id in win_ids {
                                let _ = crate::platform::dismiss_notification(&id);
                            }
                        });
                    }
                }
                self.publish(app);
                Some(Ok(()))
            }
            _ => None,
        }
    }
}

pub fn spawn(app: Arc<App>) {
    tokio::spawn(notifications_loop(app));
}

async fn notifications_loop(app: Arc<App>) {
    loop {
        sleep(Duration::from_secs(2)).await;
        if !app.hub.has_subscribers(SYSTEM_NOTIFICATIONS) {
            continue;
        }
        if let Ok((items, status, dnd_active)) = spawn_blocking(|| {
            let (items, status) = crate::platform::poll_notifications();
            let dnd = crate::platform::dnd_enabled().unwrap_or(false);
            (items, status, dnd)
        })
        .await
        {
            app.notifications.ingest(items, status, dnd_active);
            app.notifications.publish(&app);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &str, ts: u64, read: bool) -> DesktopNotification {
        DesktopNotification {
            id: id.to_owned(),
            app: "Slack".to_owned(),
            app_id: "com.tinyspeck.slackdesktop".to_owned(),
            category: "messaging".to_owned(),
            title: format!("Title {id}"),
            body: "Hello".to_owned(),
            ts,
            read,
            source: "windows".to_owned(),
        }
    }

    #[test]
    fn classify_app_recognizes_messaging_mail_and_other() {
        assert_eq!(classify_app("MSTeams_8wekyb3d8bbwe!MSTeams", "Microsoft Teams"), ("messaging", "Teams".to_owned()));
        assert_eq!(classify_app("com.tinyspeck.slackdesktop", "Slack"), ("messaging", "Slack".to_owned()));
        assert_eq!(classify_app("com.squirrel.Discord.Discord", "Discord"), ("messaging", "Discord".to_owned()));
        assert_eq!(classify_app("FACEBOOK.317180B0BB486_8xx8rvfyw5nnt!App", "Messenger"), ("messaging", "Messenger".to_owned()));
        assert_eq!(classify_app("5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App", "WhatsApp"), ("messaging", "WhatsApp".to_owned()));
        assert_eq!(classify_app("Telegram.TelegramDesktop", "Telegram Desktop"), ("messaging", "Telegram".to_owned()));
        assert_eq!(classify_app("org.whispersystems.signal", "Signal"), ("messaging", "Signal".to_owned()));
        assert_eq!(classify_app("zoom.us.ZoomVideo", "Zoom"), ("messaging", "Zoom".to_owned()));
        assert_eq!(classify_app("Microsoft.OutlookForWindows_8wekyb3d8bbwe!Microsoft.OutlookforWindows", "Outlook"), ("mail", "Outlook".to_owned()));
        assert_eq!(classify_app("microsoft.windowscommunicationsapps_8wekyb3d8bbwe!microsoft.windowslive.mail", "Mail"), ("mail", "Mail".to_owned()));
        assert_eq!(classify_app("Mozilla.Thunderbird", "Thunderbird"), ("mail", "Thunderbird".to_owned()));
        assert_eq!(classify_app("Code.exe", "Visual Studio Code"), ("app", "Visual Studio Code".to_owned()));
    }

    #[test]
    fn store_dedups_dismisses_marks_read_clears_and_caps_at_50() {
        let store = Notifications::default();

        // Initial ingest with 2 unread items -> latest_seq increments to 1
        store.ingest(vec![sample("n1", 100, false), sample("n2", 200, false)], "active", false);
        let feed = store.feed();
        assert_eq!(feed.items.len(), 2);
        assert_eq!(feed.items[0].id, "n2");
        assert_eq!(feed.unread_count, 2);
        assert_eq!(feed.latest_seq, 1);
        assert_eq!(feed.listener_status, "active");

        // Re-polling the same IDs must NOT increment latest_seq or duplicate
        store.ingest(vec![sample("n1", 100, false), sample("n2", 200, false)], "active", false);
        assert_eq!(store.feed().items.len(), 2);
        assert_eq!(store.feed().latest_seq, 1);

        // Dismiss n2 directly via inner/handle-equivalent logic
        {
            let mut inner = store.inner.lock().unwrap();
            inner.items.retain(|n| n.id != "n2");
            inner.dismissed_ids.insert("n2".to_owned());
        }
        assert_eq!(store.feed().unread_count, 1);

        // Re-polling n2 must NOT resurrect it
        store.ingest(vec![sample("n1", 100, false), sample("n2", 200, false)], "active", false);
        let feed = store.feed();
        assert_eq!(feed.items.len(), 1);
        assert_eq!(feed.items[0].id, "n1");
        assert_eq!(feed.latest_seq, 1);

        // Mark n1 read
        {
            let mut inner = store.inner.lock().unwrap();
            inner.items[0].read = true;
        }
        assert_eq!(store.feed().unread_count, 0);

        // Clear all items and ensure none resurrect
        {
            let mut inner = store.inner.lock().unwrap();
            let drained: Vec<_> = inner.items.drain(..).collect();
            for item in drained {
                inner.dismissed_ids.insert(item.id);
            }
        }
        store.ingest(vec![sample("n1", 100, false), sample("n2", 200, false)], "active", true);
        let feed = store.feed();
        assert!(feed.items.is_empty());
        assert!(feed.dnd_active);
        assert_eq!(feed.latest_seq, 1);

        // Cap at MAX_ITEMS (50)
        let batch: Vec<_> = (0..75).map(|i| sample(&format!("bulk-{i}"), i as u64, false)).collect();
        store.ingest(batch, "active", false);
        let feed = store.feed();
        assert_eq!(feed.items.len(), MAX_ITEMS);
        assert_eq!(feed.items[0].id, "bulk-74");
        assert_eq!(feed.unread_count, MAX_ITEMS);
        assert_eq!(feed.latest_seq, 2);
    }

    #[test]
    fn xml_toast_parser_extracts_title_and_body_safely() {
        let xml = r#"<toast><visual><binding template="ToastGeneric"><text id="1">Alice &amp; Bob</text><text id="2">Line 1 &lt;ok&gt;</text><text>Line 2</text></binding></visual></toast>"#;
        let parsed = parse_toast_xml(xml).unwrap();
        assert_eq!(parsed.0, "Alice & Bob");
        assert_eq!(parsed.1, "Line 1 <ok>\nLine 2");

        let single = r#"<toast><visual><binding><text><![CDATA[Only Title]]></text><text/></binding></visual></toast>"#;
        assert_eq!(parse_toast_xml(single), Some(("Only Title".to_owned(), String::new())));

        assert_eq!(parse_toast_xml(""), None);
        assert_eq!(parse_toast_xml("<toast><visual></visual></toast>"), None);
        assert_eq!(parse_toast_xml("<toast><text>unclosed"), None);
    }

    #[test]
    fn handle_and_push_manual_publish_updated_feed() {
        let dir = std::env::temp_dir().join(format!("sp-notif-test-{}", std::process::id()));
        let app = App {
            hub: crate::hub::Hub::new(),
            config: std::sync::RwLock::new(crate::config::Config::built_in()),
            config_path: dir.join("config.json"),
            port: 47800,
            art: Mutex::new(None),
            kick: tokio::sync::Notify::new(),
            tools: crate::tools::Tools::new(&dir),
            ai: crate::ai::Ai::default(),
            notifications: Notifications::default(),
            latest_ping_ms: Mutex::new(None),
            onair: Mutex::new(crate::OnAirManual::default()),
            discord: crate::discord::Discord::default(),
            pairing: crate::pairing::Pairing::new(&dir),
            tls: None,
            updates: crate::update::Updates::default(),
        };
        app.hub.add_subscriber(SYSTEM_NOTIFICATIONS);
        app.notifications.push_manual(&app, "Build Done".into(), "All good".into(), 1000);
        app.notifications.push_manual(&app, "Alert".into(), "Check logs".into(), 2000);

        let feed = app.notifications.feed();
        assert_eq!(feed.items.len(), 2);
        assert_eq!(feed.unread_count, 2);
        assert_eq!(feed.latest_seq, 2);
        assert!(app.hub.last(SYSTEM_NOTIFICATIONS).is_some());

        let first_id = feed.items[0].id.clone();
        assert!(matches!(app.notifications.handle(&app, &Action::NotifyMarkRead { id: Some(first_id.clone()) }), Some(Ok(()))));
        assert_eq!(app.notifications.feed().unread_count, 1);

        assert!(matches!(app.notifications.handle(&app, &Action::NotifyMarkRead { id: None }), Some(Ok(()))));
        assert_eq!(app.notifications.feed().unread_count, 0);

        assert!(matches!(app.notifications.handle(&app, &Action::NotifyDismiss { id: first_id }), Some(Ok(()))));
        assert_eq!(app.notifications.feed().items.len(), 1);

        assert!(matches!(app.notifications.handle(&app, &Action::NotifyClear), Some(Ok(()))));
        assert!(app.notifications.feed().items.is_empty());

        // Non-notification actions return None
        assert!(app.notifications.handle(&app, &Action::WifiToggle).is_none());
    }

    #[test]
    fn dismissed_ids_evicts_deterministically_fifo_even_with_active_items() {
        let dir = std::env::temp_dir().join(format!("sp-notif-fifo-{}", std::process::id()));
        let app = App {
            hub: crate::hub::Hub::new(),
            config: std::sync::RwLock::new(crate::config::Config::built_in()),
            config_path: dir.join("config.json"),
            port: 47800,
            art: Mutex::new(None),
            kick: tokio::sync::Notify::new(),
            tools: crate::tools::Tools::new(&dir),
            ai: crate::ai::Ai::default(),
            notifications: Notifications::default(),
            latest_ping_ms: Mutex::new(None),
            onair: Mutex::new(crate::OnAirManual::default()),
            discord: crate::discord::Discord::default(),
            pairing: crate::pairing::Pairing::new(&dir),
            tls: None,
            updates: crate::update::Updates::default(),
        };

        // Keep an active item in `inner.items` throughout all dismissals.
        app.notifications.ingest(vec![sample("keep-active", 999_999, false)], "active", false);

        // Dismiss MAX_KNOWN_IDS + 5 OS notifications via NotifyDismiss while `keep-active` stays in `items`.
        for i in 0..(MAX_KNOWN_IDS + 5) {
            let id = format!("win:{i}");
            app.notifications.ingest(vec![sample(&id, i as u64, false)], "active", false);
            let _ = app.notifications.handle(&app, &Action::NotifyDismiss { id });
        }

        // Also dismiss a push:* notification; it must NOT enter dismissed_ids.
        app.notifications.push_manual(&app, "Manual".into(), "Body".into(), 1000);
        let push_id = app
            .notifications
            .feed()
            .items
            .into_iter()
            .find(|n| n.id.starts_with("push:"))
            .unwrap()
            .id;
        let _ = app.notifications.handle(&app, &Action::NotifyDismiss { id: push_id.clone() });

        {
            let inner = app.notifications.inner.lock().unwrap();
            assert!(!inner.items.is_empty(), "keep-active should still be present");
            assert_eq!(inner.dismissed_ids.len(), MAX_KNOWN_IDS);
            assert_eq!(inner.dismissed_order.len(), MAX_KNOWN_IDS);
            assert!(!inner.dismissed_ids.contains(&push_id));
            // Oldest 5 entries (win:0..win:4) were evicted in FIFO order.
            for evicted in 0..5 {
                assert!(!inner.dismissed_ids.contains(&format!("win:{evicted}")));
            }
            // Most recent entry remains tracked.
            assert!(inner.dismissed_ids.contains(&format!("win:{}", MAX_KNOWN_IDS + 4)));
        }

        // Verify NotifyClear also respects MAX_KNOWN_IDS bound and omits push:* IDs.
        app.notifications.push_manual(&app, "Manual 2".into(), "Body".into(), 2000);
        let extra: Vec<_> = (0..20)
            .map(|i| sample(&format!("win:clear-{i}"), 100_000 + i as u64, false))
            .collect();
        app.notifications.ingest(extra, "active", false);
        let _ = app.notifications.handle(&app, &Action::NotifyClear);

        let inner = app.notifications.inner.lock().unwrap();
        assert!(inner.items.is_empty());
        assert_eq!(inner.dismissed_ids.len(), MAX_KNOWN_IDS);
        assert_eq!(inner.dismissed_order.len(), MAX_KNOWN_IDS);
        assert!(inner.dismissed_ids.contains("win:clear-19"));
        assert!(!inner.dismissed_ids.iter().any(|id| id.starts_with("push:")));
    }
}
