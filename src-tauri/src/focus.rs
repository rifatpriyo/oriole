// Window focus for service pages.
//
// WebView2 keeps `document.hasFocus()` true while another app is in front,
// because a page's focus follows focus inside Oriole rather than whether
// the Oriole window is active. Chat pages read that as "the user is
// looking", so they skip desktop notifications and mark new messages read.
// A small page script lets Oriole report when its window is inactive, the
// same signal a browser tab gets when its window goes to the background.

use tauri::{AppHandle, Emitter, EventTarget, Manager, Webview};


pub const SCRIPT: &str = r#"(() => {
  if (Object.prototype.hasOwnProperty.call(window, '__orioleWindowActive')) return;
  const nativeHasFocus = Document.prototype.hasFocus;
  let away = false;
  Document.prototype.hasFocus = function hasFocus() {
    return !away && nativeHasFocus.call(this);
  };
  Object.defineProperty(window, '__orioleWindowActive', {
    value(active) {
      const next = !active;
      if (next === away) return;
      away = next;
      if (away || nativeHasFocus.call(document)) {
        window.dispatchEvent(new FocusEvent(away ? 'blur' : 'focus'));
      }
    },
  });
})();"#;

fn call(active: bool) -> String {
    format!("window.__orioleWindowActive?.({active});")
}

/// A sleeping page is left alone: it is told when it wakes.
pub fn sync(view: &Webview, active: bool) {
    #[cfg(windows)]
    {
        let page = view.clone();
        let _ = view.with_webview(move |platform| {
            if !crate::webviews::suspended(&platform.controller()) {
                let _ = page.eval(call(active));
            }
        });
    }
    #[cfg(target_os = "macos")]
    {
        let page = view.clone();
        let _ = view.run_on_main_thread(move || {
            if !crate::webviews::suspended(&page) {
                let _ = page.eval(call(active));
            }
        });
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = view.eval(call(active));
}

/// Whether the Oriole window is the active window. A service popup in
/// front of it counts as away, like any other window.
pub fn window_active(app: &AppHandle) -> bool {
    let Some(shell) = app.get_window("shell") else {
        return false;
    };
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetAncestor, GetForegroundWindow, GA_ROOT,
        };
        let Ok(hwnd) = shell.hwnd() else {
            return shell.is_focused().unwrap_or(true);
        };
        unsafe {
            let foreground = GetForegroundWindow();
            !foreground.is_null()
                && std::ptr::eq(
                    GetAncestor(foreground, GA_ROOT).cast_const(),
                    hwnd.0.cast_const(),
                )
        }
    }
    #[cfg(not(windows))]
    shell.is_focused().unwrap_or(true)
}

/// Whether any of oriole's windows is in front, a service popup included.
fn app_in_front(app: &AppHandle) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowThreadProcessId,
        };
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
        process == std::process::id() || window_active(app)
    }
    // False once the person is in another app, whichever window they left.
    #[cfg(target_os = "macos")]
    return objc2::MainThreadMarker::new().map_or_else(
        || window_active(app),
        |mtm| objc2_app_kit::NSApplication::sharedApplication(mtm).isActive(),
    );
    #[cfg(not(any(windows, target_os = "macos")))]
    window_active(app)
}

/// The shell's starting value for `window-active`.
#[tauri::command]
pub fn is_window_active(app: AppHandle) -> bool {
    window_active(&app)
}

/// Tell every loaded service page, and the shell, whether Oriole is active. Runs after
/// the current window message, once Windows has settled the foreground.
pub fn sync_all(app: &AppHandle) {
    crate::webviews::after_callback(app, |app| {
        use std::sync::atomic::{AtomicU8, Ordering};
        // 0 unknown, 1 away, 2 active: other apps' foreground changes repeat a state.
        static LAST: AtomicU8 = AtomicU8::new(0);
        let active = window_active(app);
        // Before the check below: going from a popup to another app changes
        // nothing for the pages, but it does mean the person has left.
        crate::lock::follow_focus(app, app_in_front(app));
        if LAST.swap(1 + u8::from(active), Ordering::AcqRel) == 1 + u8::from(active) {
            return;
        }
        crate::trace::link_trace!("focus window active={active}");
        // Coming back gives the keyboard to the page that had it last, which
        // the lock screen has hidden. Typing the PIN must work at once.
        if active && crate::lock::is_locked(app) {
            crate::webviews::focus_shell(app);
        }
        for account in crate::addons::accounts(app) {
            if let Some(view) = app.get_webview(&account.label()) {
                sync(&view, active);
            }
        }
        // The title bar dims and the download toast pauses while Oriole is in the background.
        let _ = app.emit_to(EventTarget::webview("shell"), "window-active", active);
        if active {
            crate::updates::came_back(app);
            let app = app.clone();
            tauri::async_runtime::spawn(async move { crate::webviews::see_visible(&app).await });
        }
    });
}

/// Follow foreground changes system-wide. When keyboard focus is inside a
/// service page, it lives in WebView2's own window, so Oriole's main
/// window gets no focus event when the user switches to another app.
#[cfg(windows)]
pub fn watch(app: &AppHandle) {
    use std::sync::OnceLock;
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::{
            Accessibility::{SetWinEventHook, HWINEVENTHOOK},
            WindowsAndMessaging::{EVENT_SYSTEM_FOREGROUND, WINEVENT_OUTOFCONTEXT},
        },
    };

    static APP: OnceLock<AppHandle> = OnceLock::new();

    unsafe extern "system" fn foreground_changed(
        _hook: HWINEVENTHOOK,
        _event: u32,
        _window: HWND,
        _object: i32,
        _child: i32,
        _thread: u32,
        _time: u32,
    ) {
        if let Some(app) = APP.get() {
            sync_all(app);
        }
    }

    if APP.set(app.clone()).is_err() {
        return;
    }
    // Out-of-context hooks call back on this thread's message loop and live
    // until the process exits.
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            std::ptr::null_mut(),
            Some(foreground_changed),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
    if hook.is_null() {
        eprintln!("Could not follow window focus for service pages.");
    }
}

/// Follow oriole coming to the front and leaving it. The main window says
/// nothing when the person goes from a popup to another app.
#[cfg(target_os = "macos")]
pub fn watch(app: &AppHandle) {
    use objc2_app_kit::{
        NSApplicationDidBecomeActiveNotification, NSApplicationDidResignActiveNotification,
    };
    use objc2_foundation::NSNotificationCenter;

    let center = NSNotificationCenter::defaultCenter();
    for name in unsafe {
        [
            NSApplicationDidBecomeActiveNotification,
            NSApplicationDidResignActiveNotification,
        ]
    } {
        let app = app.clone();
        let changed = block2::RcBlock::new(move |_| sync_all(&app));
        let observer =
            unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, None, &changed) };
        // It stays until the process exits.
        std::mem::forget(observer);
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn watch(_app: &AppHandle) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_script_guards_itself_and_the_call_is_optional() {
        assert!(SCRIPT.contains("nativeHasFocus.call(this)"));
        assert!(SCRIPT.contains("hasOwnProperty.call(window, '__orioleWindowActive')"));
        assert_eq!(call(false), "window.__orioleWindowActive?.(false);");
        assert_eq!(call(true), "window.__orioleWindowActive?.(true);");
    }
}
