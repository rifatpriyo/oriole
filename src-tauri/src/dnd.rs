// Do not disturb: no desktop alerts and no sound from service pages, for a set
// time or until it is turned off. Badges and the unread dot keep working, and
// one banner at the end says which services had something new.

use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use tauri::{
    menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Emitter, EventTarget, Manager, State, Window,
};

use crate::{
    chrome::{self, Anchor},
    clock::{self, Timer},
    desktop, notifications,
    services::ServiceAccount,
    settings, webviews,
};

const FILE: &str = "dnd.json";
const EVENT: &str = "dnd-changed";
/// What the dial can be set to, in minutes. The menus offer a few of them.
const SHORTEST: u32 = 5;
const LONGEST: u32 = 12 * 60;
const STEP: u32 = 5;
/// What can be added while it is on.
const EXTENSIONS: [u32; 3] = [15, 30, 60];

/// How long to turn it on for.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(untagged)]
pub enum Length {
    Minutes(u32),
    Named(Named),
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Named {
    /// 8:00 tomorrow, local time.
    Morning,
}

impl Length {
    fn until(self, now: u64) -> Result<u64, String> {
        match self {
            Self::Minutes(minutes)
                if (SHORTEST..=LONGEST).contains(&minutes) && minutes % STEP == 0 =>
            {
                Ok(now + clock::minutes(minutes))
            }
            Self::Minutes(_) => Err("Choose a time from 5 minutes to 12 hours.".into()),
            Self::Named(Named::Morning) => {
                clock::tomorrow_morning().ok_or_else(|| "Could not read the time. Try again.".into())
            }
        }
    }
}

/// dnd.json. Times are Unix milliseconds.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Saved {
    on: bool,
    /// None while on: until it is turned off.
    until: Option<u64>,
    /// When it was turned on, for drawing how much time is left.
    started_at: Option<u64>,
    mute_services: bool,
    /// The last length chosen with the dial, where it starts next time.
    last_minutes: u32,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            on: false,
            until: None,
            started_at: None,
            mute_services: true,
            last_minutes: 60,
        }
    }
}

impl Saved {
    fn expired(&self, now: u64) -> bool {
        self.on && self.until.is_some_and(|until| until <= now)
    }

    /// Compares with the clock, so it is right even before the timer notices.
    fn active(&self, now: u64) -> bool {
        self.on && !self.expired(now)
    }

    fn turned_on(&self, until: Option<u64>, now: u64) -> Self {
        Self {
            on: true,
            until,
            started_at: Some(now),
            ..self.clone()
        }
    }

    fn turned_off(&self) -> Self {
        Self {
            mute_services: self.mute_services,
            last_minutes: self.last_minutes,
            ..Default::default()
        }
    }

    /// Adds time to a timed one, up to 12 hours from now. Anything else stays as
    /// it is, and so does one that already lasts longer, as until tomorrow
    /// morning can.
    fn extended(&self, minutes: u32, now: u64) -> Self {
        let mut updated = self.clone();
        if self.active(now) {
            let latest = now + clock::minutes(LONGEST);
            updated.until = self
                .until
                .map(|until| (until + clock::minutes(minutes)).min(latest).max(until));
        }
        updated
    }

    fn loaded(self, now: u64) -> Self {
        if self.expired(now) {
            self.turned_off()
        } else {
            self
        }
    }
}

#[derive(Default)]
pub struct Dnd {
    saved: Mutex<Saved>,
    /// Accounts that had something new while it was on.
    missed: Mutex<Vec<ServiceAccount>>,
    timer: Timer,
}

impl Dnd {
    fn saved(&self) -> MutexGuard<'_, Saved> {
        self.saved
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn missed(&self) -> MutexGuard<'_, Vec<ServiceAccount>> {
        self.missed
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DndState {
    on: bool,
    until: Option<u64>,
    started_at: Option<u64>,
    /// `until` as Windows writes times, such as "3:45 PM".
    until_label: Option<String>,
    mute_services: bool,
    last_minutes: u32,
}

impl From<&Saved> for DndState {
    fn from(saved: &Saved) -> Self {
        Self {
            on: saved.on,
            until: saved.until,
            started_at: saved.started_at,
            until_label: saved.until.map(clock::short_time),
            mute_services: saved.mute_services,
            last_minutes: saved.last_minutes,
        }
    }
}

pub fn setup(app: &AppHandle) {
    let Ok(path) = settings::path(app, FILE) else {
        return;
    };
    let saved = settings::read::<Saved>(&path);
    let current = saved.clone().loaded(clock::now());
    if current != saved {
        if let Err(error) = settings::write(&path, &current) {
            eprintln!("Could not save Do not disturb. {error}");
        }
    }
    let dnd = app.state::<Dnd>();
    *dnd.saved() = current.clone();
    follow_deadline(app, &dnd, &current);
}

/// Whether alerts are held back right now.
pub fn is_on(app: &AppHandle) -> bool {
    app.state::<Dnd>().saved().active(clock::now())
}

/// Whether service pages should be silent right now.
pub fn mutes_services(app: &AppHandle) -> bool {
    let dnd = app.state::<Dnd>();
    let saved = dnd.saved();
    saved.mute_services && saved.active(clock::now())
}

/// Records that a service had something new, for the banner at the end.
pub fn missed(app: &AppHandle, service: ServiceAccount) {
    let dnd = app.state::<Dnd>();
    let mut missed = dnd.missed();
    if !missed.contains(&service) {
        missed.push(service);
    }
}

fn follow_deadline(app: &AppHandle, dnd: &Dnd, saved: &Saved) {
    match saved.until.filter(|_| saved.on) {
        Some(until) => {
            let app = app.clone();
            dnd.timer.start(until, move || expire(&app));
        }
        None => dnd.timer.cancel(),
    }
}

fn expire(app: &AppHandle) {
    let dnd = app.state::<Dnd>();
    let mut saved = dnd.saved();
    // It may have been extended or turned on again just now.
    if !saved.expired(clock::now()) {
        return;
    }
    let updated = saved.turned_off();
    // It ends even if that can't be saved: the next launch sees that it is over.
    if let Err(error) = write(app, &updated) {
        eprintln!("{error}");
    }
    *saved = updated;
    drop(saved);
    announce(app, true);
}

fn write(app: &AppHandle, saved: &Saved) -> Result<(), String> {
    let path = settings::path(app, FILE)?;
    settings::write(&path, saved).map_err(|_| "Could not save Do not disturb. Try again.".into())
}

/// Saves a change, then keeps it. The lock is held while writing, so two quick
/// changes can't overwrite each other.
fn change(app: &AppHandle, update: impl FnOnce(&Saved, u64) -> Saved) -> Result<(), String> {
    let dnd = app.state::<Dnd>();
    let mut saved = dnd.saved();
    let was_on = saved.on;
    let updated = update(&saved, clock::now());
    write(app, &updated)?;
    follow_deadline(app, &dnd, &updated);
    *saved = updated;
    drop(saved);
    announce(app, was_on);
    Ok(())
}

/// Tells everything that depends on it, after a change.
fn announce(app: &AppHandle, was_on: bool) {
    let dnd = app.state::<Dnd>();
    let state = DndState::from(&*dnd.saved());
    webviews::mute_services(app);
    desktop::refresh_tray(app);
    if was_on != state.on {
        let missed = std::mem::take(&mut *dnd.missed());
        let names: Vec<_> = crate::addons::accounts(app)
            .into_iter()
            .filter(|account| missed.contains(account))
            .map(|account| crate::addons::name(app, account))
            .collect();
        if let Some(body) = summary(&names).filter(|_| !state.on) {
            notifications::show_summary(app, "While Do not disturb was on", body);
        }
    }
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, state) {
        eprintln!("Could not update Do not disturb. {error}");
    }
}

/// "New messages in Gmail 2 and Discord", naming at most three accounts.
fn summary(names: &[impl AsRef<str>]) -> Option<String> {
    let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
    let list = match names.as_slice() {
        [] => return None,
        [one] => (*one).to_owned(),
        [first, second] => format!("{first} and {second}"),
        [first, second, third] => format!("{first}, {second} and {third}"),
        [first, second, third, rest @ ..] => {
            format!("{first}, {second}, {third} and {} more", rest.len())
        }
    };
    Some(format!("New messages in {list}"))
}

/// What a menu item does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Action {
    /// None: until it is turned off.
    On(Option<Length>),
    Off,
    Extend(u32),
}

impl Action {
    const ALL: [(&'static str, Self); 9] = [
        ("dnd-30", Self::On(Some(Length::Minutes(30)))),
        ("dnd-60", Self::On(Some(Length::Minutes(60)))),
        ("dnd-120", Self::On(Some(Length::Minutes(120)))),
        ("dnd-480", Self::On(Some(Length::Minutes(480)))),
        ("dnd-morning", Self::On(Some(Length::Named(Named::Morning)))),
        ("dnd-forever", Self::On(None)),
        ("dnd-off", Self::Off),
        ("dnd-extend-30", Self::Extend(30)),
        ("dnd-extend-60", Self::Extend(60)),
    ];

    fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find_map(|(known, action)| (known == id).then_some(action))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Entry {
    /// A line that only says something.
    Status(String),
    Separator,
    Item(&'static str, &'static str),
}

/// The rail button's menu and the tray's submenu are the same list.
fn entries(saved: &Saved, label: impl Fn(u64) -> String) -> Vec<Entry> {
    use Entry::{Item, Separator, Status};
    if !saved.on {
        return vec![
            Item("dnd-30", "For 30 minutes"),
            Item("dnd-60", "For 1 hour"),
            Item("dnd-120", "For 2 hours"),
            Item("dnd-480", "For 8 hours"),
            Item("dnd-morning", "Until tomorrow morning"),
            Separator,
            Item("dnd-forever", "Until I turn it off"),
        ];
    }
    let mut entries = vec![
        Status(match saved.until {
            Some(until) => format!("On until {}", label(until)),
            None => "On until you turn it off".into(),
        }),
        Separator,
        Item("dnd-off", "Turn off"),
    ];
    if saved.until.is_some() {
        entries.extend([
            Item("dnd-extend-30", "Extend by 30 minutes"),
            Item("dnd-extend-60", "Extend by 1 hour"),
        ]);
    }
    entries
}

type Items = Vec<Box<dyn IsMenuItem<tauri::Wry>>>;

fn items(app: &AppHandle, entries: &[Entry]) -> tauri::Result<Items> {
    entries
        .iter()
        .map(|entry| {
            let item: Box<dyn IsMenuItem<tauri::Wry>> = match entry {
                Entry::Status(text) => Box::new(MenuItem::new(app, text, false, None::<&str>)?),
                Entry::Separator => Box::new(PredefinedMenuItem::separator(app)?),
                Entry::Item(id, text) => {
                    Box::new(MenuItem::with_id(app, *id, text, true, None::<&str>)?)
                }
            };
            Ok(item)
        })
        .collect()
}

fn current_entries(app: &AppHandle) -> Vec<Entry> {
    let dnd = app.state::<Dnd>();
    let saved = dnd.saved().clone();
    entries(&saved.loaded(clock::now()), clock::short_time)
}

/// The tray's submenu.
pub fn tray_submenu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    let items = items(app, &current_entries(app))?;
    let items: Vec<_> = items.iter().map(|item| &**item).collect();
    Submenu::with_items(app, "Do not disturb", true, &items)
}

/// Runs the menu item with this ID, if it is one of ours.
pub fn menu_event(app: &AppHandle, id: &str) {
    let result = match Action::from_id(id) {
        Some(Action::On(length)) => turn_on(app, length, false),
        Some(Action::Off) => turn_off(app),
        Some(Action::Extend(minutes)) => change(app, |saved, now| saved.extended(minutes, now)),
        None => Ok(()),
    };
    if let Err(error) = result {
        eprintln!("{error}");
    }
}

/// Turns it on, or gives it a new end if it is on already. `dial` keeps the
/// length for the next time the dial opens.
fn turn_on(app: &AppHandle, length: Option<Length>, dial: bool) -> Result<(), String> {
    let until = length
        .map(|length| length.until(clock::now()))
        .transpose()?;
    change(app, |saved, now| {
        let mut updated = saved.turned_on(until, now);
        if let (true, Some(Length::Minutes(minutes))) = (dial, length) {
            updated.last_minutes = minutes;
        }
        updated
    })
}

fn turn_off(app: &AppHandle) -> Result<(), String> {
    change(app, |saved, _| saved.turned_off())
}

#[tauri::command]
pub fn dnd_state(dnd: State<'_, Dnd>) -> DndState {
    let saved = dnd.saved().clone();
    DndState::from(&saved.loaded(clock::now()))
}

/// Turns it on, or replaces the time that is left. `minutes` is a whole number
/// of five minutes up to 12 hours, "morning" for 8:00 tomorrow, or null for until
/// it is turned off.
#[tauri::command]
pub async fn set_dnd(app: AppHandle, minutes: Option<Length>) -> Result<(), String> {
    turn_on(&app, minutes, true)
}

/// Adds 15, 30 or 60 minutes to the time that is left.
#[tauri::command]
pub async fn dnd_extend(app: AppHandle, minutes: u32) -> Result<(), String> {
    if !EXTENSIONS.contains(&minutes) {
        return Err("Choose one of the listed times.".into());
    }
    change(&app, |saved, now| saved.extended(minutes, now))
}

/// The dial is about to open, or has gone. Like the update popup, it can't float
/// over a service page, so the page hides meanwhile.
#[tauri::command]
pub async fn set_dnd_dial_open(app: AppHandle, open: bool) -> Result<(), String> {
    webviews::set_popup_open(&app, crate::activation::Popup::Dnd, open).await
}

#[tauri::command]
pub async fn dnd_off(app: AppHandle) -> Result<(), String> {
    turn_off(&app)
}

#[tauri::command]
pub async fn set_dnd_mute_services(app: AppHandle, enabled: bool) -> Result<(), String> {
    change(&app, |saved, _| Saved {
        mute_services: enabled,
        ..saved.clone()
    })
}

/// Opens the quick menu beside its rail button, on a right click.
#[tauri::command]
pub fn show_dnd_menu(window: Window, anchor: Anchor) -> Result<(), String> {
    chrome::open_menu(
        window,
        anchor,
        |app| {
            let entries = current_entries(app);
            let items = items(app, &entries)?;
            let items: Vec<_> = items.iter().map(|item| &**item).collect();
            let actions = entries.iter().map(|entry| match entry {
                Entry::Item(id, _) => Some(*id),
                _ => None,
            });
            Ok((Menu::with_items(app, &items)?, actions.collect()))
        },
        menu_event,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_700_000_000_000;

    #[test]
    fn it_starts_off_and_mutes_services_unless_told_not_to() {
        for json in ["{}", r#"{"on":false,"until":null}"#] {
            let saved: Saved = serde_json::from_str(json).unwrap();
            assert!(!saved.active(NOW) && saved.mute_services);
        }
        let saved: Saved = serde_json::from_str(r#"{"muteServices":false}"#).unwrap();
        assert!(!saved.mute_services);
    }

    #[test]
    fn a_time_that_passed_while_oriole_was_closed_is_over_on_launch() {
        let saved = Saved::default().turned_on(Some(NOW + 1), NOW);
        assert!(saved.active(NOW));
        assert_eq!(saved.clone().loaded(NOW), saved);
        assert!(!saved.active(NOW + 1));
        assert_eq!(saved.loaded(NOW + 1), Saved::default());
    }

    #[test]
    fn until_i_turn_it_off_never_expires() {
        let saved = Saved::default().turned_on(None, NOW);
        assert!(saved.active(u64::MAX));
        assert_eq!(saved.clone().loaded(u64::MAX), saved);
        assert_eq!(saved.extended(30, NOW), saved);
        assert_eq!(saved.turned_off(), Saved::default());
    }

    #[test]
    fn turning_it_on_again_replaces_the_time_and_extending_adds_to_it() {
        let first = Saved::default().turned_on(Some(NOW + 1_000), NOW);
        let second = first.turned_on(Some(NOW + 9_000), NOW + 500);
        assert_eq!(second.until, Some(NOW + 9_000));
        assert_eq!(second.started_at, Some(NOW + 500));
        let longer = second.extended(30, NOW + 600);
        assert_eq!(longer.until, Some(NOW + 9_000 + 30 * 60_000));
        assert_eq!(longer.started_at, second.started_at);
        // Too late: it is over already.
        assert_eq!(second.extended(30, NOW + 9_000), second);
    }

    #[test]
    fn turning_it_off_keeps_the_mute_setting() {
        let saved = Saved {
            mute_services: false,
            ..Default::default()
        }
        .turned_on(None, NOW);
        assert!(!saved.turned_off().mute_services);
    }

    #[test]
    fn five_minutes_to_twelve_hours_in_steps_of_five_are_accepted() {
        let parse = |json| serde_json::from_str::<Option<Length>>(json);
        assert_eq!(parse("null").unwrap(), None);
        assert_eq!(parse("30").unwrap(), Some(Length::Minutes(30)));
        assert_eq!(
            parse(r#""morning""#).unwrap(),
            Some(Length::Named(Named::Morning))
        );
        assert!(parse(r#""evening""#).is_err());
        for minutes in [5, 30, 45, 60, 120, 240, 480, 715, 720] {
            let until = Length::Minutes(minutes).until(NOW);
            assert_eq!(until, Ok(NOW + u64::from(minutes) * 60_000));
        }
        for minutes in [0, 1, 4, 7, 61, 725, u32::MAX] {
            assert!(Length::Minutes(minutes).until(NOW).is_err(), "{minutes}");
        }
        // The menus only offer lengths that are.
        for (id, action) in Action::ALL {
            if let Action::On(Some(length)) = action {
                assert!(length.until(NOW).is_ok(), "{id}");
            }
        }
    }

    #[test]
    fn extending_stops_at_twelve_hours_from_now_and_never_shortens() {
        let hours = |count: u64| count * 60 * 60_000;
        let timed = |until| Saved::default().turned_on(Some(until), NOW);
        assert_eq!(
            timed(NOW + hours(11)).extended(30, NOW).until,
            Some(NOW + hours(11) + 30 * 60_000)
        );
        let full = timed(NOW + hours(11) + 50 * 60_000).extended(15, NOW);
        assert_eq!(full.until, Some(NOW + hours(12)));
        assert_eq!(full.extended(60, NOW), full);
        // An hour later there is room for an hour again.
        assert_eq!(
            full.extended(60, NOW + hours(1)).until,
            Some(NOW + hours(13))
        );
        let morning = timed(NOW + hours(20));
        assert_eq!(morning.extended(60, NOW), morning);
    }

    #[test]
    fn the_dial_starts_at_an_hour_and_then_where_it_was_left() {
        // As 0.5.5 wrote it.
        let saved: Saved = serde_json::from_str(
            r#"{"on":false,"until":null,"startedAt":null,"muteServices":false}"#,
        )
        .unwrap();
        assert_eq!(saved.last_minutes, 60);
        let chosen = Saved {
            last_minutes: 90,
            ..saved
        };
        assert_eq!(
            chosen.turned_on(None, NOW).turned_off().last_minutes,
            90
        );
        assert_eq!(
            serde_json::to_value(&chosen).unwrap()["lastMinutes"],
            serde_json::json!(90)
        );
    }

    #[test]
    fn the_menu_offers_times_when_off_and_turning_off_when_on() {
        let label = |_: u64| "3:45 PM".to_owned();
        let off = entries(&Saved::default(), label);
        assert_eq!(off.len(), 7);
        assert_eq!(off[0], Entry::Item("dnd-30", "For 30 minutes"));
        assert_eq!(off[6], Entry::Item("dnd-forever", "Until I turn it off"));

        let timed = entries(&Saved::default().turned_on(Some(NOW + 1), NOW), label);
        assert_eq!(timed[0], Entry::Status("On until 3:45 PM".into()));
        assert_eq!(timed.len(), 5);

        let forever = entries(&Saved::default().turned_on(None, NOW), label);
        assert_eq!(forever[0], Entry::Status("On until you turn it off".into()));
        assert_eq!(forever.len(), 3);

        // Every item does something.
        for entry in off.iter().chain(&timed).chain(&forever) {
            if let Entry::Item(id, _) = entry {
                assert!(Action::from_id(id).is_some(), "{id}");
            }
        }
        assert_eq!(Action::from_id("quit"), None);
    }

    #[test]
    fn the_summary_names_three_services_and_counts_the_rest() {
        assert_eq!(summary(&[""; 0]), None);
        for (names, text) in [
            (&["Discord"][..], "New messages in Discord"),
            (&["Discord", "Slack"][..], "New messages in Discord and Slack"),
            (&["A", "B", "C"][..], "New messages in A, B and C"),
            (
                &["A", "B", "C", "D", "E"][..],
                "New messages in A, B, C and 2 more",
            ),
        ] {
            assert_eq!(summary(names).as_deref(), Some(text));
        }
    }
}
