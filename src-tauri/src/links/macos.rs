// Links, popups and page dialogs on macOS.
//
// Wry answers WebKit's two delegates, but tells oriole neither who asked for a
// window nor whether a person did, and leaves out what it has no use for, such
// as window.close() and confirm(). Two delegates of oriole's own stand in front
// of Wry's. They answer what is missing and pass everything else on.

use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ffi::c_void,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use block2::{Block, RcBlock};
use objc2::{
    define_class, ffi, msg_send,
    rc::{Retained, Weak},
    runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject, Sel},
    sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message,
};
use objc2_app_kit::{
    NSAlert, NSAlertFirstButtonReturn, NSApplication, NSModalResponse, NSTextField, NSWorkspace,
};
use objc2_foundation::{
    ns_string, NSData, NSDictionary, NSKeyValueChangeKey, NSKeyValueObservingOptions,
    NSObjectNSKeyValueObserverRegistration, NSPoint, NSRect, NSSize, NSString, NSURL,
};
use objc2_web_kit::{
    WKFrameInfo, WKMediaCaptureType, WKNavigationAction, WKNavigationActionPolicy,
    WKNavigationDelegate, WKPermissionDecision, WKSecurityOrigin, WKUIDelegate, WKWebView,
    WKWebViewConfiguration, WKWindowFeatures,
};
use tauri::{AppHandle, Manager, Webview};
use url::Url;

use super::{
    can_open_outside, internal_destination, provider_relay, same_service_blob, BrowserLink,
    PendingPopup,
};
use crate::{
    services::{Service, ServiceAccount},
    trace::{link_trace, shown, shown_opt},
    webviews::{after_callback, is_popup, page_account, show_popup},
};

const BLANK: &str = "about:blank";
/// A page whose process ended loads again, but not over and over.
const RELOAD_PAUSE: Duration = Duration::from_secs(30);

pub struct PopupRequest {
    url: Url,
    pub raw: String,
    pub source: Option<Url>,
    pub user: bool,
}

/// What WebKit said about a window a page asked for. Wry calls oriole's popup
/// handler right after, which takes it.
#[derive(Clone, Default)]
pub struct PopupRequests(Arc<Mutex<VecDeque<PopupRequest>>>);

impl PopupRequests {
    pub fn take(&self, url: &Url) -> Option<PopupRequest> {
        let mut requests = self.0.lock().expect("popup requests");
        let index = requests.iter().position(|request| request.url == *url)?;
        requests.remove(index)
    }

    fn push(&self, request: PopupRequest) {
        let mut requests = self.0.lock().expect("popup requests");
        if requests.len() == 32 {
            requests.pop_front();
        }
        requests.push_back(request);
    }
}

fn page_url(view: &WKWebView) -> Option<Url> {
    let address = unsafe { view.URL() }?.absoluteString()?;
    Url::parse(&address.to_string()).ok()
}

fn address(action: &WKNavigationAction) -> Option<String> {
    let url = unsafe { action.request() }.URL()?.absoluteString()?;
    Some(url.to_string())
}

/// Whether a person's click or key is behind this. WebKit has known it for many
/// releases but publishes only the part about links, which stays as the answer
/// should the rest ever go.
fn user_initiated(action: &WKNavigationAction) -> bool {
    if action.respondsToSelector(sel!(_isUserInitiated)) {
        return unsafe { msg_send![action, _isUserInitiated] };
    }
    let kind = unsafe { action.navigationType() };
    kind == objc2_web_kit::WKNavigationType::LinkActivated
}

fn redirected(action: &WKNavigationAction) -> bool {
    action.respondsToSelector(sel!(_isRedirect)) && unsafe { msg_send![action, _isRedirect] }
}

/// Whether this starts an e-mail or a call, which a person may click in a chat.
fn writes_or_calls(raw: &str) -> bool {
    Url::parse(raw).is_ok_and(|url| matches!(url.scheme(), "mailto" | "tel"))
}

/// The origin of a frame, as WebKit sees it.
pub(crate) fn frame_origin(origin: &WKSecurityOrigin) -> Option<Url> {
    let (scheme, host, port) = unsafe { (origin.protocol(), origin.host(), origin.port()) };
    let port = if port > 0 { format!(":{port}") } else { String::new() };
    Url::parse(&format!("{scheme}://{host}{port}/")).ok()
}

/// Whether a request came from the page itself rather than from a frame in it.
fn from_page(page: Option<&Url>, action: &WKNavigationAction) -> bool {
    // Not declared as missing, but it is for a page that has just gone.
    let frame: Option<Retained<WKFrameInfo>> = unsafe { msg_send![action, sourceFrame] };
    let Some(frame) = frame else { return false };
    if unsafe { frame.isMainFrame() } {
        return true;
    }
    let origin = unsafe { frame.securityOrigin() };
    page.zip(frame_origin(&origin))
        .is_some_and(|(page, frame)| page.origin() == frame.origin())
}

struct Navigation {
    inner: Weak<AnyObject>,
    app: AppHandle,
    label: String,
    service: Service,
    /// What a blank popup is for, until its first address says.
    pending: RefCell<Option<PendingPopup>>,
    /// The page is being sent through the service's own redirect page.
    relay: Cell<bool>,
    reloaded: Cell<Option<Instant>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OrioleNavigationDelegate"]
    #[ivars = Navigation]
    struct NavigationDelegate;

    impl NavigationDelegate {
        #[unsafe(method(_webCryptoMasterKeyForWebView:completionHandler:))]
        fn give_crypto_key(&self, _view: &WKWebView, done: &Block<dyn Fn(*mut NSData)>) {
            let key = self.crypto_key();
            done.call((key.as_deref().map_or(std::ptr::null_mut(), |key| {
                std::ptr::from_ref(key).cast_mut()
            }),));
        }

        /// The same for the WebKit of earlier macOS versions.
        #[unsafe(method_id(_webCryptoMasterKeyForWebView:))]
        fn crypto_key_at_once(&self, _view: &WKWebView) -> Option<Retained<NSData>> {
            self.crypto_key()
        }

        #[unsafe(method(respondsToSelector:))]
        fn responds(&self, selector: Sel) -> bool {
            let own: bool = unsafe { msg_send![super(self), respondsToSelector: selector] };
            own || answers(&self.ivars().inner, selector)
        }

        #[unsafe(method(forwardingTargetForSelector:))]
        fn forward(&self, _selector: Sel) -> *mut AnyObject {
            self.ivars().inner.load().map_or(std::ptr::null_mut(), Retained::autorelease_ptr)
        }
    }

    unsafe impl NSObjectProtocol for NavigationDelegate {}

    unsafe impl WKNavigationDelegate for NavigationDelegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(
            &self,
            view: &WKWebView,
            action: &WKNavigationAction,
            handler: &Block<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            match self.route(view, action) {
                Some(policy) => handler.call((policy,)),
                None => match self.ivars().inner.load() {
                    Some(inner) => unsafe {
                        msg_send![&*inner, webView: view, decidePolicyForNavigationAction: action, decisionHandler: handler]
                    },
                    None => handler.call((WKNavigationActionPolicy::Cancel,)),
                },
            }
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn ended(&self, view: &WKWebView) {
            let reloaded = &self.ivars().reloaded;
            let soon = reloaded.get().is_some_and(|last| last.elapsed() < RELOAD_PAUSE);
            link_trace!("{} page process ended, reload={}", self.ivars().label, !soon);
            if !soon {
                reloaded.set(Some(Instant::now()));
                unsafe { view.reload() };
            }
        }
    }
);

/// WebKit's private protocol. Without it the key goes to the keychain, see
/// `profile::macos::crypto_key`.
impl NavigationDelegate {
    fn crypto_key(&self) -> Option<Retained<NSData>> {
        let Navigation { app, label, .. } = self.ivars();
        let account: ServiceAccount = page_account(label)?;
        let profile = app
            .path()
            .app_local_data_dir()
            .ok()?
            .join(account.profile_path());
        match crate::profile::macos::crypto_key(&profile) {
            Ok(key) => Some(NSData::with_bytes(&key)),
            Err(error) => {
                eprintln!("Could not read the key of {account}. {error}");
                None
            }
        }
    }
}

impl NavigationDelegate {
    /// The decision, or `None` to leave it to Wry and oriole's navigation rule.
    fn route(&self, view: &WKWebView, action: &WKNavigationAction) -> Option<WKNavigationActionPolicy> {
        use WKNavigationActionPolicy as Policy;
        let Navigation { app, label, service, pending, relay, .. } = self.ivars();
        let service = *service;
        if unsafe { action.shouldPerformDownload() } {
            return None;
        }
        let raw = address(action)?;
        if unsafe { action.targetFrame() }.is_some_and(|frame| !unsafe { frame.isMainFrame() }) {
            // The navigation rule is about pages. Frames inside one may hold
            // what the page made itself, but never start another app.
            let allowed = Url::parse(&raw).is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https" | "about" | "blob" | "data")
            });
            return Some(if allowed { Policy::Allow } else { Policy::Cancel });
        }
        if raw == BLANK {
            return None;
        }

        let intent = pending.take();
        if let Some(intent) = intent {
            let trace = |decision: &str| {
                link_trace!(
                    "{label} pending-intent first destination raw={} source={} user={} -> {decision}",
                    shown(&raw),
                    shown(intent.source.as_str()),
                    intent.initiated_by_user
                );
            };
            if let Some(link) = intent.first_destination(service, &raw) {
                trace("browser launch, close popup");
                launch(app, service, link);
                update_popup(app, label, false);
                return Some(Policy::Cancel);
            }
            let url = Url::parse(&raw).ok();
            if url.as_ref().is_some_and(|url| same_service_blob(service, &intent.source, url)) {
                // Shown if it displays a document, and closed by the download
                // handler if it saves a file.
                trace("service blob, wait for a document or download");
            } else if url.as_ref().is_some_and(|url| {
                internal_destination(service, url)
                    || (super::authentication_page(service, &intent.source)
                        && super::web_url(&raw).is_some_and(|url| url.scheme() == "https"))
            }) {
                trace("show popup");
                update_popup(app, label, true);
            } else {
                trace("cancel, close popup");
                update_popup(app, label, false);
                return Some(Policy::Cancel);
            }
            return None;
        }

        let source = page_url(view);
        let user = user_initiated(action) && from_page(source.as_ref(), action);
        let redirect = redirected(action);
        if !redirect {
            relay.set(
                user && source.as_ref().is_some_and(|url| can_open_outside(service, url))
                    && Url::parse(&raw).is_ok_and(|url| provider_relay(service, &url)),
            );
        }
        // Only a redirect in the same relay a person started may carry the
        // gesture forward. Background redirects stay in the page.
        let deliberate = if redirect { relay.get() } else { user };
        let link = BrowserLink::from_activation(service, source.as_ref(), &raw, deliberate);
        let Some(link) = link else {
            // WebKit opens no other app. Windows asks for these, except for
            // the services whose pages may not start one.
            if user && !service.uses_profile_popups() && writes_or_calls(&raw) {
                link_trace!("{label} navigation {} -> other app", shown(&raw));
                if let Some(url) = NSURL::URLWithString(&NSString::from_str(&raw)) {
                    NSWorkspace::sharedWorkspace().openURL(&url);
                }
                return Some(Policy::Cancel);
            }
            return None;
        };
        link_trace!("{label} navigation {} -> browser launch", shown(&raw));
        relay.set(false);
        launch(app, service, link);
        Some(Policy::Cancel)
    }
}

struct Ui {
    inner: Weak<AnyObject>,
    app: AppHandle,
    label: String,
    popup: bool,
    requests: PopupRequests,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OrioleUIDelegate"]
    #[ivars = Ui]
    struct UiDelegate;

    impl UiDelegate {
        #[unsafe(method(respondsToSelector:))]
        fn responds(&self, selector: Sel) -> bool {
            let own: bool = unsafe { msg_send![super(self), respondsToSelector: selector] };
            own || answers(&self.ivars().inner, selector)
        }

        #[unsafe(method(forwardingTargetForSelector:))]
        fn forward(&self, _selector: Sel) -> *mut AnyObject {
            self.ivars().inner.load().map_or(std::ptr::null_mut(), Retained::autorelease_ptr)
        }
    }

    unsafe impl NSObjectProtocol for UiDelegate {}

    unsafe impl WKUIDelegate for UiDelegate {
        #[unsafe(method_id(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:))]
        fn create(
            &self,
            view: &WKWebView,
            configuration: &WKWebViewConfiguration,
            action: &WKNavigationAction,
            features: &WKWindowFeatures,
        ) -> Option<Retained<WKWebView>> {
            self.open(view, configuration, action, features)
        }

        #[unsafe(method(webViewDidClose:))]
        fn closed(&self, _view: &WKWebView) {
            let Ui { app, label, popup, .. } = self.ivars();
            if !popup {
                return;
            }
            // A window opened only to fetch a file asks to close as soon as its
            // download starts. The download handler closes it once it is saved.
            if crate::downloads::popup_busy(app, label) {
                link_trace!("{label} close requested while saving -> keep");
                return;
            }
            link_trace!("{label} close requested -> close");
            update_popup(app, label, false);
        }

        #[unsafe(method(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn alert(
            &self,
            view: &WKWebView,
            message: &NSString,
            frame: &WKFrameInfo,
            done: &Block<dyn Fn()>,
        ) {
            let done = done.copy();
            self.ask(view, message, frame, None, &["OK"], move |_, _| done.call(()));
        }

        #[unsafe(method(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn confirm(
            &self,
            view: &WKWebView,
            message: &NSString,
            frame: &WKFrameInfo,
            done: &Block<dyn Fn(objc2::runtime::Bool)>,
        ) {
            let done = done.copy();
            self.ask(view, message, frame, None, &["OK", "Cancel"], move |yes, _| {
                done.call((yes.into(),));
            });
        }

        #[unsafe(method(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:))]
        fn prompt(
            &self,
            view: &WKWebView,
            message: &NSString,
            default: Option<&NSString>,
            frame: &WKFrameInfo,
            done: &Block<dyn Fn(*mut NSString)>,
        ) {
            let done = done.copy();
            let default = default.map_or_else(NSString::new, |text| text.retain());
            self.ask(view, message, frame, Some(&default), &["OK", "Cancel"], move |yes, text| {
                let text = text.filter(|_| yes);
                done.call((text.as_deref().map_or(std::ptr::null_mut(), |text| {
                    std::ptr::from_ref(text).cast_mut()
                }),));
            });
        }

        /// WebKit asks before a page may listen or look. Wry would say yes to all.
        #[unsafe(method(webView:requestMediaCapturePermissionForOrigin:initiatedByFrame:type:decisionHandler:))]
        fn capture(
            &self,
            _view: &WKWebView,
            _origin: &WKSecurityOrigin,
            _frame: &WKFrameInfo,
            _kind: WKMediaCaptureType,
            decide: &Block<dyn Fn(WKPermissionDecision)>,
        ) {
            decide.call((WKPermissionDecision::Prompt,));
        }
    }
);

impl UiDelegate {
    fn open(
        &self,
        view: &WKWebView,
        configuration: &WKWebViewConfiguration,
        action: &WKNavigationAction,
        features: &WKWindowFeatures,
    ) -> Option<Retained<WKWebView>> {
        // Without an address there is nothing for Wry to go by. An empty one, as
        // in window.open(''), means a blank window.
        let raw = Some(address(action)?)
            .filter(|raw| !raw.is_empty())
            .unwrap_or_else(|| BLANK.to_owned());
        let url = Url::parse(&raw).ok()?;
        let source = page_url(view);
        let gesture = user_initiated(action);
        let same_frame_origin = from_page(source.as_ref(), action);
        link_trace!(
            "{} new window raw={} source={} gesture={gesture} same_frame_origin={same_frame_origin}",
            self.ivars().label,
            shown(&raw),
            shown_opt(source.as_ref())
        );
        self.ivars().requests.push(PopupRequest {
            url,
            raw,
            source,
            user: gesture && same_frame_origin,
        });
        let inner = self.ivars().inner.load()?;
        // Wry measures the screen the page is on, and takes for granted that
        // there is one. Nothing opens from a window that isn't anywhere.
        view.window()?.screen()?;
        unsafe {
            msg_send![&*inner, webView: view, createWebViewWithConfiguration: configuration, forNavigationAction: action, windowFeatures: features]
        }
    }

    /// Shows a page's alert(), confirm() or prompt() as a sheet on its window. A
    /// page that isn't on screen gets the answer of someone who said no.
    fn ask(
        &self,
        view: &WKWebView,
        message: &NSString,
        frame: &WKFrameInfo,
        field: Option<&NSString>,
        buttons: &[&str],
        done: impl Fn(bool, Option<Retained<NSString>>) + 'static,
    ) {
        let mtm = self.mtm();
        let window = view
            .window()
            .filter(|window| window.isVisible() && !view.isHiddenOrHasHiddenAncestor());
        let Some(window) = window.filter(|_| !crate::lock::is_locked(&self.ivars().app)) else {
            done(false, None);
            return;
        };
        let host = unsafe { frame.securityOrigin().host() };
        let alert = NSAlert::new(mtm);
        alert.setMessageText(&NSString::from_str(&if host.is_empty() {
            crate::brand::name(&self.ivars().app).to_string()
        } else {
            host.to_string()
        }));
        alert.setInformativeText(message);
        for button in buttons {
            alert.addButtonWithTitle(&NSString::from_str(button));
        }
        let input = field.map(|text| {
            let input = NSTextField::textFieldWithString(text, mtm);
            input.setFrame(NSRect::new(NSPoint::ZERO, NSSize::new(260.0, 24.0)));
            alert.setAccessoryView(Some(&input));
            alert.window().setInitialFirstResponder(Some(&input));
            input
        });
        let answer = RcBlock::new(move |response: NSModalResponse| {
            done(
                response == NSAlertFirstButtonReturn,
                input.as_ref().map(|input| input.stringValue()),
            );
        });
        alert.beginSheetModalForWindow_completionHandler(&window, Some(&answer));
    }
}

fn answers(inner: &Weak<AnyObject>, selector: Sel) -> bool {
    inner
        .load()
        .is_some_and(|inner| unsafe { msg_send![&*inner, respondsToSelector: selector] })
}

/// Keeps `value` alive for as long as `view` is, and no longer. WebKit doesn't
/// hold on to its delegates.
fn keep(view: &WKWebView, key: &'static u8, value: &AnyObject) {
    unsafe {
        ffi::objc_setAssociatedObject(
            std::ptr::from_ref(view).cast_mut().cast(),
            std::ptr::from_ref(key).cast::<c_void>(),
            std::ptr::from_ref(value).cast_mut(),
            ffi::OBJC_ASSOCIATION_RETAIN_NONATOMIC,
        );
    }
}

/// Runs `action` with WebKit's own view, on the main thread.
pub(crate) fn with_native(
    view: &Webview,
    action: impl FnOnce(&WKWebView, MainThreadMarker) + Send + 'static,
) -> bool {
    view.with_webview(move |platform| {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        // SAFETY: Wry keeps the view while this runs.
        if let Some(native) = unsafe { platform.inner().cast::<WKWebView>().as_ref() } {
            action(native, mtm);
        }
    })
    .is_ok()
}

/// Takes away the channel through which oriole's own page calls Rust. Tauri
/// gives it to every page, and turns these down, but they have no use for it.
pub fn close_ipc(view: &Webview) {
    with_native(view, |view, _| unsafe {
        view.configuration()
            .userContentController()
            .removeScriptMessageHandlerForName(ns_string!("ipc"));
    });
}

/// Whether a page other than an empty one has ever shown here. Call it on the
/// main thread.
pub fn shows_document(view: &Webview) -> bool {
    let (answer, answers) = std::sync::mpsc::channel();
    with_native(view, move |view, _| {
        let page = unsafe { view.backForwardList().currentItem() }
            .and_then(|item| unsafe { item.URL() }.absoluteString());
        let _ = answer.send(page.is_some_and(|page| page.to_string() != BLANK));
    });
    answers.try_recv().unwrap_or(false)
}

pub fn attach(
    view: &Webview,
    service: Service,
    requests: PopupRequests,
    pending: Option<PendingPopup>,
) {
    static NAVIGATION: u8 = 0;
    static UI: u8 = 0;
    let app = view.app_handle().clone();
    let label = view.label().to_owned();
    let popup = is_popup(&label);
    let attached = with_native(view, move |view, mtm| unsafe {
        // Videos and calls may fill the screen, as in a browser.
        view.configuration().preferences().setElementFullscreenEnabled(true);

        let wry: Option<Retained<AnyObject>> = msg_send![view, navigationDelegate];
        let delegate = NavigationDelegate::alloc(mtm).set_ivars(Navigation {
            inner: wry.as_ref().map_or_else(Weak::default, Weak::from_retained),
            app: app.clone(),
            label: label.clone(),
            service,
            pending: RefCell::new(pending),
            relay: Cell::new(false),
            reloaded: Cell::new(None),
        });
        let delegate: Retained<NavigationDelegate> = msg_send![super(delegate), init];
        view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        keep(view, &NAVIGATION, &delegate);

        let wry: Option<Retained<AnyObject>> = msg_send![view, UIDelegate];
        let delegate = UiDelegate::alloc(mtm).set_ivars(Ui {
            inner: wry.as_ref().map_or_else(Weak::default, Weak::from_retained),
            app,
            label,
            popup,
            requests,
        });
        let delegate: Retained<UiDelegate> = msg_send![super(delegate), init];
        view.setUIDelegate(Some(ProtocolObject::from_ref(&*delegate)));
        keep(view, &UI, &delegate);
    });
    if !attached {
        eprintln!("Could not configure {} link handling.", service.spec().name);
    }
}

struct Address {
    view: Weak<WKWebView>,
    last: RefCell<Option<Retained<NSURL>>>,
    changed: Box<dyn Fn()>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[name = "OrioleAddressObserver"]
    #[ivars = Address]
    struct AddressObserver;

    impl AddressObserver {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn changed(
            &self,
            _path: Option<&NSString>,
            _object: Option<&AnyObject>,
            _change: Option<&NSDictionary<NSKeyValueChangeKey, AnyObject>>,
            _context: *mut c_void,
        ) {
            let Address { view, last, changed } = self.ivars();
            let now = view.load().and_then(|view| unsafe { view.URL() });
            if last.replace(now.clone()) != now {
                link_trace!("page address changed");
                changed();
            }
        }
    }
);

/// Calls `changed` each time the page's address does, also when only the part
/// after the # does and no new document loads.
pub fn on_address_change(view: &Webview, changed: impl Fn() + Send + 'static) {
    static KEY: u8 = 0;
    with_native(view, move |view, _| unsafe {
        let observer = AddressObserver::alloc().set_ivars(Address {
            view: Weak::from(view),
            last: RefCell::new(view.URL()),
            changed: Box::new(changed),
        });
        let observer: Retained<AddressObserver> = msg_send![super(observer), init];
        // It goes when the view does, so it never has to be taken off.
        view.addObserver_forKeyPath_options_context(
            &observer,
            ns_string!("URL"),
            NSKeyValueObservingOptions::empty(),
            std::ptr::null_mut(),
        );
        keep(view, &KEY, &observer);
    });
}

/// Closes a page's alert() and the like as if it had been cancelled, because
/// oriole is locking.
pub fn dismiss_dialogs(app: &AppHandle) {
    let _ = app.run_on_main_thread(|| {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        for window in NSApplication::sharedApplication(mtm).windows() {
            if let Some(sheet) = window.attachedSheet() {
                window.endSheet(&sheet);
            }
        }
    });
}

fn update_popup(app: &AppHandle, label: &str, show: bool) {
    let label = label.to_owned();
    after_callback(app, move |app| {
        if let Some(window) = app.get_webview_window(&label) {
            if show {
                show_popup(app, &window);
            } else {
                let _ = window.close();
            }
        }
    });
}

pub fn launch(app: &AppHandle, service: Service, link: BrowserLink) {
    after_callback(app, move |app| {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        // Nothing opens by itself while the person is somewhere else. A
        // Command-click reaches a window without bringing oriole to the front.
        let shown = app.get_window("shell").is_some_and(|window| {
            window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(true)
        });
        if !shown && !NSApplication::sharedApplication(mtm).isActive() {
            return;
        }
        let opened = link.open_with(|url| {
            NSURL::URLWithString(&NSString::from_str(url))
                .filter(|url| NSWorkspace::sharedWorkspace().openURL(url))
                .map(drop)
                .ok_or(())
        });
        if opened.is_err() {
            eprintln!("Could not open a link from {}.", service.spec().name);
            let alert = NSAlert::new(mtm);
            alert.setMessageText(ns_string!("Couldn't open your default browser."));
            alert.setInformativeText(ns_string!("Try the link again, or check the default web browser in System Settings > Desktop & Dock."));
            alert.runModal();
        }
    });
}
