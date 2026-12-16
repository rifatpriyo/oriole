// Menus and tooltips beside the rail's tiles, as AppKit draws them. Both are
// windows of their own, so they can lie over a service's page.

use std::cell::{Cell, RefCell};

use objc2::{
    define_class, msg_send, rc::Retained, runtime::AnyObject, sel, DefinedClass, MainThreadMarker,
    MainThreadOnly,
};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSColor, NSControlStateValueOn, NSEventModifierFlags,
    NSFont, NSMenu, NSMenuItem, NSPanel, NSPopUpMenuWindowLevel, NSTextField,
    NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView,
    NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSObject, NSPoint, NSRect, NSSize, NSString};
use tauri::{
    menu::{Menu, MenuItemKind},
    Window,
};

use super::{Anchor, Placement, Tooltip};

/// Points between a tile and its tooltip, and between a tile and its menu.
const TOOLTIP_GAP: f64 = 12.0;
const MENU_GAP: f64 = 8.0;

struct Choice(Cell<Option<usize>>);

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and this has no Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OrioleMenuTarget"]
    #[ivars = Choice]
    struct Target;

    impl Target {
        #[unsafe(method(choose:))]
        fn choose(&self, item: &NSMenuItem) {
            self.ivars().0.set(usize::try_from(item.tag()).ok());
        }
    }
);

impl Target {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Choice(Cell::new(None)));
        unsafe { msg_send![super(this), init] }
    }
}

/// Borrows the AppKit window. Only for the length of one call on the main thread.
fn native(window: &Window) -> Option<Retained<NSWindow>> {
    let pointer = window.ns_window().ok()?.cast::<NSWindow>();
    unsafe { Retained::retain(pointer) }
}

/// Turns a point counted from the window's top left into one on the screen,
/// where y counts upwards.
fn on_screen(window: &NSWindow, x: f64, y: f64) -> NSPoint {
    let frame = window.frame();
    NSPoint::new(
        frame.origin.x + x,
        frame.origin.y + frame.size.height - y,
    )
}

/// The same items as a menu of AppKit's own, which says what was chosen
/// instead of sending it to the whole app.
fn build(menu: &Menu<tauri::Wry>, target: &Target, mtm: MainThreadMarker) -> Option<Retained<NSMenu>> {
    let native = NSMenu::new(mtm);
    native.setAutoenablesItems(false);
    for (index, item) in menu.items().ok()?.iter().enumerate() {
        let (text, enabled, checked) = match item {
            MenuItemKind::MenuItem(item) => (item.text().ok()?, item.is_enabled().ok()?, false),
            MenuItemKind::Check(item) => (
                item.text().ok()?,
                item.is_enabled().ok()?,
                item.is_checked().ok()?,
            ),
            _ => {
                native.addItem(&NSMenuItem::separatorItem(mtm));
                continue;
            }
        };
        let line = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(&text),
                Some(sel!(choose:)),
                &NSString::new(),
            )
        };
        let receiver: &AnyObject = target;
        unsafe { line.setTarget(Some(receiver)) };
        line.setTag(index as isize);
        line.setEnabled(enabled);
        line.setKeyEquivalentModifierMask(NSEventModifierFlags::empty());
        if checked {
            line.setState(NSControlStateValueOn);
        }
        native.addItem(&line);
    }
    Some(native)
}

/// Where the menu's top left corner goes, from the window's top left. A
/// horizontal rail's menu lines up with the tile's far edge, because the tile
/// sits at the end of the rail.
fn menu_origin(anchor: &Anchor, size: NSSize) -> (f64, f64) {
    match anchor.placement {
        Placement::Right => (anchor.right + MENU_GAP, anchor.top),
        Placement::Left => (anchor.left - MENU_GAP - size.width, anchor.top),
        Placement::Below => (anchor.right - size.width, anchor.bottom + MENU_GAP),
        Placement::Above => (
            anchor.right - size.width,
            anchor.top - MENU_GAP - size.height,
        ),
    }
}

pub(super) fn choose(window: &Window, menu: &Menu<tauri::Wry>, anchor: &Anchor) -> Option<usize> {
    let mtm = MainThreadMarker::new()?;
    let owner = native(window)?;
    if !owner.isVisible() || owner.isMiniaturized() {
        return None;
    }
    dismiss_tooltip();
    let target = Target::new(mtm);
    let menu = build(menu, &target, mtm)?;
    let (x, y) = menu_origin(anchor, menu.size());
    // Waits here until the menu has closed. Its choice arrives before that.
    menu.popUpMenuPositioningItem_atLocation_inView(None, on_screen(&owner, x, y), None);
    target.ivars().0.take()
}

struct Bubble {
    panel: Retained<NSPanel>,
    label: Retained<NSTextField>,
}

thread_local! {
    static BUBBLE: RefCell<Option<Bubble>> = const { RefCell::new(None) };
}

impl Bubble {
    fn new(mtm: MainThreadMarker) -> Self {
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            NSRect::ZERO,
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            true,
        );
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setLevel(NSPopUpMenuWindowLevel);
        panel.setIgnoresMouseEvents(true);
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(true);

        // The look of the system's own tooltips, in light and dark.
        let back = NSVisualEffectView::new(mtm);
        back.setMaterial(NSVisualEffectMaterial::ToolTip);
        back.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        back.setState(NSVisualEffectState::Active);
        back.setWantsLayer(true);
        if let Some(layer) = back.layer() {
            layer.setCornerRadius(5.0);
            layer.setMasksToBounds(true);
        }
        let label = NSTextField::labelWithString(&NSString::new(), mtm);
        label.setFont(Some(&NSFont::toolTipsFontOfSize(0.0)));
        back.addSubview(&label);
        panel.setContentView(Some(&back));
        Self { panel, label }
    }
}

/// Where a tooltip of `size` goes, from the window's top left. Beside a tile it
/// is centred on it, and above or below it also stays inside the window.
fn tooltip_origin(tooltip: &Tooltip, size: NSSize, window_width: f64) -> (f64, f64) {
    const MARGIN: f64 = 4.0;
    let beside = (tooltip.top + tooltip.bottom - size.height) / 2.0;
    let centred = ((tooltip.left + tooltip.right - size.width) / 2.0)
        .min(window_width - size.width - MARGIN)
        .max(MARGIN);
    match tooltip.placement {
        Placement::Right => (tooltip.right + TOOLTIP_GAP, beside),
        Placement::Left => (tooltip.left - TOOLTIP_GAP - size.width, beside),
        Placement::Below => (centred, tooltip.bottom + TOOLTIP_GAP),
        Placement::Above => (centred, tooltip.top - TOOLTIP_GAP - size.height),
    }
}

pub(super) fn show_tooltip(window: &Window, tooltip: Tooltip) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Some(owner) = native(window) else { return };
    if !NSApplication::sharedApplication(mtm).isActive()
        || !owner.isVisible()
        || owner.isMiniaturized()
    {
        return;
    }
    BUBBLE.with_borrow_mut(|bubble| {
        let Bubble { panel, label } = bubble.get_or_insert_with(|| Bubble::new(mtm));
        label.setStringValue(&NSString::from_str(&tooltip.text));
        label.sizeToFit();
        let text = label.frame().size;
        let size = NSSize::new((text.width + 12.0).ceil(), (text.height + 6.0).ceil());
        label.setFrameOrigin(NSPoint::new(6.0, 3.0));
        let (x, y) = tooltip_origin(&tooltip, size, owner.frame().size.width);
        let corner = on_screen(&owner, x, y + size.height);
        panel.setFrame_display(NSRect::new(corner, size), true);
        panel.orderFront(None);
    });
}

pub(super) fn dismiss_tooltip() {
    if MainThreadMarker::new().is_none() {
        return;
    }
    BUBBLE.with_borrow(|bubble| {
        if let Some(Bubble { panel, .. }) = bubble {
            panel.orderOut(None);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchor(placement: Placement) -> Anchor {
        Anchor {
            left: 10.0,
            top: 100.0,
            right: 60.0,
            bottom: 150.0,
            placement,
        }
    }

    #[test]
    fn a_menu_opens_toward_the_content_on_every_side() {
        let size = NSSize::new(200.0, 80.0);
        for (placement, expected) in [
            (Placement::Right, (68.0, 100.0)),
            (Placement::Left, (-198.0, 100.0)),
            (Placement::Below, (-140.0, 158.0)),
            (Placement::Above, (-140.0, 12.0)),
        ] {
            assert_eq!(menu_origin(&anchor(placement), size), expected);
        }
    }

    #[test]
    fn a_tooltip_is_centred_on_its_tile_and_stays_in_the_window() {
        let tooltip = |placement, left| Tooltip {
            text: "Slack".into(),
            left,
            top: 100.0,
            right: left + 50.0,
            bottom: 150.0,
            placement,
        };
        let size = NSSize::new(80.0, 20.0);
        let at = |tip| tooltip_origin(&tip, size, 500.0);
        assert_eq!(at(tooltip(Placement::Right, 10.0)), (72.0, 115.0));
        assert_eq!(at(tooltip(Placement::Left, 440.0)), (348.0, 115.0));
        assert_eq!(at(tooltip(Placement::Below, 200.0)), (185.0, 162.0));
        assert_eq!(at(tooltip(Placement::Above, 0.0)), (4.0, 68.0));
        assert_eq!(at(tooltip(Placement::Below, 450.0)), (416.0, 162.0));
    }
}
