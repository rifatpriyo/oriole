// The last notifications oriole received, kept in memory only.
//
// Nothing here may reach a file, a setting, a log line or an error message:
// quitting oriole is what forgets it. The shell is sent the list only while
// oriole is unlocked.

use std::{
    collections::VecDeque,
    sync::{Mutex, MutexGuard},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager, State};

use crate::{lock, services::ServiceAccount};

const EVENT: &str = "history-changed";
const LIMIT: usize = 50;

/// Why no banner was shown for a notification.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Silenced {
    Dnd,
    AlertsOff,
    Focused,
}

/// Who wrote and what, already trimmed. Empty while previews are off.
#[derive(Default)]
pub struct Text {
    pub title: Option<String>,
    pub body: Option<String>,
}

impl Text {
    /// Keeps a notification's text only if previews are on as it arrives.
    pub fn new(previews: bool, read: impl FnOnce() -> (String, String)) -> Self {
        if !previews {
            return Self::default();
        }
        let (title, body) = read();
        Self {
            title: Some(title).filter(|text| !text.is_empty()),
            body: Some(body).filter(|text| !text.is_empty()),
        }
    }
}

// No Debug here, so an entry can't be printed by accident.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    id: u64,
    #[serde(rename = "serviceId")]
    service: ServiceAccount,
    /// Unix time in milliseconds.
    #[serde(rename = "at")]
    at_ms: u64,
    title: Option<String>,
    body: Option<String>,
    silenced: Option<Silenced>,
    read: bool,
}

#[derive(Default)]
struct Entries {
    /// Oldest first.
    list: VecDeque<Entry>,
    last_id: u64,
    /// The newest entry that was there when the panel was last open.
    seen: u64,
}

impl Entries {
    fn add(
        &mut self,
        service: ServiceAccount,
        at_ms: u64,
        text: Text,
        silenced: Option<Silenced>,
        read: bool,
    ) {
        self.last_id += 1;
        self.list.push_back(Entry {
            id: self.last_id,
            service,
            at_ms,
            title: text.title,
            body: text.body,
            silenced,
            read,
        });
        if self.list.len() > LIMIT {
            self.list.pop_front();
        }
    }

    /// Entries that came since the panel was last open, apart from those whose
    /// service has been looked at since.
    fn unseen(&self) -> usize {
        self.list
            .iter()
            .filter(|entry| entry.id > self.seen && !entry.read)
            .count()
    }

    /// Returns whether anything changed, as the rest do.
    fn see(&mut self) -> bool {
        let before = self.unseen();
        self.seen = self.last_id;
        before > 0
    }

    fn read_service(&mut self, service: ServiceAccount) -> bool {
        let mut changed = false;
        for entry in &mut self.list {
            if entry.service == service && !entry.read {
                entry.read = true;
                changed = true;
            }
        }
        changed
    }

    fn read_one(&mut self, id: u64) -> Option<ServiceAccount> {
        let entry = self.list.iter_mut().find(|entry| entry.id == id)?;
        entry.read = true;
        Some(entry.service)
    }

    fn remove(&mut self, gone: impl Fn(&Entry) -> bool) -> bool {
        let before = self.list.len();
        self.list.retain(|entry| !gone(entry));
        self.list.len() != before
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            entries: self.list.iter().rev().cloned().collect(),
            unseen: self.unseen(),
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Snapshot {
    /// Newest first.
    entries: Vec<Entry>,
    unseen: usize,
}

#[derive(Default)]
pub struct History(Mutex<Entries>);

impl History {
    fn lock(&self) -> MutexGuard<'_, Entries> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Makes a change and tells the shell if it changed anything. The list stays
/// locked while it is sent, so two changes can't arrive in the wrong order.
fn change(app: &AppHandle, change: impl FnOnce(&mut Entries) -> bool) {
    let history = app.state::<History>();
    let mut entries = history.lock();
    // While locked the shell gets nothing. It asks for the list after unlocking.
    if change(&mut entries) && !lock::is_locked(app) {
        let sent = app.emit_to(EventTarget::webview("shell"), EVENT, entries.snapshot());
        if sent.is_err() {
            eprintln!("Could not update the notification history.");
        }
    }
}

/// A service raised a notification. `read` means it was on screen at the time.
pub fn record(
    app: &AppHandle,
    service: ServiceAccount,
    text: Text,
    silenced: Option<Silenced>,
    read: bool,
) {
    change(app, |entries| {
        entries.add(service, crate::clock::now(), text, silenced, read);
        true
    });
}

/// The service is on screen in the active window.
pub fn seen(app: &AppHandle, service: ServiceAccount) {
    change(app, |entries| entries.read_service(service));
}

/// The account was taken out of the sidebar. Its entries go with it: there is
/// nothing left for them to open.
pub fn forget(app: &AppHandle, service: ServiceAccount) {
    change(app, |entries| {
        entries.remove(|entry| entry.service == service)
    });
}

#[tauri::command]
pub fn notification_history(
    app: AppHandle,
    history: State<'_, History>,
) -> Result<Snapshot, String> {
    lock::require_unlocked(&app)?;
    Ok(history.lock().snapshot())
}

#[tauri::command]
pub fn mark_history_seen(app: AppHandle) -> Result<(), String> {
    lock::require_unlocked(&app)?;
    change(&app, Entries::see);
    Ok(())
}

/// Marks an entry read and returns its service, which the shell then opens
/// the way it opens any other.
#[tauri::command]
pub fn open_from_history(
    app: AppHandle,
    history: State<'_, History>,
    id: u64,
) -> Result<ServiceAccount, String> {
    lock::require_unlocked(&app)?;
    let service = history
        .lock()
        .list
        .iter()
        .find(|entry| entry.id == id)
        .map(|entry| entry.service)
        .ok_or("That notification isn't in the history any more.")?;
    crate::addons::require(&app, service)
        .map_err(|_| "That service isn't in your sidebar any more.")?;
    change(&app, |entries| entries.read_one(id).is_some());
    Ok(service)
}

#[tauri::command]
pub fn dismiss_history_entry(app: AppHandle, id: u64) -> Result<(), String> {
    lock::require_unlocked(&app)?;
    change(&app, |entries| entries.remove(|entry| entry.id == id));
    Ok(())
}

#[tauri::command]
pub fn clear_notification_history(app: AppHandle) -> Result<(), String> {
    lock::require_unlocked(&app)?;
    change(&app, |entries| entries.remove(|_| true));
    Ok(())
}

/// Debug builds only: ORIOLE_FAKE_NOTIFICATIONS=60 fills the history with made
/// up entries, to see the panel without waiting for messages.
#[cfg(debug_assertions)]
pub fn fill_for_testing(app: &AppHandle) {
    let count = std::env::var("ORIOLE_FAKE_NOTIFICATIONS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .unwrap_or(0);
    let now = crate::clock::now();
    let silenced = [None, None, Some(Silenced::Dnd), Some(Silenced::AlertsOff)];
    use crate::services::Service;
    let services = [
        Service::Discord,
        Service::WhatsApp,
        Service::Gmail,
        Service::Slack,
        Service::Telegram,
    ];
    change(app, |entries| {
        for number in 1..=count {
            let index = number as usize;
            let text = Text::new(number % 4 != 0, || {
                (
                    format!("Test sender {number}"),
                    format!("Made up message {number}, to fill the notification history."),
                )
            });
            entries.add(
                services[index % services.len()].first(),
                now.saturating_sub((count - number) * 37 * 60_000),
                text,
                silenced[index % silenced.len()],
                false,
            );
        }
        count > 0
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::Service;

    const DISCORD: ServiceAccount = Service::Discord.first();
    const SLACK: ServiceAccount = Service::Slack.first();

    fn arrive(entries: &mut Entries, service: ServiceAccount) -> u64 {
        entries.add(service, 1000, Text::default(), None, false);
        entries.last_id
    }

    #[test]
    fn only_the_newest_fifty_are_kept_newest_first() {
        let mut entries = Entries::default();
        for _ in 0..LIMIT + 5 {
            arrive(&mut entries, DISCORD);
        }
        let shown = entries.snapshot().entries;
        assert_eq!(shown.len(), 50);
        assert_eq!((shown[0].id, shown[49].id), (55, 6));
    }

    #[test]
    fn unseen_counts_what_came_since_the_panel_was_open() {
        let mut entries = Entries::default();
        assert!(!entries.see());
        arrive(&mut entries, DISCORD);
        let second = arrive(&mut entries, SLACK);
        assert_eq!(entries.unseen(), 2);
        assert!(entries.see());
        assert_eq!(entries.unseen(), 0);

        let third = arrive(&mut entries, SLACK);
        assert_eq!(entries.unseen(), 1);
        assert!(entries.remove(|entry| entry.id == second));
        assert_eq!(entries.unseen(), 1);
        assert!(entries.remove(|entry| entry.id == third));
        assert_eq!(entries.unseen(), 0);

        // One that arrived on screen needs no attention.
        entries.add(
            DISCORD,
            1000,
            Text::default(),
            Some(Silenced::Focused),
            true,
        );
        assert_eq!(entries.unseen(), 0);
    }

    #[test]
    fn without_previews_no_text_is_read_or_kept() {
        let mut entries = Entries::default();
        let hidden = Text::new(false, || panic!("the text was read"));
        entries.add(DISCORD, 1000, hidden, None, false);
        let shown = Text::new(true, || ("Friend".into(), String::new()));
        entries.add(DISCORD, 1000, shown, None, false);

        let list = entries.snapshot().entries;
        assert!(list[1].title.is_none() && list[1].body.is_none());
        assert_eq!(list[0].title.as_deref(), Some("Friend"));
        assert!(list[0].body.is_none());
    }

    #[test]
    fn looking_at_a_service_reads_its_entries_only() {
        let mut entries = Entries::default();
        let discord = arrive(&mut entries, DISCORD);
        arrive(&mut entries, SLACK);
        arrive(&mut entries, DISCORD);
        assert!(entries.read_service(DISCORD));
        assert!(!entries.read_service(DISCORD));
        let read = |entries: &Entries| -> Vec<bool> {
            entries.list.iter().map(|entry| entry.read).collect()
        };
        assert_eq!(read(&entries), [true, false, true]);
        assert_eq!(entries.unseen(), 1);

        assert_eq!(entries.read_one(2), Some(SLACK));
        assert_eq!(entries.read_one(99), None);
        assert_eq!(read(&entries), [true, true, true]);

        // Taking a service out of the sidebar takes its entries along.
        assert!(entries.remove(|entry| entry.service == DISCORD));
        assert!(entries.list.iter().all(|entry| entry.id != discord));
        assert_eq!(entries.list.len(), 1);
    }

    #[test]
    fn entries_reach_the_shell_under_its_own_names() {
        let mut entries = Entries::default();
        let text = Text::new(true, || ("Friend".into(), "Hello".into()));
        entries.add(SLACK, 1234, text, Some(Silenced::AlertsOff), false);
        assert_eq!(
            serde_json::to_value(entries.snapshot()).unwrap(),
            serde_json::json!({
                "entries": [{
                    "id": 1,
                    "serviceId": "slack",
                    "at": 1234,
                    "title": "Friend",
                    "body": "Hello",
                    "silenced": "alertsOff",
                    "read": false,
                }],
                "unseen": 1,
            })
        );
    }

    #[test]
    fn entries_belong_to_one_account() {
        let second = ServiceAccount::new(Service::Discord, 2).unwrap();
        let mut entries = Entries::default();
        arrive(&mut entries, DISCORD);
        arrive(&mut entries, second);
        assert!(entries.read_service(second));
        assert_eq!(entries.unseen(), 1);
        let shown = serde_json::to_value(entries.snapshot()).unwrap();
        assert_eq!(shown["entries"][0]["serviceId"], "discord-2");
        assert!(entries.remove(|entry| entry.service == second));
        assert_eq!(entries.list[0].service, DISCORD);
    }
}
