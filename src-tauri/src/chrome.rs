use serde::Deserialize;
use tauri::{menu::Menu, AppHandle, Manager, Window};

/// The side of its tile a tooltip or menu opens on, always toward the content.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Placement {
    Right,
    Left,
    Below,
    Above,
}

/// A tooltip and the edges of the tile it names, in logical pixels.
#[derive(Deserialize)]
pub struct Tooltip {
    text: String,
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    placement: Placement,
}

/// The edges of the tile a menu belongs to, in logical pixels.
#[derive(Deserialize)]
pub struct Anchor {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    placement: Placement,
}

impl Anchor {
    fn is_finite(&self) -> bool {
        [self.left, self.top, self.right, self.bottom]
            .into_iter()
            .all(f64::is_finite)
    }
}

/// Opens a native menu beside its tile. An HTML menu would be hidden behind the
/// service page. `build` makes the menu and says what each of its lines does,
/// and `act` runs the one that was chosen.
pub fn open_menu<T: 'static>(
    window: Window,
    anchor: Anchor,
    build: impl FnOnce(&AppHandle) -> tauri::Result<(Menu<tauri::Wry>, Vec<Option<T>>)> + Send + 'static,
    act: impl FnOnce(&AppHandle, T) + Send + 'static,
) -> Result<(), String> {
    crate::lock::require_unlocked(window.app_handle())?;
    if window.label() != "shell" || !anchor.is_finite() {
        return Err("Could not open the menu.".into());
    }
    let handle = window.app_handle().clone();
    // The menu runs its own message loop, which must not start inside the
    // WebView2 callback that delivered the command.
    crate::webviews::after_callback(&handle, move |app| {
        if crate::lock::is_locked(app) {
            return;
        }
        let chosen = match build(app) {
            Ok((menu, actions)) => choose(&window, &menu, &anchor)
                .and_then(|index| actions.into_iter().nth(index))
                .flatten(),
            Err(error) => {
                eprintln!("Could not open a menu. {error}");
                None
            }
        };
        // The keyboard goes back to the button it came from.
        crate::webviews::focus_shell(app);
        if let Some(action) = chosen {
            act(app, action);
        }
    });
    Ok(())
}

/// Opens a native menu beside its tile and waits for a choice. Returns the
/// position of the chosen item. Runs on the main thread, outside any WebView2
/// callback.
fn choose(_window: &Window, _menu: &Menu<tauri::Wry>, _anchor: &Anchor) -> Option<usize> {
    #[cfg(windows)]
    {
        windows::choose(_window, _menu, _anchor)
    }
    #[cfg(target_os = "macos")]
    {
        macos::choose(_window, _menu, _anchor)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

#[tauri::command]
pub fn set_rail_tooltip(window: Window, tooltip: Option<Tooltip>) {
    if window.label() != "shell" {
        return;
    }
    let locked = crate::lock::is_locked(window.app_handle());
    if let Some(tooltip) = tooltip.filter(|tip| {
        !locked
            && !tip.text.is_empty()
            && tip.text.len() <= 64
            && [tip.left, tip.top, tip.right, tip.bottom]
                .into_iter()
                .all(f64::is_finite)
    }) {
        #[cfg(windows)]
        windows::show_tooltip(&window, tooltip);
        #[cfg(target_os = "macos")]
        macos::show_tooltip(&window, tooltip);
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = tooltip;
    } else {
        dismiss_tooltip(&window);
    }
}

pub fn dismiss_tooltip(_window: &Window) {
    #[cfg(windows)]
    windows::dismiss_tooltip(_window);
    #[cfg(target_os = "macos")]
    macos::dismiss_tooltip();
}

/// Full screen takes the window buttons away, so the title bar gives their
/// room back. The shell reads the mark in its CSS.
#[cfg(target_os = "macos")]
pub fn follow_fullscreen(window: &Window) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static FULLSCREEN: AtomicBool = AtomicBool::new(false);
    let fullscreen = window.is_fullscreen().unwrap_or(false);
    if FULLSCREEN.swap(fullscreen, Ordering::AcqRel) == fullscreen {
        return;
    }
    if let Some(shell) = window.app_handle().get_webview("shell") {
        let _ = shell.eval(format!(
            "document.documentElement.toggleAttribute('data-fullscreen', {fullscreen})"
        ));
    }
}

/// What the shell has to know about the Mac before it draws anything: that it
/// is one, and what a double-click on a title bar does there.
#[cfg(target_os = "macos")]
pub fn platform_script() -> String {
    use objc2_foundation::{ns_string, NSUserDefaults};
    let double_click = NSUserDefaults::standardUserDefaults()
        .stringForKey(ns_string!("AppleActionOnDoubleClick"))
        .map(|action| action.to_string())
        .unwrap_or_default();
    format!(
        "window.__ORIOLE_MAC__ = {}",
        serde_json::json!({ "doubleClick": double_click })
    )
}

pub fn style_caption(_window: &Window, _palette: crate::appearance::Palette) {
    #[cfg(windows)]
    windows::style_caption(_window, _palette);
}

#[cfg(target_os = "macos")]
mod macos;

#[cfg(windows)]
mod windows {
    use std::{cell::Cell, ffi::c_void, mem::size_of, ptr::null_mut};

    use tauri::{
        menu::{ContextMenu, Menu},
        Window,
    };
    use windows_sys::Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::{
            Dwm::{
                DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
            },
            Gdi::ClientToScreen,
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            Controls::{
                InitCommonControlsEx, ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, TOOLTIPS_CLASSW,
                TTF_ABSOLUTE, TTF_TRACK, TTM_ADDTOOLW, TTM_GETBUBBLESIZE, TTM_TRACKACTIVATE,
                TTM_TRACKPOSITION, TTM_UPDATETIPTEXTW, TTS_NOANIMATE, TTS_NOFADE, TTS_NOPREFIX,
                TTTOOLINFOW, WC_STATICW,
            },
            Input::KeyboardAndMouse::SetFocus,
            WindowsAndMessaging::{
                CreateWindowExW, DestroyWindow, GetClientRect, GetForegroundWindow,
                GetMenuItemCount, GetMenuItemID, IsIconic, IsWindowVisible, SendMessageW,
                SetForegroundWindow, SystemParametersInfoW, TrackPopupMenuEx, HMENU,
                SPI_GETHIGHCONTRAST, TPMPARAMS, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD,
                TPM_RIGHTALIGN, TPM_TOPALIGN, WS_CHILD, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
                WS_POPUP,
            },
        },
    };

    use super::{Anchor, Placement, Tooltip};

    /// Logical pixels between a tile and its tooltip.
    const GAP: f64 = 12.0;

    thread_local! {
        // Windows owns the popup and destroys it with the shell window.
        static RAIL_TOOLTIP: Cell<HWND> = const { Cell::new(null_mut()) };
    }

    /// COLORREF stores red in the low byte.
    fn colorref([r, g, b]: [u8; 3]) -> u32 {
        u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
    }

    pub(super) fn style_caption(window: &Window, palette: crate::appearance::Palette) {
        let Ok(handle) = window.hwnd() else { return };
        let mut contrast = HIGHCONTRASTW {
            cbSize: size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        unsafe {
            if SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                contrast.cbSize,
                (&mut contrast as *mut HIGHCONTRASTW).cast(),
                0,
            ) == 0
                || contrast.dwFlags & HCF_HIGHCONTRASTON != 0
            {
                return;
            }
            // Color the Windows caption without changing the provider WebView2 theme.
            // The dark-mode attribute only affects this frame's caption buttons.
            for (attribute, color) in [
                (DWMWA_USE_IMMERSIVE_DARK_MODE, u32::from(palette.dark)),
                (DWMWA_CAPTION_COLOR, colorref(palette.rail)),
                (DWMWA_TEXT_COLOR, colorref(palette.foreground)),
            ] {
                DwmSetWindowAttribute(
                    handle.0,
                    attribute as u32,
                    (&color as *const u32).cast(),
                    size_of::<u32>() as u32,
                );
            }
        }
    }

    fn tool(owner: HWND) -> TTTOOLINFOW {
        TTTOOLINFOW {
            cbSize: size_of::<TTTOOLINFOW>() as u32,
            uFlags: TTF_TRACK | TTF_ABSOLUTE,
            hwnd: owner,
            uId: 1,
            ..Default::default()
        }
    }

    /// Where the tooltip's top-left corner goes, in the window's physical
    /// pixels. `size` is the tooltip's own width and height.
    fn tooltip_origin(
        tooltip: &Tooltip,
        (width, height): (i32, i32),
        window_width: i32,
        scale: f64,
    ) -> POINT {
        let physical = |value: f64| (value * scale).round() as i32;
        let beside_y = physical(tooltip.top + GAP);
        // Centred on the tile, and kept inside the window at the rail's ends.
        let margin = physical(4.0);
        let centred_x = (physical((tooltip.left + tooltip.right) / 2.0) - width / 2)
            .min(window_width - width - margin)
            .max(margin);
        let (x, y) = match tooltip.placement {
            Placement::Right => (physical(tooltip.right + GAP), beside_y),
            Placement::Left => (physical(tooltip.left - GAP) - width, beside_y),
            Placement::Below => (centred_x, physical(tooltip.bottom + GAP)),
            Placement::Above => (centred_x, physical(tooltip.top - GAP) - height),
        };
        POINT { x, y }
    }

    /// Which corner of a menu goes where, in the window's physical pixels. A
    /// horizontal rail's menu lines up with the tile's far edge, because the
    /// tile sits at the end of the rail.
    fn menu_origin(anchor: &Anchor, scale: f64) -> (POINT, u32) {
        /// Logical pixels between a tile and its menu.
        const MENU_GAP: f64 = 8.0;
        let physical = |value: f64| (value * scale).round() as i32;
        let (x, y, align) = match anchor.placement {
            Placement::Right => (
                anchor.right + MENU_GAP,
                anchor.top,
                TPM_LEFTALIGN | TPM_TOPALIGN,
            ),
            Placement::Left => (
                anchor.left - MENU_GAP,
                anchor.top,
                TPM_RIGHTALIGN | TPM_TOPALIGN,
            ),
            Placement::Below => (
                anchor.right,
                anchor.bottom + MENU_GAP,
                TPM_RIGHTALIGN | TPM_TOPALIGN,
            ),
            Placement::Above => (
                anchor.right,
                anchor.top - MENU_GAP,
                TPM_RIGHTALIGN | TPM_BOTTOMALIGN,
            ),
        };
        let point = POINT {
            x: physical(x),
            y: physical(y),
        };
        (point, align)
    }

    pub(super) fn choose(
        window: &Window,
        menu: &Menu<tauri::Wry>,
        anchor: &Anchor,
    ) -> Option<usize> {
        let owner = window.hwnd().ok()?.0;
        let scale = window.scale_factor().ok()?;
        let popup = menu.hpopupmenu().ok()? as HMENU;
        let (mut at, align) = menu_origin(anchor, scale);
        let physical = |value: f64| (value * scale).round() as i32;
        // If Windows has to move the menu, it keeps clear of the tile.
        let mut near = POINT {
            x: physical(anchor.left),
            y: physical(anchor.top),
        };
        let mut far = POINT {
            x: physical(anchor.right),
            y: physical(anchor.bottom),
        };
        unsafe {
            if IsWindowVisible(owner) == 0
                || IsIconic(owner) != 0
                || [&mut at, &mut near, &mut far]
                    .into_iter()
                    .any(|point| ClientToScreen(owner, point) == 0)
            {
                return None;
            }
            let params = TPMPARAMS {
                cbSize: size_of::<TPMPARAMS>() as u32,
                rcExclude: RECT {
                    left: near.x,
                    top: near.y,
                    right: far.x,
                    bottom: far.y,
                },
            };
            SetForegroundWindow(owner);
            // Keys go to the focused window. While that is a WebView2 page, a
            // menu on this thread never sees them, so a window of our own
            // holds the keyboard until the menu closes.
            let keys = CreateWindowExW(
                0,
                WC_STATICW,
                std::ptr::null(),
                WS_CHILD,
                0,
                0,
                0,
                0,
                owner,
                null_mut(),
                null_mut(),
                std::ptr::null::<c_void>(),
            );
            if !keys.is_null() {
                SetFocus(keys);
            }
            let chosen = TrackPopupMenuEx(popup, align | TPM_RETURNCMD, at.x, at.y, owner, &params);
            if !keys.is_null() {
                DestroyWindow(keys);
            }
            // The command is the item's ID, or 0 if nothing was chosen.
            let chosen = u32::try_from(chosen).ok().filter(|id| *id != 0)?;
            (0..GetMenuItemCount(popup))
                .find(|&index| GetMenuItemID(popup, index) == chosen)
                .and_then(|index| usize::try_from(index).ok())
        }
    }

    pub(super) fn dismiss_tooltip(window: &Window) {
        let Ok(owner) = window.hwnd() else { return };
        let popup = RAIL_TOOLTIP.get();
        if !popup.is_null() {
            unsafe {
                SendMessageW(
                    popup,
                    TTM_TRACKACTIVATE,
                    0,
                    &tool(owner.0) as *const _ as isize,
                );
            }
        }
    }

    pub(super) fn show_tooltip(window: &Window, tooltip: Tooltip) {
        let Ok(owner) = window.hwnd() else { return };
        let Ok(scale) = window.scale_factor() else {
            return;
        };
        let owner = owner.0;
        let mut text: Vec<u16> = tooltip.text.encode_utf16().chain([0]).collect();
        let mut tool = tool(owner);
        tool.lpszText = text.as_mut_ptr();
        let tool_info = &tool as *const TTTOOLINFOW as isize;

        unsafe {
            if GetForegroundWindow() != owner
                || IsWindowVisible(owner) == 0
                || IsIconic(owner) != 0
            {
                return;
            }
            let mut popup = RAIL_TOOLTIP.get();
            if popup.is_null() {
                InitCommonControlsEx(&INITCOMMONCONTROLSEX {
                    dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                    dwICC: ICC_WIN95_CLASSES,
                });
                popup = CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    TOOLTIPS_CLASSW,
                    std::ptr::null(),
                    WS_POPUP | TTS_NOPREFIX | TTS_NOANIMATE | TTS_NOFADE,
                    0,
                    0,
                    0,
                    0,
                    owner,
                    null_mut(),
                    null_mut(),
                    std::ptr::null::<c_void>(),
                );
                if popup.is_null() {
                    return;
                }
                if SendMessageW(popup, TTM_ADDTOOLW, 0, tool_info) == 0 {
                    DestroyWindow(popup);
                    return;
                }
                RAIL_TOOLTIP.set(popup);
            } else {
                SendMessageW(popup, TTM_UPDATETIPTEXTW, 0, tool_info);
            }
            // The size depends on the text, so it is read after the text is set:
            // width in the low word, height in the high word.
            let size = SendMessageW(popup, TTM_GETBUBBLESIZE, 0, tool_info) as u32;
            let size = ((size & 0xffff) as i32, (size >> 16) as i32);
            let mut client = RECT::default();
            if GetClientRect(owner, &mut client) == 0 {
                return;
            }
            let mut position = tooltip_origin(&tooltip, size, client.right, scale);
            if ClientToScreen(owner, &mut position) == 0 {
                return;
            }
            // TTM_TRACKPOSITION expects two signed screen coordinates packed into LPARAM.
            let screen_point = u32::from(position.x as u16) | (u32::from(position.y as u16) << 16);
            SendMessageW(popup, TTM_TRACKPOSITION, 0, screen_point as isize);
            SendMessageW(popup, TTM_TRACKACTIVATE, 1, tool_info);
        }
    }
}
