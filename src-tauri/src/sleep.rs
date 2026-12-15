// Sleep: a chosen service that has not been used for a while is suspended.
//
// WebView2 stops the page's scripts and lets Windows take its memory back. The
// page itself stays, with its drafts and open chat, and resumes when it is
// shown. Until then it receives nothing, so its badge and alerts stand still.
// That is why every service is awake unless someone chooses otherwise.

use std::{
    collections::{HashMap, HashSet},
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::{
    clock, downloads,
    services::{in_order, ServiceAccount},
    settings, webviews,
};

const FILE: &str = "sleep-settings.json";
const TIMES: [u32; 4] = [5, 15, 30, 60];
const CHECK_EVERY: Duration = Duration::from_secs(15);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Saved {
    after_minutes: u32,
    services: HashSet<ServiceAccount>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            after_minutes: 15,
            services: HashSet::new(),
        }
    }
}

impl Saved {
    /// A time that isn't offered, from an edited file, becomes the usual one.
    fn readable(mut self) -> Self {
        if !TIMES.contains(&self.after_minutes) {
            self.after_minutes = Self::default().after_minutes;
        }
        self
    }
}

/// When each loaded service was last in use, in Unix milliseconds.
#[derive(Default)]
struct Idle(HashMap<ServiceAccount, u64>);

impl Idle {
    /// Starts counting for services that just stopped being used, and forgets
    /// those in use or not loaded.
    fn follow(&mut self, unused: &[ServiceAccount], now: u64) {
        self.0.retain(|service, _| unused.contains(service));
        for &service in unused {
            self.0.entry(service).or_insert(now);
        }
    }

    /// The chosen services whose time is up. Each starts counting again, so one
    /// that can't sleep now, such as during a call, gets the full time afterwards.
    fn take_due(&mut self, saved: &Saved, now: u64) -> Vec<ServiceAccount> {
        let wait = clock::minutes(saved.after_minutes);
        let due: Vec<_> = in_order(saved.services.iter().copied())
            .into_iter()
            .filter(|service| {
                self.0
                    .get(service)
                    .is_some_and(|since| since.saturating_add(wait) <= now)
            })
            .collect();
        for &service in &due {
            self.0.insert(service, now);
        }
        due
    }
}

#[derive(Default)]
pub struct Sleep {
    saved: Mutex<Saved>,
    idle: Mutex<Idle>,
}

impl Sleep {
    fn saved(&self) -> MutexGuard<'_, Saved> {
        self.saved
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn idle(&self) -> MutexGuard<'_, Idle> {
        self.idle
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Reads the settings and starts checking for unused services.
pub fn setup(app: &AppHandle) {
    if let Ok(path) = settings::path(app, FILE) {
        *app.state::<Sleep>().saved() = settings::read::<Saved>(&path).readable();
    }
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(CHECK_EVERY);
        tauri::async_runtime::block_on(check(&app));
    });
}

async fn check(app: &AppHandle) {
    let state = app.state::<Sleep>();
    let saved = state.saved().clone();
    if saved.services.is_empty() {
        state.idle().follow(&[], 0);
        return;
    }
    let mut unused = webviews::unused(app).await;
    unused.retain(|&service| saved.services.contains(&service) && !downloads::saving(app, service));
    // Checked all along, not only when the time is up: a quiet moment in a call
    // must not look like a service nobody is using.
    let unused = webviews::silent(app, unused).await;
    let due = {
        let now = clock::now();
        let mut idle = state.idle();
        idle.follow(&unused, now);
        idle.take_due(&saved, now)
    };
    for service in due {
        webviews::suspend(app, service).await;
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SleepSettings {
    after_minutes: u32,
    services: Vec<ServiceAccount>,
}

#[tauri::command]
pub fn sleep_settings(state: State<'_, Sleep>) -> SleepSettings {
    let saved = state.saved();
    SleepSettings {
        after_minutes: saved.after_minutes,
        services: in_order(saved.services.iter().copied()),
    }
}

/// Saves a change, then keeps it. The lock is held while writing, so two quick
/// changes can't overwrite each other.
fn change(app: &AppHandle, update: impl FnOnce(&mut Saved)) -> Result<(), String> {
    let state = app.state::<Sleep>();
    let mut saved = state.saved();
    let mut updated = saved.clone();
    update(&mut updated);
    let path = settings::path(app, FILE)?;
    settings::write(&path, &updated).map_err(|_| "Could not save the sleep setting.")?;
    *saved = updated;
    Ok(())
}

#[tauri::command]
pub fn set_sleep_after(app: AppHandle, minutes: u32) -> Result<(), String> {
    if !TIMES.contains(&minutes) {
        return Err("Choose one of the listed times.".into());
    }
    change(&app, |saved| saved.after_minutes = minutes)
}

/// The account was removed for good.
pub fn forget(app: &AppHandle, service: ServiceAccount) {
    if !app.state::<Sleep>().saved().services.contains(&service) {
        return;
    }
    if let Err(error) = change(app, |saved| {
        saved.services.remove(&service);
    }) {
        eprintln!("{error}");
    }
}

#[tauri::command]
pub fn set_service_sleep(
    app: AppHandle,
    service_id: ServiceAccount,
    enabled: bool,
) -> Result<(), String> {
    crate::addons::require(&app, service_id)?;
    change(&app, |saved| {
        if enabled {
            saved.services.insert(service_id);
        } else {
            saved.services.remove(&service_id);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::Service;

    const DISCORD: ServiceAccount = Service::Discord.first();
    const SLACK: ServiceAccount = Service::Slack.first();
    const TELEGRAM: ServiceAccount = Service::Telegram.first();

    fn choosing(services: &[ServiceAccount]) -> Saved {
        Saved {
            after_minutes: 5,
            services: services.iter().copied().collect(),
        }
    }

    #[test]
    fn every_service_stays_awake_until_someone_chooses() {
        let saved: Saved = serde_json::from_str("{}").unwrap();
        assert_eq!(saved.after_minutes, 15);
        assert!(saved.services.is_empty());
        let mut idle = Idle::default();
        idle.follow(&[DISCORD], 0);
        assert!(idle.take_due(&saved, u64::MAX).is_empty());
    }

    #[test]
    fn only_chosen_services_sleep_and_only_after_the_full_time() {
        let saved = choosing(&[DISCORD]);
        let mut idle = Idle::default();
        idle.follow(&[DISCORD, SLACK], 1_000);
        idle.follow(&[DISCORD, SLACK], 200_000);
        assert!(idle.take_due(&saved, 300_999).is_empty());
        assert_eq!(idle.take_due(&saved, 301_000), [DISCORD]);
    }

    #[test]
    fn using_a_service_starts_its_time_again() {
        let saved = choosing(&[DISCORD, TELEGRAM]);
        let mut idle = Idle::default();
        idle.follow(&[DISCORD, TELEGRAM], 0);
        idle.follow(&[TELEGRAM], 299_000);
        idle.follow(&[DISCORD, TELEGRAM], 300_000);
        assert_eq!(idle.take_due(&saved, 300_000), [TELEGRAM]);
        // Both are due now, in rail order.
        assert_eq!(idle.take_due(&saved, 600_000), [DISCORD, TELEGRAM]);
    }

    #[test]
    fn a_service_that_could_not_sleep_waits_the_full_time_again() {
        let saved = choosing(&[DISCORD]);
        let mut idle = Idle::default();
        idle.follow(&[DISCORD], 0);
        assert_eq!(idle.take_due(&saved, 300_000), [DISCORD]);
        assert!(idle.take_due(&saved, 599_999).is_empty());
        assert_eq!(idle.take_due(&saved, 600_000), [DISCORD]);
    }

    #[test]
    fn an_unlisted_time_in_the_file_becomes_the_default() {
        for (minutes, expected) in [(5, 5), (60, 60), (0, 15), (7, 15)] {
            let saved = Saved {
                after_minutes: minutes,
                ..choosing(&[SLACK])
            }
            .readable();
            assert_eq!(saved.after_minutes, expected);
            assert!(saved.services.contains(&SLACK));
        }
    }

    #[test]
    fn each_account_sleeps_on_its_own_and_older_files_still_read() {
        let second = ServiceAccount::new(Service::Gmail, 2).unwrap();
        let saved = choosing(&[second]);
        let mut idle = Idle::default();
        idle.follow(&[Service::Gmail.first(), second], 0);
        assert_eq!(idle.take_due(&saved, 300_000), [second]);

        // As 0.5.5 wrote it.
        let older: Saved =
            serde_json::from_str(r#"{"afterMinutes":30,"services":["gmail","slack"]}"#).unwrap();
        assert_eq!(older.after_minutes, 30);
        assert_eq!(
            older.services,
            HashSet::from([Service::Gmail.first(), SLACK])
        );
    }
}
