// Services people can add and remove: Outlook and Messenger.
//
// Every other service is built in and always shown. Outlook is there from the
// start, and Messenger once it is added in Settings. Removing one keeps its
// profile folder, so adding it again brings the sign-in back, unless the person
// asks to sign out too.

use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, Manager, State};

use crate::{
    reset,
    services::{OutlookAccount, Service},
    settings, webviews,
};

const FILE: &str = "services.json";
const EVENT: &str = "services-changed";

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Saved {
    addons: Vec<Service>,
    /// Add-ons that are there from the start and were taken out. Files written
    /// before v0.5.5 don't have it, so everyone gets Outlook once.
    removed: Vec<Service>,
    /// Which of Outlook's two web addresses to open.
    outlook_account: OutlookAccount,
}

impl Saved {
    fn enabled(&self, service: Service) -> bool {
        !service.is_addon()
            || self.addons.contains(&service)
            || (service == Service::Outlook && !self.removed.contains(&service))
    }

    fn add(&mut self, service: Service) {
        self.removed.retain(|id| *id != service);
        if !self.addons.contains(&service) {
            self.addons.push(service);
        }
    }

    fn remove(&mut self, service: Service) {
        self.addons.retain(|id| *id != service);
        if !self.removed.contains(&service) {
            self.removed.push(service);
        }
    }

    /// Built-in services plus the added add-ons, in rail order.
    fn services(&self) -> Vec<Service> {
        Service::ALL
            .into_iter()
            .filter(|&service| self.enabled(service))
            .collect()
    }
}

#[derive(Default)]
pub struct Addons(Mutex<Saved>);

impl Addons {
    fn lock(&self) -> MutexGuard<'_, Saved> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellService {
    id: Service,
    name: &'static str,
    supports_preferences: bool,
}

#[derive(Serialize)]
pub struct Addon {
    id: Service,
    name: &'static str,
    added: bool,
}

pub fn setup(app: &AppHandle) {
    if let Ok(path) = settings::path(app, FILE) {
        *app.state::<Addons>().lock() = settings::read(&path);
    }
}

pub fn enabled(app: &AppHandle, service: Service) -> bool {
    app.state::<Addons>().lock().enabled(service)
}

/// Refuses an add-on that isn't in the sidebar.
pub fn require(app: &AppHandle, service: Service) -> Result<(), String> {
    if enabled(app, service) {
        Ok(())
    } else {
        Err(format!(
            "{} isn't in your sidebar. Add it in Settings first.",
            service.spec().name
        ))
    }
}

/// The page a service opens on. Only Outlook's depends on a choice.
pub fn start_url(app: &AppHandle, service: Service) -> &'static str {
    match service {
        Service::Outlook => app.state::<Addons>().lock().outlook_account.url(),
        _ => service.spec().url,
    }
}

fn shell_services(saved: &Saved) -> Vec<ShellService> {
    saved
        .services()
        .into_iter()
        .map(|id| ShellService {
            id,
            name: id.spec().name,
            supports_preferences: id.supports_preferences(),
        })
        .collect()
}

/// The services the shell draws, in rail order.
pub fn shown(app: &AppHandle) -> Vec<ShellService> {
    shell_services(&app.state::<Addons>().lock())
}

/// Every add-on, whether or not it has been added.
pub fn list(app: &AppHandle) -> Vec<Addon> {
    let state = app.state::<Addons>();
    let saved = state.lock();
    Service::ALL
        .into_iter()
        .filter(|service| service.is_addon())
        .map(|id| Addon {
            id,
            name: id.spec().name,
            added: saved.enabled(id),
        })
        .collect()
}

/// Saves a change, then keeps it. The lock is held while writing, so two quick
/// changes can't overwrite each other.
fn change(
    app: &AppHandle,
    state: &Addons,
    update: impl FnOnce(&mut Saved),
) -> Result<Vec<ShellService>, String> {
    let path = settings::path(app, FILE)?;
    let mut saved = state.lock();
    let mut updated = saved.clone();
    update(&mut updated);
    settings::write(&path, &updated).map_err(|_| "Could not save your services. Try again.")?;
    *saved = updated;
    Ok(shell_services(&saved))
}

fn publish(app: &AppHandle, services: &[ShellService]) {
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, services) {
        eprintln!("Could not update the sidebar. {error}");
    }
}

fn require_addon(service: Service) -> Result<(), String> {
    if service.is_addon() {
        Ok(())
    } else {
        Err("This service is always in your sidebar.".into())
    }
}

#[tauri::command]
pub fn add_service(
    app: AppHandle,
    state: State<'_, Addons>,
    service_id: Service,
) -> Result<Vec<ShellService>, String> {
    require_addon(service_id)?;
    let services = change(&app, &state, |saved| saved.add(service_id))?;
    publish(&app, &services);
    Ok(services)
}

/// Takes an add-on out of the sidebar and closes its pages. `sign_out` also
/// deletes its profile folder, once WebView2 has let go of it.
#[tauri::command]
pub async fn remove_service(
    app: AppHandle,
    state: State<'_, Addons>,
    service_id: Service,
    sign_out: bool,
) -> Result<Vec<ShellService>, String> {
    require_addon(service_id)?;
    // From here on nothing can open the service again.
    let services = change(&app, &state, |saved| saved.remove(service_id))?;
    webviews::forget(&app, service_id).await;
    if sign_out {
        reset::sign_out(&app, service_id);
    }
    publish(&app, &services);
    Ok(services)
}

#[tauri::command]
pub fn outlook_account(state: State<'_, Addons>) -> OutlookAccount {
    state.lock().outlook_account
}

/// Chooses between Outlook's two web addresses. A page that is already open
/// closes, so the next visit starts at the right one. Sign-ins stay.
#[tauri::command]
pub async fn set_outlook_account(
    app: AppHandle,
    state: State<'_, Addons>,
    account: OutlookAccount,
) -> Result<(), String> {
    if state.lock().outlook_account == account {
        return Ok(());
    }
    change(&app, &state, |saved| saved.outlook_account = account)?;
    webviews::forget(&app, Service::Outlook).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlook_is_there_from_the_start_and_telegram_stays_last() {
        use Service::*;
        let mut saved = Saved::default();
        assert_eq!(
            saved.services(),
            [Discord, WhatsApp, Classroom, Slack, Teams, Gmail, Outlook, Telegram]
        );
        saved.add(Messenger);
        assert_eq!(
            saved.services(),
            [Discord, WhatsApp, Classroom, Slack, Teams, Gmail, Outlook, Messenger, Telegram]
        );
        saved.remove(Messenger);
        assert!(!saved.enabled(Messenger) && saved.enabled(Outlook) && saved.enabled(Telegram));
    }

    #[test]
    fn outlook_stays_away_once_removed_until_it_is_added_again() {
        // Added before it was there from the start, then removed.
        let mut saved: Saved =
            serde_json::from_str(r#"{"addons":["outlook"],"outlookAccount":"work"}"#).unwrap();
        assert!(saved.enabled(Service::Outlook));
        saved.remove(Service::Outlook);
        let again: Saved = serde_json::from_str(&serde_json::to_string(&saved).unwrap()).unwrap();
        assert!(!again.enabled(Service::Outlook));
        saved.add(Service::Outlook);
        assert!(saved.enabled(Service::Outlook) && saved.removed.is_empty());
        assert_eq!(saved.outlook_account, OutlookAccount::Work);
        // Someone who never added it gets it too.
        let before: Saved = serde_json::from_str(r#"{"addons":["messenger"]}"#).unwrap();
        assert!(before.enabled(Service::Outlook) && before.enabled(Service::Messenger));
    }

    #[test]
    fn the_settings_file_reads_back_and_a_broken_one_means_no_add_ons() {
        let saved: Saved =
            serde_json::from_str(r#"{"addons":["messenger"],"outlookAccount":"work"}"#).unwrap();
        assert_eq!(saved.addons, [Service::Messenger]);
        assert_eq!(saved.outlook_account, OutlookAccount::Work);
        let older: Saved = serde_json::from_str(r#"{"addons":["outlook"]}"#).unwrap();
        assert_eq!(older.outlook_account, OutlookAccount::Personal);

        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join(FILE);
        assert_eq!(settings::read::<Saved>(&file), Saved::default());
        std::fs::write(&file, "{ broken").unwrap();
        assert_eq!(settings::read::<Saved>(&file), Saved::default());
        settings::write(&file, &saved).unwrap();
        assert_eq!(settings::read::<Saved>(&file), saved);
    }

    #[test]
    fn only_add_ons_can_be_added_or_removed() {
        assert!(require_addon(Service::Messenger).is_ok());
        assert!(require_addon(Service::Outlook).is_ok());
        assert!(require_addon(Service::Telegram).is_err());
    }
}
