// A service page's sound and sleep on macOS.
//
// WebKit does both, but publishes neither. Each private method is looked for
// before it is called, so a macOS without it loses that one feature only.

use std::{cell::RefCell, collections::HashSet};

use block2::RcBlock;
use objc2::{msg_send, runtime::Bool, sel};
use objc2_foundation::NSObjectProtocol;
use objc2_web_kit::{WKMediaCaptureState, WKWebView};

use crate::{services::ServiceAccount, trace::link_trace};

/// The first of WebKit's media muted states. The others stop a microphone or a
/// camera, which isn't what Do not disturb is about.
const AUDIO: usize = 1;

/// Muting covers everything the page plays, calls included.
pub fn set_muted(view: &WKWebView, muted: bool) {
    if !view.respondsToSelector(sel!(_setPageMuted:)) {
        eprintln!("Could not change a service's sound.");
        return;
    }
    let others: usize = if view.respondsToSelector(sel!(_mediaMutedState)) {
        let state: usize = unsafe { msg_send![view, _mediaMutedState] };
        state & !AUDIO
    } else {
        0
    };
    let state = others | if muted { AUDIO } else { 0 };
    unsafe { msg_send![view, _setPageMuted: state] }
}

/// Whether a page is playing sound, even if it is muted, or using a microphone
/// or a camera. `None` if that can't be told.
pub fn in_call(view: &WKWebView) -> Option<bool> {
    let capturing = unsafe {
        view.microphoneCaptureState() != WKMediaCaptureState::None
            || view.cameraCaptureState() != WKMediaCaptureState::None
    };
    if capturing {
        return Some(true);
    }
    view.respondsToSelector(sel!(_isPlayingAudio))
        .then(|| unsafe { msg_send![view, _isPlayingAudio] })
}

thread_local! {
    /// WebKit doesn't say which pages are suspended, so they are written down.
    static ASLEEP: RefCell<HashSet<ServiceAccount>> = RefCell::default();
}

/// Whether a page is asleep. Call it on the main thread, as the rest here.
pub fn asleep(service: ServiceAccount) -> bool {
    ASLEEP.with_borrow(|asleep| asleep.contains(&service))
}

/// Stops the page's scripts and timers. macOS takes back the memory of a
/// process that does nothing.
pub fn suspend(view: &WKWebView, service: ServiceAccount) {
    if asleep(service) || !view.isHiddenOrHasHiddenAncestor() {
        return;
    }
    if !view.respondsToSelector(sel!(_suspendPage:))
        || !view.respondsToSelector(sel!(_resumePage:))
    {
        eprintln!("Could not put {service} to sleep.");
        return;
    }
    ASLEEP.with_borrow_mut(|asleep| asleep.insert(service));
    let done = RcBlock::new(move |done: Bool| {
        link_trace!("{service} sleep asleep={}", done.as_bool());
    });
    unsafe { msg_send![view, _suspendPage: &*done] }
}

/// Resumes a page, and does nothing to one that is awake.
pub fn resume(view: &WKWebView, service: ServiceAccount) {
    if !ASLEEP.with_borrow_mut(|asleep| asleep.remove(&service)) {
        return;
    }
    let done = RcBlock::new(move |done: Bool| {
        link_trace!("{service} woke={}", done.as_bool());
        if !done.as_bool() {
            eprintln!("Could not wake a service.");
        }
    });
    unsafe { msg_send![view, _resumePage: &*done] }
}

/// The page has closed.
pub fn forget(service: ServiceAccount) {
    ASLEEP.with_borrow_mut(|asleep| asleep.remove(&service));
}
