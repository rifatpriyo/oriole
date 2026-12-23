// What is in the sidebar: the services people can add and remove (Outlook and
// Messenger), and the extra accounts of the services that can have several.
//
// Every other service is built in and always shown. Outlook and Messenger are
// there from the start until someone removes them. Removing one keeps its
// profile folders, so adding it again brings the sign-ins back, unless the
// person asks to sign out too. Removing an extra account always signs it out,
// because nothing could bring its folder back.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, Manager, State};

use crate::{
    reset,
    services::{OutlookAccount, Service, ServiceAccount, MAX_ACCOUNTS},
    settings, webviews,
};

const FILE: &str = "services.json";
const EVENT: &str = "services-changed";
/// Characters in an account's name.
const LONGEST_NAME: usize = 24;

/// An account added beside the original one.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Extra {
    id: ServiceAccount,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    outlook_account: Option<OutlookAccount>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct Saved {
    addons: Vec<Service>,
    /// Add-ons that were taken out. Files written before v0.5.5 don't have it,
    /// so everyone gets Outlook once. Messenger was off by default before
    /// v0.6.2, so anyone who never took it out gets it then.
    removed: Vec<Service>,
    /// Which of Outlook's two web addresses the original account opens.
    outlook_account: OutlookAccount,
    /// The extra accounts, in the order they were added. Files written before
    /// v0.6.0 have none.
    accounts: Vec<Extra>,
    /// The names people gave the original accounts.
    names: HashMap<ServiceAccount, String>,
}

impl Saved {
    /// Whether a service is in the sidebar.
    fn enabled(&self, service: Service) -> bool {
        !service.is_addon()
            || self.addons.contains(&service)
            || !self.removed.contains(&service)
    }

    /// Whether an account is in the sidebar.
    fn has(&self, account: ServiceAccount) -> bool {
        self.enabled(account.service)
            && (account.is_first() || self.accounts.iter().any(|extra| extra.id == account))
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

    /// Every account of one service, the original first and the others in the
    /// order they were added. It doesn't matter whether the service is shown.
    fn accounts_of(&self, service: Service) -> Vec<ServiceAccount> {
        std::iter::once(service.first())
            .chain(
                self.accounts
                    .iter()
                    .map(|extra| extra.id)
                    .filter(|id| id.service == service && !id.is_first()),
            )
            .collect()
    }

    /// What the sidebar shows, in rail order: the built-in services and the
    /// added add-ons, each with its extra accounts right after it.
    fn shown(&self) -> Vec<ServiceAccount> {
        Service::ALL
            .into_iter()
            .filter(|&service| self.enabled(service))
            .flat_map(|service| self.accounts_of(service))
            .collect()
    }

    /// Adds an account in the lowest free slot.
    fn add_account(&mut self, service: Service) -> Result<ServiceAccount, String> {
        let name = service.spec().name;
        if !service.supports_accounts() {
            return Err(format!("{name} can only have one account."));
        }
        let taken = self.accounts_of(service);
        let account = (2..=MAX_ACCOUNTS)
            .filter_map(|slot| ServiceAccount::new(service, slot))
            .find(|account| !taken.contains(account))
            .ok_or_else(|| format!("You can have up to {MAX_ACCOUNTS} {name} accounts."))?;
        self.accounts.push(Extra {
            id: account,
            name: None,
            outlook_account: None,
        });
        Ok(account)
    }

    fn remove_account(&mut self, account: ServiceAccount) {
        self.accounts.retain(|extra| extra.id != account);
    }

    fn nickname(&self, account: ServiceAccount) -> Option<&str> {
        if account.is_first() {
            self.names.get(&account).map(String::as_str)
        } else {
            self.extra(account)?.name.as_deref()
        }
    }

    fn rename(&mut self, account: ServiceAccount, name: Option<String>) {
        if account.is_first() {
            match name {
                Some(name) => self.names.insert(account, name),
                None => self.names.remove(&account),
            };
        } else if let Some(extra) = self.accounts.iter_mut().find(|extra| extra.id == account) {
            extra.name = name;
        }
    }

    fn extra(&self, account: ServiceAccount) -> Option<&Extra> {
        self.accounts.iter().find(|extra| extra.id == account)
    }

    /// The name of an account nobody named: the service's, with its place among
    /// the service's accounts from the second one on. The place and not the
    /// slot, so the numbers on screen never have a gap.
    fn default_name(&self, account: ServiceAccount) -> String {
        let name = account.spec().name;
        let place = self
            .accounts_of(account.service)
            .iter()
            .position(|id| *id == account);
        match place {
            Some(0) => name.to_owned(),
            Some(place) => format!("{name} {}", place + 1),
            // Already removed. The slot is all there is to tell it by.
            None => format!("{name} {}", account.slot),
        }
    }

    fn name(&self, account: ServiceAccount) -> String {
        self.nickname(account)
            .map_or_else(|| self.default_name(account), str::to_owned)
    }

    fn outlook(&self, account: ServiceAccount) -> OutlookAccount {
        if account.is_first() {
            self.outlook_account
        } else {
            self.extra(account)
                .and_then(|extra| extra.outlook_account)
                .unwrap_or_default()
        }
    }

    fn set_outlook(&mut self, account: ServiceAccount, kind: OutlookAccount) {
        if account.is_first() {
            self.outlook_account = kind;
        } else if let Some(extra) = self.accounts.iter_mut().find(|extra| extra.id == account) {
            extra.outlook_account = Some(kind);
        }
    }
}

/// A name as it is kept: trimmed, with an empty one meaning none.
fn clean_name(name: Option<&str>) -> Result<Option<String>, String> {
    let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) else {
        return Ok(None);
    };
    if name.chars().any(char::is_control) {
        return Err("A name can't have line breaks or tabs in it.".into());
    }
    if name.chars().count() > LONGEST_NAME {
        return Err(format!("A name can have up to {LONGEST_NAME} characters."));
    }
    Ok(Some(name.to_owned()))
}

#[derive(Default)]
pub struct Addons {
    saved: Mutex<Saved>,
    /// Held while something is added or removed. A slot that was just freed
    /// must not be given out before the pages of the old account are closed.
    changing: tauri::async_runtime::Mutex<()>,
}

impl Addons {
    fn lock(&self) -> MutexGuard<'_, Saved> {
        self.saved
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Where an account stands among those of its service.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Place {
    slot: u8,
    /// From 1, with no gaps. This is the number people see.
    position: usize,
    count: usize,
    /// The name the person gave it.
    nickname: Option<String>,
    /// What it is called without one.
    default_name: String,
    /// Which address an Outlook account opens.
    outlook: Option<OutlookAccount>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellService {
    id: ServiceAccount,
    name: String,
    supports_preferences: bool,
    supports_accounts: bool,
    account: Place,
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

pub fn enabled(app: &AppHandle, account: ServiceAccount) -> bool {
    app.state::<Addons>().lock().has(account)
}

/// Every account in the sidebar, in order.
pub fn accounts(app: &AppHandle) -> Vec<ServiceAccount> {
    app.state::<Addons>().lock().shown()
}

/// What people call an account: "Gmail", "Gmail 2" or the name they gave it.
pub fn name(app: &AppHandle, account: ServiceAccount) -> String {
    app.state::<Addons>().lock().name(account)
}

/// Refuses a service or an account that isn't in the sidebar.
pub fn require(app: &AppHandle, account: ServiceAccount) -> Result<(), String> {
    let state = app.state::<Addons>();
    let saved = state.lock();
    if saved.has(account) {
        Ok(())
    } else {
        Err(format!(
            "{} isn't in your sidebar. Add it in Settings first.",
            saved.name(account)
        ))
    }
}

/// The page an account opens on. Only Outlook's depends on a choice.
pub fn start_url(app: &AppHandle, account: ServiceAccount) -> &'static str {
    match account.service {
        Service::Outlook => outlook(app, account).url(),
        service => service.spec().url,
    }
}

/// Which address an Outlook account opens.
pub fn outlook(app: &AppHandle, account: ServiceAccount) -> OutlookAccount {
    app.state::<Addons>().lock().outlook(account)
}

/// How many accounts of a service there are.
pub fn count(app: &AppHandle, service: Service) -> usize {
    app.state::<Addons>().lock().accounts_of(service).len()
}

fn shell_services(saved: &Saved) -> Vec<ShellService> {
    saved
        .shown()
        .into_iter()
        .map(|id| {
            let all = saved.accounts_of(id.service);
            ShellService {
                id,
                name: saved.name(id),
                supports_preferences: id.service.supports_preferences(),
                supports_accounts: id.service.supports_accounts(),
                account: Place {
                    slot: id.slot,
                    position: all.iter().position(|one| *one == id).unwrap_or(0) + 1,
                    count: all.len(),
                    nickname: saved.nickname(id).map(str::to_owned),
                    default_name: saved.default_name(id),
                    outlook: (id.service == Service::Outlook).then(|| saved.outlook(id)),
                },
            }
        })
        .collect()
}

/// What the shell draws in the sidebar, in order.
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
fn change<T>(
    app: &AppHandle,
    state: &Addons,
    update: impl FnOnce(&mut Saved) -> Result<T, String>,
) -> Result<(T, Vec<ShellService>), String> {
    let path = settings::path(app, FILE)?;
    let mut saved = state.lock();
    let mut updated = saved.clone();
    let value = update(&mut updated)?;
    settings::write(&path, &updated).map_err(|_| "Could not save your services. Try again.")?;
    *saved = updated;
    Ok((value, shell_services(&saved)))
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

/// Only extra accounts can be removed on their own.
fn require_extra(account: ServiceAccount) -> Result<(), String> {
    if !account.is_first() {
        Ok(())
    } else if account.service.is_addon() {
        Err("The first account can't be removed. Remove the service instead.".into())
    } else {
        Err("The first account can't be removed.".into())
    }
}

#[tauri::command]
pub async fn add_service(
    app: AppHandle,
    state: State<'_, Addons>,
    service_id: Service,
) -> Result<Vec<ShellService>, String> {
    require_addon(service_id)?;
    let _changing = state.changing.lock().await;
    let ((), services) = change(&app, &state, |saved| {
        saved.add(service_id);
        Ok(())
    })?;
    publish(&app, &services);
    Ok(services)
}

/// Takes an add-on out of the sidebar, with every account of it, and closes
/// its pages. `sign_out` also deletes their profile folders, once WebView2 has
/// let go of them, and then only the original account comes back later.
#[tauri::command]
pub async fn remove_service(
    app: AppHandle,
    state: State<'_, Addons>,
    service_id: Service,
    sign_out: bool,
) -> Result<Vec<ShellService>, String> {
    require_addon(service_id)?;
    let _changing = state.changing.lock().await;
    // From here on nothing can open the service again.
    let (accounts, services) = change(&app, &state, |saved| {
        let accounts = saved.accounts_of(service_id);
        saved.remove(service_id);
        if sign_out {
            saved
                .accounts
                .retain(|extra| extra.id.service != service_id);
            saved.names.remove(&service_id.first());
        }
        Ok(accounts)
    })?;
    for account in accounts {
        webviews::forget(&app, account).await;
        if sign_out {
            reset::sign_out(&app, account);
            if !account.is_first() {
                forget_settings(&app, account);
            }
        }
    }
    publish(&app, &services);
    Ok(services)
}

/// Adds another account of a service. It starts signed out, in a profile of
/// its own.
#[tauri::command]
pub async fn add_account(
    app: AppHandle,
    state: State<'_, Addons>,
    service_id: Service,
) -> Result<ServiceAccount, String> {
    crate::lock::require_unlocked(&app)?;
    let _changing = state.changing.lock().await;
    let (account, services) = change(&app, &state, |saved| {
        if !saved.enabled(service_id) {
            return Err(format!(
                "{} isn't in your sidebar. Add it in Settings first.",
                service_id.spec().name
            ));
        }
        saved.add_account(service_id)
    })?;
    publish(&app, &services);
    Ok(account)
}

/// Removes an extra account: its pages close, and what oriole knew about it is
/// forgotten, its sign-in included.
#[tauri::command]
pub async fn remove_account(
    app: AppHandle,
    state: State<'_, Addons>,
    account: ServiceAccount,
) -> Result<Vec<ShellService>, String> {
    crate::lock::require_unlocked(&app)?;
    require_extra(account)?;
    let _changing = state.changing.lock().await;
    let ((), services) = change(&app, &state, |saved| {
        saved.remove_account(account);
        Ok(())
    })?;
    webviews::forget(&app, account).await;
    forget_settings(&app, account);
    reset::sign_out(&app, account);
    publish(&app, &services);
    Ok(services)
}

/// Drops what was chosen for an account in Settings, so a later one in the same
/// slot starts with the usual choices.
fn forget_settings(app: &AppHandle, account: ServiceAccount) {
    crate::notifications::forget_settings(app, account);
    crate::sleep::forget(app, account);
    crate::desktop::forget(app, account);
}

/// Names an account, or goes back to its usual name with null or an empty one.
#[tauri::command]
pub fn rename_account(
    app: AppHandle,
    state: State<'_, Addons>,
    account: ServiceAccount,
    name: Option<String>,
) -> Result<Vec<ShellService>, String> {
    crate::lock::require_unlocked(&app)?;
    require(&app, account)?;
    let name = clean_name(name.as_deref())?;
    let ((), services) = change(&app, &state, |saved| {
        saved.rename(account, name);
        Ok(())
    })?;
    publish(&app, &services);
    Ok(services)
}

/// Chooses between Outlook's two web addresses for one account. A page that is
/// already open closes, so the next visit starts at the right one. The sign-in
/// stays.
#[tauri::command]
pub async fn set_account_outlook(
    app: AppHandle,
    state: State<'_, Addons>,
    account: ServiceAccount,
    kind: OutlookAccount,
) -> Result<Vec<ShellService>, String> {
    crate::lock::require_unlocked(&app)?;
    require(&app, account)?;
    if account.service != Service::Outlook {
        return Err("Only Outlook has a work or school address.".into());
    }
    let changed = outlook(&app, account) != kind;
    let ((), services) = change(&app, &state, |saved| {
        saved.set_outlook(account, kind);
        Ok(())
    })?;
    if changed {
        webviews::forget(&app, account).await;
        publish(&app, &services);
    }
    Ok(services)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn services(saved: &Saved) -> Vec<Service> {
        saved.shown().into_iter().map(|id| id.service).collect()
    }

    fn ids(saved: &Saved) -> Vec<String> {
        saved.shown().iter().map(ToString::to_string).collect()
    }

    fn names(saved: &Saved, service: Service) -> Vec<String> {
        let accounts = saved.accounts_of(service);
        accounts.into_iter().map(|id| saved.name(id)).collect()
    }

    #[test]
    fn outlook_and_messenger_are_there_from_the_start_and_telegram_stays_last() {
        use Service::*;
        let mut saved = Saved::default();
        assert_eq!(
            services(&saved),
            [Discord, WhatsApp, Classroom, Slack, Teams, Gmail, Outlook, Messenger, Telegram]
        );
        saved.remove(Messenger);
        assert_eq!(
            services(&saved),
            [Discord, WhatsApp, Classroom, Slack, Teams, Gmail, Outlook, Telegram]
        );
        assert!(!saved.enabled(Messenger) && saved.enabled(Outlook) && saved.enabled(Telegram));
        saved.add(Messenger);
        assert!(saved.enabled(Messenger) && saved.removed.is_empty());
    }

    #[test]
    fn messenger_appears_after_updating_unless_it_was_removed() {
        // Older files: never added, added, and added then removed.
        for (file, shown) in [
            (r#"{"outlookAccount":"work"}"#, true),
            (r#"{"addons":[],"removed":[]}"#, true),
            (r#"{"addons":["messenger"],"removed":[]}"#, true),
            (r#"{"addons":[],"removed":["messenger"]}"#, false),
            (r#"{"addons":[],"removed":["outlook","messenger"]}"#, false),
        ] {
            let saved: Saved = serde_json::from_str(file).unwrap();
            assert_eq!(saved.enabled(Service::Messenger), shown, "{file}");
        }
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

    #[test]
    fn a_file_from_0_5_5_has_no_extra_accounts_and_looks_the_same() {
        let saved: Saved = serde_json::from_str(
            r#"{"addons":["messenger"],"removed":[],"outlookAccount":"work"}"#,
        )
        .unwrap();
        assert!(saved.accounts.is_empty() && saved.names.is_empty());
        assert_eq!(
            ids(&saved),
            [
                "discord",
                "whatsapp",
                "classroom",
                "slack",
                "teams",
                "gmail",
                "outlook",
                "messenger",
                "telegram"
            ]
        );
        for service in shell_services(&saved) {
            assert_eq!(service.name, service.id.spec().name);
            assert_eq!((service.account.position, service.account.count), (1, 1));
        }
        assert_eq!(
            saved.outlook(Service::Outlook.first()),
            OutlookAccount::Work
        );
    }

    #[test]
    fn extra_accounts_follow_their_service_in_the_order_they_were_added() {
        let mut saved = Saved::default();
        let outlook = saved.add_account(Service::Outlook).unwrap();
        for _ in 0..2 {
            saved.add_account(Service::Gmail).unwrap();
        }
        saved.add_account(Service::Discord).unwrap();
        assert_eq!(
            ids(&saved),
            [
                "discord",
                "discord-2",
                "whatsapp",
                "classroom",
                "slack",
                "teams",
                "gmail",
                "gmail-2",
                "gmail-3",
                "outlook",
                "outlook-2",
                "messenger",
                "telegram"
            ]
        );
        // They leave and come back with their service.
        saved.remove(Service::Outlook);
        assert!(!saved.has(outlook) && !ids(&saved).contains(&"outlook-2".to_owned()));
        saved.add(Service::Outlook);
        assert!(saved.has(outlook));
        assert!(!saved.has(ServiceAccount::new(Service::WhatsApp, 2).unwrap()));
    }

    #[test]
    fn an_account_takes_the_lowest_free_slot_and_four_is_the_most() {
        let mut saved = Saved::default();
        let slots: Vec<_> = (0..3)
            .map(|_| saved.add_account(Service::Gmail).unwrap().slot)
            .collect();
        assert_eq!(slots, [2, 3, 4]);
        assert_eq!(
            saved.add_account(Service::Gmail).unwrap_err(),
            "You can have up to 4 Gmail accounts."
        );
        saved.remove_account(ServiceAccount::new(Service::Gmail, 3).unwrap());
        assert_eq!(saved.add_account(Service::Gmail).unwrap().slot, 3);
        // Others aren't affected, and some services have one account only.
        assert_eq!(saved.add_account(Service::Discord).unwrap().slot, 2);
        assert_eq!(saved.add_account(Service::Classroom).unwrap().slot, 2);
        assert_eq!(saved.add_account(Service::Slack).unwrap().slot, 2);
        assert!(saved.add_account(Service::Teams).is_err());
    }

    #[test]
    fn accounts_are_called_by_their_place_unless_they_have_a_name() {
        let mut saved = Saved::default();
        assert_eq!(names(&saved, Service::Gmail), ["Gmail"]);
        let second = saved.add_account(Service::Gmail).unwrap();
        let third = saved.add_account(Service::Gmail).unwrap();
        assert_eq!(
            names(&saved, Service::Gmail),
            ["Gmail", "Gmail 2", "Gmail 3"]
        );
        saved.rename(third, Some("Work".into()));
        saved.rename(Service::Gmail.first(), Some("Personal".into()));
        assert_eq!(
            names(&saved, Service::Gmail),
            ["Personal", "Gmail 2", "Work"]
        );
        assert_eq!(saved.default_name(third), "Gmail 3");

        // The third is now the second, in the folder it always had.
        saved.remove_account(second);
        saved.rename(third, None);
        assert_eq!(names(&saved, Service::Gmail), ["Personal", "Gmail 2"]);
        assert_eq!(
            third.profile_folder(),
            crate::profile::folder_name("gmail-3")
        );
        let place = &shell_services(&saved)
            .into_iter()
            .find(|service| service.id == third)
            .unwrap()
            .account;
        assert_eq!((place.slot, place.position, place.count), (3, 2, 2));
        saved.rename(Service::Gmail.first(), None);
        assert_eq!(names(&saved, Service::Gmail), ["Gmail", "Gmail 2"]);
    }

    #[test]
    fn names_are_trimmed_short_and_on_one_line() {
        assert_eq!(clean_name(None), Ok(None));
        assert_eq!(clean_name(Some("")), Ok(None));
        assert_eq!(clean_name(Some("  ")), Ok(None));
        assert_eq!(clean_name(Some(" Work ")), Ok(Some("Work".into())));
        let longest = "é".repeat(LONGEST_NAME);
        assert_eq!(clean_name(Some(&longest)), Ok(Some(longest.clone())));
        assert!(clean_name(Some(&format!("{longest}e"))).is_err());
        assert!(clean_name(Some("Work\nhome")).is_err());
    }

    #[test]
    fn each_outlook_account_has_its_own_address_and_the_file_keeps_it() {
        let mut saved = Saved::default();
        let second = saved.add_account(Service::Outlook).unwrap();
        assert_eq!(saved.outlook(second), OutlookAccount::Personal);
        saved.set_outlook(second, OutlookAccount::Work);
        assert_eq!(
            saved.outlook(Service::Outlook.first()),
            OutlookAccount::Personal
        );
        saved.set_outlook(Service::Outlook.first(), OutlookAccount::Work);
        saved.set_outlook(second, OutlookAccount::Personal);
        saved.rename(second, Some("School".into()));
        saved.rename(Service::Gmail.first(), Some("Personal".into()));

        let text = serde_json::to_value(&saved).unwrap();
        assert_eq!(
            text["accounts"],
            serde_json::json!([
                { "id": "outlook-2", "name": "School", "outlookAccount": "personal" }
            ])
        );
        assert_eq!(text["names"], serde_json::json!({ "gmail": "Personal" }));
        assert_eq!(serde_json::from_value::<Saved>(text).unwrap(), saved);
    }

    #[test]
    fn only_extra_accounts_can_be_removed_on_their_own() {
        assert!(require_extra(ServiceAccount::new(Service::Gmail, 2).unwrap()).is_ok());
        let addon = require_extra(Service::Outlook.first()).unwrap_err();
        assert!(addon.contains("Remove the service instead"));
        assert!(require_extra(Service::Gmail.first()).is_err());
    }
}
