// The menu bar at the top of the screen, on macOS only.
//
// A chat page leaves ⌘ keys to these menus, so its Copy and Paste live here,
// and so do oriole's own shortcuts. Rust answers what it can. The shell does
// the rest, because it draws what opens.

use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;
use tauri::{
    menu::{AboutMetadata, Menu, MenuItem, MenuItemBuilder, PredefinedMenuItem, Submenu},
    AppHandle, Emitter, EventTarget, Manager,
};

use crate::{brand, desktop, lock, webviews};

const EVENT: &str = "menu-command";

/// What the shell opens.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Command {
    Settings,
    Search,
    Find,
    Next,
    Previous,
}

const COMMANDS: [(&str, Command); 5] = [
    ("menu-settings", Command::Settings),
    ("menu-search", Command::Search),
    ("menu-find", Command::Find),
    ("menu-find-next", Command::Next),
    ("menu-find-previous", Command::Previous),
];
const LOCK: &str = "menu-lock";
const QUIT: &str = "menu-quit";

struct MenuBar {
    /// They open something in the window, so not while it is locked.
    unlocked: Vec<MenuItem<tauri::Wry>>,
    /// Only while there is a search to step through. Until then a page keeps ⌘G.
    searching: Vec<MenuItem<tauri::Wry>>,
    lock: MenuItem<tauri::Wry>,
    has_search: AtomicBool,
}

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let name = brand::name(app);
    let item = |id: &str, text: &str, keys: Option<&str>| {
        let item = MenuItemBuilder::with_id(id, text).enabled(false);
        match keys {
            Some(keys) => item.accelerator(keys),
            None => item,
        }
        .build(app)
    };
    let line = || PredefinedMenuItem::separator(app);
    let settings = item("menu-settings", "Settings…", Some("Cmd+,"))?;
    let search = item("menu-search", "Search…", None)?;
    let find = item("menu-find", "Find…", Some("Cmd+F"))?;
    let next = item("menu-find-next", "Find Next", Some("Cmd+G"))?;
    let previous = item("menu-find-previous", "Find Previous", Some("Cmd+Shift+G"))?;
    let lock = item(LOCK, &format!("Lock {name}"), Some("Cmd+Shift+L"))?;
    let quit = MenuItemBuilder::with_id(QUIT, format!("Quit {name}"))
        .accelerator("Cmd+Q")
        .build(app)?;

    let about = AboutMetadata {
        name: Some(name.to_owned()),
        short_version: Some(app.package_info().version.to_string()),
        // Empty, or the panel repeats the version in brackets.
        version: Some(String::new()),
        copyright: app.config().bundle.copyright.clone(),
        ..Default::default()
    };
    let app_menu = Submenu::with_items(
        app,
        name,
        true,
        &[
            &PredefinedMenuItem::about(app, Some(&format!("About {name}")), Some(about))?,
            &line()?,
            &settings,
            &line()?,
            &PredefinedMenuItem::hide(app, Some(&format!("Hide {name}")))?,
            &PredefinedMenuItem::hide_others(app, Some("Hide Others"))?,
            &PredefinedMenuItem::show_all(app, Some("Show All"))?,
            &line()?,
            &quit,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("Undo"))?,
            &PredefinedMenuItem::redo(app, Some("Redo"))?,
            &line()?,
            &PredefinedMenuItem::cut(app, Some("Cut"))?,
            &PredefinedMenuItem::copy(app, Some("Copy"))?,
            &PredefinedMenuItem::paste(app, Some("Paste"))?,
            &PredefinedMenuItem::select_all(app, Some("Select All"))?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[&search, &line()?, &find, &next, &previous, &line()?, &lock],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("Minimise"))?,
            &PredefinedMenuItem::maximize(app, Some("Zoom"))?,
            &line()?,
            &PredefinedMenuItem::close_window(app, Some("Close Window"))?,
        ],
    )?;
    app.set_menu(Menu::with_items(app, &[&app_menu, &edit, &view, &window])?)?;
    // macOS adds its own window commands and the list of open windows to it.
    window.set_as_windows_menu_for_nsapp()?;

    app.manage(MenuBar {
        unlocked: vec![settings, search, find],
        searching: vec![next, previous],
        lock,
        has_search: AtomicBool::new(false),
    });
    app.on_menu_event(|app, event| chosen(app, event.id().as_ref()));
    refresh(app);
    Ok(())
}

fn chosen(app: &AppHandle, id: &str) {
    match id {
        QUIT => desktop::quit(app),
        LOCK if lock::can_lock(app) => lock::engage_soon(app),
        _ => {
            let Some((_, command)) = COMMANDS.iter().find(|(item, _)| *item == id) else {
                return;
            };
            if lock::is_locked(app) || !desktop::restore(app) {
                return;
            }
            // What opens takes the keyboard from the page. Stepping through
            // matches leaves it where it is.
            if matches!(command, Command::Settings | Command::Find) {
                webviews::focus_shell(app);
            }
            if let Err(error) = app.emit_to(EventTarget::webview("shell"), EVENT, command) {
                eprintln!("Could not carry out a menu choice. {error}");
            }
        }
    }
}

/// Follows whether oriole is locked, and whether it can be.
pub fn refresh(app: &AppHandle) {
    let Some(bar) = app.try_state::<MenuBar>() else {
        return;
    };
    let unlocked = !lock::is_locked(app);
    let searching = unlocked && bar.has_search.load(Ordering::Acquire);
    for (items, enabled) in [(&bar.unlocked, unlocked), (&bar.searching, searching)] {
        for item in items {
            let _ = item.set_enabled(enabled);
        }
    }
    let _ = bar.lock.set_enabled(lock::can_lock(app));
}

/// A search started or ended in the open page.
pub fn set_searching(app: &AppHandle, searching: bool) {
    let Some(bar) = app.try_state::<MenuBar>() else {
        return;
    };
    if bar.has_search.swap(searching, Ordering::AcqRel) != searching {
        refresh(app);
    }
}
