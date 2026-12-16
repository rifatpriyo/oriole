#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account_menu;
mod activation;
mod addons;
mod appearance;
#[cfg(windows)]
mod audio;
mod brand;
mod chrome;
mod clock;
mod desktop;
mod dnd;
mod downloads;
mod find;
mod focus;
mod history;
mod links;
mod lock;
#[cfg(target_os = "macos")]
mod menu_bar;
mod migrate;
mod notifications;
mod outside;
mod profile;
mod reset;
mod services;
mod settings;
mod sleep;
mod startup;
mod taskbar;
mod trace;
mod unread;
mod update_schedule;
mod updates;
mod webviews;

use tauri::Manager;

fn main() {
    let minimized = startup::minimized_launch(std::env::args_os());
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            startup::second_launch(app, args);
        }))
        // The plugin's default click script runs in every webview, service views
        // included. It cancels each target="_blank" link and asks for an IPC
        // call those views cannot make, so attachment links did nothing.
        // Link routing lives in links.rs and webviews.rs instead.
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .args([startup::MINIMIZED_FLAG])
                .build(),
        )
        .manage(desktop::Desktop::default())
        .manage(startup::LaunchState::new(minimized))
        .manage(webviews::ServiceViews::default())
        .manage(unread::UnreadCounts::default())
        .manage(taskbar::Taskbar::default())
        .manage(downloads::Downloads::default())
        .manage(appearance::Appearance::default())
        .manage(updates::Updates::default())
        .manage(addons::Addons::default())
        .manage(reset::Reset::default())
        .manage(lock::Lock::default())
        .manage(dnd::Dnd::default())
        .manage(sleep::Sleep::default())
        .manage(find::Find::default())
        .manage(history::History::default())
        .setup(move |app| {
            // Data from before the rename moves before anything creates Oriole's folders, so
            // the shell window is built here rather than from the config.
            if !migrate::run(app) {
                std::process::exit(0);
            }
            // Old sign-ins go before any webview exists to lock or use them.
            let reset = reset::run(app.handle());
            if reset {
                app.state::<startup::LaunchState>().show();
            }
            addons::setup(app.handle());
            lock::setup(app.handle());
            dnd::setup(app.handle());
            updates::setup(app.handle())?;
            let shell = app
                .config()
                .app
                .windows
                .iter()
                .find(|window| window.label == "shell")
                .cloned()
                .ok_or("The shell window is missing from tauri.conf.json.")?;
            let shell = tauri::WebviewWindowBuilder::from_config(app.handle(), &shell)?;
            #[cfg(target_os = "macos")]
            let shell = shell.initialization_script(chrome::platform_script());
            shell.build()?;
            // Colour the caption before the window is first shown.
            let theme = appearance::load(app.handle());
            appearance::apply(app.handle(), theme);
            notifications::setup(app);
            downloads::setup(app.handle());
            focus::watch(app.handle());
            taskbar::watch(app.handle());
            lock::watch(app.handle());
            sleep::setup(app.handle());
            #[cfg(debug_assertions)]
            history::fill_for_testing(app.handle());
            let tray_available = desktop::setup(app);
            #[cfg(target_os = "macos")]
            menu_bar::setup(app.handle())?;
            startup::ready(app.handle(), tray_available);
            if minimized && tray_available && !reset {
                desktop::preload_startup_chats(app.handle());
            }
            Ok(())
        })
        .on_window_event(desktop::window_event)
        .invoke_handler(tauri::generate_handler![
            webviews::shell_state,
            webviews::is_service_loaded,
            webviews::activate_service,
            webviews::set_settings_open,
            webviews::set_downloads_open,
            webviews::set_history_open,
            webviews::set_content_bounds,
            webviews::reveal_after_unlock,
            webviews::focus_service,
            webviews::set_palette_open,
            webviews::set_support_open,
            find::find_start,
            find::find_next,
            find::find_previous,
            find::find_stop,
            history::notification_history,
            history::mark_history_seen,
            history::open_from_history,
            history::dismiss_history_entry,
            history::clear_notification_history,
            lock::lock_state,
            lock::set_pin,
            lock::unlock,
            lock::lock_now,
            lock::verify_current_pin,
            lock::reset_pin_and_sign_out,
            lock::lock_settings,
            lock::set_auto_lock,
            dnd::dnd_state,
            dnd::set_dnd,
            dnd::dnd_off,
            dnd::dnd_extend,
            dnd::set_dnd_dial_open,
            clock::clock_labels,
            dnd::set_dnd_mute_services,
            dnd::show_dnd_menu,
            sleep::sleep_settings,
            sleep::set_sleep_after,
            sleep::set_service_sleep,
            addons::add_service,
            addons::remove_service,
            addons::add_account,
            addons::remove_account,
            addons::rename_account,
            addons::set_account_outlook,
            account_menu::show_service_menu,
            chrome::set_rail_tooltip,
            unread::sync_unread,
            notifications::desktop_alerts,
            notifications::set_desktop_alert,
            notifications::desktop_alerts_blocked,
            notifications::open_alert_settings,
            notifications::alert_previews,
            notifications::set_alert_previews,
            desktop::tray_settings,
            desktop::set_close_to_tray,
            desktop::set_preload_chat,
            desktop::set_taskbar_dot,
            desktop::quit_app,
            startup::startup_registration,
            startup::set_startup_registration,
            startup::open_startup_settings,
            focus::is_window_active,
            downloads::list_downloads,
            downloads::open_download,
            downloads::reveal_download,
            downloads::remove_download,
            downloads::clear_finished_downloads,
            appearance::appearance_settings,
            appearance::set_theme,
            appearance::set_rail_position,
            updates::check_for_update,
            updates::install_update,
            updates::update_state,
            updates::set_auto_update_check,
            updates::open_update_popup,
            updates::update_popup_shown,
            updates::update_popup_closed,
            updates::unskip_update,
            outside::open_link,
            outside::report_details
        ])
        .build(tauri::generate_context!())
        .expect("failed to build oriole")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                desktop::exit(app);
            }
            // The Dock icon was clicked, or the app was opened again.
            #[cfg(target_os = "macos")]
            if matches!(event, tauri::RunEvent::Reopen { .. }) {
                desktop::restore(app);
            }
        });
}
