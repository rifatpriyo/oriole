// The PIN lock. Rust decides everything: it keeps only a salted hash of the
// PIN, checks attempts, counts them, and hides the services. The shell only
// draws the lock screen.
//
// This is a privacy lock, not encryption. It keeps people who use this PC
// from reading messages in oriole. It does not protect the profile folders.

#[cfg(target_os = "macos")]
mod macos;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex, MutexGuard,
};

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, Manager, State};

use crate::{
    clock::{self, Timer},
    desktop, reset,
    services::ServiceAccount,
    settings, updates, webviews,
};

pub const FILE: &str = "pin.json";
const SETTINGS_FILE: &str = "lock-settings.json";
const EVENT: &str = "lock-changed";

/// What every refused command answers while oriole is locked.
pub const LOCKED: &str = "oriole is locked.";

const PIN_LENGTH: usize = 4;
/// Wrong PINs in a row before the first wait.
const FREE_ATTEMPTS: u32 = 5;
const FIRST_WAIT: u64 = 30_000;
const LONGEST_WAIT: u64 = 15 * 60_000;
/// How long a checked PIN allows choosing a new one.
const CHANGE_WINDOW: u64 = 2 * 60_000;
const AUTO_LOCK_MINUTES: [u32; 4] = [1, 5, 15, 60];

/// The wait after this many wrong PINs in a row: 30 s at the fifth, then
/// twice as long each time, up to 15 minutes.
fn wait_after(failed: u32) -> Option<u64> {
    let extra = failed.checked_sub(FREE_ATTEMPTS)?;
    Some((FIRST_WAIT << extra.min(10)).min(LONGEST_WAIT))
}

fn valid_pin(pin: &str) -> bool {
    pin.len() == PIN_LENGTH && pin.bytes().all(|byte| byte.is_ascii_digit())
}

fn hash_pin(pin: &str) -> Option<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pin.as_bytes(), &salt)
        .ok()
        .map(|hash| hash.to_string())
}

fn matches_hash(pin: &str, hash: &str) -> bool {
    PasswordHash::new(hash).is_ok_and(|hash| {
        Argon2::default()
            .verify_password(pin.as_bytes(), &hash)
            .is_ok()
    })
}

/// pin.json. The PIN itself is never stored.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct SavedPin {
    /// Argon2id, as a PHC string.
    hash: Option<String>,
    /// Wrong PINs in a row.
    failed: u32,
    /// Unix time in milliseconds. No PIN is checked before it.
    locked_until: Option<u64>,
}

impl SavedPin {
    /// A hash that can't be read is the same as no PIN.
    fn readable(mut self) -> Self {
        if !self
            .hash
            .as_deref()
            .is_some_and(|hash| PasswordHash::new(hash).is_ok())
        {
            self.hash = None;
        }
        self
    }

    /// What is left of the current wait. Turning the clock back can't make it
    /// longer than the wait was.
    fn wait(&self, now: u64) -> Option<u64> {
        let left = self.locked_until?.saturating_sub(now);
        (left > 0).then(|| left.min(wait_after(self.failed).unwrap_or(LONGEST_WAIT)))
    }

    /// Checks a PIN and counts the attempt. During a wait nothing is checked.
    fn attempt(&mut self, pin: &str, now: u64) -> Attempt {
        if let Some(left) = self.wait(now) {
            return Attempt::wait(left);
        }
        let Some(hash) = self.hash.as_deref() else {
            return Attempt::default();
        };
        if matches_hash(pin, hash) {
            self.failed = 0;
            self.locked_until = None;
            return Attempt {
                ok: true,
                ..Default::default()
            };
        }
        self.failed = self.failed.saturating_add(1);
        match wait_after(self.failed) {
            Some(wait) => {
                self.locked_until = Some(now + wait);
                Attempt::wait(wait)
            }
            None => Attempt {
                attempts_left: Some(FREE_ATTEMPTS - self.failed),
                ..Default::default()
            },
        }
    }
}

#[derive(Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attempt {
    ok: bool,
    wait_ms: Option<u64>,
    /// Wrong PINs left before a wait.
    attempts_left: Option<u32>,
    /// The service to open once the lock screen has cleared.
    resume: Option<ServiceAccount>,
}

impl Attempt {
    fn wait(left: u64) -> Self {
        Self {
            wait_ms: Some(left),
            attempts_left: Some(0),
            ..Default::default()
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LockSettings {
    /// Minutes away before oriole locks. None: only when oriole starts.
    auto_lock: Option<u32>,
}

impl LockSettings {
    /// When to lock, for someone who left at `since`.
    fn deadline(self, since: u64) -> Option<u64> {
        self.auto_lock.map(|minutes| since + clock::minutes(minutes))
    }
}

#[derive(Default)]
struct Inner {
    pin: SavedPin,
    settings: LockSettings,
    /// Shown again after unlocking: what was open, or what an alert asked for.
    resume: Option<ServiceAccount>,
    /// Until when a new PIN may be chosen without asking for the old one again.
    may_change_until: Option<u64>,
    /// When another app came to the front.
    away_since: Option<u64>,
}

pub struct Lock {
    /// True from the start, and all through PIN setup.
    locked: AtomicBool,
    has_pin: AtomicBool,
    /// Held while a PIN is checked, so attempts can't run side by side.
    inner: Mutex<Inner>,
    away: Timer,
}

impl Default for Lock {
    fn default() -> Self {
        Self {
            locked: AtomicBool::new(true),
            has_pin: AtomicBool::new(false),
            inner: Mutex::default(),
            away: Timer::default(),
        }
    }
}

impl Lock {
    fn data(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn has_pin(&self) -> bool {
        self.has_pin.load(Ordering::Acquire)
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LockState {
    has_pin: bool,
    /// Also true while there is no PIN yet.
    locked: bool,
    wait_ms: Option<u64>,
    /// How long the whole wait is, for drawing what is left of it.
    wait_total_ms: Option<u64>,
    /// A reset could not remove every sign-in yet.
    reset_incomplete: bool,
}

pub fn is_locked(app: &AppHandle) -> bool {
    app.state::<Lock>().locked.load(Ordering::Acquire)
}

/// For commands that show something. Nothing is shown while locked.
pub fn require_unlocked(app: &AppHandle) -> Result<(), String> {
    if is_locked(app) {
        Err(LOCKED.into())
    } else {
        Ok(())
    }
}

/// Whether there is a PIN to lock oriole with.
pub fn has_pin(app: &AppHandle) -> bool {
    app.state::<Lock>().has_pin()
}

/// Whether the tray can offer to lock oriole.
pub fn can_lock(app: &AppHandle) -> bool {
    has_pin(app) && !is_locked(app)
}

pub fn setup(app: &AppHandle) {
    let lock = app.state::<Lock>();
    let mut inner = lock.data();
    if let Ok(path) = settings::path(app, FILE) {
        inner.pin = settings::read::<SavedPin>(&path).readable();
    }
    if let Ok(path) = settings::path(app, SETTINGS_FILE) {
        inner.settings = settings::read(&path);
    }
    lock.has_pin
        .store(inner.pin.hash.is_some(), Ordering::Release);
}

fn save_pin(app: &AppHandle, pin: &SavedPin) -> Result<(), String> {
    let path = settings::path(app, FILE)?;
    settings::write(&path, pin).map_err(|_| "Could not save your PIN. Try again.".into())
}

fn state(app: &AppHandle) -> LockState {
    let lock = app.state::<Lock>();
    let inner = lock.data();
    let wait_ms = inner.pin.wait(clock::now());
    LockState {
        has_pin: lock.has_pin(),
        locked: lock.locked.load(Ordering::Acquire),
        wait_ms,
        wait_total_ms: wait_ms.and_then(|_| wait_after(inner.pin.failed)),
        reset_incomplete: reset::incomplete(app),
    }
}

fn publish(app: &AppHandle) {
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, state(app)) {
        eprintln!("Could not update the lock screen. {error}");
    }
}

/// Locks oriole. Every service is hidden before the shell hears about it, so
/// no page is left above the lock screen.
pub async fn engage(app: &AppHandle) {
    let lock = app.state::<Lock>();
    if !lock.has_pin() || lock.locked.swap(true, Ordering::AcqRel) {
        return;
    }
    {
        let mut inner = lock.data();
        inner.resume = None;
        inner.may_change_until = None;
    }
    let open = webviews::conceal(app).await;
    {
        let mut inner = lock.data();
        // An alert clicked in the meantime is the newer wish.
        inner.resume = inner.resume.or(open);
    }
    desktop::refresh_tray(app);
    publish(app);
}

/// Locks from code that can't wait, such as the tray menu and the shortcut.
pub fn engage_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move { engage(&app).await });
}

/// Unlocks, and returns the service to show again. The shell opens it once
/// its animation is done.
fn release(app: &AppHandle) -> Option<ServiceAccount> {
    let lock = app.state::<Lock>();
    let resume = lock
        .data()
        .resume
        .take()
        .filter(|&service| crate::addons::enabled(app, service));
    lock.locked.store(false, Ordering::Release);
    desktop::refresh_tray(app);
    publish(app);
    updates::came_back(app);
    resume
}

/// Remembers a service an alert asked for, if oriole is locked. Returns false
/// when it isn't, so the caller can open the service now.
pub fn hold_for_unlock(app: &AppHandle, service: ServiceAccount) -> bool {
    if !is_locked(app) {
        return false;
    }
    app.state::<Lock>().data().resume = Some(service);
    true
}

/// Follows whether the person is using oriole. `active` is true while any of
/// its windows is in front. Runs on every foreground change.
pub fn follow_focus(app: &AppHandle, active: bool) {
    let lock = app.state::<Lock>();
    let mut inner = lock.data();
    if active {
        lock.away.cancel();
        // The PC may have slept through the deadline and woken straight into oriole.
        let overdue = inner
            .away_since
            .take()
            .and_then(|since| inner.settings.deadline(since))
            .is_some_and(|deadline| deadline <= clock::now());
        drop(inner);
        if overdue {
            engage_soon(app);
        }
    } else if inner.away_since.is_none() {
        let since = clock::now();
        inner.away_since = Some(since);
        if let Some(deadline) = inner.settings.deadline(since) {
            let app = app.clone();
            lock.away.start(deadline, move || engage_soon(&app));
        }
    }
}

/// Windows itself was locked. oriole follows if it locks while away at all.
#[cfg(any(windows, target_os = "macos"))]
fn session_locked(app: &AppHandle) {
    if app.state::<Lock>().data().settings.auto_lock.is_some() {
        engage_soon(app);
    }
}

/// Follows Windows being locked. Call it on the window's own thread.
#[cfg(windows)]
pub fn watch(app: &AppHandle) {
    use std::sync::OnceLock;
    use windows_sys::Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::RemoteDesktop::{WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION},
        UI::{
            Shell::{DefSubclassProc, SetWindowSubclass},
            WindowsAndMessaging::{WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK},
        },
    };

    /// taskbar.rs uses 1 on the same window.
    const SUBCLASS_ID: usize = 2;
    static APP: OnceLock<AppHandle> = OnceLock::new();

    unsafe extern "system" fn follow(
        window: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        if message == WM_WTSSESSION_CHANGE && wparam == WTS_SESSION_LOCK as usize {
            if let Some(app) = APP.get() {
                session_locked(app);
            }
        }
        DefSubclassProc(window, message, wparam, lparam)
    }

    let Some(hwnd) = app.get_window("shell").and_then(|shell| shell.hwnd().ok()) else {
        return;
    };
    if APP.set(app.clone()).is_err() {
        return;
    }
    let following = unsafe {
        SetWindowSubclass(hwnd.0, Some(follow), SUBCLASS_ID, 0) != 0
            && WTSRegisterSessionNotification(hwnd.0, NOTIFY_FOR_THIS_SESSION) != 0
    };
    if !following {
        eprintln!("Could not follow Windows being locked.");
    }
}

#[cfg(target_os = "macos")]
pub use self::macos::watch;

#[cfg(not(any(windows, target_os = "macos")))]
pub fn watch(_app: &AppHandle) {}

// Checking a PIN takes long enough to notice, so these commands are async:
// they run off the main thread.

#[tauri::command]
pub async fn lock_state(app: AppHandle) -> LockState {
    state(&app)
}

/// Saves a new PIN: the first one, or one chosen right after the current PIN
/// was checked. Saving the first one unlocks oriole and returns the service
/// an alert may have asked for.
#[tauri::command]
pub async fn set_pin(
    app: AppHandle,
    lock: State<'_, Lock>,
    pin: String,
) -> Result<Option<ServiceAccount>, String> {
    if !valid_pin(&pin) {
        return Err("A PIN is 4 digits.".into());
    }
    {
        let mut inner = lock.data();
        if inner.pin.hash.is_some()
            && !inner
                .may_change_until
                .is_some_and(|until| clock::now() < until)
        {
            return Err("Enter your current PIN first.".into());
        }
        let updated = SavedPin {
            hash: Some(hash_pin(&pin).ok_or("Could not save your PIN. Try again.")?),
            ..Default::default()
        };
        save_pin(&app, &updated)?;
        inner.pin = updated;
        inner.may_change_until = None;
        lock.has_pin.store(true, Ordering::Release);
    }
    if is_locked(&app) {
        Ok(release(&app))
    } else {
        Ok(None)
    }
}

/// Checks a PIN, and saves the count so that restarting oriole doesn't reset it.
fn check(app: &AppHandle, lock: &Lock, pin: &str) -> Result<Attempt, String> {
    if !valid_pin(pin) {
        return Err("A PIN is 4 digits.".into());
    }
    let mut inner = lock.data();
    if inner.pin.hash.is_none() {
        return Err("Create a PIN first.".into());
    }
    let before = inner.pin.clone();
    let attempt = inner.pin.attempt(pin, clock::now());
    if inner.pin != before {
        if let Err(error) = save_pin(app, &inner.pin) {
            eprintln!("{error}");
        }
    }
    Ok(attempt)
}

#[tauri::command]
pub async fn unlock(
    app: AppHandle,
    lock: State<'_, Lock>,
    pin: String,
) -> Result<Attempt, String> {
    let mut attempt = check(&app, &lock, &pin)?;
    if attempt.ok {
        attempt.resume = release(&app);
    }
    Ok(attempt)
}

#[tauri::command]
pub async fn lock_now(app: AppHandle) -> Result<(), String> {
    if !app.state::<Lock>().has_pin() {
        return Err("Create a PIN first.".into());
    }
    engage(&app).await;
    Ok(())
}

/// The first step of Change PIN. A correct PIN allows `set_pin` for a while.
#[tauri::command]
pub async fn verify_current_pin(
    app: AppHandle,
    lock: State<'_, Lock>,
    pin: String,
) -> Result<Attempt, String> {
    require_unlocked(&app)?;
    let attempt = check(&app, &lock, &pin)?;
    if attempt.ok {
        lock.data().may_change_until = Some(clock::now() + CHANGE_WINDOW);
    }
    Ok(attempt)
}

/// Forgot PIN: signs out of every service. WebView2 holds the profiles open,
/// so the next launch does the deleting (see reset.rs).
#[tauri::command]
pub async fn reset_pin_and_sign_out(app: AppHandle) -> Result<(), String> {
    reset::schedule_everything(&app)?;
    app.request_restart();
    Ok(())
}

#[tauri::command]
pub fn lock_settings(lock: State<'_, Lock>) -> LockSettings {
    lock.data().settings
}

#[tauri::command]
pub fn set_auto_lock(
    app: AppHandle,
    lock: State<'_, Lock>,
    minutes: Option<u32>,
) -> Result<(), String> {
    if minutes.is_some_and(|minutes| !AUTO_LOCK_MINUTES.contains(&minutes)) {
        return Err("Choose one of the listed times.".into());
    }
    let path = settings::path(&app, SETTINGS_FILE)?;
    let mut inner = lock.data();
    let updated = LockSettings { auto_lock: minutes };
    settings::write(&path, &updated).map_err(|_| "Could not save the lock setting.")?;
    inner.settings = updated;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_starts_at_the_fifth_wrong_pin_and_doubles_to_fifteen_minutes() {
        for failed in 0..5 {
            assert_eq!(wait_after(failed), None);
        }
        let seconds: Vec<_> = (5..12).map(|n| wait_after(n).unwrap() / 1000).collect();
        assert_eq!(seconds, [30, 60, 120, 240, 480, 900, 900]);
        assert_eq!(wait_after(u32::MAX), Some(LONGEST_WAIT));
    }

    #[test]
    fn a_pin_is_exactly_four_ascii_digits() {
        assert!(valid_pin("0000") && valid_pin("1234"));
        for pin in ["", "123", "12345", "12a4", " 123", "12.4", "١٢٣٤", "１２３４"] {
            assert!(!valid_pin(pin), "{pin}");
        }
    }

    #[test]
    fn the_hash_is_salted_argon2id_and_only_the_same_pin_matches() {
        let hash = hash_pin("1234").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert_ne!(hash, hash_pin("1234").unwrap());
        assert!(matches_hash("1234", &hash));
        assert!(!matches_hash("1235", &hash));
        assert!(!matches_hash("1234", "not a hash"));
    }

    fn saved(pin: &str) -> SavedPin {
        SavedPin {
            hash: hash_pin(pin),
            ..Default::default()
        }
    }

    #[test]
    fn attempts_count_down_then_wait_and_a_correct_pin_starts_over() {
        let mut pin = saved("1234");
        let mut now = 1_000_000;
        for left in [4, 3, 2, 1] {
            let attempt = pin.attempt("0000", now);
            assert_eq!((attempt.ok, attempt.attempts_left), (false, Some(left)));
            assert_eq!(attempt.wait_ms, None);
        }
        assert_eq!(pin.attempt("0000", now).wait_ms, Some(30_000));

        // Even the right PIN isn't checked during the wait, and nothing is counted.
        now += 10_000;
        let early = pin.attempt("1234", now);
        assert_eq!((early.ok, early.wait_ms), (false, Some(20_000)));
        assert_eq!(pin.failed, 5);

        now += 20_000;
        assert_eq!(pin.attempt("0000", now).wait_ms, Some(60_000));
        now += 60_000;
        assert!(pin.attempt("1234", now).ok);
        assert_eq!((pin.failed, pin.locked_until), (0, None));
        assert_eq!(pin.attempt("0000", now).attempts_left, Some(4));
    }

    #[test]
    fn the_wait_survives_a_restart_and_a_clock_turned_back() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join(FILE);
        let pin = SavedPin {
            failed: 5,
            locked_until: Some(5_000_000),
            ..saved("1234")
        };
        settings::write(&file, &pin).unwrap();
        let loaded = settings::read::<SavedPin>(&file).readable();
        assert_eq!(loaded, pin);
        assert_eq!(loaded.wait(4_990_000), Some(10_000));
        assert_eq!(loaded.wait(5_000_000), None);
        assert_eq!(loaded.wait(0), Some(30_000));
    }

    #[test]
    fn a_missing_or_broken_file_means_no_pin() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join(FILE);
        let read = || settings::read::<SavedPin>(&file).readable().hash;
        assert_eq!(read(), None);
        for text in ["{", "{}", r#"{"hash":null}"#, r#"{"hash":"nonsense"}"#] {
            std::fs::write(&file, text).unwrap();
            assert_eq!(read(), None, "{text}");
        }
    }

    #[test]
    fn locking_while_away_is_off_by_default() {
        assert_eq!(LockSettings::default().deadline(1_000), None);
        let settings: LockSettings = serde_json::from_str(r#"{"autoLock":5}"#).unwrap();
        assert_eq!(settings.deadline(1_000), Some(301_000));
    }
}
