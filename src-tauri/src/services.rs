// The service catalog: ids, names, URLs and data paths.

use std::{
    fmt,
    path::{Path, PathBuf},
};

use serde::{de, Deserialize, Deserializer, Serialize, Serializer};
use url::Url;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Service {
    Telegram,
    Discord,
    WhatsApp,
    Classroom,
    Slack,
    Teams,
    Messenger,
    Gmail,
    Outlook,
}

/// Outlook's hosts. Work accounts move between the last three.
pub const OUTLOOK_HOSTS: [&str; 4] = [
    "outlook.live.com",
    "outlook.office.com",
    "outlook.office365.com",
    "outlook.cloud.microsoft",
];

/// Outlook has one web address for personal accounts and another for work and
/// school accounts. The person picks one in Settings.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OutlookAccount {
    #[default]
    Personal,
    Work,
}

impl OutlookAccount {
    pub fn url(self) -> &'static str {
        match self {
            // Without nlp=1 ("no landing page"), someone who isn't signed in
            // is sent to a Microsoft advert instead of the sign-in page.
            Self::Personal => "https://outlook.live.com/mail/?nlp=1",
            Self::Work => "https://outlook.office.com/mail/",
        }
    }
}

pub struct ServiceSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub label: &'static str,
    pub url: &'static str,
}

impl Service {
    /// The rail's order, and so the order everywhere else. Telegram is always last.
    pub const ALL: [Self; 9] = [
        Self::Discord,
        Self::WhatsApp,
        Self::Classroom,
        Self::Slack,
        Self::Teams,
        Self::Gmail,
        Self::Outlook,
        Self::Messenger,
        Self::Telegram,
    ];

    /// Add-ons can be added and removed in Settings (see addons.rs).
    pub fn is_addon(self) -> bool {
        matches!(self, Self::Messenger | Self::Outlook)
    }

    pub fn spec(self) -> ServiceSpec {
        match self {
            Self::Telegram => ServiceSpec {
                id: "telegram",
                name: "Telegram",
                label: "svc-telegram",
                url: "https://web.telegram.org/a/",
            },
            Self::Discord => ServiceSpec {
                id: "discord",
                name: "Discord",
                label: "svc-discord",
                url: "https://discord.com/app",
            },
            Self::WhatsApp => ServiceSpec {
                id: "whatsapp",
                name: "WhatsApp",
                label: "svc-whatsapp",
                url: "https://web.whatsapp.com/",
            },
            Self::Classroom => ServiceSpec {
                id: "classroom",
                name: "Classroom",
                label: "svc-classroom",
                url: "https://classroom.google.com/",
            },
            Self::Slack => ServiceSpec {
                id: "slack",
                name: "Slack",
                label: "svc-slack",
                url: "https://app.slack.com/client",
            },
            Self::Teams => ServiceSpec {
                id: "teams",
                name: "Microsoft Teams",
                label: "svc-teams",
                url: "https://teams.microsoft.com/",
            },
            Self::Messenger => ServiceSpec {
                id: "messenger",
                name: "Messenger",
                label: "svc-messenger",
                url: "https://www.messenger.com/",
            },
            Self::Gmail => ServiceSpec {
                id: "gmail",
                name: "Gmail",
                label: "svc-gmail",
                url: "https://mail.google.com/",
            },
            // addons::start_url swaps in the work address when that was chosen.
            Self::Outlook => ServiceSpec {
                id: "outlook",
                name: "Outlook",
                label: "svc-outlook",
                url: OutlookAccount::Personal.url(),
            },
        }
    }

    /// Whether people can sign in to more than one account of it.
    pub fn supports_accounts(self) -> bool {
        matches!(
            self,
            Self::Discord
                | Self::WhatsApp
                | Self::Classroom
                | Self::Slack
                | Self::Gmail
                | Self::Outlook
        )
    }

    /// The account every service has from the start.
    pub const fn first(self) -> ServiceAccount {
        ServiceAccount {
            service: self,
            slot: 1,
        }
    }

    pub fn supports_preferences(self) -> bool {
        self != Self::Classroom
    }

    pub fn uses_profile_popups(self) -> bool {
        self.is_work_chat() || self.has_contextual_signals() || self == Self::Outlook
    }

    /// Services whose notifications are called emails rather than messages.
    pub fn is_mail(self) -> bool {
        matches!(self, Self::Gmail | Self::Outlook)
    }

    pub fn has_contextual_signals(self) -> bool {
        matches!(self, Self::Messenger | Self::Gmail)
    }

    pub fn is_service_page(self, url: &Url) -> bool {
        if url.scheme() != "https"
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return false;
        }
        match (self, url.host_str()) {
            (Self::Messenger, Some("www.messenger.com")) => {
                let path = url.path().trim_end_matches('/');
                path.is_empty()
                    || ["/t/", "/e2ee/t/"]
                        .iter()
                        .any(|prefix| path.starts_with(prefix))
            }
            // Messenger's chats inside Facebook, where messenger.com may send people.
            (Self::Messenger, Some("www.facebook.com")) => {
                let path = url.path().trim_end_matches('/');
                path == "/messages"
                    || ["/messages/t/", "/messages/e2ee/t/"]
                        .iter()
                        .any(|prefix| path.starts_with(prefix))
            }
            (Self::Gmail, Some("mail.google.com")) => {
                let path = url.path().trim_end_matches('/');
                path == "/mail"
                    || path.strip_prefix("/mail/u/").is_some_and(|account| {
                        !account.is_empty() && account.bytes().all(|byte| byte.is_ascii_digit())
                    })
            }
            _ => false,
        }
    }

    pub fn is_work_chat(self) -> bool {
        matches!(self, Self::Slack | Self::Teams)
    }

    /// Whether a host serves the service's own app, for services that use several.
    pub fn is_app_host(self, host: &str) -> bool {
        match self {
            Self::Slack => host == "app.slack.com",
            Self::Teams => matches!(
                host,
                "teams.microsoft.com" | "teams.cloud.microsoft" | "teams.live.com"
            ),
            Self::Outlook => OUTLOOK_HOSTS.contains(&host),
            Self::Messenger => {
                matches!(host, "www.messenger.com" | "messenger.com" | "www.facebook.com")
            }
            _ => false,
        }
    }
}

/// The original account plus three more. Each one is a whole browser profile
/// with its own processes.
pub const MAX_ACCOUNTS: u8 = 4;

/// One signed-in account of a service. What a service is, such as its address
/// and its links, belongs to `service`. What one account has, such as its page,
/// its sign-in and its unread count, is kept by `ServiceAccount`.
///
/// Slot 1 is written as the plain service id ("gmail") and the others with
/// their slot ("gmail-2"), so files from before there were accounts still read.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ServiceAccount {
    pub service: Service,
    /// 1 is the original. The number never changes: it names the profile folder.
    pub slot: u8,
}

impl ServiceAccount {
    /// None if the service can't have this account.
    pub fn new(service: Service, slot: u8) -> Option<Self> {
        (slot == 1 || (service.supports_accounts() && (2..=MAX_ACCOUNTS).contains(&slot)))
            .then_some(Self { service, slot })
    }

    pub fn is_first(self) -> bool {
        self.slot == 1
    }

    pub fn spec(self) -> ServiceSpec {
        self.service.spec()
    }

    /// The name of its webview. Popups add to it (see webviews.rs).
    pub fn label(self) -> String {
        let label = self.spec().label;
        if self.is_first() {
            label.to_owned()
        } else {
            format!("{label}-{}", self.slot)
        }
    }

    /// The name of its folder under `profiles`.
    pub fn profile_folder(self) -> String {
        crate::profile::folder_name(&self.to_string())
    }

    pub fn profile_path(self) -> PathBuf {
        Path::new("profiles").join(self.profile_folder())
    }

}

/// Puts accounts in a steady order, for lists kept in a set. The sidebar has
/// its own order, which also knows when each account was added (see addons.rs).
pub fn in_order(accounts: impl IntoIterator<Item = ServiceAccount>) -> Vec<ServiceAccount> {
    let mut accounts: Vec<_> = accounts.into_iter().collect();
    accounts.sort_by_key(|account| {
        let service = Service::ALL.iter().position(|id| *id == account.service);
        (service, account.slot)
    });
    accounts
}

impl From<Service> for ServiceAccount {
    fn from(service: Service) -> Self {
        service.first()
    }
}

impl fmt::Display for ServiceAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.spec().id)?;
        if self.is_first() {
            Ok(())
        } else {
            write!(f, "-{}", self.slot)
        }
    }
}

impl std::str::FromStr for ServiceAccount {
    type Err = String;

    fn from_str(id: &str) -> Result<Self, Self::Err> {
        // The numbered ids are tried in full, so "gmail-02" isn't one of them.
        Service::ALL
            .into_iter()
            .flat_map(|service| (1..=MAX_ACCOUNTS).filter_map(move |slot| Self::new(service, slot)))
            .find(|account| account.to_string() == id)
            .ok_or_else(|| format!("{id} is not a service."))
    }
}

impl Serialize for ServiceAccount {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ServiceAccount {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_services_have_stable_ids_and_separate_profiles() {
        let mut profiles = std::collections::HashSet::new();
        for service in Service::ALL {
            assert!(profiles.insert(service.first().profile_path()));
        }
        for (key, service, name, label, url) in [
            (
                "slack",
                Service::Slack,
                "Slack",
                "svc-slack",
                "https://app.slack.com/client",
            ),
            (
                "teams",
                Service::Teams,
                "Microsoft Teams",
                "svc-teams",
                "https://teams.microsoft.com/",
            ),
            (
                "messenger",
                Service::Messenger,
                "Messenger",
                "svc-messenger",
                "https://www.messenger.com/",
            ),
            (
                "gmail",
                Service::Gmail,
                "Gmail",
                "svc-gmail",
                "https://mail.google.com/",
            ),
            (
                "outlook",
                Service::Outlook,
                "Outlook",
                "svc-outlook",
                "https://outlook.live.com/mail/?nlp=1",
            ),
        ] {
            assert_eq!(
                serde_json::from_value::<Service>(key.into()).unwrap(),
                service
            );
            let spec = service.spec();
            assert_eq!((spec.name, spec.label, spec.url), (name, label, url));
            #[cfg(windows)]
            assert_eq!(
                service.first().profile_path(),
                Path::new("profiles").join(label)
            );
        }
    }

    #[test]
    fn the_rail_order_puts_add_ons_before_telegram() {
        use Service::*;
        assert_eq!(
            Service::ALL,
            [Discord, WhatsApp, Classroom, Slack, Teams, Gmail, Outlook, Messenger, Telegram]
        );
        let addons: Vec<_> = Service::ALL.into_iter().filter(|id| id.is_addon()).collect();
        assert_eq!(addons, [Outlook, Messenger]);
    }

    #[test]
    fn outlook_opens_the_address_for_its_account_type() {
        for account in [OutlookAccount::Personal, OutlookAccount::Work] {
            let url = Url::parse(account.url()).unwrap();
            assert!(Service::Outlook.is_app_host(url.host_str().unwrap()));
        }
        assert_ne!(OutlookAccount::Personal.url(), OutlookAccount::Work.url());
        assert!(Service::Outlook.uses_profile_popups() && Service::Outlook.is_mail());
        assert!(!Service::Outlook.is_app_host("outlook.live.com.example.test"));
    }

    #[test]
    fn classroom_has_an_independent_persistent_profile() {
        let id: Service = serde_json::from_str(r#""classroom""#).unwrap();
        let spec = id.spec();
        assert_eq!(spec.url, "https://classroom.google.com/");
        assert_eq!(spec.label, "svc-classroom");
        assert_eq!(
            id.first().profile_path(),
            Path::new("profiles").join(crate::profile::folder_name("classroom"))
        );
        assert!(!id.supports_preferences());
        for chat in [Service::Telegram, Service::Discord, Service::WhatsApp] {
            assert_ne!(id.first().profile_path(), chat.first().profile_path());
        }
    }

    #[test]
    fn telegram_keeps_its_label_and_windows_profile() {
        let telegram = Service::Telegram.spec();
        assert_eq!(telegram.label, "svc-telegram");
        assert_eq!(telegram.url, "https://web.telegram.org/a/");
        #[cfg(windows)]
        assert_eq!(
            Service::Telegram.first().profile_path(),
            Path::new("profiles/svc-telegram")
        );
    }

    #[test]
    fn discord_uses_a_separate_view_and_profile() {
        let discord = Service::Discord.spec();
        assert_eq!(discord.label, "svc-discord");
        assert_eq!(discord.url, "https://discord.com/app");
        #[cfg(windows)]
        assert_eq!(
            Service::Discord.first().profile_path(),
            Path::new("profiles/svc-discord")
        );
        assert_ne!(
            Service::Discord.first().profile_path(),
            Service::Telegram.first().profile_path()
        );
    }

    #[test]
    fn whatsapp_uses_its_official_url_and_own_stable_profile() {
        let whatsapp = Service::WhatsApp.spec();
        assert_eq!(whatsapp.url, "https://web.whatsapp.com/");
        assert_eq!(whatsapp.label, "svc-whatsapp");
        let profile = Service::WhatsApp.first().profile_path();
        #[cfg(windows)]
        assert_eq!(profile, Path::new("profiles/svc-whatsapp"));
        #[cfg(not(windows))]
        assert_eq!(profile, Path::new("profiles/whatsapp"));
        for service in [Service::Telegram, Service::Discord] {
            assert_ne!(whatsapp.label, service.spec().label);
            assert_ne!(profile, service.first().profile_path());
        }
    }

    #[test]
    fn account_ids_round_trip_and_others_are_refused() {
        let parse = |id: &str| serde_json::from_value::<ServiceAccount>(id.into());
        for (id, service, slot) in [
            ("gmail", Service::Gmail, 1),
            ("gmail-2", Service::Gmail, 2),
            ("whatsapp-3", Service::WhatsApp, 3),
            ("outlook-4", Service::Outlook, 4),
            ("slack-2", Service::Slack, 2),
            ("classroom-2", Service::Classroom, 2),
            ("teams", Service::Teams, 1),
        ] {
            let account = parse(id).unwrap();
            assert_eq!(account, ServiceAccount { service, slot });
            assert_eq!(serde_json::to_value(account).unwrap(), id);
        }
        for id in [
            "gmail-1", "gmail-0", "gmail-5", "teams-2", "gmail-02", "gmail-x", "gmail-", "Gmail",
            "gmail-2 ", "",
        ] {
            assert!(parse(id).is_err(), "{id:?}");
        }
        assert_eq!(ServiceAccount::new(Service::Teams, 2), None);
        assert_eq!(ServiceAccount::new(Service::Gmail, MAX_ACCOUNTS + 1), None);
    }

    #[test]
    fn the_first_account_keeps_the_label_and_folder_it_always_had() {
        use std::collections::HashSet;
        let (mut labels, mut folders) = (HashSet::new(), HashSet::new());
        for service in Service::ALL {
            let first = service.first();
            assert_eq!(first.label(), format!("svc-{}", service.spec().id));
            assert_eq!(first.label(), service.spec().label);
            assert_eq!(
                first.profile_folder(),
                crate::profile::folder_name(service.spec().id)
            );
            for slot in 1..=MAX_ACCOUNTS {
                if let Some(account) = ServiceAccount::new(service, slot) {
                    assert!(labels.insert(account.label()));
                    assert!(folders.insert(account.profile_path()));
                }
            }
        }
        // Nine services, and three more accounts for each of the six that can.
        assert_eq!((labels.len(), folders.len()), (27, 27));
        let second = ServiceAccount::new(Service::Gmail, 2).unwrap();
        assert_eq!(second.label(), "svc-gmail-2");
        #[cfg(windows)]
        assert_eq!(second.profile_path(), Path::new("profiles/svc-gmail-2"));
    }

    #[test]
    fn accounts_are_keys_in_settings_files_old_and_new() {
        use std::collections::HashMap;
        // As 0.5.5 wrote it.
        let old: HashMap<ServiceAccount, bool> =
            serde_json::from_str(r#"{"telegram":true,"gmail":false}"#).unwrap();
        assert_eq!(
            old,
            HashMap::from([
                (Service::Telegram.first(), true),
                (Service::Gmail.first(), false)
            ])
        );
        let second = ServiceAccount::new(Service::Gmail, 2).unwrap();
        let saved = serde_json::to_string(&HashMap::from([(second, true)])).unwrap();
        assert_eq!(saved, r#"{"gmail-2":true}"#);
    }
}
