// Service webview creation, visibility, focus and bounds placement.

#[cfg(target_os = "macos")]
mod macos;

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;
use tauri::async_runtime::Mutex;
use tauri::webview::{NewWindowFeatures, NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Rect, State, Webview, WebviewUrl};
use url::Url;

use crate::activation::{Activation, ActivationResult, Overlay, Popup};
use crate::services::{Service, ServiceAccount};
use crate::trace::link_trace;

static NEXT_POPUP: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub struct ServiceViews {
    opening: Mutex<()>,
    session: Mutex<Session>,
    /// Popups kept out of sight while oriole is locked, to show again after.
    held_popups: std::sync::Mutex<HashSet<String>>,
    /// Whether the palette or the support card is open, for code that can't
    /// wait for the session. Written only while the session is held.
    card_open: AtomicBool,
}

impl ServiceViews {
    /// Whether the palette or the support card is open.
    pub fn card_open(&self) -> bool {
        self.card_open.load(Ordering::Acquire)
    }

    fn held_popups(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.held_popups
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[derive(Default)]
struct Session {
    activation: Activation,
    bounds: Option<Rect>,
    bounds_revision: u64,
    creating: Option<ServiceAccount>,
}

impl Session {
    fn update_bounds(&mut self, measurement: ContentBounds) -> Result<Rect, String> {
        let rect = measurement.to_rect()?;
        if measurement.revision >= self.bounds_revision {
            self.bounds_revision = measurement.revision;
            self.bounds = Some(rect);
        }
        Ok(self.bounds.unwrap_or(rect))
    }
}

#[derive(Deserialize)]
pub struct ContentBounds {
    revision: u64,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl ContentBounds {
    fn to_rect(&self) -> Result<Rect, String> {
        if ![self.x, self.y, self.width, self.height]
            .into_iter()
            .all(f64::is_finite)
            || self.x < 0.0
            || self.y < 0.0
            || self.width <= 0.0
            || self.height <= 0.0
        {
            return Err("The content area has invalid bounds.".into());
        }

        Ok(Rect {
            position: LogicalPosition::new(self.x, self.y).into(),
            size: LogicalSize::new(self.width, self.height).into(),
        })
    }
}

#[derive(Serialize)]
pub struct ShellState {
    selection: ActivationResult,
    /// The services in the sidebar, in order.
    services: Vec<crate::addons::ShellService>,
    /// Every add-on, for Settings.
    addons: Vec<crate::addons::Addon>,
}

#[tauri::command]
pub async fn shell_state(
    app: AppHandle,
    views: State<'_, ServiceViews>,
) -> Result<ShellState, String> {
    let session = views.session.lock().await;
    Ok(ShellState {
        selection: session.activation.current(),
        services: crate::addons::shown(&app),
        addons: crate::addons::list(&app),
    })
}

/// Whether a service's page already exists, opened before or preloaded. One
/// that is still being created does not count: the shell shows it as loading.
#[tauri::command]
pub async fn is_service_loaded(
    app: AppHandle,
    views: State<'_, ServiceViews>,
    service_id: ServiceAccount,
) -> Result<bool, String> {
    crate::addons::require(&app, service_id)?;
    let session = views.session.lock().await;
    Ok(session.creating != Some(service_id) && app.get_webview(&service_id.label()).is_some())
}

// Creating a WebView2 child from a synchronous command can deadlock on Windows.
#[tauri::command]
pub async fn activate_service(
    shell: Webview,
    views: State<'_, ServiceViews>,
    service_id: ServiceAccount,
    request_id: u64,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    let app = shell.app_handle();
    crate::lock::require_unlocked(app)?;
    crate::addons::require(app, service_id)?;
    let (ready_view, measured_bounds) = {
        let mut session = views.session.lock().await;
        let bounds = session.update_bounds(bounds)?;
        if !session.activation.request(request_id) {
            return Ok(session.activation.current());
        }
        // Reuse loaded views without waiting for a different service to open.
        // Tauri registers a new child before ensure_loaded finishes hiding it.
        let ready = if session.creating != Some(service_id) {
            app.get_webview(&service_id.label())
        } else {
            None
        };
        (ready, bounds)
    };
    let name = crate::addons::name(app, service_id);

    let loaded = if let Some(view) = ready_view {
        Ok(view)
    } else {
        load_service(&shell, &views, service_id).await
    };

    let mut session = views.session.lock().await;
    let bounds = session.bounds.unwrap_or(measured_bounds);
    let popup_open = session.activation.popup_open();
    // Either way the previous page is hidden already, and stays so.
    let overlay_open = session.activation.overlay.is_some() || popup_open;
    let result = session
        .activation
        .finish(request_id, service_id, |previous| {
            let leaving = previous != Some(service_id);
            let previous = service_view(app, previous);
            let result = loaded.and_then(|webview| {
                // oriole may have locked, or the service been removed, while it was opening.
                crate::lock::require_unlocked(app)?;
                crate::addons::require(app, service_id)?;
                // The page shows once the popup has closed.
                if popup_open {
                    return Ok(());
                }
                let previous_to_hide = previous
                    .as_ref()
                    .filter(|view| !overlay_open && view.label() != webview.label());
                show_view(&webview, previous_to_hide, bounds)
                    .map_err(|error| format!("Could not show {name}. {error}"))
            });
            if result.is_ok() {
                // The page that was searched is no longer on screen.
                if leaving {
                    crate::find::halt(app);
                }
                set_caption(&shell, Some(&name));
            } else if !overlay_open && !crate::lock::is_locked(app) {
                if let Some(view) = previous {
                    let _ = view.show();
                    let _ = focus_if_foreground(&view);
                }
            }
            result
        });
    drop(session);
    see_visible(app).await;
    Ok(result)
}

/// Clears the alert mark of the service on screen and marks its notifications
/// read, if someone can see it: oriole is the active window and no pane covers
/// the service.
pub async fn see_visible(app: &AppHandle) {
    let visible = {
        let views = app.state::<ServiceViews>();
        let session = views.session.lock().await;
        session.activation.visible()
    };
    if let Some(service) = visible.filter(|_| crate::focus::window_active(app)) {
        crate::unread::seen(app, service);
        crate::history::seen(app, service);
    }
}

#[tauri::command]
pub async fn set_settings_open(
    shell: Webview,
    views: State<'_, ServiceViews>,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    set_overlay(shell, &views, Overlay::Settings, request_id, open, bounds).await
}

/// The notification history covers the service page in a narrow window, as
/// Settings and Downloads do. Beside the page it needs nothing from here.
#[tauri::command]
pub async fn set_history_open(
    shell: Webview,
    views: State<'_, ServiceViews>,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    set_overlay(shell, &views, Overlay::History, request_id, open, bounds).await
}

#[tauri::command]
pub async fn set_downloads_open(
    shell: Webview,
    views: State<'_, ServiceViews>,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    set_overlay(shell, &views, Overlay::Downloads, request_id, open, bounds).await
}

async fn set_overlay(
    shell: Webview,
    views: &ServiceViews,
    overlay: Overlay,
    request_id: u64,
    open: bool,
    bounds: ContentBounds,
) -> Result<ActivationResult, String> {
    let mut session = views.session.lock().await;
    let bounds = session.update_bounds(bounds)?;
    // Checked under the session lock: `conceal` waits for it, so nothing
    // shown here can outlast the lock screen.
    crate::lock::require_unlocked(shell.app_handle())?;
    let popup_open = session.activation.popup_open();
    let result = session
        .activation
        .set_overlay(request_id, overlay, open, |active, target| {
            if let Some(view) = service_view(shell.app_handle(), active) {
                if target.is_some() || popup_open {
                    view.hide()
                } else {
                    show_view(&view, None, bounds)
                }
                .map_err(|error| format!("Could not change the view. {error}"))?;
            }
            if target.is_some() {
                crate::find::halt(shell.app_handle());
                let _ = focus_if_foreground(&shell);
            } else if overlay == Overlay::History {
                // The history button takes the keyboard back, as it does when
                // the panel closes beside the page.
                let _ = focus_if_foreground(&shell);
            }
            let pane = match target {
                Some(Overlay::Settings) => Some("Settings".to_owned()),
                Some(Overlay::Downloads) => Some("Downloads".to_owned()),
                Some(Overlay::History) => Some("Notifications".to_owned()),
                None => active.map(|id| crate::addons::name(shell.app_handle(), id)),
            };
            set_caption(&shell, pane.as_deref());
            Ok(())
        });
    drop(session);
    // Closing a pane shows the service behind it again.
    see_visible(shell.app_handle()).await;
    Ok(result)
}

/// Hides the service page for a popup the shell draws, or shows it again once
/// the popup has gone. The shell decides where the keyboard goes after that.
pub async fn set_popup_open(app: &AppHandle, popup: Popup, open: bool) -> Result<(), String> {
    let views = app.state::<ServiceViews>();
    let mut session = views.session.lock().await;
    if open {
        // Checked under the session lock, as in `set_overlay`.
        crate::lock::require_unlocked(app)?;
    }
    let before = session.activation.visible();
    session.activation.set_popup(popup, open);
    let after = session.activation.visible();
    if before != after {
        if let Some(view) = service_view(app, before.or(after)) {
            let changed = if after.is_none() {
                view.hide()
            } else {
                show_unfocused(&view, session.bounds)
            };
            if let Err(error) = changed {
                session.activation.set_popup(popup, !open);
                return Err(format!("Could not change the view. {error}"));
            }
        }
    }
    views
        .card_open
        .store(session.activation.card_open(), Ordering::Release);
    if popup == Popup::Update {
        crate::updates::popup_changed(app, open);
    }
    drop(session);
    if open {
        focus_shell(app);
    } else {
        see_visible(app).await;
    }
    Ok(())
}

/// The palette is about to open, or has gone. The shell draws it, and calls
/// this first, because nothing it draws can float over a service page.
#[tauri::command]
pub async fn set_palette_open(app: AppHandle, open: bool) -> Result<(), String> {
    crate::lock::require_unlocked(&app)?;
    set_popup_open(&app, Popup::Palette, open).await
}

/// The same for the bug report and support card.
#[tauri::command]
pub async fn set_support_open(app: AppHandle, open: bool) -> Result<(), String> {
    crate::lock::require_unlocked(&app)?;
    set_popup_open(&app, Popup::Support, open).await
}

/// Hides every service page and popup because oriole is locking, and returns
/// the service that was open. The lock is already on, so nothing can show a
/// page again once this has hidden it.
pub async fn conceal(app: &AppHandle) -> Option<ServiceAccount> {
    let views = app.state::<ServiceViews>();
    let mut session = views.session.lock().await;
    let open = session.activation.suspend();
    views.card_open.store(false, Ordering::Release);
    crate::updates::popup_interrupted(app);
    // Highlights go while the pages are still there to clear.
    crate::find::close(app);
    // Every page there is, one that is just being removed included.
    for (label, view) in app.webviews() {
        if label.starts_with("svc-") && !is_popup(&label) {
            let _ = view.hide();
        }
    }
    for (label, window) in app.webview_windows() {
        if is_popup(&label) && window.is_visible().unwrap_or(true) {
            views.held_popups().insert(label);
            let _ = window.hide();
        }
    }
    if let Some(shell) = app.get_webview("shell") {
        set_caption(&shell, None);
        let window = shell.window();
        let _ = app.run_on_main_thread(move || crate::chrome::dismiss_tooltip(&window));
    }
    #[cfg(target_os = "macos")]
    crate::links::macos::dismiss_dialogs(app);
    // The keyboard must not stay in a hidden page.
    focus_shell(app);
    open
}

/// Runs `act` with a service's page if it is the one on screen. The selection
/// can't change until `act` returns.
pub async fn with_visible<T>(
    app: &AppHandle,
    service: ServiceAccount,
    act: impl FnOnce(&Webview) -> T,
) -> Option<T> {
    let views = app.state::<ServiceViews>();
    let session = views.session.lock().await;
    if session.activation.visible() != Some(service) {
        return None;
    }
    service_view(app, Some(service)).map(|view| act(&view))
}

/// Gives a service's page the keyboard back, after the find bar closed. Does
/// nothing if another page or a pane has taken its place.
#[tauri::command]
pub async fn focus_service(app: AppHandle, service_id: ServiceAccount) -> Result<(), String> {
    crate::lock::require_unlocked(&app)?;
    with_visible(&app, service_id, |view| {
        let _ = focus_if_foreground(view);
    })
    .await;
    Ok(())
}

/// Gives the shell the keyboard, if oriole is the active window.
pub fn focus_shell(app: &AppHandle) {
    if let Some(shell) = app.get_webview("shell") {
        let _ = focus_if_foreground(&shell);
    }
}

/// Brings back the popups the lock screen hid. The shell calls this once the
/// lock screen has cleared.
#[tauri::command]
pub async fn reveal_after_unlock(app: AppHandle) -> Result<(), String> {
    crate::lock::require_unlocked(&app)?;
    let held = std::mem::take(&mut *app.state::<ServiceViews>().held_popups());
    for label in held {
        if let Some(window) = app.get_webview_window(&label) {
            show_popup(&app, &window);
        }
    }
    Ok(())
}

/// Shows a popup and gives it the keyboard, or keeps it for later while locked.
pub(crate) fn show_popup(app: &AppHandle, window: &tauri::WebviewWindow) {
    if crate::lock::is_locked(app) {
        app.state::<ServiceViews>()
            .held_popups()
            .insert(window.label().to_owned());
        return;
    }
    let _ = window.show();
    let _ = window.set_focus();
}

/// A popup is named after the page that opened it, which is how it is found
/// again when that page closes.
fn popup_label(owner: ServiceAccount, sequence: u64) -> String {
    format!("{}-popup-{sequence}", owner.label())
}

pub(crate) fn is_popup(label: &str) -> bool {
    label.starts_with("svc-") && label.contains("-popup-")
}

fn set_caption(shell: &Webview, pane: Option<&str>) {
    let title = crate::brand::caption(crate::brand::name(shell), pane);
    if let Err(error) = shell.window().set_title(&title) {
        eprintln!("Could not update the window title. {error}");
    }
}

pub fn preload(app: &AppHandle, chats: Vec<ServiceAccount>) {
    let Some(shell) = app.get_webview("shell") else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let views = app.state::<ServiceViews>();
        for chat in chats {
            if load_service(&shell, &views, chat).await.is_err() {
                eprintln!("Could not preload {chat}. Select it to try again.");
            }
        }
    });
}

/// Silences every service page and popup, or lets them sound again, to match
/// Do not disturb. New ones are matched in `restrict_remote`.
pub fn mute_services(_app: &AppHandle) {
    #[cfg(target_os = "macos")]
    for (label, view) in _app.webviews() {
        if label.starts_with("svc-") {
            let muted = crate::dnd::mutes_services(_app);
            crate::links::macos::with_native(&view, move |view, _| macos::set_muted(view, muted));
        }
    }
    #[cfg(windows)]
    for (label, view) in _app.webviews() {
        if label.starts_with("svc-") {
            let app = _app.clone();
            let _ = view.with_webview(move |platform| unsafe {
                if let Ok(core) = platform.controller().CoreWebView2() {
                    set_muted(&core, crate::dnd::mutes_services(&app));
                }
            });
        }
    }
}

/// Muting covers everything the page plays, calls included.
#[cfg(windows)]
unsafe fn set_muted(
    core: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2,
    muted: bool,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
    use windows::core::Interface;

    let result = core
        .cast::<ICoreWebView2_8>()
        .and_then(|core| core.SetIsMuted(muted));
    if let Err(error) = result {
        eprintln!("Could not change a service's sound. {error}");
    }
}

/// The loaded services nobody is using. The open one counts as in use, behind
/// a pane or with oriole in the tray too. So does one with a popup, which
/// shares its page's processes.
pub async fn unused(app: &AppHandle) -> Vec<ServiceAccount> {
    let views = app.state::<ServiceViews>();
    let session = views.session.lock().await;
    let windows = app.webview_windows();
    crate::addons::accounts(app)
        .into_iter()
        .filter(|&service| {
            let label = service.label();
            session.activation.active != Some(service)
                && session.creating != Some(service)
                && app.get_webview(&label).is_some()
                && !windows.keys().any(|window| popup_of(window, &label))
        })
        .collect()
}

/// Leaves out the services that are playing sound, even if it is muted, or
/// using a microphone. If that can't be told, none is left.
pub async fn silent(_app: &AppHandle, services: Vec<ServiceAccount>) -> Vec<ServiceAccount> {
    if services.is_empty() {
        return services;
    }
    #[cfg(windows)]
    {
        let recording = match crate::audio::recording() {
            Ok(recording) => std::sync::Arc::new(recording),
            Err(error) => {
                eprintln!("Could not check the microphone. {error}");
                return Vec::new();
            }
        };
        let (answer, answers) = std::sync::mpsc::channel();
        for service in services {
            if let Some(view) = service_view(_app, Some(service)) {
                let (answer, recording) = (answer.clone(), recording.clone());
                let _ = view.with_webview(move |platform| {
                    let busy = unsafe { in_call(&platform.controller(), &recording) };
                    if !busy.unwrap_or(true) {
                        let _ = answer.send(service);
                    }
                });
            }
        }
        // The last sender goes with the last page that answers.
        drop(answer);
        tauri::async_runtime::spawn_blocking(move || {
            let mut silent = Vec::new();
            while let Ok(service) = answers.recv_timeout(Duration::from_secs(5)) {
                silent.push(service);
            }
            silent
        })
        .await
        .unwrap_or_default()
    }
    #[cfg(target_os = "macos")]
    {
        let (answer, answers) = std::sync::mpsc::channel();
        for service in services {
            if let Some(view) = service_view(_app, Some(service)) {
                let answer = answer.clone();
                crate::links::macos::with_native(&view, move |view, _| {
                    if macos::in_call(view) == Some(false) {
                        let _ = answer.send(service);
                    }
                });
            }
        }
        // The last sender goes with the last page that answers.
        drop(answer);
        tauri::async_runtime::spawn_blocking(move || {
            let mut silent = Vec::new();
            while let Ok(service) = answers.recv_timeout(Duration::from_secs(5)) {
                silent.push(service);
            }
            silent
        })
        .await
        .unwrap_or_default()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    Vec::new()
}

/// Whether a page is playing sound, or one of its processes is recording.
#[cfg(windows)]
unsafe fn in_call(
    controller: &Controller,
    recording: &HashSet<u32>,
) -> windows::core::Result<bool> {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2Environment8, ICoreWebView2_2, ICoreWebView2_8,
    };
    use windows::core::{Interface, BOOL};

    let core = controller.CoreWebView2()?;
    let mut playing = BOOL::default();
    core.cast::<ICoreWebView2_8>()?
        .IsDocumentPlayingAudio(&mut playing)?;
    if playing.as_bool() {
        return Ok(true);
    }
    // Each account has its own profile folder, so these are its processes only.
    let processes = core
        .cast::<ICoreWebView2_2>()?
        .Environment()?
        .cast::<ICoreWebView2Environment8>()?
        .GetProcessInfos()?;
    let mut count = 0;
    processes.Count(&mut count)?;
    for index in 0..count {
        let mut id = 0;
        processes.GetValueAtIndex(index)?.ProcessId(&mut id)?;
        if recording.contains(&(id as u32)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Puts an unused service to sleep, unless it was opened just now. WebView2
/// refuses a page that is on screen.
pub async fn suspend(app: &AppHandle, service: ServiceAccount) {
    let views = app.state::<ServiceViews>();
    let session = views.session.lock().await;
    if session.activation.active == Some(service) {
        return;
    }
    #[cfg(target_os = "macos")]
    if let Some(view) = service_view(app, Some(service)) {
        crate::links::macos::with_native(&view, move |view, _| macos::suspend(view, service));
    }
    #[cfg(windows)]
    if let Some(view) = service_view(app, Some(service)) {
        let _ = view.with_webview(move |platform| unsafe {
            if let Err(error) = try_suspend(&platform.controller(), service) {
                eprintln!("Could not put {service} to sleep. {error}");
            }
        });
    }
}

#[cfg(windows)]
type Controller = webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller;

#[cfg(windows)]
unsafe fn try_suspend(controller: &Controller, _service: ServiceAccount) -> windows::core::Result<()> {
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::ICoreWebView2_3, TrySuspendCompletedHandler,
    };
    use windows::core::Interface;

    if suspended(controller) {
        return Ok(());
    }
    controller
        .CoreWebView2()?
        .cast::<ICoreWebView2_3>()?
        .TrySuspend(&TrySuspendCompletedHandler::create(Box::new(
            move |_result, _asleep| {
                link_trace!("{_service:?} sleep {_result:?} asleep={_asleep}");
                Ok(())
            },
        )))
}

/// Whether a page is asleep. Call it on the main thread.
#[cfg(windows)]
pub fn suspended(controller: &Controller) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
    use windows::core::{Interface, BOOL};

    let mut asleep = BOOL::default();
    unsafe {
        controller
            .CoreWebView2()
            .and_then(|core| core.cast::<ICoreWebView2_3>())
            .and_then(|core| core.IsSuspended(&mut asleep))
            .is_ok()
            && asleep.as_bool()
    }
}

/// The same on a Mac, by the view that shows the page.
#[cfg(target_os = "macos")]
pub fn suspended(view: &Webview) -> bool {
    page_account(view.label()).is_some_and(macos::asleep)
}

/// The account a service page or one of its popups belongs to.
#[cfg(target_os = "macos")]
pub(crate) fn page_account(label: &str) -> Option<ServiceAccount> {
    let account = label.strip_prefix("svc-")?;
    account
        .split_once("-popup-")
        .map_or(account, |(account, _)| account)
        .parse()
        .ok()
}

/// Resumes a page that is about to be used, and tells it whether oriole is the
/// active window, which it may have missed. Does nothing to one that is awake.
fn wake(_view: &Webview) {
    #[cfg(target_os = "macos")]
    if let Some(service) = page_account(_view.label()) {
        let page = _view.clone();
        crate::links::macos::with_native(_view, move |view, _| {
            macos::resume(view, service);
            crate::focus::sync(&page, crate::focus::window_active(page.app_handle()));
        });
    }
    #[cfg(windows)]
    {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
        use windows::core::Interface;

        let page = _view.clone();
        let _ = _view.with_webview(move |platform| unsafe {
            let controller = platform.controller();
            if suspended(&controller) {
                let resumed = controller
                    .CoreWebView2()
                    .and_then(|core| core.cast::<ICoreWebView2_3>())
                    .and_then(|core| core.Resume());
                if let Err(error) = resumed {
                    eprintln!("Could not wake a service. {error}");
                }
            }
            crate::focus::sync(&page, crate::focus::window_active(page.app_handle()));
        });
    }
}

/// Closes a removed account's page and popups, and forgets that it was open.
pub async fn forget(app: &AppHandle, service_id: ServiceAccount) {
    let views = app.state::<ServiceViews>();
    // A page that is still being made exists by the time this lock is free, and
    // ensure_loaded makes no new one for a service that isn't in the sidebar.
    let _opening = views.opening.lock().await;
    views.session.lock().await.activation.forget(service_id);
    let label = service_id.label();
    let (done, closed) = std::sync::mpsc::channel();
    let handle = app.clone();
    let queued = app.run_on_main_thread(move || {
        // WebView2 objects must be let go before the view that owns them.
        crate::notifications::detach(service_id);
        crate::find::detach(&handle, service_id);
        #[cfg(target_os = "macos")]
        macos::forget(service_id);
        for (popup, window) in handle.webview_windows() {
            if popup_of(&popup, &label) {
                let _ = window.destroy();
            }
        }
        if let Some(view) = handle.get_webview(&label) {
            let _ = view.close();
        }
        let _ = done.send(());
    });
    if queued.is_ok() {
        let _ = tauri::async_runtime::spawn_blocking(move || {
            closed.recv_timeout(Duration::from_secs(5))
        })
        .await;
    }
    crate::unread::forget(app, service_id);
    crate::history::forget(app, service_id);
}

/// Whether `label` is a popup that belongs to the service view `owner`.
fn popup_of(label: &str, owner: &str) -> bool {
    label
        .strip_prefix(owner)
        .is_some_and(|rest| rest.starts_with("-popup-"))
}

async fn load_service(
    shell: &Webview,
    views: &ServiceViews,
    service_id: ServiceAccount,
) -> Result<Webview, String> {
    let _opening = views.opening.lock().await;
    views.session.lock().await.creating = Some(service_id);
    let loaded = ensure_loaded(shell, service_id);
    views.session.lock().await.creating = None;
    loaded
}

fn service_view(app: &AppHandle, service: Option<ServiceAccount>) -> Option<Webview> {
    service.and_then(|service| app.get_webview(&service.label()))
}

fn focus_if_foreground(view: &Webview) -> tauri::Result<()> {
    let view = view.clone();
    let window = view.window();
    // Check on the UI thread when the focus operation runs. The user may have
    // closed to the tray while the service was still opening.
    window.clone().run_on_main_thread(move || {
        if window.is_visible().unwrap_or(false)
            && !window.is_minimized().unwrap_or(true)
            && window.is_focused().unwrap_or(false)
        {
            let _ = view.set_focus();
        }
    })
}

fn ensure_loaded(shell: &Webview, service_id: ServiceAccount) -> Result<Webview, String> {
    let app = shell.app_handle();
    let (service, label) = (service_id.service, service_id.label());
    if let Some(existing) = app.get_webview(&label) {
        return Ok(existing);
    }
    crate::addons::require(app, service_id)?;
    let name = crate::addons::name(app, service_id);

    let local_data = app
        .path()
        .app_local_data_dir()
        .map_err(|error| format!("Could not locate local app data. {error}"))?;
    crate::reset::ready_to_open(app, &local_data, service_id)?;
    let data_directory = local_data.join(service_id.profile_path());
    std::fs::create_dir_all(&data_directory)
        .map_err(|error| format!("Could not create the {name} profile. {error}"))?;

    let url = crate::addons::start_url(app, service_id)
        .parse()
        .map_err(|error| format!("Could not parse the {name} URL. {error}"))?;
    #[cfg(any(windows, target_os = "macos"))]
    let popup_requests = crate::links::engine::PopupRequests::default();
    #[cfg(target_os = "macos")]
    let store = crate::profile::macos::data_store(&data_directory)
        .map_err(|error| format!("Could not create the {name} profile. {error}"))?;
    let builder = WebviewBuilder::new(&label, WebviewUrl::External(url))
        .data_directory(data_directory.clone())
        .focused(false)
        .devtools(cfg!(debug_assertions))
        .initialization_script(crate::focus::SCRIPT)
        .on_page_load(move |view, load| {
            if load.event() == PageLoadEvent::Finished {
                let active = crate::focus::window_active(view.app_handle());
                crate::focus::sync(&view, active);
                crate::find::page_loaded(view.app_handle(), service_id);
            }
            if service.uses_profile_popups()
                && service != Service::Slack
                && ((service == Service::Teams
                    && !crate::unread::is_teams_chat_page(load.url()))
                    || (service.has_contextual_signals()
                        && load.event() == PageLoadEvent::Started))
            {
                crate::unread::clear(&view, service_id);
            }
        })
        .on_download(crate::downloads::handler(app.clone(), service_id))
        .on_new_window(service_popup_handler(
            app.clone(),
            service_id,
            data_directory,
            label.clone(),
            #[cfg(any(windows, target_os = "macos"))]
            popup_requests.clone(),
        ));

    let builder = if service.uses_profile_popups() {
        let builder =
            builder.on_navigation(traced_navigation(label, work_navigation));
        builder.on_document_title_changed(crate::unread::title_handler(service_id))
    } else if service.supports_preferences() {
        builder.on_document_title_changed(crate::unread::title_handler(service_id))
    } else {
        // Classroom and its identity providers run in the same profile, using
        // ordinary HTTPS navigation and the default WebView2 user agent.
        builder
            .on_document_title_changed(crate::unread::title_handler(service_id))
            .on_navigation(traced_navigation(
                label,
                classroom_navigation,
            ))
    };

    // WebKit keeps sign-ins in stores of its own, not in the profile folder.
    // Popups take over the store of the page that opened them.
    #[cfg(target_os = "macos")]
    let builder = builder
        .profile_identifier(store)
        .user_agent(crate::profile::macos::user_agent())
        // A hidden service still has to hear of new messages.
        .background_throttling(tauri::utils::config::BackgroundThrottlingPolicy::Disabled);
    #[cfg(target_os = "macos")]
    let builder = if service.supports_preferences() {
        builder.initialization_script_for_all_frames(crate::notifications::macos::page_script(
            app, service_id,
        ))
    } else {
        builder
    };

    // Child builders start visible. Keep the new child outside the client area until it is hidden.
    let webview = shell
        .window()
        .add_child(
            builder,
            LogicalPosition::new(-1.0, -1.0),
            LogicalSize::new(1.0, 1.0),
        )
        .map_err(|error| format!("Could not open {name}. {error}"))?;
    if let Err(error) = webview.hide() {
        let _ = webview.close();
        return Err(format!("Could not prepare {name}. {error}"));
    }
    if service.supports_preferences() {
        crate::notifications::attach(&webview, service_id);
    }
    restrict_remote(&webview, service.uses_profile_popups(), false);
    #[cfg(any(windows, target_os = "macos"))]
    crate::find::attach(&webview, service_id);
    #[cfg(any(windows, target_os = "macos"))]
    crate::links::engine::attach(&webview, service, popup_requests, None);
    #[cfg(any(windows, target_os = "macos"))]
    if service.has_contextual_signals() {
        crate::unread::clear_on_source_change(&webview, service_id);
    }
    Ok(webview)
}

fn classroom_navigation(url: &Url) -> bool {
    url.scheme() == "https"
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
}

fn work_navigation(url: &Url) -> bool {
    url.as_str() == "about:blank"
        || (classroom_navigation(url)
            && !url
                .host_str()
                .is_some_and(|host| host == "localhost" || host.ends_with(".localhost")))
}

/// Popups may also open the service's own blob: files, such as a document
/// WhatsApp decrypted in the page. Main views keep their stricter rules.
fn popup_navigation_allows(service: Service, url: &Url) -> bool {
    work_navigation(url) || crate::links::service_blob(service, url)
}

/// Wraps a navigation rule so each decision appears in the link trace.
fn traced_navigation(
    label: String,
    allow: impl Fn(&Url) -> bool + Send + 'static,
) -> impl Fn(&Url) -> bool + Send + 'static {
    move |url| {
        let allowed = allow(url);
        link_trace!(
            "{label} navigate {} -> {}",
            crate::trace::shown(url.as_str()),
            if allowed { "allow" } else { "block" }
        );
        allowed
    }
}

/// Runs an action on the main thread after the current WebView2 callback has
/// returned. Closing a window from inside its own event handler is unsafe.
pub(crate) fn after_callback(app: &AppHandle, action: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || action(&handle));
    });
}

/// How long a hidden popup may wait for a document or a download. WhatsApp
/// fetches and decrypts a file before it gives the window a URL, which can
/// take well over ten seconds for a large file.
const POPUP_TIMEOUT: Duration = Duration::from_secs(60);

/// How a new service popup starts.
enum PopupStart {
    /// Shown at once.
    Visible,
    /// Hidden until its first destination is known (see links::windows).
    #[cfg(any(windows, target_os = "macos"))]
    Pending(crate::links::PendingPopup),
    /// A window opened to a file. Hidden until it shows a document, and
    /// closed by the download handler if it turns into a download instead.
    #[cfg(any(windows, target_os = "macos"))]
    File,
}

fn service_popup_handler(
    app: AppHandle,
    account: ServiceAccount,
    profile: PathBuf,
    source_label: String,
    #[cfg(any(windows, target_os = "macos"))] requests: crate::links::engine::PopupRequests,
) -> impl Fn(Url, NewWindowFeatures) -> NewWindowResponse<tauri::Wry> + Send + 'static {
    let service = account.service;
    move |url, features| {
        let source_view = app.get_webview(&source_label);
        #[cfg(any(windows, target_os = "macos"))]
        let request = requests.take(&url);
        #[cfg(any(windows, target_os = "macos"))]
        let source = request
            .as_ref()
            .and_then(|data| data.source.clone())
            .or_else(|| source_view.as_ref().and_then(|view| view.url().ok()));
        #[cfg(any(windows, target_os = "macos"))]
        let user = request.as_ref().is_some_and(|data| data.user);
        #[cfg(not(any(windows, target_os = "macos")))]
        let (source, user): (Option<Url>, bool) = (None, false);
        let source_text = crate::trace::shown_opt(source.as_ref());
        let decide = |decision: &str, branch: &str| {
            link_trace!(
                "{source_label} new-window url={} source={source_text} user={user} -> {decision} ({branch})",
                crate::trace::shown(url.as_str())
            );
        };
        #[cfg(any(windows, target_os = "macos"))]
        let (start, user_popup) = {
            use crate::links::{authentication_page, can_open_outside, BrowserLink, PendingPopup};

            let raw = request
                .as_ref()
                .map_or(url.as_str(), |data| data.raw.as_str());
            if let Some(link) = BrowserLink::from_activation(service, source.as_ref(), raw, user) {
                decide("browser launch", "BrowserLink");
                crate::links::engine::launch(&app, service, link);
                return NewWindowResponse::Deny;
            }

            // Attachment links and the service's own blob: files open a window
            // first. Every service gets one for a deliberate click.
            if user
                && source
                    .as_ref()
                    .is_some_and(|source| crate::links::file_destination(service, source, &url))
            {
                return create_popup(
                    &app,
                    account,
                    &profile,
                    features,
                    PopupStart::File,
                    &decide,
                    "file window",
                );
            }

            if url.as_str() == "about:blank" {
                let Some(source) = source.filter(|source| {
                    (user && can_open_outside(service, source))
                        || (service.uses_profile_popups() && authentication_page(service, source))
                }) else {
                    decide("Deny", "about:blank without trusted source");
                    return NewWindowResponse::Deny;
                };
                (
                    PopupStart::Pending(PendingPopup {
                        source,
                        initiated_by_user: user,
                    }),
                    user,
                )
            } else {
                if source
                    .as_ref()
                    .is_some_and(|source| can_open_outside(service, source))
                    && !crate::links::internal_destination(service, &url)
                {
                    decide("Deny", "not internal and not a browser link");
                    return NewWindowResponse::Deny;
                }
                (PopupStart::Visible, user)
            }
        };
        #[cfg(not(any(windows, target_os = "macos")))]
        let (start, user_popup) = (PopupStart::Visible, false);

        let deferred = !matches!(start, PopupStart::Visible);
        if !service.uses_profile_popups() && !deferred {
            let within_service = user_popup && crate::links::service_document(service, &url);
            if classroom_navigation(&url) && (within_service || service == Service::Classroom) {
                decide(
                    "Deny + navigate opener",
                    "non-profile service, same-service page",
                );
                if let Some(view) = source_view {
                    let _ = view.navigate(url);
                }
            } else {
                decide("Deny", "non-profile service");
            }
            return NewWindowResponse::Deny;
        }
        if !work_navigation(&url) {
            decide("Deny", "work_navigation rejected");
            return NewWindowResponse::Deny;
        }
        let branch = if deferred {
            "hidden pending popup"
        } else {
            "profile popup"
        };
        create_popup(&app, account, &profile, features, start, &decide, branch)
    }
}

fn create_popup(
    app: &AppHandle,
    account: ServiceAccount,
    profile: &Path,
    features: NewWindowFeatures,
    start: PopupStart,
    decide: &dyn Fn(&str, &str),
    branch: &str,
) -> NewWindowResponse<tauri::Wry> {
    match open_service_popup(app, account, profile, features, start) {
        Ok(Some(window)) => {
            decide(&format!("Create {}", window.label()), branch);
            NewWindowResponse::Create { window }
        }
        Ok(None) => {
            decide("Deny", "shell hidden or minimized");
            NewWindowResponse::Deny
        }
        Err(_) => {
            decide("Deny", "popup build failed");
            eprintln!("Could not open the {account} web popup.");
            NewWindowResponse::Deny
        }
    }
}

fn open_service_popup(
    app: &AppHandle,
    account: ServiceAccount,
    profile: &Path,
    features: NewWindowFeatures,
    start: PopupStart,
) -> tauri::Result<Option<tauri::WebviewWindow>> {
    // The shell already contains child webviews when a service requests a popup.
    // Tauri's single-webview window lookup therefore cannot resolve its owner.
    let Some(owner) = app.get_window("shell") else {
        return Ok(None);
    };
    // A page in the background must not open a window over the lock screen.
    if !owner.is_visible()? || owner.is_minimized()? || crate::lock::is_locked(app) {
        return Ok(None);
    }

    let service = account.service;
    let sequence = NEXT_POPUP.fetch_add(1, Ordering::Relaxed);
    let label = popup_label(account, sequence);
    #[cfg(any(windows, target_os = "macos"))]
    let requests = crate::links::engine::PopupRequests::default();
    let visible = matches!(start, PopupStart::Visible);
    let builder = tauri::WebviewWindowBuilder::new(
        app,
        &label,
        WebviewUrl::External(Url::parse("about:blank").expect("valid empty popup URL")),
    )
    .title(crate::addons::name(app, account))
    .inner_size(850.0, 680.0)
    .visible(visible)
    .focused(visible);
    #[cfg(windows)]
    let builder = builder.owner_raw(owner.hwnd()?);
    // A window of its own, as a Mac app would open. A child window would follow
    // the main one around the screen.
    #[cfg(target_os = "macos")]
    let builder = builder.center().user_agent(crate::profile::macos::user_agent());
    #[cfg(not(any(windows, target_os = "macos")))]
    let builder = if let Some(owner) = app.get_webview_window("shell") {
        builder.parent(&owner)?
    } else {
        builder
    };
    // On Windows this carries the opener's WebView2 environment into the popup.
    let window = builder
        .window_features(features)
        .data_directory(profile.to_path_buf())
        .devtools(cfg!(debug_assertions))
        .on_navigation(traced_navigation(label.clone(), move |url: &Url| {
            popup_navigation_allows(service, url)
        }))
        .on_page_load(|window, load| {
            let finished = load.event() == PageLoadEvent::Finished;
            link_trace!(
                "{} page {} {}",
                window.label(),
                if finished { "finished" } else { "started" },
                crate::trace::shown(load.url().as_str())
            );
            // A hidden popup is shown once it displays a document. One that
            // turned into a download stays blank, and the download handler
            // closes it when the file is saved.
            if finished && load.url().as_str() != "about:blank" {
                let label = window.label().to_owned();
                after_callback(window.app_handle(), move |app| {
                    let Some(window) = app.get_webview_window(&label) else {
                        return;
                    };
                    if !window.is_visible().unwrap_or(true)
                        && !crate::downloads::popup_busy(app, &label)
                    {
                        link_trace!("{label} shows a document -> show popup");
                        show_popup(app, &window);
                    }
                });
            }
        })
        .on_download(crate::downloads::handler(app.clone(), account))
        .on_new_window(service_popup_handler(
            app.clone(),
            account,
            profile.to_path_buf(),
            label.clone(),
            #[cfg(any(windows, target_os = "macos"))]
            requests.clone(),
        ))
        .build()?;

    restrict_remote(window.as_ref(), true, true);
    #[cfg(any(windows, target_os = "macos"))]
    crate::links::engine::attach(
        window.as_ref(),
        service,
        requests,
        match start {
            PopupStart::Pending(intent) => Some(intent),
            _ => None,
        },
    );
    if !visible {
        close_when_unused(app, label);
    } else if crate::lock::is_locked(app) {
        // oriole locked while this window was being made.
        let _ = window.hide();
        show_popup(app, &window);
    }
    Ok(Some(window))
}

/// Closes a hidden popup that neither showed a document nor started a
/// download in time. A popup that is still saving a file is left alone.
fn close_when_unused(app: &AppHandle, label: String) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(POPUP_TIMEOUT);
        after_callback(&app, move |app| {
            let Some(window) = app.get_webview_window(&label) else {
                return;
            };
            let held = app.state::<ServiceViews>().held_popups().contains(&label);
            if !window.is_visible().unwrap_or(false)
                && !held
                && !crate::downloads::popup_busy(app, &label)
            {
                link_trace!("{label} hidden popup unused after {POPUP_TIMEOUT:?} -> close");
                let _ = window.close();
            }
        });
    });
}

fn restrict_remote(_webview: &Webview, _block_external_schemes: bool, _popup: bool) {
    // The rest of what follows is in links::macos.
    #[cfg(target_os = "macos")]
    {
        crate::links::macos::close_ipc(_webview);
        if crate::dnd::mutes_services(_webview.app_handle()) {
            crate::links::macos::with_native(_webview, |view, _| macos::set_muted(view, true));
        }
    }
    #[cfg(windows)]
    {
        use webview2_com::{
            LaunchingExternalUriSchemeEventHandler,
            Microsoft::Web::WebView2::Win32::ICoreWebView2_18, WindowCloseRequestedEventHandler,
        };
        use windows::core::Interface;

        let app = _webview.app_handle().clone();
        let label = _webview.label().to_owned();
        let _ = _webview.with_webview(move |platform| unsafe {
            let Ok(view) = platform.controller().CoreWebView2() else {
                return;
            };
            if let Ok(settings) = view.Settings() {
                let _ = settings.SetIsWebMessageEnabled(false);
            }
            if crate::dnd::mutes_services(&app) {
                set_muted(&view, true);
            }
            if _block_external_schemes {
                if let Ok(core) = view.cast::<ICoreWebView2_18>() {
                    let _ = core.add_LaunchingExternalUriScheme(
                        &LaunchingExternalUriSchemeEventHandler::create(Box::new(|_, args| {
                            if let Some(args) = args {
                                args.SetCancel(true)?;
                            }
                            Ok(())
                        })),
                        &mut 0,
                    );
                }
            }
            if _popup {
                let _ = view.add_WindowCloseRequested(
                    &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                        // A window opened only to fetch a file asks to close as
                        // soon as its download starts. Closing it then destroys
                        // the WebView2 that reports the download's completion,
                        // so the download handler closes it once the file is saved.
                        if crate::downloads::popup_busy(&app, &label) {
                            link_trace!("{label} close requested while saving -> keep");
                            return Ok(());
                        }
                        link_trace!("{label} close requested -> close");
                        if let Some(window) = app.get_webview_window(&label) {
                            let _ = window.close();
                        }
                        Ok(())
                    })),
                    &mut 0,
                );
            }
        });
    }
}

fn show_unfocused(webview: &Webview, bounds: Option<Rect>) -> tauri::Result<()> {
    if let Some(bounds) = bounds {
        webview.set_bounds(bounds)?;
    }
    wake(webview);
    webview.show()
}

fn show_view(webview: &Webview, previous: Option<&Webview>, bounds: Rect) -> tauri::Result<()> {
    webview.set_bounds(bounds)?;
    wake(webview);
    if let Some(previous) = previous {
        previous.hide()?;
    }
    if let Err(error) = webview.show().and_then(|()| focus_if_foreground(webview)) {
        let _ = webview.hide();
        return Err(error);
    }
    Ok(())
}

#[tauri::command]
pub async fn set_content_bounds(
    app: AppHandle,
    views: State<'_, ServiceViews>,
    bounds: ContentBounds,
) -> Result<(), String> {
    let mut session = views.session.lock().await;
    let bounds = session.update_bounds(bounds)?;
    if let Some(webview) = service_view(&app, session.activation.active)
        .filter(|_| session.activation.overlay.is_none())
    {
        webview
            .set_bounds(bounds)
            .map_err(|error| format!("Could not position the active service. {error}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn pages_and_their_popups_lead_to_their_account() {
        let gmail = Service::Gmail.first();
        assert_eq!(page_account(&gmail.label()), Some(gmail));
        assert_eq!(page_account(&popup_label(gmail, 3)), Some(gmail));
        let second: ServiceAccount = "gmail-2".parse().unwrap();
        assert_eq!(page_account("svc-gmail-2-popup-12"), Some(second));
        assert_eq!(page_account("shell"), None);
        assert_eq!(page_account("svc-nothing"), None);
    }

    #[test]
    fn classroom_allows_https_identity_redirects_without_external_protocols() {
        for address in [
            "https://classroom.google.com/",
            "https://accounts.google.com/v3/signin/identifier",
            "https://identity.example.test/saml/sign-in",
        ] {
            assert!(classroom_navigation(&Url::parse(address).unwrap()));
        }
        for address in [
            "http://identity.example.test/sign-in",
            "https://user:password@example.test/",
            "mailto:someone@example.test",
            "microsoft-edge:https://example.test/",
            "file:///C:/index.html",
        ] {
            assert!(!classroom_navigation(&Url::parse(address).unwrap()));
        }
    }

    #[test]
    fn profile_popup_navigation_keeps_web_sign_in_and_blocks_external_app_launches() {
        for address in [
            "https://app.slack.com/client",
            "https://slack.com/signin",
            "https://teams.microsoft.com/",
            "https://teams.cloud.microsoft/v2/",
            "https://login.microsoftonline.com/organizations/oauth2/v2.0/authorize",
            "https://www.messenger.com/",
            "https://www.messenger.com/login/password/",
            "https://www.facebook.com/messages/",
            "https://www.facebook.com/login/",
            "https://www.facebook.com/checkpoint/",
            "https://mail.google.com/",
            "https://accounts.google.com/AccountChooser",
            "https://identity.example.test/saml/sign-in",
            "about:blank",
        ] {
            assert!(work_navigation(&Url::parse(address).unwrap()), "{address}");
        }
        for address in [
            "slack://open",
            "msteams://teams.microsoft.com/",
            "ms-teams:launch",
            "microsoft-edge:https://teams.microsoft.com/",
            "mailto:user@example.test",
            "https://tauri.localhost/",
            "http://example.test/",
        ] {
            assert!(!work_navigation(&Url::parse(address).unwrap()), "{address}");
        }
    }

    #[test]
    fn a_popup_belongs_to_the_service_in_its_label() {
        assert!(popup_of("svc-messenger-popup-3", "svc-messenger"));
        assert!(!popup_of("svc-messenger", "svc-messenger"));
        assert!(!popup_of("svc-gmail-popup-3", "svc-messenger"));
        assert!(!popup_of("shell", "svc-messenger"));
        assert!(is_popup("svc-gmail-popup-12"));
        assert!(!is_popup("svc-gmail") && !is_popup("shell"));

        // Two accounts of one service never take each other's popups.
        let first = Service::Gmail.first();
        let second = ServiceAccount::new(Service::Gmail, 2).unwrap();
        assert_eq!(popup_label(second, 3), "svc-gmail-2-popup-3");
        assert!(popup_of(&popup_label(second, 3), &second.label()));
        assert!(!popup_of(&popup_label(second, 3), &first.label()));
        assert!(popup_of(&popup_label(first, 2), &first.label()));
        assert!(!popup_of(&popup_label(first, 2), &second.label()));
        assert!(is_popup(&popup_label(second, 3)) && !is_popup(&second.label()));
    }

    #[test]
    fn popups_may_open_their_services_blob_files_and_nothing_riskier() {
        let allows =
            |service, raw: &str| popup_navigation_allows(service, &Url::parse(raw).unwrap());
        assert!(allows(
            Service::WhatsApp,
            "blob:https://web.whatsapp.com/1b2c3d4e-0000-4000-8000-000000000000"
        ));
        assert!(allows(
            Service::Discord,
            "https://cdn.discordapp.com/attachments/1/2/a.pdf"
        ));
        assert!(allows(Service::WhatsApp, "about:blank"));
        for (service, raw) in [
            (Service::Discord, "blob:https://web.whatsapp.com/1b2c3d4e"),
            (Service::WhatsApp, "blob:https://example.com/1b2c3d4e"),
            (Service::WhatsApp, "blob:null/1b2c3d4e"),
            (Service::WhatsApp, "http://localhost:1420/"),
            (Service::WhatsApp, "https://tauri.localhost/"),
            (Service::WhatsApp, "https://user:pass@web.whatsapp.com/"),
            (Service::WhatsApp, "whatsapp://send?phone=1"),
            (Service::WhatsApp, "file:///C:/Users/"),
            (Service::WhatsApp, "data:text/html,hi"),
        ] {
            assert!(!allows(service, raw), "{service:?} {raw}");
        }
    }
}
