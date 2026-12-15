// The menu on a service's tile, for adding and looking after its accounts.
//
// Rust only asks. The shell carries the choice out, because most of them end
// in something it draws: a new tile, or a row in Settings.

use serde::Serialize;
use tauri::{
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem},
    AppHandle, Emitter, EventTarget, Window,
};

use crate::{
    addons,
    chrome::{self, Anchor},
    services::{OutlookAccount, Service, ServiceAccount, MAX_ACCOUNTS},
};

const EVENT: &str = "service-menu";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Action {
    Add,
    Rename,
    Remove,
    /// Which of Outlook's two addresses this account opens.
    Personal,
    Work,
}

#[derive(Clone, Serialize)]
struct Chosen {
    account: ServiceAccount,
    action: Action,
}

#[derive(Debug, Eq, PartialEq)]
enum Entry {
    Separator,
    Item {
        text: String,
        enabled: bool,
        action: Action,
    },
    /// One of two, with a tick beside the current one.
    Choice {
        text: &'static str,
        current: bool,
        action: Action,
    },
}

/// The menu of one account of a service that has `count` of them.
fn entries(account: ServiceAccount, count: usize, outlook: OutlookAccount) -> Vec<Entry> {
    let item = |text: &str, action| Entry::Item {
        text: text.to_owned(),
        enabled: true,
        action,
    };
    let name = account.spec().name;
    let full = count >= usize::from(MAX_ACCOUNTS);
    let mut entries = vec![Entry::Item {
        text: if full {
            format!("Add another {name} account ({MAX_ACCOUNTS} is the most)")
        } else {
            format!("Add another {name} account")
        },
        enabled: !full,
        action: Action::Add,
    }];
    if count < 2 {
        return entries;
    }
    entries.extend([Entry::Separator, item("Rename…", Action::Rename)]);
    if account.service == Service::Outlook {
        let choice = |text, kind, action| Entry::Choice {
            text,
            current: outlook == kind,
            action,
        };
        entries.extend([
            Entry::Separator,
            choice("Personal account", OutlookAccount::Personal, Action::Personal),
            choice("Work or school account", OutlookAccount::Work, Action::Work),
        ]);
    }
    if !account.is_first() {
        entries.extend([
            Entry::Separator,
            item("Remove this account…", Action::Remove),
        ]);
    }
    entries
}

fn menu(app: &AppHandle, entries: &[Entry]) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::new(app)?;
    for entry in entries {
        let item: Box<dyn IsMenuItem<tauri::Wry>> = match entry {
            Entry::Separator => Box::new(PredefinedMenuItem::separator(app)?),
            Entry::Item { text, enabled, .. } => {
                Box::new(MenuItem::new(app, text, *enabled, None::<&str>)?)
            }
            Entry::Choice { text, current, .. } => {
                Box::new(CheckMenuItem::new(app, text, true, *current, None::<&str>)?)
            }
        };
        menu.append(&*item)?;
    }
    Ok(menu)
}

/// Opens the menu beside the account's tile, on a right click.
#[tauri::command]
pub fn show_service_menu(
    app: AppHandle,
    window: Window,
    account: ServiceAccount,
    anchor: Anchor,
) -> Result<(), String> {
    addons::require(&app, account)?;
    if !account.service.supports_accounts() {
        return Ok(());
    }
    chrome::open_menu(
        window,
        anchor,
        move |app| {
            let entries = entries(
                account,
                addons::count(app, account.service),
                addons::outlook(app, account),
            );
            let actions = entries.iter().map(|entry| match entry {
                Entry::Separator => None,
                Entry::Item { action, .. } | Entry::Choice { action, .. } => Some(*action),
            });
            Ok((menu(app, &entries)?, actions.collect()))
        },
        move |app, action| {
            let chosen = Chosen { account, action };
            if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, chosen) {
                eprintln!("Could not carry out a menu choice. {error}");
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actions(entries: &[Entry]) -> Vec<Action> {
        entries
            .iter()
            .filter_map(|entry| match entry {
                Entry::Separator => None,
                Entry::Item { action, .. } | Entry::Choice { action, .. } => Some(*action),
            })
            .collect()
    }

    #[test]
    fn a_single_account_only_offers_another_one() {
        let personal = OutlookAccount::Personal;
        assert_eq!(
            entries(Service::Gmail.first(), 1, personal),
            [Entry::Item {
                text: "Add another Gmail account".into(),
                enabled: true,
                action: Action::Add
            }]
        );
    }

    #[test]
    fn only_extra_accounts_can_be_removed_and_only_outlook_has_two_kinds() {
        use Action::{Add, Personal, Remove, Rename, Work};
        let second = |service| ServiceAccount::new(service, 2).unwrap();
        let personal = OutlookAccount::Personal;
        assert_eq!(
            actions(&entries(Service::Gmail.first(), 2, personal)),
            [Add, Rename]
        );
        assert_eq!(
            actions(&entries(second(Service::Gmail), 2, personal)),
            [Add, Rename, Remove]
        );
        let outlook = entries(second(Service::Outlook), 2, OutlookAccount::Work);
        assert_eq!(actions(&outlook), [Add, Rename, Personal, Work, Remove]);
        assert!(outlook.contains(&Entry::Choice {
            text: "Work or school account",
            current: true,
            action: Work
        }));
    }

    #[test]
    fn the_fourth_account_is_the_last_one() {
        let full = entries(Service::Discord.first(), 4, OutlookAccount::Personal);
        assert_eq!(
            full[0],
            Entry::Item {
                text: "Add another Discord account (4 is the most)".into(),
                enabled: false,
                action: Action::Add
            }
        );
    }

    #[test]
    fn the_shell_gets_the_account_and_the_choice() {
        let chosen = Chosen {
            account: ServiceAccount::new(Service::Gmail, 2).unwrap(),
            action: Action::Remove,
        };
        assert_eq!(
            serde_json::to_value(chosen).unwrap(),
            serde_json::json!({ "account": "gmail-2", "action": "remove" })
        );
    }
}
