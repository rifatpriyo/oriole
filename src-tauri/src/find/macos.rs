// The search itself on macOS: page.js, in a script world that the page can't
// see. Runs on the main thread, as WebKit's objects ask.

use std::cell::{Cell, RefCell};

use block2::RcBlock;
use objc2::{
    define_class, msg_send,
    rc::{Retained, Weak},
    runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject},
    DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSView};
use objc2_foundation::{ns_string, NSDictionary, NSError, NSNumber, NSString};
use objc2_web_kit::{
    WKContentWorld, WKScriptMessage, WKScriptMessageHandler, WKUserContentController, WKWebView,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager, Webview};

use super::{
    active_match, publish, Answer, Find, FindResult, Search, ServiceAccount, FAILED, UNAVAILABLE,
};
use crate::links::macos::with_native;

const SCRIPT: &str = include_str!("page.js");
const CHANNEL: &str = "orioleFind";
const ESCAPE: u16 = 53;

thread_local! {
    static RUNNING: RefCell<Option<(ServiceAccount, Weak<WKWebView>)>> = const { RefCell::new(None) };
}

fn world(mtm: MainThreadMarker) -> Retained<WKContentWorld> {
    unsafe { WKContentWorld::worldWithName(ns_string!("oriole"), mtm) }
}

fn evaluate(view: &WKWebView, script: &str) {
    unsafe {
        view.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
            &NSString::from_str(script),
            None,
            &world(view.mtm()),
            None,
        );
    }
}

/// Replaces the running search.
pub fn start(view: &WKWebView, search: &Search, answer: Option<Answer>) {
    stop();
    RUNNING.set(Some((search.service, Weak::from(view))));
    let term = NSString::from_str(&search.query.term);
    let (match_case, whole_word, request) = (
        NSNumber::new_bool(search.query.match_case),
        NSNumber::new_bool(search.query.whole_word),
        NSNumber::new_f64(search.request as f64),
    );
    // Handed over as values. What was typed never becomes part of a script.
    let arguments = NSDictionary::<NSString, AnyObject>::from_slices(
        &[
            ns_string!("term"),
            ns_string!("matchCase"),
            ns_string!("wholeWord"),
            ns_string!("request"),
        ],
        &[&***term, &***match_case, &***whole_word, &***request],
    );
    let script = format!("{SCRIPT}\nreturn orioleFind.start(term, matchCase, wholeWord, request);");
    let answer = Cell::new(answer);
    let done = RcBlock::new(move |result: *mut AnyObject, error: *mut NSError| {
        let started = unsafe { result.as_ref() }
            .and_then(|result| result.downcast_ref::<NSNumber>())
            .map(NSNumber::as_bool);
        if let Some(error) = unsafe { error.as_ref() } {
            crate::trace::link_trace!("find: {error:?}");
        }
        if let Some(answer) = answer.take() {
            let _ = answer.send(match started {
                Some(true) => Ok(()),
                Some(false) => Err(UNAVAILABLE),
                None => Err(FAILED),
            });
        }
    });
    unsafe {
        view.callAsyncJavaScript_arguments_inFrame_inContentWorld_completionHandler(
            &NSString::from_str(&script),
            Some(&arguments),
            None,
            &world(view.mtm()),
            Some(&done),
        );
    }
}

pub fn step(service: ServiceAccount, forward: bool) {
    RUNNING.with_borrow(|running| {
        if let Some((_, view)) = running.as_ref().filter(|(running, _)| *running == service) {
            if let Some(view) = view.load() {
                evaluate(&view, &format!("globalThis.orioleFind?.step({forward})"));
            }
        }
    });
}

pub fn stop() {
    if let Some(view) = RUNNING.take().and_then(|(_, view)| view.load()) {
        evaluate(&view, "globalThis.orioleFind?.stop()");
    }
}

struct Channel {
    app: AppHandle,
    service: ServiceAccount,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OrioleFindChannel"]
    #[ivars = Channel]
    struct FindChannel;

    unsafe impl NSObjectProtocol for FindChannel {}

    unsafe impl WKScriptMessageHandler for FindChannel {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn receive(&self, _controller: &WKUserContentController, message: &WKScriptMessage) {
            let body = unsafe { message.body() };
            if let Some((request, matches, active)) = read(&body) {
                self.report(request, matches, active);
            }
        }
    }
);

fn read(body: &AnyObject) -> Option<(u64, i32, i32)> {
    let message = body.downcast_ref::<NSDictionary>()?;
    // SAFETY: a dictionary takes any object as a key.
    let message: &NSDictionary<NSString, AnyObject> = unsafe { message.cast_unchecked() };
    let number = |key: &NSString| Some(message.objectForKey(key)?.downcast::<NSNumber>().ok()?);
    Some((
        number(ns_string!("request"))?.as_f64() as u64,
        number(ns_string!("matches"))?.as_i32().max(0),
        number(ns_string!("active"))?.as_i32(),
    ))
}

impl FindChannel {
    /// Tells the shell the numbers, unless this search has been replaced.
    fn report(&self, request_id: u64, matches: i32, active: i32) {
        let Channel { app, service } = self.ivars();
        if !app.state::<Find>().lock().current(request_id) {
            return;
        }
        publish(
            app,
            FindResult {
                service_id: *service,
                request_id,
                matches,
                active: active_match(active, matches),
                searching: true,
            },
        );
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct Target {
    service_id: ServiceAccount,
}

/// The menu bar has every key but one. Esc in a page closes the find bar while
/// it is open, and is the page's own otherwise.
fn watch_escape(app: &AppHandle, mtm: MainThreadMarker) {
    thread_local!(static WATCHING: Cell<bool> = const { Cell::new(false) });
    if WATCHING.replace(true) {
        return;
    }
    let app = app.clone();
    let pressed = RcBlock::new(move |event: std::ptr::NonNull<NSEvent>| {
        let keep = event.as_ptr();
        let event = unsafe { event.as_ref() };
        let plain = (event.modifierFlags()
            & NSEventModifierFlags::DeviceIndependentFlagsMask
            & !NSEventModifierFlags::CapsLock)
            .is_empty();
        if event.keyCode() != ESCAPE || !plain || !app.state::<Find>().lock().open {
            return keep;
        }
        let Some(service_id) = typing_in(&app, event, mtm) else {
            return keep;
        };
        if !event.isARepeat() {
            let shell = EventTarget::webview("shell");
            let _ = app.emit_to(shell, "find-close", Target { service_id });
        }
        std::ptr::null_mut()
    });
    let monitor = unsafe {
        NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::KeyDown, &pressed)
    };
    // It stays until the process exits.
    std::mem::forget(monitor);
}

/// The service whose page has the keyboard.
fn typing_in(app: &AppHandle, event: &NSEvent, mtm: MainThreadMarker) -> Option<ServiceAccount> {
    let responder = event.window(mtm)?.firstResponder()?.downcast::<NSView>().ok()?;
    crate::addons::accounts(app).into_iter().find(|service| {
        app.get_webview(&service.label()).is_some_and(|page| {
            let (answer, answers) = std::sync::mpsc::channel();
            let responder = Retained::as_ptr(&responder) as usize;
            with_native(&page, move |view, _| {
                // SAFETY: this runs at once, while the window still holds it.
                let responder = unsafe { &*(responder as *const NSView) };
                let _ = answer.send(responder.isDescendantOf(view));
            });
            answers.try_recv().unwrap_or(false)
        })
    })
}

pub fn attach(view: &Webview, service: ServiceAccount) {
    let app = view.app_handle().clone();
    with_native(view, move |view, mtm| unsafe {
        watch_escape(&app, mtm);
        let channel = FindChannel::alloc(mtm).set_ivars(Channel { app, service });
        let channel: Retained<FindChannel> = msg_send![super(channel), init];
        view.configuration()
            .userContentController()
            .addScriptMessageHandler_contentWorld_name(
                ProtocolObject::from_ref(&*channel),
                &world(mtm),
                &NSString::from_str(CHANNEL),
            );
    });
}
