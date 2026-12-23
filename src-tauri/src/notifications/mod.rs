// Notification routing and generic previews for service notifications.

#[cfg(target_os = "macos")]
pub(crate) mod macos;
#[cfg(windows)]
mod windows;

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};

use serde::{Deserialize, Serialize};
use tauri::{App, AppHandle, Emitter, EventTarget, Manager, State, Webview};
use url::Url;

use crate::{
    desktop,
    history::Silenced,
    services::{Service, ServiceAccount},
    settings,
};

const SETTINGS_FILE: &str = "desktop-alerts.json";
const PREVIEW_FILE: &str = "alert-previews.json";
type Preferences = HashMap<ServiceAccount, bool>;

pub struct Alerts(Mutex<Preferences>);

/// Whether banners show the sender and message text. Off by default: a
/// preview reaches Windows' notification centre and anyone who sees the screen.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct PreviewSetting {
    show_preview: bool,
}

pub struct Previews(AtomicBool);

impl Previews {
    fn shown(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

/// Banner pictures, written next to the profiles because Windows only loads
/// toast images from files.
pub struct Icons(Option<PathBuf>);

const APP_ICON: &[u8] = include_bytes!("../../icons/oriole.png");
const APP_ICON_FILE: &str = "oriole.png";

fn service_icon(service: Service) -> &'static [u8] {
    match service {
        Service::Telegram => include_bytes!("../../icons/services/telegram.png"),
        Service::Discord => include_bytes!("../../icons/services/discord.png"),
        Service::WhatsApp => include_bytes!("../../icons/services/whatsapp.png"),
        Service::Classroom => include_bytes!("../../icons/services/classroom.png"),
        Service::Slack => include_bytes!("../../icons/services/slack.png"),
        Service::Teams => include_bytes!("../../icons/services/teams.png"),
        Service::Messenger => include_bytes!("../../icons/services/messenger.png"),
        Service::Gmail => include_bytes!("../../icons/services/gmail.png"),
        Service::Outlook => include_bytes!("../../icons/services/outlook.png"),
    }
}

fn icon_name(service: Service) -> String {
    let id = serde_json::to_value(service).expect("service id");
    format!("{}.png", id.as_str().expect("service id is a string"))
}

fn write_icons(directory: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(directory)?;
    let mut files = vec![(APP_ICON_FILE.to_owned(), APP_ICON)];
    files.extend(Service::ALL.map(|service| (icon_name(service), service_icon(service))));
    for (name, bytes) in files {
        let path = directory.join(name);
        if std::fs::read(&path).ok().as_deref() != Some(bytes) {
            std::fs::write(path, bytes)?;
        }
    }
    Ok(())
}

impl Icons {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    fn app(&self) -> Option<PathBuf> {
        self.0
            .as_ref()
            .map(|directory| directory.join(APP_ICON_FILE))
    }

    fn service(&self, service: Service) -> Option<PathBuf> {
        self.0
            .as_ref()
            .map(|directory| directory.join(icon_name(service)))
    }
}

pub fn setup(app: &App) {
    let preferences = settings::path(app.handle(), SETTINGS_FILE)
        .ok()
        .map(|path| settings::read(&path))
        .unwrap_or_default();
    app.manage(Alerts(Mutex::new(preferences)));
    let preview = settings::path(app.handle(), PREVIEW_FILE)
        .ok()
        .map(|path| settings::read::<PreviewSetting>(&path))
        .unwrap_or_default();
    app.manage(Previews(AtomicBool::new(preview.show_preview)));
    let icons = app
        .path()
        .app_local_data_dir()
        .ok()
        .map(|directory| directory.join("toast-icons"))
        .filter(|directory| write_icons(directory).is_ok());
    app.manage(Icons(icons));
    #[cfg(target_os = "macos")]
    macos::setup(app.handle());
    #[cfg(windows)]
    windows::register_identity(app.handle());
}

#[tauri::command]
pub fn alert_previews(state: State<'_, Previews>) -> bool {
    state.shown()
}

#[tauri::command]
pub fn set_alert_previews(
    app: AppHandle,
    state: State<'_, Previews>,
    enabled: bool,
) -> Result<(), String> {
    let path = settings::path(&app, PREVIEW_FILE)?;
    settings::write(
        &path,
        &PreviewSetting {
            show_preview: enabled,
        },
    )
    .map_err(|_| "Could not save the message preview setting.")?;
    state.0.store(enabled, Ordering::Release);
    Ok(())
}

#[tauri::command]
pub fn desktop_alerts(state: State<'_, Alerts>) -> Preferences {
    state.0.lock().expect("desktop alert settings").clone()
}

#[tauri::command]
pub fn set_desktop_alert(
    app: AppHandle,
    state: State<'_, Alerts>,
    service_id: ServiceAccount,
    enabled: bool,
) -> Result<(), String> {
    if !service_id.service.supports_preferences() {
        return Err("Choose a service that supports desktop alerts.".into());
    }
    crate::addons::require(&app, service_id)?;
    let path = settings::path(&app, SETTINGS_FILE)?;
    let mut preferences = state.0.lock().expect("desktop alert settings");
    let mut updated = preferences.clone();
    updated.insert(service_id, enabled);
    settings::write(&path, &updated).map_err(|_| "Could not save the desktop alert setting.")?;
    *preferences = updated;
    #[cfg(target_os = "macos")]
    {
        drop(preferences);
        macos::allow(&app, service_id, enabled);
        if enabled {
            macos::ask(&app);
        }
    }
    Ok(())
}

/// Whether the system keeps oriole's banners back whatever is chosen here.
/// Only a Mac says so, and only its Settings ask.
#[tauri::command]
pub async fn desktop_alerts_blocked() -> bool {
    #[cfg(target_os = "macos")]
    return macos::blocked();
    #[cfg(not(target_os = "macos"))]
    false
}

/// Opens the system's page about oriole's banners.
#[tauri::command]
pub fn open_alert_settings(_app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    if macos::open_settings(&_app) {
        return Ok(());
    }
    Err("Could not open the notification settings.".into())
}

/// The account was removed for good.
pub fn forget_settings(app: &AppHandle, account: ServiceAccount) {
    let state = app.state::<Alerts>();
    let mut preferences = state.0.lock().expect("desktop alert settings");
    let mut updated = preferences.clone();
    if updated.remove(&account).is_none() {
        return;
    }
    let saved = settings::path(app, SETTINGS_FILE)
        .and_then(|path| settings::write(&path, &updated).map_err(|error| error.to_string()));
    if let Err(error) = saved {
        eprintln!("Could not save the desktop alert setting. {error}");
    }
    *preferences = updated;
}

fn trusted_origin(service: Service, origin: &str) -> bool {
    let spec = service.spec();
    let Ok(origin) = Url::parse(origin) else {
        return false;
    };
    let expected = Url::parse(spec.url).expect("trusted service URL");
    let trusted_host = if service.is_work_chat()
        || matches!(service, Service::Outlook | Service::Messenger)
    {
        origin.port().is_none()
            && origin
                .host_str()
                .is_some_and(|host| service.is_app_host(host))
    } else {
        origin.origin() == expected.origin()
    };
    origin.scheme() == "https"
        && trusted_host
        && origin.username().is_empty()
        && origin.password().is_none()
        && origin.path() == "/"
        && origin.query().is_none()
        && origin.fragment().is_none()
}

/// What a banner says when one may be shown: "New email" or "New message".
fn route(
    service: Service,
    origin: &str,
    enabled: bool,
    app_foreground: bool,
    view_focused: bool,
    page: Option<&Url>,
    dnd_on: bool,
) -> Option<&'static str> {
    if dnd_on
        || !service.supports_preferences()
        || !enabled
        || !trusted_origin(service, origin)
        || (app_foreground && view_focused)
        || (service.has_contextual_signals()
            && !page.is_some_and(|url| service.is_service_page(url)))
    {
        return None;
    }
    Some(if service.is_mail() {
        "New email"
    } else {
        "New message"
    })
}

/// Whether a notification leaves the service marked as unread until someone
/// looks at it. Unlike `route`, this holds even if no banner is shown, as
/// during Do not disturb, unless the service is already on screen in the
/// active window.
fn leaves_unread(service: Service, origin: &str, enabled: bool, in_view: bool) -> bool {
    service.supports_preferences() && enabled && !in_view && trusted_origin(service, origin)
}

/// Whether a notification is a message or an email from the service itself,
/// and so belongs in the history. Unlike `leaves_unread`, this also holds
/// while the service's alerts are off, and while it is on screen.
fn is_message(service: Service, origin: &str, page: Option<&Url>) -> bool {
    service.supports_preferences()
        && trusted_origin(service, origin)
        && (!service.has_contextual_signals()
            || page.is_some_and(|url| service.is_service_page(url)))
}

/// Why `route` shows no banner for a message, if it doesn't.
fn silenced(enabled: bool, dnd_on: bool, looking: bool) -> Option<Silenced> {
    if !enabled {
        Some(Silenced::AlertsOff)
    } else if dnd_on {
        Some(Silenced::Dnd)
    } else {
        looking.then_some(Silenced::Focused)
    }
}

/// What a banner says. Without a preview it names only the account.
#[derive(Debug, Eq, PartialEq)]
struct Banner {
    title: String,
    body: String,
    attribution: Option<String>,
}

const PREVIEW_LIMIT: usize = 200;

fn clip(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > PREVIEW_LIMIT {
        let mut clipped: String = text.chars().take(PREVIEW_LIMIT - 1).collect();
        clipped.push('…');
        clipped
    } else {
        text
    }
}

fn banner(name: &str, generic_body: &str, preview: Option<(&str, &str)>) -> Banner {
    match preview.map(|(title, body)| (clip(title), clip(body))) {
        Some((title, body)) if !title.is_empty() => Banner {
            title,
            body: if body.is_empty() {
                generic_body.to_owned()
            } else {
                body
            },
            attribution: Some(name.to_owned()),
        },
        _ => Banner {
            title: name.to_owned(),
            body: generic_body.to_owned(),
            attribution: None,
        },
    }
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
fn xml_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            // XML 1.0 forbids most control characters.
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
fn toast_xml(service: Service, banner: &Banner, icon: Option<&Path>, silent: bool) -> String {
    let image = icon
        .and_then(|path| Url::from_file_path(path).ok())
        .map(|url| {
            format!(
                r#"<image placement="appLogoOverride" src="{}"/>"#,
                xml_text(url.as_str())
            )
        })
        .unwrap_or_default();
    let attribution = banner
        .attribution
        .as_deref()
        .map(|name| {
            format!(
                r#"<text placement="attribution">via {}</text>"#,
                xml_text(name)
            )
        })
        .unwrap_or_default();
    let audio = if silent {
        r#"<audio silent="true"/>"#
    } else if service.is_mail() {
        r#"<audio src="ms-winsoundevent:Notification.Mail"/>"#
    } else {
        r#"<audio src="ms-winsoundevent:Notification.IM"/>"#
    };
    format!(
        r#"<toast><visual><binding template="ToastGeneric">{image}<text hint-maxLines="1">{}</text><text>{}</text>{attribution}</binding></visual>{audio}</toast>"#,
        xml_text(&banner.title),
        xml_text(&banner.body),
    )
}

/// A banner from oriole itself. It never names people or messages.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn summary_xml(title: &str, body: &str) -> String {
    format!(
        r#"<toast><visual><binding template="ToastGeneric"><text hint-maxLines="1">{}</text><text>{}</text></binding></visual></toast>"#,
        xml_text(title),
        xml_text(body),
    )
}

/// What a banner from oriole itself is about. A new one replaces the last one
/// of its kind only.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Own {
    Summary,
    Update,
}

/// Shows the banner after Do not disturb. Clicking it opens the window.
pub fn show_summary(app: &AppHandle, title: &'static str, body: String) {
    show_own(app, Own::Summary, title.into(), body, |app| {
        desktop::restore(app);
    });
}

/// Says that a new version is ready. Clicking it shows what's new.
pub fn show_update(app: &AppHandle, title: String, body: String) {
    show_own(
        app,
        Own::Update,
        title,
        body,
        crate::updates::open_from_banner,
    );
}

fn show_own(app: &AppHandle, kind: Own, title: String, body: String, clicked: fn(&AppHandle)) {
    crate::webviews::after_callback(app, move |_app| {
        #[cfg(windows)]
        if let Err(error) = windows::show_own(_app, kind, &title, &body, clicked) {
            eprintln!(
                "Windows could not deliver a desktop alert (0x{:08X}).",
                error.code().0 as u32
            );
        }
        #[cfg(target_os = "macos")]
        macos::show_own(kind, &title, &body, clicked);
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = (kind, title, body, clicked);
    });
}

#[cfg_attr(target_os = "macos", allow(dead_code))]
fn click_callback(account: ServiceAccount, select: impl Fn(ServiceAccount)) -> impl Fn() {
    let clicked = AtomicBool::new(false);
    move || {
        if !clicked.swap(true, Ordering::AcqRel) {
            select(account);
        }
    }
}

fn open_service(app: &AppHandle, account: ServiceAccount) {
    // While locked the window shows the lock screen, and the service waits.
    if desktop::restore(app) && !crate::lock::hold_for_unlock(app, account) {
        let _ = app.emit_to(EventTarget::webview("shell"), "desktop-alert-open", account);
    }
}

pub fn attach(webview: &Webview, account: ServiceAccount) {
    #[cfg(windows)]
    windows::attach(webview, account);
    #[cfg(target_os = "macos")]
    macos::attach(webview, account);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (webview, account);
}

/// Lets go of a service's page before its view closes, so adding the service
/// again can attach to the new one. Runs on the main thread.
pub fn detach(account: ServiceAccount) {
    #[cfg(windows)]
    windows::detach(account);
    #[cfg(target_os = "macos")]
    macos::detach(account);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = account;
}

pub fn detach_all() {
    #[cfg(target_os = "macos")]
    macos::detach_all();
    #[cfg(windows)]
    windows::detach_all();
}

#[cfg(test)]
mod tests {
    use super::*;
    use Service::{Discord, Telegram, WhatsApp};

    #[test]
    fn work_chat_alerts_default_off_and_only_trust_chat_origins() {
        let legacy: Preferences = serde_json::from_str(r#"{"telegram":true}"#).unwrap();
        assert!(legacy[&Telegram.first()]);
        for (service, origin) in [
            (Service::Slack, "https://app.slack.com"),
            (Service::Teams, "https://teams.microsoft.com"),
            (Service::Teams, "https://teams.cloud.microsoft"),
        ] {
            assert_eq!(
                route(
                    service,
                    origin,
                    legacy.get(&service.first()).copied().unwrap_or(false),
                    false,
                    false,
                    None,
                    false,
                ),
                None
            );
            assert_eq!(
                route(service, origin, true, false, false, None, false),
                Some("New message")
            );
        }
        assert!(!trusted_origin(Service::Slack, "https://slack.com"));
        assert!(!trusted_origin(
            Service::Teams,
            "https://login.microsoftonline.com"
        ));
        assert!(!trusted_origin(
            Service::Teams,
            "https://teams.cloud.microsoft.example.test"
        ));
    }

    #[test]
    fn outlook_alerts_come_from_any_of_its_hosts_and_say_new_email() {
        for origin in [
            "https://outlook.live.com",
            "https://outlook.office.com",
            "https://outlook.cloud.microsoft",
        ] {
            assert_eq!(
                route(Service::Outlook, origin, true, false, false, None, false),
                Some("New email")
            );
        }
        assert!(!trusted_origin(Service::Outlook, "https://login.live.com"));
    }

    #[test]
    fn first_banner_keeps_its_service_after_a_second_banner_arrives() {
        let selections = Mutex::new(Vec::new());
        assert!(route(
            WhatsApp,
            "https://web.whatsapp.com/",
            true,
            true,
            false,
            None,
            false
        )
        .is_some());
        let first = click_callback(WhatsApp.first(), |service| selections.lock().unwrap().push(service));
        assert!(route(Discord, "https://discord.com/", true, true, false, None, false).is_some());
        let _second = click_callback(Discord.first(), |service| selections.lock().unwrap().push(service));
        first();
        first();
        assert_eq!(*selections.lock().unwrap(), [WhatsApp.first()]);
    }

    #[test]
    fn focused_chat_is_suppressed_and_minimized_or_background_app_can_show() {
        let origin = "https://web.whatsapp.com/";
        assert_eq!(route(WhatsApp, origin, true, true, true, None, false), None);
        assert_eq!(
            route(WhatsApp, origin, true, false, true, None, false),
            Some("New message")
        );
        assert_eq!(
            route(WhatsApp, origin, true, true, false, None, false),
            Some("New message")
        );
        assert_eq!(route(WhatsApp, origin, false, false, false, None, false), None);
    }

    #[test]
    fn an_alert_marks_a_service_unread_unless_it_is_in_view() {
        let origin = "https://discord.com";
        assert!(leaves_unread(Discord, origin, true, false));
        assert!(!leaves_unread(Discord, origin, true, true));
        assert!(!leaves_unread(Discord, origin, false, false));
        assert!(!leaves_unread(Discord, "https://example.test", true, false));
        assert!(!leaves_unread(
            Service::Classroom,
            "https://classroom.google.com",
            true,
            false
        ));
    }

    #[test]
    fn the_history_takes_every_message_and_says_why_it_was_quiet() {
        let origin = "https://discord.com";
        assert!(is_message(Discord, origin, None));
        assert!(!is_message(Discord, "https://example.test", None));
        assert!(!is_message(
            Service::Classroom,
            "https://classroom.google.com",
            None
        ));
        // Messenger's chats count, on messenger.com and inside Facebook, but
        // Facebook's own notifications are not messages.
        for (origin, page, message) in [
            ("https://www.messenger.com", "/t/test/", true),
            ("https://www.messenger.com", "/marketplace/", false),
            ("https://www.facebook.com", "/messages/t/test/", true),
            ("https://www.facebook.com", "/notifications/", false),
        ] {
            let page = Url::parse(&format!("{origin}{page}")).unwrap();
            assert_eq!(
                is_message(Service::Messenger, origin, Some(&page)),
                message,
                "{page}"
            );
            assert!(!is_message(Service::Messenger, origin, None));
        }
        for origin in ["https://messenger.com.example.test", "https://m.facebook.com"] {
            let page = Url::parse(&format!("{origin}/t/test/")).unwrap();
            assert!(!is_message(Service::Messenger, origin, Some(&page)));
        }

        // It names a reason exactly when no banner is shown.
        for (enabled, dnd_on, looking, reason) in [
            (true, false, false, None),
            (true, false, true, Some(Silenced::Focused)),
            (true, true, true, Some(Silenced::Dnd)),
            (false, true, false, Some(Silenced::AlertsOff)),
        ] {
            assert_eq!(silenced(enabled, dnd_on, looking), reason);
            assert_eq!(
                route(Discord, origin, enabled, looking, looking, None, dnd_on).is_none(),
                reason.is_some()
            );
        }
    }

    #[test]
    fn new_services_require_opt_in_and_their_service_page_for_generic_alerts() {
        let legacy: Preferences =
            serde_json::from_str(r#"{"telegram":true,"slack":true,"teams":false}"#).unwrap();
        assert!(legacy[&Telegram.first()] && legacy[&Service::Slack.first()]);
        assert!(!legacy[&Service::Teams.first()]);
        for (service, origin, page, other, body) in [
            (
                Service::Gmail,
                "https://mail.google.com",
                "https://mail.google.com/mail/u/2/#sent",
                "https://accounts.google.com/AccountChooser",
                "New email",
            ),
            (
                Service::Messenger,
                "https://www.messenger.com",
                "https://www.messenger.com/t/test/",
                "https://www.messenger.com/marketplace/",
                "New message",
            ),
            (
                Service::Messenger,
                "https://www.facebook.com",
                "https://www.facebook.com/messages/t/test/",
                "https://www.facebook.com/notifications/",
                "New message",
            ),
        ] {
            let page = Url::parse(page).unwrap();
            let other = Url::parse(other).unwrap();
            assert!(!legacy.contains_key(&service.first()));
            assert_eq!(
                route(service, origin, false, false, false, Some(&page), false),
                None
            );
            assert_eq!(
                route(service, origin, true, false, false, Some(&page), false),
                Some(body)
            );
            assert_eq!(route(service, origin, true, true, true, Some(&page), false), None);
            assert_eq!(
                route(service, origin, true, false, false, Some(&other), false),
                None
            );
            assert_eq!(
                route(
                    service,
                    "https://accounts.google.com",
                    true,
                    false,
                    false,
                    Some(&page),
                    false
                ),
                None
            );
            assert_eq!(route(service, origin, true, false, false, None, false), None);
        }
    }
    #[test]
    fn banners_stay_generic_unless_a_preview_has_a_sender() {
        let banner = |preview| banner("Discord", "New message", preview);
        assert_eq!(
            banner(None),
            Banner {
                title: "Discord".into(),
                body: "New message".into(),
                attribution: None
            }
        );
        assert_eq!(
            banner(Some(("  ", "hi"))).title,
            "Discord"
        );
        let shown = banner(Some(("Friend", "  see\nyou   soon ")));
        assert_eq!(
            shown,
            Banner {
                title: "Friend".into(),
                body: "see you soon".into(),
                attribution: Some("Discord".into())
            }
        );
        assert_eq!(
            banner(Some(("Friend", ""))).body,
            "New message"
        );
        let long = "x".repeat(500);
        let clipped = banner(Some((&long, &long)));
        assert_eq!(clipped.body.chars().count(), PREVIEW_LIMIT);
        assert!(clipped.body.ends_with('…'));
    }

    #[test]
    fn toast_xml_escapes_page_text_and_picks_icon_and_sound() {
        let shown = Banner {
            title: "<b>Tom & \"Jo\"</b>".into(),
            body: "a\u{7}b".into(),
            attribution: Some("Discord".into()),
        };
        let icon = std::env::temp_dir().join("toast icons").join("discord.png");
        let xml = toast_xml(Discord, &shown, Some(&icon), false);
        assert!(xml.contains("&lt;b&gt;Tom &amp; &quot;Jo&quot;&lt;/b&gt;"));
        assert!(xml.contains("<text>a b</text>"));
        assert!(xml.contains(r#"<text placement="attribution">via Discord</text>"#));
        assert!(xml.contains(r#"placement="appLogoOverride" src="file:///"#));
        assert!(xml.contains("toast%20icons/discord.png"));
        assert!(xml.contains("Notification.IM"));
        let gmail = toast_xml(
            Service::Gmail,
            &banner("Gmail", "New email", None),
            None,
            false,
        );
        assert!(gmail.contains("Notification.Mail") && !gmail.contains("<image"));
        assert!(!gmail.contains("attribution"));
        assert!(toast_xml(Discord, &shown, None, true).contains(r#"<audio silent="true"/>"#));
    }

    #[test]
    fn do_not_disturb_holds_back_the_banner_but_not_the_unread_mark() {
        let origin = "https://discord.com";
        assert!(route(Discord, origin, true, false, false, None, false).is_some());
        assert_eq!(route(Discord, origin, true, false, false, None, true), None);
        assert!(leaves_unread(Discord, origin, true, false));
        assert!(summary_xml("A & B", "<b>").contains("<text>&lt;b&gt;</text>"));
    }

    #[test]
    fn previews_default_off_and_every_service_has_an_icon() {
        assert!(!PreviewSetting::default().show_preview);
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join(PREVIEW_FILE);
        assert!(!settings::read::<PreviewSetting>(&file).show_preview);
        settings::write(&file, &PreviewSetting { show_preview: true }).unwrap();
        assert!(settings::read::<PreviewSetting>(&file).show_preview);
        let icons = directory.path().join("icons");
        write_icons(&icons).unwrap();
        for service in Service::ALL {
            let bytes = std::fs::read(icons.join(icon_name(service))).unwrap();
            assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        }
        assert!(icons.join("oriole.png").exists());
    }

    #[test]
    fn sender_must_match_the_services_exact_https_origin() {
        assert!(trusted_origin(Telegram, "https://web.telegram.org"));
        assert!(trusted_origin(Discord, "https://discord.com"));
        for origin in [
            "http://web.whatsapp.com/",
            "https://whatsapp.com/",
            "https://web.whatsapp.com.evil.example/",
            "https://web.whatsapp.com:123/",
            "https://user@web.whatsapp.com/",
            "https://web.whatsapp.com/path",
            "https://discord.com/",
        ] {
            assert!(!trusted_origin(WhatsApp, origin));
        }
    }

    #[test]
    fn preferences_start_empty_and_support_replacements_on_disk() {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("settings").join(SETTINGS_FILE);
        assert!(settings::read::<Preferences>(&file).is_empty());
        settings::write(&file, &HashMap::from([(WhatsApp.first(), true)])).unwrap();
        settings::write(&file, &HashMap::from([(WhatsApp.first(), false), (Discord.first(), true)])).unwrap();
        assert_eq!(
            settings::read::<Preferences>(&file),
            HashMap::from([(WhatsApp.first(), false), (Discord.first(), true)])
        );
    }

    #[test]
    fn a_banner_names_the_account_and_each_has_its_own_switch() {
        let second = ServiceAccount::new(Service::Gmail, 2).unwrap();
        assert_eq!(banner("Gmail 2", "New email", None).title, "Gmail 2");
        let shown = banner("Work", "New email", Some(("Friend", "Hi")));
        assert_eq!(shown.attribution.as_deref(), Some("Work"));
        let preferences: Preferences =
            serde_json::from_str(r#"{"gmail":false,"gmail-2":true}"#).unwrap();
        assert!(preferences[&second] && !preferences[&Service::Gmail.first()]);
    }
}
