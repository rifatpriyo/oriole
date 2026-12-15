// Find in page: searching the service on screen with WebView2's own find.
//
// The browser engine counts and highlights the matches. Nothing is added to
// the page, and the engine's own find box stays hidden: the shell draws the
// bar (FindBar.svelte). The engine's objects belong to the main thread, so
// this state only says what should be searched, and `engine` does it there.
//
// The few keys that oriole takes from a page are followed here too.

#[cfg(target_os = "macos")]
mod macos;

use std::{
    collections::HashSet,
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager, Webview};

use crate::{lock, services::ServiceAccount, webviews};

const EVENT: &str = "find-result";
const NOT_OPEN: &str = "Open the chat first, then search.";
#[cfg(not(target_os = "macos"))]
const UNAVAILABLE: &str = "Find isn't available. Update Microsoft Edge WebView2 and try again.";
#[cfg(target_os = "macos")]
const UNAVAILABLE: &str = "Find needs macOS 14.2 or newer.";
#[cfg(any(windows, target_os = "macos"))]
const FAILED: &str = "Could not search this page. Try again.";

#[derive(Clone, Debug, Eq, PartialEq)]
struct Query {
    term: String,
    match_case: bool,
    whole_word: bool,
}

#[derive(Clone, Debug)]
struct Search {
    service: ServiceAccount,
    query: Query,
    /// Names this search. An answer that carries an older one is dropped.
    request: u64,
}

#[derive(Default)]
struct Inner {
    /// The shell's bar is open, so Esc and F3 in a page belong to it.
    open: bool,
    search: Option<Search>,
    last_request: u64,
    /// Services whose page has finished loading at least once. Before that
    /// there is nothing to search yet.
    loaded: HashSet<ServiceAccount>,
}

impl Inner {
    fn next_request(&mut self) -> u64 {
        self.last_request += 1;
        self.last_request
    }

    /// Makes `query` the only search. An empty term searches for nothing.
    fn begin(&mut self, service: ServiceAccount, query: Query) -> u64 {
        let request = self.next_request();
        self.open = true;
        self.search = (!query.term.is_empty()).then_some(Search {
            service,
            query,
            request,
        });
        request
    }

    /// Ends the search. The new request id makes its late answers old.
    fn end(&mut self) -> Option<(ServiceAccount, u64)> {
        let service = self.search.take()?.service;
        Some((service, self.next_request()))
    }

    fn current(&self, request: u64) -> bool {
        self.search
            .as_ref()
            .is_some_and(|search| search.request == request)
    }
}

#[derive(Default)]
pub struct Find(Mutex<Inner>);

impl Find {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FindResult {
    service_id: ServiceAccount,
    request_id: u64,
    matches: i32,
    /// Counted from 1. None while no match is picked out.
    active: Option<i32>,
    /// False once the search has ended, so the zero means nothing was counted.
    searching: bool,
}

impl FindResult {
    fn ended(service_id: ServiceAccount, request_id: u64) -> Self {
        Self {
            service_id,
            request_id,
            matches: 0,
            active: None,
            searching: false,
        }
    }
}

/// The engine counts the active match from 1, and says -1 when there is none.
#[cfg(any(windows, target_os = "macos", test))]
fn active_match(index: i32, matches: i32) -> Option<i32> {
    (1..=matches).contains(&index).then_some(index)
}

fn publish(app: &AppHandle, result: FindResult) {
    #[cfg(target_os = "macos")]
    crate::menu_bar::set_searching(app, result.searching);
    if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, result) {
        eprintln!("Could not update the find bar. {error}");
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Started {
    request_id: u64,
    /// The page is still loading. The search runs once it has.
    waiting: bool,
}

#[tauri::command]
pub async fn find_start(
    app: AppHandle,
    service_id: ServiceAccount,
    term: String,
    match_case: bool,
    whole_word: bool,
) -> Result<Started, String> {
    lock::require_unlocked(&app)?;
    crate::addons::require(&app, service_id)?;
    let query = Query {
        term,
        match_case,
        whole_word,
    };
    let (answer, answers) = std::sync::mpsc::channel();
    // The selection can't change while this runs, so a search can't start on a
    // page that has just been left.
    let started = webviews::with_visible(&app, service_id, |view| {
        let empty = query.term.is_empty();
        let (request_id, loaded) = {
            let find = app.state::<Find>();
            let mut inner = find.lock();
            let request = inner.begin(service_id, query);
            (request, inner.loaded.contains(&service_id))
        };
        if empty {
            publish(&app, FindResult::ended(service_id, request_id));
            stop_engine(&app);
        } else if loaded {
            run(&app, view, request_id, Some(answer));
        } else {
            stop_engine(&app);
        }
        Started {
            request_id,
            waiting: !empty && !loaded,
        }
    })
    .await
    .ok_or(NOT_OPEN)?;

    // Nothing arrives when there was nothing to run, because the sender is gone.
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        answers.recv_timeout(Duration::from_secs(5))
    })
    .await;
    if let Ok(Ok(Err(message))) = outcome {
        return Err(message.into());
    }
    Ok(started)
}

#[tauri::command]
pub async fn find_next(app: AppHandle, service_id: ServiceAccount) -> Result<(), String> {
    lock::require_unlocked(&app)?;
    step(&app, service_id, true);
    Ok(())
}

#[tauri::command]
pub async fn find_previous(app: AppHandle, service_id: ServiceAccount) -> Result<(), String> {
    lock::require_unlocked(&app)?;
    step(&app, service_id, false);
    Ok(())
}

/// The bar closed. Clears every highlight.
#[tauri::command]
pub async fn find_stop(app: AppHandle, service_id: ServiceAccount) -> Result<(), String> {
    let ours = {
        let find = app.state::<Find>();
        let mut inner = find.lock();
        inner.open = false;
        inner
            .search
            .as_ref()
            .is_some_and(|search| search.service == service_id)
    };
    if ours {
        halt(&app);
    }
    Ok(())
}

/// Ends the running search, because its page is leaving the screen.
pub fn halt(app: &AppHandle) {
    let ended = app.state::<Find>().lock().end();
    if let Some((service, request)) = ended {
        publish(app, FindResult::ended(service, request));
        stop_engine(app);
    }
}

/// oriole is locking: the search ends and the bar counts as closed.
pub fn close(app: &AppHandle) {
    app.state::<Find>().lock().open = false;
    halt(app);
}

/// A service's page is about to close. Runs on the main thread, before the
/// view that owns the engine's objects goes.
pub fn detach(app: &AppHandle, service: ServiceAccount) {
    let ours = {
        let find = app.state::<Find>();
        let mut inner = find.lock();
        inner.loaded.remove(&service);
        inner
            .search
            .as_ref()
            .is_some_and(|search| search.service == service)
    };
    if ours {
        halt(app);
    }
}

/// oriole is closing.
pub fn detach_all() {
    #[cfg(target_os = "macos")]
    macos::stop();
    #[cfg(windows)]
    engine::stop();
}

/// A service's page finished loading. A search that was waiting for it runs,
/// and one whose page was replaced runs again.
pub fn page_loaded(app: &AppHandle, service: ServiceAccount) {
    let request = {
        let find = app.state::<Find>();
        let mut inner = find.lock();
        inner.loaded.insert(service);
        inner
            .search
            .as_ref()
            .filter(|search| search.service == service)
            .map(|search| search.request)
    };
    if let Some(request) = request {
        webviews::after_callback(app, move |app| {
            if let Some(view) = app.get_webview(&service.label()) {
                run(app, &view, request, None);
            }
        });
    }
}

type Answer = std::sync::mpsc::Sender<Result<(), &'static str>>;

/// Runs the search called `request` on its page, unless a newer one took over.
fn run(app: &AppHandle, _view: &Webview, request: u64, answer: Option<Answer>) {
    #[cfg(windows)]
    {
        let app = app.clone();
        let _ = _view.with_webview(move |platform| {
            let search = {
                let find = app.state::<Find>();
                let inner = find.lock();
                inner
                    .search
                    .clone()
                    .filter(|search| search.request == request)
            };
            let result = search.map_or(Ok(()), |search| {
                engine::start(&app, &platform.controller(), &search)
            });
            if result.is_err() {
                let find = app.state::<Find>();
                let mut inner = find.lock();
                if inner.current(request) {
                    inner.search = None;
                }
            }
            if let Some(answer) = answer {
                let _ = answer.send(result);
            }
        });
    }
    #[cfg(target_os = "macos")]
    {
        let app = app.clone();
        crate::links::macos::with_native(_view, move |view, _| {
            let search = app.state::<Find>().lock().search.clone();
            match search.filter(|search| search.request == request) {
                Some(search) => macos::start(view, &search, answer),
                None => {
                    if let Some(answer) = answer {
                        let _ = answer.send(Ok(()));
                    }
                }
            }
        });
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (app, request);
        if let Some(answer) = answer {
            let _ = answer.send(Err(UNAVAILABLE));
        }
    }
}

fn step(_app: &AppHandle, _service: ServiceAccount, _forward: bool) {
    #[cfg(target_os = "macos")]
    let _ = _app.run_on_main_thread(move || macos::step(_service, _forward));
    #[cfg(windows)]
    let _ = _app.run_on_main_thread(move || engine::step(_service, _forward));
}

fn stop_engine(_app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = _app.run_on_main_thread(macos::stop);
    #[cfg(windows)]
    let _ = _app.run_on_main_thread(engine::stop);
}

/// What a key pressed inside a service page does.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Shortcut {
    Open,
    Next,
    Previous,
    Close,
    /// Locks oriole, as Lock now does.
    Lock,
    /// Closes the palette or the support card.
    CloseCard,
}

#[cfg(any(windows, test))]
#[derive(Clone, Copy, Default)]
struct Modifiers {
    ctrl: bool,
    shift: bool,
    alt: bool,
}

/// What is going on while a key is pressed.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Default)]
struct Situation {
    /// Also true while there is no PIN yet.
    locked: bool,
    has_pin: bool,
    /// The find bar is open.
    bar_open: bool,
    /// The palette or the support card is open.
    card_open: bool,
    /// The key is being held down.
    repeated: bool,
}

#[cfg(any(windows, test))]
mod keys {
    pub const ESCAPE: u32 = 0x1B;
    pub const F: u32 = 0x46;
    pub const L: u32 = 0x4C;
    pub const F3: u32 = 0x72;
}

/// The only keys oriole takes from a page. Everything else is the page's own.
#[cfg(any(windows, test))]
fn shortcut(key: u32, modifiers: Modifiers, now: Situation) -> Option<Shortcut> {
    if now.locked {
        return None;
    }
    let bar_open = now.bar_open;
    match (key, modifiers.ctrl, modifiers.shift, modifiers.alt) {
        (keys::F, true, false, false) => Some(Shortcut::Open),
        (keys::L, true, true, false) if now.has_pin && !now.repeated => Some(Shortcut::Lock),
        (keys::ESCAPE, false, false, false) if now.card_open => Some(Shortcut::CloseCard),
        (keys::F3, false, false, false) if bar_open => Some(Shortcut::Next),
        (keys::F3, false, true, false) if bar_open => Some(Shortcut::Previous),
        (keys::ESCAPE, false, false, false) if bar_open => Some(Shortcut::Close),
        _ => None,
    }
}

/// Listens for oriole's keys in a service's page. While a page has the
/// keyboard, its keys go to WebView2's own window and never reach the shell.
#[cfg(windows)]
pub fn attach(view: &Webview, service: ServiceAccount) {
    let app = view.app_handle().clone();
    let _ = view.with_webview(move |platform| {
        if unsafe { engine::watch_keys(&app, &platform.controller(), service) }.is_err() {
            eprintln!("Could not follow oriole's keys in {service}.");
        }
    });
}

#[cfg(target_os = "macos")]
pub fn attach(view: &Webview, service: ServiceAccount) {
    macos::attach(view, service);
}

#[cfg(windows)]
mod engine {
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };

    use serde::Serialize;
    use tauri::{AppHandle, Emitter, EventTarget, Manager};
    use webview2_com::{
        AcceleratorKeyPressedEventHandler, FindActiveMatchIndexChangedEventHandler,
        FindMatchCountChangedEventHandler, FindStartCompletedHandler,
        Microsoft::Web::WebView2::Win32::{
            ICoreWebView2Controller, ICoreWebView2Environment15, ICoreWebView2Find,
            ICoreWebView2FindOptions, ICoreWebView2_2, ICoreWebView2_28,
            COREWEBVIEW2_KEY_EVENT_KIND, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
            COREWEBVIEW2_PHYSICAL_KEY_STATUS,
        },
    };
    use windows::core::{Interface, Result, HSTRING};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_CONTROL, VK_MENU, VK_SHIFT,
    };

    use super::{
        active_match, publish, shortcut, step as step_soon, Find, FindResult, Modifiers, Search,
        ServiceAccount, Shortcut, Situation, FAILED, UNAVAILABLE,
    };

    thread_local! {
        static RUNNING: RefCell<Option<Running>> = const { RefCell::new(None) };
    }

    struct Running {
        service: ServiceAccount,
        find: ICoreWebView2Find,
        count_changed: i64,
        active_changed: i64,
    }

    impl Drop for Running {
        fn drop(&mut self) {
            unsafe {
                let _ = self.find.remove_MatchCountChanged(self.count_changed);
                let _ = self.find.remove_ActiveMatchIndexChanged(self.active_changed);
                // This also clears the highlights.
                let _ = self.find.Stop();
            }
        }
    }

    pub fn stop() {
        // Taken out first: stopping may call back into this thread.
        let running = RUNNING.take();
        drop(running);
    }

    pub fn step(service: ServiceAccount, forward: bool) {
        let find = RUNNING.with_borrow(|running| {
            running
                .as_ref()
                .filter(|running| running.service == service)
                .map(|running| running.find.clone())
        });
        if let Some(find) = find {
            // Both wrap around at the ends.
            let _ = unsafe {
                if forward {
                    find.FindNext()
                } else {
                    find.FindPrevious()
                }
            };
        }
    }

    /// Replaces the running search.
    pub fn start(
        app: &AppHandle,
        controller: &ICoreWebView2Controller,
        search: &Search,
    ) -> std::result::Result<(), &'static str> {
        stop();
        // An older WebView2 Runtime has neither of these.
        let (find, options) = unsafe { open(controller) }.map_err(|_| UNAVAILABLE)?;
        unsafe { begin(app, find, &options, search) }.map_err(|_| FAILED)
    }

    unsafe fn open(
        controller: &ICoreWebView2Controller,
    ) -> Result<(ICoreWebView2Find, ICoreWebView2FindOptions)> {
        let core = controller.CoreWebView2()?;
        let find = core.cast::<ICoreWebView2_28>()?.Find()?;
        let options = core
            .cast::<ICoreWebView2_2>()?
            .Environment()?
            .cast::<ICoreWebView2Environment15>()?
            .CreateFindOptions()?;
        Ok((find, options))
    }

    unsafe fn begin(
        app: &AppHandle,
        find: ICoreWebView2Find,
        options: &ICoreWebView2FindOptions,
        search: &Search,
    ) -> Result<()> {
        options.SetFindTerm(&HSTRING::from(search.query.term.as_str()))?;
        options.SetIsCaseSensitive(search.query.match_case)?;
        options.SetShouldMatchWord(search.query.whole_word)?;
        options.SetShouldHighlightAllMatches(true)?;
        options.SetSuppressDefaultFindDialog(true)?;

        let (service, request) = (search.service, search.request);
        // Until the search has started, the numbers are the last one's.
        let started = Rc::new(Cell::new(false));
        // From here on, dropping it removes the handlers and the highlights.
        let mut running = Running {
            service,
            find: find.clone(),
            count_changed: 0,
            active_changed: 0,
        };

        let (handle, ready) = (app.clone(), started.clone());
        find.add_MatchCountChanged(
            &FindMatchCountChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(find) = sender.filter(|_| ready.get()) {
                    report(&handle, &find, service, request);
                }
                Ok(())
            })),
            &mut running.count_changed,
        )?;
        let (handle, ready) = (app.clone(), started.clone());
        find.add_ActiveMatchIndexChanged(
            &FindActiveMatchIndexChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(find) = sender.filter(|_| ready.get()) {
                    report(&handle, &find, service, request);
                }
                Ok(())
            })),
            &mut running.active_changed,
        )?;

        let (handle, finished) = (app.clone(), find.clone());
        find.Start(
            options,
            &FindStartCompletedHandler::create(Box::new(move |_| {
                started.set(true);
                report(&handle, &finished, service, request);
                Ok(())
            })),
        )?;
        RUNNING.set(Some(running));
        Ok(())
    }

    /// Tells the shell the numbers, unless this search has been replaced.
    fn report(app: &AppHandle, find: &ICoreWebView2Find, service_id: ServiceAccount, request_id: u64) {
        if !app.state::<Find>().lock().current(request_id) {
            return;
        }
        let (mut matches, mut index) = (0, -1);
        unsafe {
            let _ = find.MatchCount(&mut matches);
            let _ = find.ActiveMatchIndex(&mut index);
        }
        let matches = matches.max(0);
        publish(
            app,
            FindResult {
                service_id,
                request_id,
                matches,
                active: active_match(index, matches),
                searching: true,
            },
        );
    }

    fn held(key: u16) -> bool {
        unsafe { GetKeyState(i32::from(key)) < 0 }
    }

    #[derive(Clone, Copy, Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Target {
        service_id: ServiceAccount,
    }

    pub unsafe fn watch_keys(
        app: &AppHandle,
        controller: &ICoreWebView2Controller,
        service_id: ServiceAccount,
    ) -> Result<()> {
        let app = app.clone();
        let pressed = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()) };
            let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
            args.KeyEventKind(&mut kind)?;
            if kind != COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                return Ok(());
            }
            let mut key = 0;
            args.VirtualKey(&mut key)?;
            let modifiers = Modifiers {
                ctrl: held(VK_CONTROL),
                shift: held(VK_SHIFT),
                alt: held(VK_MENU),
            };
            let mut status = COREWEBVIEW2_PHYSICAL_KEY_STATUS::default();
            args.PhysicalKeyStatus(&mut status)?;
            let repeated = status.WasKeyDown.as_bool();
            let now = Situation {
                locked: crate::lock::is_locked(&app),
                has_pin: crate::lock::has_pin(&app),
                bar_open: app.state::<Find>().lock().open,
                card_open: app.state::<crate::webviews::ServiceViews>().card_open(),
                repeated,
            };
            let Some(shortcut) = shortcut(key, modifiers, now) else {
                return Ok(());
            };
            // Neither the page nor the browser sees it, held down or not.
            args.SetHandled(true)?;
            if repeated && !matches!(shortcut, Shortcut::Next | Shortcut::Previous) {
                return Ok(());
            }
            // The browser waits for this handler, so the work comes after it.
            crate::webviews::after_callback(&app, move |app| {
                let shell = EventTarget::webview("shell");
                match shortcut {
                    Shortcut::Open => {
                        crate::webviews::focus_shell(app);
                        let _ = app.emit_to(shell, "find-open", Target { service_id });
                    }
                    Shortcut::Close => {
                        let _ = app.emit_to(shell, "find-close", Target { service_id });
                    }
                    Shortcut::Lock => crate::lock::engage_soon(app),
                    Shortcut::CloseCard => {
                        crate::webviews::focus_shell(app);
                        let _ = app.emit_to(shell, "card-close", ());
                    }
                    Shortcut::Next => step_soon(app, service_id, true),
                    Shortcut::Previous => step_soon(app, service_id, false),
                }
            });
            Ok(())
        }));
        controller.add_AcceleratorKeyPressed(&pressed, &mut 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::Service;

    const DISCORD: ServiceAccount = Service::Discord.first();
    const SLACK: ServiceAccount = Service::Slack.first();

    fn query(term: &str) -> Query {
        Query {
            term: term.into(),
            match_case: false,
            whole_word: false,
        }
    }

    #[test]
    fn only_the_find_keys_are_taken_from_a_page() {
        let none = Modifiers::default();
        let ctrl = Modifiers { ctrl: true, ..none };
        let shift = Modifiers {
            shift: true,
            ..none
        };
        let closed = Situation {
            has_pin: true,
            ..Default::default()
        };
        let open = Situation {
            bar_open: true,
            ..closed
        };
        for now in [closed, open] {
            assert_eq!(shortcut(keys::F, ctrl, now), Some(Shortcut::Open));
            assert_eq!(shortcut(keys::F, none, now), None);
            for modifiers in [
                Modifiers {
                    shift: true,
                    ..ctrl
                },
                // AltGr arrives as Ctrl and Alt together.
                Modifiers { alt: true, ..ctrl },
            ] {
                assert_eq!(shortcut(keys::F, modifiers, now), None);
            }
            // Ctrl+G, Ctrl+K, Ctrl+1 and Enter belong to the page.
            for key in [0x47, 0x4B, 0x31, 0x0D] {
                assert_eq!(shortcut(key, ctrl, now), None);
            }
        }
        assert_eq!(shortcut(keys::F3, none, open), Some(Shortcut::Next));
        assert_eq!(shortcut(keys::F3, shift, open), Some(Shortcut::Previous));
        assert_eq!(shortcut(keys::ESCAPE, none, open), Some(Shortcut::Close));
        assert_eq!(shortcut(keys::ESCAPE, shift, open), None);
        for key in [keys::F3, keys::ESCAPE] {
            assert_eq!(shortcut(key, none, closed), None);
        }
        let locked = Situation {
            locked: true,
            ..open
        };
        assert_eq!(shortcut(keys::F, ctrl, locked), None);
        assert_eq!(shortcut(keys::ESCAPE, none, locked), None);
    }

    #[test]
    fn ctrl_shift_l_locks_once_and_only_with_a_pin() {
        let ctrl = Modifiers {
            ctrl: true,
            ..Default::default()
        };
        let both = Modifiers {
            shift: true,
            ..ctrl
        };
        let ready = Situation {
            has_pin: true,
            ..Default::default()
        };
        assert_eq!(shortcut(keys::L, both, ready), Some(Shortcut::Lock));
        // Plain typing, Ctrl+L and AltGr+Shift+L stay with the page.
        for modifiers in [
            Modifiers::default(),
            ctrl,
            Modifiers { alt: true, ..both },
        ] {
            assert_eq!(shortcut(keys::L, modifiers, ready), None);
        }
        for now in [
            Situation {
                has_pin: false,
                ..ready
            },
            Situation {
                repeated: true,
                ..ready
            },
            Situation {
                locked: true,
                ..ready
            },
        ] {
            assert_eq!(shortcut(keys::L, both, now), None);
        }
    }

    #[test]
    fn esc_closes_a_card_before_the_find_bar_under_it() {
        let none = Modifiers::default();
        let card = Situation {
            has_pin: true,
            card_open: true,
            ..Default::default()
        };
        assert_eq!(shortcut(keys::ESCAPE, none, card), Some(Shortcut::CloseCard));
        let both = Situation {
            bar_open: true,
            ..card
        };
        assert_eq!(shortcut(keys::ESCAPE, none, both), Some(Shortcut::CloseCard));
        let neither = Situation {
            card_open: false,
            ..card
        };
        assert_eq!(shortcut(keys::ESCAPE, none, neither), None);
    }

    #[test]
    fn the_active_match_counts_from_one_and_may_be_missing() {
        assert_eq!(active_match(1, 17), Some(1));
        assert_eq!(active_match(17, 17), Some(17));
        for (index, matches) in [(-1, 17), (0, 17), (18, 17), (1, 0)] {
            assert_eq!(active_match(index, matches), None);
        }
    }

    #[test]
    fn a_newer_search_or_the_end_makes_earlier_answers_old() {
        let mut inner = Inner::default();
        let first = inner.begin(DISCORD, query("a"));
        let second = inner.begin(SLACK, query("ab"));
        assert!(second > first);
        assert!(!inner.current(first) && inner.current(second));

        let (service, ended) = inner.end().unwrap();
        assert_eq!(service, SLACK);
        assert!(ended > second && !inner.current(second));
        // Leaving the page keeps the bar open, and there is nothing left to end.
        assert!(inner.open);
        assert!(inner.end().is_none());
    }

    #[test]
    fn an_empty_term_opens_the_bar_without_searching() {
        let mut inner = Inner::default();
        inner.begin(DISCORD, query("a"));
        let request = inner.begin(DISCORD, query(""));
        assert!(inner.open && inner.search.is_none() && !inner.current(request));
    }
}
