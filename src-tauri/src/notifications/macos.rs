// Service notifications on macOS.
//
// WebKit has no web notifications for an app, so page.js provides them and
// hands each one over through a message handler that only this page has. The
// rules in mod.rs decide what becomes of it, as they do on Windows, and
// macOS' notification centre shows the banner.

use std::{cell::RefCell, collections::HashMap, path::PathBuf, sync::OnceLock};

use block2::{Block, RcBlock};
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject},
    AnyThread, DefinedClass, MainThreadOnly,
};
use objc2_app_kit::{NSApplication, NSView, NSWorkspace};
use objc2_foundation::{
    ns_string, NSArray, NSBundle, NSDictionary, NSError, NSNumber, NSString, NSURL,
};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNAuthorizationStatus, UNMutableNotificationContent, UNNotification,
    UNNotificationAttachment, UNNotificationDefaultActionIdentifier,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNNotificationSettings, UNNotificationSound, UNUserNotificationCenter,
    UNUserNotificationCenterDelegate,
};
use objc2_web_kit::{
    WKFrameInfo, WKScriptMessage, WKScriptMessageHandler, WKUserContentController, WKUserScript,
    WKWebView,
};
use tauri::{AppHandle, Emitter, EventTarget, Manager, Webview};
use url::Url;

use super::{
    banner, clip, is_message, leaves_unread, open_service, route, silenced, Alerts, Icons, Own,
    Previews, ServiceAccount,
};
use crate::{
    links::macos::{frame_origin, with_native},
    trace::link_trace,
};

const CHANNEL: &str = "orioleNotification";
const SCRIPT: &str = include_str!("page.js");
const GRANTED: &str = "let granted = __GRANTED__;";
/// More than any page shows at a time. The oldest can no longer be clicked
/// through to its page, only to its service.
const BANNERS: usize = 200;
const ACCOUNT: &str = "account";
const OWN: &str = "own";

/// The page script for a service whose alerts are on or off at the moment.
pub fn page_script(app: &AppHandle, account: ServiceAccount) -> String {
    script(enabled(app, account))
}

fn script(granted: bool) -> String {
    SCRIPT.replace(GRANTED, &format!("let granted = {granted};"))
}

fn enabled(app: &AppHandle, account: ServiceAccount) -> bool {
    // Views can be made before the settings are there only if setup failed.
    app.try_state::<Alerts>().is_some_and(|alerts| {
        alerts
            .0
            .lock()
            .expect("desktop alert settings")
            .get(&account)
            .copied()
            .unwrap_or(false)
    })
}

/// The notification centre, which exists only for an app in a bundle. Asking
/// for it from a bare program, as a developer runs it, ends the program.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    static BUNDLED: OnceLock<bool> = OnceLock::new();
    BUNDLED
        .get_or_init(|| {
            let bundle = NSBundle::mainBundle();
            bundle.bundleIdentifier().is_some()
                && bundle.bundlePath().to_string().ends_with(".app")
        })
        .then(UNUserNotificationCenter::currentNotificationCenter)
}

struct PageBanner {
    /// What the notification centre knows it by.
    identifier: String,
    account: ServiceAccount,
    /// What the page knows it by, in which frame.
    page: f64,
    frame: Retained<WKFrameInfo>,
}

thread_local! {
    /// Oldest first.
    static SHOWN: RefCell<Vec<PageBanner>> = const { RefCell::new(Vec::new()) };
    static OWN_CLICKS: RefCell<HashMap<&'static str, fn(&AppHandle)>> = RefCell::default();
    static CENTER_DELEGATE: RefCell<Option<Retained<CenterDelegate>>> = const { RefCell::new(None) };
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[name = "OrioleNotificationCenterDelegate"]
    #[ivars = AppHandle]
    struct CenterDelegate;

    unsafe impl NSObjectProtocol for CenterDelegate {}

    unsafe impl UNUserNotificationCenterDelegate for CenterDelegate {
        /// oriole decides for itself what is shown while it is in front.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn present(
            &self,
            _center: &UNUserNotificationCenter,
            _notification: &UNNotification,
            present: &Block<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            present.call((UNNotificationPresentationOptions::Banner
                | UNNotificationPresentationOptions::List
                | UNNotificationPresentationOptions::Sound,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn respond(
            &self,
            _center: &UNUserNotificationCenter,
            response: &UNNotificationResponse,
            done: &Block<dyn Fn()>,
        ) {
            let action = response.actionIdentifier();
            if &*action == unsafe { UNNotificationDefaultActionIdentifier } {
                let request = response.notification().request();
                let info = request.content().userInfo();
                let value = |key: &str| {
                    // SAFETY: a dictionary takes any object as a key.
                    let info: &NSDictionary<NSString, AnyObject> = unsafe { info.cast_unchecked() };
                    info.objectForKey(&NSString::from_str(key))?
                        .downcast::<NSString>()
                        .ok()
                        .map(|value| value.to_string())
                };
                let identifier = request.identifier().to_string();
                let (account, own) = (value(ACCOUNT), value(OWN));
                // macOS may call this on a thread of its own.
                let app = self.ivars().clone();
                let _ = self.ivars().run_on_main_thread(move || {
                    if let Some(account) = account.and_then(|id| id.parse().ok()) {
                        clicked(&app, &identifier, account);
                    } else if let Some(own) = own {
                        own_clicked(&app, &own);
                    }
                });
            }
            done.call(());
        }
    }
);

pub(super) fn setup(app: &AppHandle) {
    let Some(center) = center() else {
        link_trace!("not running from an app bundle: no desktop alerts");
        return;
    };
    let delegate = CenterDelegate::alloc().set_ivars(app.clone());
    let delegate: Retained<CenterDelegate> = unsafe { msg_send![super(delegate), init] };
    center.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    CENTER_DELEGATE.set(Some(delegate));
}

/// Asks to show banners. macOS puts the question to the person once, and
/// answers for them ever after.
pub(super) fn ask(app: &AppHandle) {
    let Some(center) = center() else { return };
    let app = app.clone();
    center.requestAuthorizationWithOptions_completionHandler(
        UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
        &RcBlock::new(move |granted: Bool, error: *mut NSError| {
            link_trace!("macOS alerts allowed={}", granted.as_bool());
            if let Some(error) = unsafe { error.as_ref() } {
                link_trace!("macOS alerts: {}", error.localizedDescription());
            }
            let _ = app.emit_to(EventTarget::webview("shell"), "desktop-alerts-asked", ());
        }),
    );
}

/// Whether the person has switched oriole's alerts off in System Settings.
pub(super) fn blocked() -> bool {
    let Some(center) = center() else { return false };
    let (answer, answers) = std::sync::mpsc::channel();
    center.getNotificationSettingsWithCompletionHandler(&RcBlock::new(
        move |settings: std::ptr::NonNull<UNNotificationSettings>| {
            let status = unsafe { settings.as_ref() }.authorizationStatus();
            let _ = answer.send(status == UNAuthorizationStatus::Denied);
        },
    ));
    answers
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap_or(false)
}

/// Opens oriole's page in System Settings.
pub(super) fn open_settings(app: &AppHandle) -> bool {
    let address = format!(
        "x-apple.systempreferences:com.apple.Notifications-Settings.extension?id={}",
        app.config().identifier
    );
    NSURL::URLWithString(&NSString::from_str(&address))
        .is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url))
}

/// What a page sent, checked. Pages can send anything at all.
enum Sent {
    Show {
        id: f64,
        title: String,
        body: String,
        tag: String,
        silent: bool,
    },
    Close {
        id: f64,
    },
}

fn read(body: &AnyObject) -> Option<Sent> {
    let message = body.downcast_ref::<NSDictionary>()?;
    if message.count() > 8 {
        return None;
    }
    // SAFETY: a dictionary takes any object as a key.
    let message: &NSDictionary<NSString, AnyObject> = unsafe { message.cast_unchecked() };
    let get = |key: &str| message.objectForKey(&NSString::from_str(key));
    let text = |key: &str, limit: usize| {
        let text = get(key)?.downcast::<NSString>().ok()?;
        (text.length() <= limit).then(|| text.to_string())
    };
    let number = |key: &str| Some(get(key)?.downcast::<NSNumber>().ok()?.as_f64());
    let id = number("id").filter(|id| id.is_finite() && *id >= 0.0)?;
    match text("kind", 8)?.as_str() {
        "show" => Some(Sent::Show {
            id,
            title: text("title", 500)?,
            body: text("body", 2000)?,
            tag: text("tag", 200)?,
            silent: number("silent")? != 0.0,
        }),
        "close" => Some(Sent::Close { id }),
        _ => None,
    }
}

struct Channel {
    app: AppHandle,
    account: ServiceAccount,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OrioleNotificationChannel"]
    #[ivars = Channel]
    struct NotificationChannel;

    unsafe impl NSObjectProtocol for NotificationChannel {}

    unsafe impl WKScriptMessageHandler for NotificationChannel {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn receive(&self, _controller: &WKUserContentController, message: &WKScriptMessage) {
            let Channel { app, account } = self.ivars();
            let Some(view) = (unsafe { message.webView() }) else {
                return;
            };
            // A popup shares this with its opener. It may not notify, as on Windows.
            let own = app.get_webview(&account.label()).is_some_and(|page| {
                let (answer, answers) = std::sync::mpsc::channel();
                let sender = Retained::as_ptr(&view) as usize;
                with_native(&page, move |page, _| {
                    let _ = answer.send(std::ptr::from_ref(page) as usize == sender);
                });
                answers.try_recv().unwrap_or(false)
            });
            if !own {
                return;
            }
            match read(unsafe { &message.body() }) {
                Some(Sent::Show { id, title, body, tag, silent }) => {
                    let frame = unsafe { message.frameInfo() };
                    let page = Page { id, title, body, tag, silent, frame };
                    received(app, *account, &view, page);
                }
                Some(Sent::Close { id }) => {
                    take_down(|banner| banner.account == *account && banner.page == id);
                }
                None => link_trace!("notification {account} malformed -> ignored"),
            }
        }
    }
);

struct Page {
    id: f64,
    title: String,
    body: String,
    tag: String,
    silent: bool,
    frame: Retained<WKFrameInfo>,
}

struct ChatFocus {
    /// oriole is the active window.
    foreground: bool,
    /// The service is the one on screen.
    visible: bool,
    /// The service has the keyboard.
    focused: bool,
}

fn chat_focus(view: &WKWebView) -> ChatFocus {
    let window = view.window();
    let foreground = window.as_ref().is_some_and(|window| {
        window.isKeyWindow()
            && window.isVisible()
            && !window.isMiniaturized()
            && NSApplication::sharedApplication(view.mtm()).isActive()
    });
    let visible = window.as_ref().is_some_and(|window| window.isVisible())
        && !view.isHiddenOrHasHiddenAncestor();
    let focused = visible
        && window
            .and_then(|window| window.firstResponder())
            .and_then(|responder| responder.downcast::<NSView>().ok())
            .is_some_and(|responder| responder.isDescendantOf(view));
    ChatFocus {
        foreground,
        visible,
        focused,
    }
}

/// The same steps as the handler in windows.rs.
fn received(app: &AppHandle, account: ServiceAccount, view: &WKWebView, sent: Page) {
    let service = account.service;
    // From WebKit. What the page says about itself counts for nothing.
    let origin = unsafe { sent.frame.securityOrigin() };
    let origin = frame_origin(&origin).map_or_else(String::new, Url::into);
    let enabled = enabled(app, account);
    let ChatFocus {
        foreground,
        visible,
        focused,
    } = chat_focus(view);
    let dnd_on = crate::dnd::is_on(app);
    if leaves_unread(service, &origin, enabled, foreground && visible) {
        crate::unread::mark_alerted(app, account);
        if dnd_on {
            crate::dnd::missed(app, account);
        }
    }
    let page = service
        .has_contextual_signals()
        .then(|| unsafe { view.URL() }?.absoluteString())
        .flatten()
        .and_then(|url| Url::parse(&url.to_string()).ok());
    link_trace!(
        "notification {account} origin={origin} enabled={enabled} foreground={foreground} focused={focused}"
    );
    if is_message(service, &origin, page.as_ref()) {
        // Kept in memory only, and shown only while oriole is unlocked.
        let previews = app.state::<Previews>().shown();
        let text =
            crate::history::Text::new(previews, || (clip(&sent.title), clip(&sent.body)));
        crate::history::record(
            app,
            account,
            text,
            silenced(enabled, dnd_on, foreground && focused),
            foreground && visible,
        );
    }
    if let Some(body) = route(
        service,
        &origin,
        enabled,
        foreground,
        focused,
        page.as_ref(),
        dnd_on,
    ) {
        show(app, account, body, sent);
    }
}

fn show(app: &AppHandle, account: ServiceAccount, body: &str, sent: Page) {
    // Without previews, only the account's name and a generic body reach macOS.
    // While oriole is locked there is never a preview.
    let previews = app.state::<Previews>().shown() && !crate::lock::is_locked(app);
    let text = banner(
        &crate::addons::name(app, account),
        body,
        previews.then_some((sent.title.as_str(), sent.body.as_str())),
    );
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(&text.title));
    if let Some(name) = &text.attribution {
        content.setSubtitle(&NSString::from_str(name));
    }
    content.setBody(&NSString::from_str(&text.body));
    // One stack for each account.
    content.setThreadIdentifier(&NSString::from_str(&account.label()));
    if !sent.silent {
        content.setSound(Some(&UNNotificationSound::defaultSound()));
    }
    if let Some(picture) = picture(app, account) {
        content.setAttachments(&NSArray::from_retained_slice(&[picture]));
    }
    set_info(&content, ACCOUNT, &account.to_string());

    // A page reuses a tag to bring an earlier notification up to date.
    let name = if sent.tag.is_empty() {
        uuid::Uuid::new_v4().to_string()
    } else {
        sent.tag
    };
    let identifier = format!("{}/{name}", account.label());
    SHOWN.with_borrow_mut(|shown| {
        shown.retain(|banner| banner.identifier != identifier);
        if shown.len() == BANNERS {
            shown.remove(0);
        }
        shown.push(PageBanner {
            identifier: identifier.clone(),
            account,
            page: sent.id,
            frame: sent.frame,
        });
    });
    deliver(&identifier, &content);
}

fn set_info(content: &UNMutableNotificationContent, key: &str, value: &str) {
    let info = NSDictionary::from_slices(
        &[&*NSString::from_str(key)],
        &[&*NSString::from_str(value)],
    );
    // SAFETY: strings are property list types, which is what this has to hold.
    unsafe { content.setUserInfo(info.cast_unchecked()) };
}

fn deliver(identifier: &str, content: &UNMutableNotificationContent) {
    let Some(center) = center() else {
        link_trace!("banner {identifier} not shown: no app bundle");
        return;
    };
    let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
        &NSString::from_str(identifier),
        content,
        None,
    );
    center.addNotificationRequest_withCompletionHandler(
        &request,
        Some(&RcBlock::new(|error: *mut NSError| {
            if let Some(error) = unsafe { error.as_ref() } {
                eprintln!(
                    "macOS could not deliver a desktop alert. {}",
                    error.localizedDescription()
                );
            }
        })),
    );
}

/// The service's icon. macOS moves the file it is given into a store of its
/// own, so it gets a copy.
fn picture(app: &AppHandle, account: ServiceAccount) -> Option<Retained<UNNotificationAttachment>> {
    let icon = app.state::<Icons>().service(account.service)?;
    let copy: PathBuf =
        std::env::temp_dir().join(format!("oriole-{}.png", uuid::Uuid::new_v4().simple()));
    std::fs::copy(icon, &copy).ok()?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(copy.to_str()?));
    let attachment = unsafe {
        UNNotificationAttachment::attachmentWithIdentifier_URL_options_error(
            ns_string!("service"),
            &url,
            None,
        )
    };
    if let Err(error) = &attachment {
        link_trace!("alert picture: {}", error.localizedDescription());
        let _ = std::fs::remove_file(copy);
    }
    attachment.ok()
}

/// Takes banners down, and out of Notification Center.
fn take_down(gone: impl Fn(&PageBanner) -> bool) {
    let identifiers: Vec<_> = SHOWN.with_borrow_mut(|shown| {
        shown
            .extract_if(.., |banner| gone(banner))
            .map(|banner| NSString::from_str(&banner.identifier))
            .collect()
    });
    if let Some(center) = center().filter(|_| !identifiers.is_empty()) {
        let identifiers = NSArray::from_retained_slice(&identifiers);
        center.removePendingNotificationRequestsWithIdentifiers(&identifiers);
        center.removeDeliveredNotificationsWithIdentifiers(&identifiers);
    }
}

fn clicked(app: &AppHandle, identifier: &str, account: ServiceAccount) {
    let banner = SHOWN.with_borrow_mut(|shown| {
        let index = shown
            .iter()
            .position(|banner| banner.identifier == identifier)?;
        Some(shown.remove(index))
    });
    // The page learns of the click first, so it can open the conversation.
    if let (Some(banner), Some(page)) = (banner, app.get_webview(&account.label())) {
        let script = format!("window.__orioleNotifications?.clicked({})", banner.page);
        // Frames stay on the main thread, where this already is.
        let frame = MainThreadBound(banner.frame);
        with_native(&page, move |view, _| {
            let frame = frame;
            evaluate(view, &script, Some(&frame.0));
        });
    }
    if crate::addons::require(app, account).is_ok() {
        open_service(app, account);
    } else {
        crate::desktop::restore(app);
    }
}

struct MainThreadBound(Retained<WKFrameInfo>);
// SAFETY: made and used on the main thread only. `with_native` asks for `Send`
// because it can also be called from elsewhere.
unsafe impl Send for MainThreadBound {}

fn evaluate(view: &WKWebView, script: &str, frame: Option<&WKFrameInfo>) {
    unsafe {
        view.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
            &NSString::from_str(script),
            frame,
            &objc2_web_kit::WKContentWorld::pageWorld(view.mtm()),
            None,
        );
    }
}

/// Tells a service's page that its alerts went on or off, now and for every
/// document it loads from here on.
pub(super) fn allow(app: &AppHandle, account: ServiceAccount, granted: bool) {
    let Some(page) = app.get_webview(&account.label()) else {
        return;
    };
    with_native(&page, move |view, mtm| unsafe {
        let controller = view.configuration().userContentController();
        let scripts = controller.userScripts();
        controller.removeAllUserScripts();
        for old in &scripts {
            if old.source().containsString(ns_string!("orioleNotification")) {
                controller.addUserScript(&WKUserScript::initWithSource_injectionTime_forMainFrameOnly(
                    WKUserScript::alloc(mtm),
                    &NSString::from_str(&script(granted)),
                    old.injectionTime(),
                    old.isForMainFrameOnly(),
                ));
            } else {
                controller.addUserScript(&old);
            }
        }
        evaluate(
            view,
            &format!("window.__orioleNotifications?.allow({granted})"),
            None,
        );
    });
}

pub(super) fn attach(view: &Webview, account: ServiceAccount) {
    let app = view.app_handle().clone();
    with_native(view, move |view, mtm| unsafe {
        let channel = NotificationChannel::alloc(mtm).set_ivars(Channel { app, account });
        let channel: Retained<NotificationChannel> = msg_send![super(channel), init];
        let controller = view.configuration().userContentController();
        let name = NSString::from_str(CHANNEL);
        // Registering a name twice is an error in WebKit's eyes.
        controller.removeScriptMessageHandlerForName(&name);
        controller.addScriptMessageHandler_name(ProtocolObject::from_ref(&*channel), &name);
    });
}

pub(super) fn show_own(kind: Own, title: &str, body: &str, clicked: fn(&AppHandle)) {
    let kind = match kind {
        Own::Summary => "summary",
        Own::Update => "update",
    };
    OWN_CLICKS.with_borrow_mut(|clicks| clicks.insert(kind, clicked));
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setBody(&NSString::from_str(body));
    content.setSound(Some(&UNNotificationSound::defaultSound()));
    set_info(&content, OWN, kind);
    deliver(&format!("own/{kind}"), &content);
}

fn own_clicked(app: &AppHandle, kind: &str) {
    // One left over from before oriole last started has nothing to run.
    match OWN_CLICKS.with_borrow(|clicks| clicks.get(kind).copied()) {
        Some(clicked) => clicked(app),
        None => {
            crate::desktop::restore(app);
        }
    }
}

/// Takes down one account's banners. Its message handler goes with its page.
pub(super) fn detach(account: ServiceAccount) {
    take_down(|banner| banner.account == account);
}

pub(super) fn detach_all() {
    SHOWN.take();
    if let Some(center) = center() {
        center.removeAllPendingNotificationRequests();
        center.removeAllDeliveredNotifications();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_script_starts_with_the_setting() {
        assert!(script(true).contains("let granted = true;"));
        assert!(script(false).contains("let granted = false;"));
        assert!(!script(true).contains("__GRANTED__"));
    }

    #[test]
    fn only_well_formed_messages_are_read() {
        let string = |text: &str| -> Retained<AnyObject> { NSString::from_str(text).into() };
        let number = |value: f64| -> Retained<AnyObject> { NSNumber::new_f64(value).into() };
        let message = |entries: Vec<(&str, Retained<AnyObject>)>| {
            let keys: Vec<_> = entries
                .iter()
                .map(|(key, _)| NSString::from_str(key))
                .collect();
            let keys: Vec<&NSString> = keys.iter().map(|key| &**key).collect();
            let values: Vec<&AnyObject> = entries.iter().map(|(_, value)| &**value).collect();
            NSDictionary::from_slices(&keys, &values)
        };
        let show = |title: Retained<AnyObject>, id: f64| {
            message(vec![
                ("kind", string("show")),
                ("id", number(id)),
                ("title", title),
                ("body", string("Hello")),
                ("tag", string("")),
                ("silent", number(0.0)),
            ])
        };
        assert!(matches!(
            read(&show(string("Ada"), 1.0)),
            Some(Sent::Show { id, title, silent: false, .. }) if id == 1.0 && title == "Ada"
        ));
        assert!(read(&show(string(&"a".repeat(501)), 1.0)).is_none());
        assert!(read(&show(number(5.0), 1.0)).is_none());
        assert!(read(&show(string("Ada"), f64::NAN)).is_none());
        assert!(read(&message(vec![("kind", string("close"))])).is_none());
        assert!(read(&message(vec![("kind", string("run")), ("id", number(1.0))])).is_none());
        assert!(read(&NSString::from_str("show")).is_none());
    }
}
