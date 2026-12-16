// Check for updates: finds the latest GitHub release, downloads its installer
// and runs it. oriole looks for a new version once a week by itself
// (update_schedule.rs holds the rules), but nothing is downloaded or installed
// unless the person asks for it.
//
// It goes through Tauri's updater rather than running the newest .exe the
// GitHub API lists, because the updater checks the installer's signature
// against the public key built into this app. Without that check, anyone who
// could swap a release file would get their code run on this PC.

#[cfg(target_os = "macos")]
mod macos;

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Condvar, Mutex, MutexGuard,
    },
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, Manager, State};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

use crate::{
    activation::Popup,
    clock::{self, Timer},
    desktop, dnd, focus, lock, notifications, settings,
    trace::link_trace,
    update_schedule::{
        next_check_at, should_show_popup, Found, Moment, Saved, INTERVAL, START_DELAY,
    },
    webviews,
};

const FILE: &str = "update-check.json";
/// The longest the schedule sleeps before it looks at the clock again.
const LONGEST_SLEEP: Duration = Duration::from_secs(60 * 60);
/// How long the schedule waits while the popup is open or an update installs.
const BUSY_SLEEP: Duration = Duration::from_secs(60);
/// After turning automatic checks on, so trying the switch sends no request.
const TURN_ON_DELAY: Duration = Duration::from_secs(30);
/// Lets the window settle before the popup appears over it, in milliseconds.
const SETTLE: u64 = 600;
const NOTHING_FOUND: &str = "There is no update to show.";

/// What tauri.conf.json holds until a real key is pasted in (see the README).
const PLACEHOLDER_KEY: &str = "REPLACE_WITH_UPDATER_PUBLIC_KEY";
const NOT_SET_UP: &str = "Updates aren't set up in this build.";
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
/// The longest the installer waits for the app to tidy up.
const TIDY_UP_TIMEOUT: Duration = Duration::from_secs(5);

/// Who wants to know.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CheckOrigin {
    Manual,
    Background,
}

/// The last answer, and how many there have been, so a check that had to wait
/// for another one can use its result.
#[derive(Default)]
struct Answer {
    count: u64,
    result: Option<Result<UpdateInfo, String>>,
}

#[derive(Default)]
struct Inner {
    saved: Saved,
    /// Automatic checks wait until then.
    not_before: Option<Instant>,
    popup_open: bool,
    /// The popup was asked for while it could not open yet.
    requested: bool,
    /// What the tray menu offers, to know when it has to be rebuilt.
    in_tray: Option<String>,
}

#[derive(Default)]
pub struct Updates {
    /// What the last check found, for the install step.
    found: Mutex<Option<Update>>,
    /// Held during a check, so there is only ever one request at a time.
    checking: tauri::async_runtime::Mutex<()>,
    answer: Mutex<Answer>,
    inner: Mutex<Inner>,
    /// Wakes the schedule after something it depends on has changed.
    changed: Condvar,
    settle: Timer,
    installing: AtomicBool,
    /// The app has shut itself down to make way for the installer.
    closing: AtomicBool,
}

impl Updates {
    fn memory(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn answer(&self) -> MutexGuard<'_, Answer> {
        self.answer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// The answer of a check that finished after the first `count` of them.
    fn answer_after(&self, count: u64) -> Option<Result<UpdateInfo, String>> {
        let answer = self.answer();
        if answer.count == count {
            return None;
        }
        answer.result.clone()
    }

    fn keep(&self, result: &Result<UpdateInfo, String>) {
        let mut answer = self.answer();
        answer.count += 1;
        answer.result = Some(result.clone());
    }

    fn installing(&self) -> bool {
        self.installing.load(Ordering::Acquire)
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    available: bool,
    current: String,
    version: Option<String>,
    notes: Option<String>,
    date: Option<String>,
    size_bytes: Option<u64>,
}

impl UpdateInfo {
    fn found(&self) -> Option<Found> {
        Some(Found {
            version: self.version.clone()?,
            notes: self.notes.clone(),
            date: self.date.clone(),
            size_bytes: self.size_bytes,
        })
    }
}

#[derive(Clone, Serialize)]
struct Available {
    current: String,
    #[serde(flatten)]
    found: Found,
}

/// What Settings, the title bar and the popup draw.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    auto: bool,
    last_checked_ms: Option<u64>,
    available: Option<Available>,
    skipped: Option<String>,
    /// It will open by itself at the next calm moment.
    popup_pending: bool,
    /// Rust has hidden the service page for it.
    popup_open: bool,
    installing: bool,
}

#[derive(Clone, Serialize)]
struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

#[derive(Clone, Copy)]
enum Step {
    Check,
    Install,
}

fn usable_key(key: &str) -> bool {
    let key = key.trim();
    !key.is_empty() && key != PLACEHOLDER_KEY
}

fn set_up(app: &AppHandle) -> bool {
    app.config()
        .plugins
        .0
        .get("updater")
        .and_then(|config| config.get("pubkey")?.as_str())
        .is_some_and(usable_key)
}

/// Whether `version` comes after the one that is running.
fn newer_than<V: std::str::FromStr + PartialOrd>(version: &str, running: &V) -> bool {
    version
        .parse::<V>()
        .is_ok_and(|version| version > *running)
}

/// Adds the updater and starts the weekly check, unless this build has no real
/// key to check downloads with.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let ready = set_up(app);
    let mut saved = settings::path(app, FILE)
        .map(|path| settings::read::<Saved>(&path))
        .unwrap_or_default();
    // It may have been installed since it was found.
    let running = &app.package_info().version;
    saved.found = saved
        .found
        .filter(|found| ready && newer_than(&found.version, running));
    let (interval, start_delay) = timing();
    {
        let updates = app.state::<Updates>();
        let mut inner = updates.memory();
        inner.in_tray = saved.offered().map(|found| found.version.clone());
        inner.saved = saved;
        inner.not_before = Some(Instant::now() + Duration::from_millis(start_delay));
    }
    if ready {
        app.plugin(tauri_plugin_updater::Builder::new().build())?;
        follow_schedule(app, interval);
    } else {
        link_trace!("update checks are off: this build has no updater key");
    }
    Ok(())
}

/// How often to check, and how long to wait after a launch, in milliseconds.
/// Debug builds can shorten both: ORIOLE_UPDATE_INTERVAL_SECS=20.
fn timing() -> (u64, u64) {
    #[cfg(debug_assertions)]
    if let Some(seconds) = std::env::var("ORIOLE_UPDATE_INTERVAL_SECS")
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
    {
        let wait = seconds.clamp(1, INTERVAL / 1000) * 1000;
        return (wait, wait);
    }
    (INTERVAL, START_DELAY)
}

/// The weekly check. One thread, which sleeps until the check is due but never
/// for more than an hour, then asks the rules again. That way the PC sleeping
/// or the clock changing can't make it miss a check or do one twice.
fn follow_schedule(app: &AppHandle, interval: u64) {
    let app = app.clone();
    std::thread::spawn(move || {
        let updates = app.state::<Updates>();
        loop {
            let inner = updates.memory();
            let now = clock::now();
            let held_back = inner.not_before.map_or(Duration::ZERO, |until| {
                until.saturating_duration_since(Instant::now())
            });
            let wait = if inner.popup_open || updates.installing() {
                // What the popup shows must not change while it is open.
                BUSY_SLEEP
            } else {
                let not_before = now + held_back.as_millis() as u64;
                match next_check_at(now, &inner.saved, not_before, interval) {
                    Some(at) => {
                        let left = at.saturating_sub(now);
                        link_trace!("update next check in {} s", left / 1000);
                        LONGEST_SLEEP.min(Duration::from_millis(left))
                    }
                    None => LONGEST_SLEEP,
                }
            };
            if wait.is_zero() {
                drop(inner);
                // A failure is counted and traced, and shown nowhere.
                let _ = tauri::async_runtime::block_on(check(&app, CheckOrigin::Background));
            } else {
                drop(updates.changed.wait_timeout(inner, wait));
            }
        }
    });
}

fn write(app: &AppHandle, saved: &Saved) -> Result<(), String> {
    let path = settings::path(app, FILE)?;
    settings::write(&path, saved).map_err(|error| {
        link_trace!("update settings failed: {error}");
        "Could not save the update setting.".into()
    })
}

/// Changes what is remembered, saves it, and tells everything that shows it.
/// The change stays even if the file can't be written: losing it only means
/// asking again sooner.
fn remember(app: &AppHandle, change: impl FnOnce(&mut Saved)) {
    {
        let updates = app.state::<Updates>();
        let mut inner = updates.memory();
        change(&mut inner.saved);
        if inner.saved.found.is_none() {
            inner.requested = false;
        }
        let _ = write(app, &inner.saved);
        updates.changed.notify_all();
    }
    publish(app);
}

fn state(app: &AppHandle) -> UpdateState {
    let updates = app.state::<Updates>();
    let inner = updates.memory();
    let saved = &inner.saved;
    UpdateState {
        auto: saved.auto,
        last_checked_ms: saved.last_success_ms,
        available: saved.found.clone().map(|found| Available {
            current: app.package_info().version.to_string(),
            found,
        }),
        skipped: saved.skipped.clone(),
        popup_pending: !inner.popup_open && (inner.requested || saved.unseen().is_some()),
        popup_open: inner.popup_open,
        installing: updates.installing(),
    }
}

fn publish(app: &AppHandle) {
    emit(app, "update-state", state(app));
    let changed = {
        let updates = app.state::<Updates>();
        let mut inner = updates.memory();
        let offered = inner.saved.offered().map(|found| found.version.clone());
        let changed = offered != inner.in_tray;
        inner.in_tray = offered;
        changed
    };
    if changed {
        desktop::refresh_tray(app);
    }
}

/// The version the tray menu offers, if there is one.
pub fn offered(app: &AppHandle) -> Option<String> {
    let updates = app.state::<Updates>();
    let inner = updates.memory();
    inner.saved.offered().map(|found| found.version.clone())
}

/// The tray's update item. The window is already open again.
pub fn open_from_tray(app: &AppHandle) {
    if offered(app).is_some() {
        request_popup(app);
    } else {
        // Opens Settings at About and checks there.
        emit(app, "open-update-check", ());
    }
}

/// The update banner was clicked.
pub fn open_from_banner(app: &AppHandle) {
    if desktop::restore(app) {
        request_popup(app);
    }
}

/// Opens the popup as soon as it can: right away, or after unlocking.
fn request_popup(app: &AppHandle) {
    app.state::<Updates>().memory().requested = true;
    came_back(app);
}

/// The person has just come back to oriole, or unlocked it. If an update is
/// waiting to be shown, this is the moment, once the window has settled.
pub fn came_back(app: &AppHandle) {
    let updates = app.state::<Updates>();
    let waiting = {
        let inner = updates.memory();
        inner.requested || inner.saved.unseen().is_some()
    };
    if waiting {
        let handle = app.clone();
        updates
            .settle
            .start(clock::now() + SETTLE, move || show_if_calm(&handle));
    }
}

fn window_visible(app: &AppHandle) -> bool {
    app.get_window("shell")
        .is_some_and(|window| window.is_visible().unwrap_or(false))
}

fn show_if_calm(app: &AppHandle) {
    // Asked before taking the lock: the window answers from the main thread.
    let visible = window_visible(app);
    let active = focus::window_active(app);
    let locked = lock::is_locked(app);
    let dnd = dnd::is_on(app);
    let updates = app.state::<Updates>();
    let inner = updates.memory();
    let moment = Moment {
        locked,
        dnd,
        visible,
        active,
        popup_open: inner.popup_open,
        card_open: app.state::<webviews::ServiceViews>().card_open(),
        installing: updates.installing(),
        requested: inner.requested,
    };
    let show = should_show_popup(moment, &inner.saved);
    drop(inner);
    if show {
        emit(app, "update-popup", ());
    }
}

/// Follows whether the service page is hidden for the popup. Called with the
/// view session held, so locking and opening can't overtake each other.
pub fn popup_changed(app: &AppHandle, open: bool) {
    let updates = app.state::<Updates>();
    let mut inner = updates.memory();
    inner.popup_open = open;
    if open {
        inner.requested = false;
    }
}

/// Locking closed the popup before the person chose anything, so it opens again
/// after unlocking, also if they had opened it themselves.
pub fn popup_interrupted(app: &AppHandle) {
    let updates = app.state::<Updates>();
    let mut inner = updates.memory();
    if std::mem::take(&mut inner.popup_open) {
        inner.requested = true;
    }
}

/// Remembers a check's result, then says so where it is due.
fn record(app: &AppHandle, origin: CheckOrigin, result: &Result<UpdateInfo, String>) {
    let now = clock::now();
    let scheduled = origin == CheckOrigin::Background;
    let found = match result {
        Ok(info) => info.found(),
        // A failed check by hand is shown in Settings and changes nothing.
        Err(_) if !scheduled => return,
        Err(_) => {
            remember(app, |saved| saved.failed(now));
            return;
        }
    };
    let quiet = !scheduled || lock::is_locked(app) || dnd::is_on(app) || window_visible(app);
    let mut announce = None;
    remember(app, |saved| {
        saved.succeeded(found, scheduled, now);
        let version = saved.unseen().map(|found| found.version.clone());
        if !quiet && version.is_some() && version != saved.announced {
            saved.announced.clone_from(&version);
            announce = version;
        }
    });
    // Closed to the tray there is no title bar to notice, so one banner.
    if let Some(version) = announce {
        notifications::show_update(
            app,
            format!("{} {version} is ready", crate::brand::name(app)),
            "See what's new".into(),
        );
    }
}

fn emit<T: Serialize + Clone>(app: &AppHandle, event: &str, payload: T) {
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), event, payload) {
        link_trace!("{event} failed: {error}");
    }
}

/// Plain words for the person. The detail only goes to the trace.
fn explain(error: &Error, step: Step) -> String {
    link_trace!("update failed: {error:?}");
    match error {
        // A reply that isn't JSON is also a decode error, but not an offline one.
        Error::Reqwest(error)
            if !error.is_builder()
                && (!error.is_decode() || error.is_timeout() || matches!(step, Step::Install)) =>
        {
            "Couldn't reach GitHub. Check your connection and try again."
        }
        Error::ReleaseNotFound | Error::TargetNotFound(_) | Error::TargetsNotFound(_) => {
            "No update information was found for the latest release."
        }
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => {
            "The download couldn't be verified, so it wasn't installed."
        }
        _ => match step {
            Step::Check => "Couldn't check for updates.",
            Step::Install => "Couldn't install the update.",
        },
    }
    .into()
}

/// Every check goes through here. One that starts while another is running
/// waits for it and takes its answer, so GitHub is asked once.
async fn check(app: &AppHandle, origin: CheckOrigin) -> Result<UpdateInfo, String> {
    if !set_up(app) {
        return Err(NOT_SET_UP.into());
    }
    let updates = app.state::<Updates>();
    if updates.installing() {
        return Err("The update is already being installed.".into());
    }
    let before = updates.answer().count;
    let turn = updates.checking.lock().await;
    let result = match updates.answer_after(before) {
        Some(result) => result,
        None => {
            let result = request(app, &updates).await;
            updates.keep(&result);
            result
        }
    };
    drop(turn);
    record(app, origin, &result);
    result
}

#[tauri::command]
pub async fn check_for_update(app: AppHandle) -> Result<UpdateInfo, String> {
    check(&app, CheckOrigin::Manual).await
}

/// Asks GitHub for latest.json. Nothing about the person is sent, beyond what
/// any download sends.
async fn request(app: &AppHandle, updates: &Updates) -> Result<UpdateInfo, String> {
    let exiting = app.clone();
    let updater = app
        .updater_builder()
        // For the check only. A download takes as long as it needs, but gives
        // up once the connection goes quiet.
        .timeout(Duration::from_secs(30))
        .configure_client(|client| {
            client
                .connect_timeout(Duration::from_secs(15))
                .read_timeout(Duration::from_secs(60))
        })
        // By default the installer reopens the app with the arguments this
        // copy was started with. After a quiet start at sign-in that would put
        // it back in the tray, so ask for a plain restart instead.
        .restart_after_install(false)
        .installer_arg("/R")
        .on_before_exit(move || tidy_up(&exiting))
        .build()
        .map_err(|error| explain(&error, Step::Check))?;
    let found = updater.check().await;
    // A release without a Mac version is no update for a Mac.
    #[cfg(target_os = "macos")]
    let found = macos::only_for_this_mac(found);
    let found = found
        .map_err(|error| explain(&error, Step::Check))?;
    let info = UpdateInfo {
        available: found.is_some(),
        current: app.package_info().version.to_string(),
        version: found.as_ref().map(|update| update.version.clone()),
        notes: found
            .as_ref()
            .and_then(|update| update.body.as_deref())
            .map(str::trim)
            .filter(|notes| !notes.is_empty())
            .map(str::to_owned),
        date: found
            .as_ref()
            .and_then(|update| update.raw_json.get("pub_date")?.as_str())
            .map(str::to_owned),
        // The updater learns the size only once it downloads, so
        // release-manifest.ps1 writes it into latest.json.
        // That is the Windows installer's. A Mac version has its own, if any.
        #[cfg(not(target_os = "macos"))]
        size_bytes: found
            .as_ref()
            .and_then(|update| update.raw_json.get("size")?.as_u64()),
        #[cfg(target_os = "macos")]
        size_bytes: found.as_ref().and_then(macos::size),
    };
    *updates.found.lock().expect("found update") = found;
    Ok(info)
}

/// Downloads and runs the update the last check found. On success this never
/// returns: the installer closes the app, then opens the new version.
#[tauri::command]
pub async fn install_update(app: AppHandle, updates: State<'_, Updates>) -> Result<(), String> {
    // After a restart oriole remembers the version, but not where to get it.
    let known = updates.found.lock().expect("found update").is_some();
    if !known {
        check(&app, CheckOrigin::Manual).await?;
    }
    let update = updates
        .found
        .lock()
        .expect("found update")
        .clone()
        .ok_or("You already have the latest version.")?;
    if updates.installing.swap(true, Ordering::AcqRel) {
        return Err("The update is already being installed.".into());
    }
    publish(&app);
    #[cfg(target_os = "macos")]
    let result = match macos::can_replace() {
        Ok(()) => download_and_run(&app, update).await,
        Err(message) => Err(message.into()),
    };
    #[cfg(not(target_os = "macos"))]
    let result = download_and_run(&app, update).await;
    updates.installing.store(false, Ordering::Release);
    publish(&app);
    result
}

#[tauri::command]
pub fn update_state(app: AppHandle) -> UpdateState {
    state(&app)
}

#[tauri::command]
pub fn set_auto_update_check(app: AppHandle, on: bool) -> Result<(), String> {
    {
        let updates = app.state::<Updates>();
        let mut inner = updates.memory();
        let saved = Saved {
            auto: on,
            ..inner.saved.clone()
        };
        write(&app, &saved)?;
        inner.saved = saved;
        if on {
            let soon = Instant::now() + TURN_ON_DELAY;
            inner.not_before = Some(inner.not_before.map_or(soon, |until| until.max(soon)));
        }
        updates.changed.notify_all();
    }
    publish(&app);
    Ok(())
}

fn require_found(app: &AppHandle) -> Result<(), String> {
    let updates = app.state::<Updates>();
    let found = updates.memory().saved.found.is_some();
    if found {
        Ok(())
    } else {
        Err(NOTHING_FOUND.into())
    }
}

/// Opens the popup, for the title bar and Settings.
#[tauri::command]
pub fn open_update_popup(app: AppHandle) -> Result<(), String> {
    lock::require_unlocked(&app)?;
    require_found(&app)?;
    emit(&app, "update-popup", ());
    Ok(())
}

/// The shell is about to draw the popup: hides the service page first.
#[tauri::command]
pub async fn update_popup_shown(app: AppHandle) -> Result<(), String> {
    require_found(&app)?;
    webviews::set_popup_open(&app, Popup::Update, true).await?;
    publish(&app);
    Ok(())
}

/// How the popup was closed.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PopupChoice {
    Later,
    Skip,
    /// Esc, or opening something else. The same as Later.
    Dismiss,
}

/// The popup has gone: remembers the choice and shows the service page again.
#[tauri::command]
pub async fn update_popup_closed(app: AppHandle, choice: PopupChoice) -> Result<(), String> {
    let now = clock::now();
    remember(&app, |saved| match choice {
        PopupChoice::Skip => saved.skip(),
        PopupChoice::Later | PopupChoice::Dismiss => saved.put_off(now),
    });
    webviews::set_popup_open(&app, Popup::Update, false).await?;
    publish(&app);
    Ok(())
}

#[tauri::command]
pub fn unskip_update(app: AppHandle) {
    remember(&app, |saved| saved.skipped = None);
}

async fn download_and_run(app: &AppHandle, update: Update) -> Result<(), String> {
    let mut downloaded = 0u64;
    let mut reported: Option<Instant> = None;
    let installer = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                let due = reported.is_none_or(|last| last.elapsed() >= PROGRESS_INTERVAL);
                if due || total == Some(downloaded) {
                    reported = Some(Instant::now());
                    emit(app, "update-progress", Progress { downloaded, total });
                }
            },
            || {},
        )
        .await
        .map_err(|error| explain(&error, Step::Install))?;

    // The signature is good. It is checked once more just before it runs.
    emit(app, "update-installing", ());
    let outcome = tauri::async_runtime::spawn_blocking(move || update.install(installer)).await;
    let message = match outcome {
        Ok(Ok(())) => {
            // The new version is in place, and nothing else will start it.
            #[cfg(target_os = "macos")]
            macos::reopen(app);
            return Ok(());
        }
        Ok(Err(error)) => explain(&error, Step::Install),
        Err(error) => {
            link_trace!("update install stopped: {error}");
            "Couldn't install the update.".into()
        }
    };
    // The installer didn't start, but the app has already shut itself down for
    // it. Start again rather than stay half closed.
    if app.state::<Updates>().closing.load(Ordering::Acquire) {
        app.request_restart();
    }
    Err(message)
}

/// Runs just before the installer starts and the process ends, which skips
/// the usual exit event. Notification hooks belong to the main thread, so the
/// work happens there while this thread waits.
fn tidy_up(app: &AppHandle) {
    app.state::<Updates>()
        .closing
        .store(true, Ordering::Release);
    let (done, finished) = mpsc::channel();
    let main = app.clone();
    let queued = app.run_on_main_thread(move || {
        desktop::exit(&main);
        main.cleanup_before_exit();
        let _ = done.send(());
    });
    if queued.is_err() || finished.recv_timeout(TIDY_UP_TIMEOUT).is_err() {
        link_trace!("the app did not tidy up before the update");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_need_a_real_key() {
        assert!(!usable_key(""));
        assert!(!usable_key("  "));
        assert!(!usable_key(PLACEHOLDER_KEY));
        assert!(usable_key("dW50cnVzdGVkIGNvbW1lbnQ6"));
    }

    #[test]
    fn only_a_later_version_is_still_an_update_after_a_restart() {
        assert!(newer_than("6", &5u32));
        assert!(!newer_than("5", &5u32));
        assert!(!newer_than("soon", &5u32));
    }

    #[test]
    fn a_check_that_waited_takes_the_answer_it_waited_for() {
        let updates = Updates::default();
        let before = updates.answer().count;
        assert!(updates.answer_after(before).is_none());
        updates.keep(&Err("offline".into()));
        assert!(matches!(updates.answer_after(before), Some(Err(error)) if error == "offline"));
        // The next check asks again.
        let next = updates.answer().count;
        assert!(updates.answer_after(next).is_none());
    }

    #[test]
    fn the_shell_names_how_the_popup_closed() {
        for (text, choice) in [
            ("later", PopupChoice::Later),
            ("skip", PopupChoice::Skip),
            ("dismiss", PopupChoice::Dismiss),
        ] {
            let parsed: PopupChoice = serde_json::from_value(text.into()).unwrap();
            assert_eq!(parsed, choice);
        }
    }

    #[test]
    fn failures_read_as_plain_words() {
        assert_eq!(
            explain(&Error::ReleaseNotFound, Step::Check),
            "No update information was found for the latest release."
        );
        let mismatch = Error::SignedVersionMismatch {
            signed: "0.5.0".into(),
            announced: "0.5.1".into(),
        };
        assert_eq!(
            explain(&mismatch, Step::Install),
            "The download couldn't be verified, so it wasn't installed."
        );
        let status = Error::Network("404".into());
        assert_eq!(explain(&status, Step::Check), "Couldn't check for updates.");
        assert_eq!(
            explain(&status, Step::Install),
            "Couldn't install the update."
        );
    }
}
