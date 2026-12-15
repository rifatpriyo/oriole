// Latest-request activation: only the most recent service request takes effect.
// Copyright (c) 2026 Muntahi Safwan. See LICENSE-CLOISTER.

use serde::{Deserialize, Serialize};

use crate::services::ServiceAccount;

/// A local shell pane drawn over the content area. While one is open the
/// active service view is hidden, because native children cover the shell.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Overlay {
    Settings,
    Downloads,
    /// The notification history, only while it has no room beside the service.
    History,
}

/// A card drawn over everything. A pane under it stays open and comes back as
/// it was.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Popup {
    Update,
    /// The Do not disturb dial.
    Dnd,
    /// The command palette.
    Palette,
    /// The bug report and support card.
    Support,
}

#[derive(Default)]
pub struct Activation {
    latest_request: u64,
    /// Requests up to this id were dropped when oriole locked.
    dropped: u64,
    pub active: Option<ServiceAccount>,
    pub overlay: Option<Overlay>,
    update_open: bool,
    dnd_open: bool,
    palette_open: bool,
    support_open: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivationResult {
    pub active: Option<ServiceAccount>,
    pub settings_open: bool,
    pub downloads_open: bool,
    pub history_open: bool,
    pub error: Option<String>,
}

impl Activation {
    pub fn request(&mut self, request_id: u64) -> bool {
        if request_id <= self.latest_request {
            return false;
        }
        self.latest_request = request_id;
        true
    }

    pub fn current(&self) -> ActivationResult {
        ActivationResult {
            active: self.active,
            settings_open: self.overlay == Some(Overlay::Settings),
            downloads_open: self.overlay == Some(Overlay::Downloads),
            history_open: self.overlay == Some(Overlay::History),
            error: None,
        }
    }

    /// The service on screen. A pane or a popup hides it.
    pub fn visible(&self) -> Option<ServiceAccount> {
        self.uncovered().filter(|_| !self.popup_open())
    }

    /// Whether a popup lies over the content area. The shell shows one at a time.
    /// When one takes another's place, both count until the first has gone, so
    /// the page doesn't come back in between.
    pub fn popup_open(&self) -> bool {
        self.update_open || self.dnd_open || self.card_open()
    }

    /// Whether the palette or the support card is open.
    pub fn card_open(&self) -> bool {
        self.palette_open || self.support_open
    }

    pub fn set_popup(&mut self, popup: Popup, open: bool) {
        match popup {
            Popup::Update => self.update_open = open,
            Popup::Dnd => self.dnd_open = open,
            Popup::Palette => self.palette_open = open,
            Popup::Support => self.support_open = open,
        }
    }

    /// The service that is on screen once the popups have gone.
    fn uncovered(&self) -> Option<ServiceAccount> {
        self.active.filter(|_| self.overlay.is_none())
    }

    #[cfg(test)]
    fn set_settings(
        &mut self,
        request_id: u64,
        open: bool,
        update: impl FnOnce(Option<ServiceAccount>) -> Result<(), String>,
    ) -> ActivationResult {
        self.set_overlay(request_id, Overlay::Settings, open, |active, _| {
            update(active)
        })
    }

    /// oriole is locking: nothing stays selected, and a service that is still
    /// opening must not appear later. Returns what was open, behind a pane or not.
    pub fn suspend(&mut self) -> Option<ServiceAccount> {
        self.dropped = self.latest_request;
        self.overlay = None;
        self.update_open = false;
        self.dnd_open = false;
        self.palette_open = false;
        self.support_open = false;
        self.active.take()
    }

    /// A service left the sidebar. If it was the selected one, nothing is now,
    /// and the start screen shows. Request ids stay as they are.
    pub fn forget(&mut self, service: ServiceAccount) {
        if self.active == Some(service) {
            self.active = None;
        }
    }

    /// Opens `overlay`, or closes it if it is the open one. Closing an overlay
    /// that is not open leaves the current one in place.
    pub fn set_overlay(
        &mut self,
        request_id: u64,
        overlay: Overlay,
        open: bool,
        update: impl FnOnce(Option<ServiceAccount>, Option<Overlay>) -> Result<(), String>,
    ) -> ActivationResult {
        if !self.request(request_id) {
            return self.current();
        }
        let target = if open {
            Some(overlay)
        } else if self.overlay == Some(overlay) {
            None
        } else {
            self.overlay
        };
        if target == self.overlay {
            return self.current();
        }
        match update(self.active, target) {
            Ok(()) => {
                self.overlay = target;
                self.current()
            }
            Err(error) => self.failed(error),
        }
    }

    pub fn finish(
        &mut self,
        request_id: u64,
        service: ServiceAccount,
        show: impl FnOnce(Option<ServiceAccount>) -> Result<(), String>,
    ) -> ActivationResult {
        // A newer click may have arrived while creating this child.
        if request_id != self.latest_request || request_id <= self.dropped {
            return self.current();
        }

        match show(self.active) {
            Ok(()) => {
                self.active = Some(service);
                self.overlay = None;
                self.current()
            }
            Err(error) => self.failed(error),
        }
    }

    fn failed(&self, error: String) -> ActivationResult {
        ActivationResult {
            error: Some(error),
            ..self.current()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::Service;

    const TELEGRAM: ServiceAccount = Service::Telegram.first();
    const DISCORD: ServiceAccount = Service::Discord.first();
    const WHATSAPP: ServiceAccount = Service::WhatsApp.first();

    #[test]
    fn slow_discord_open_cannot_take_focus_from_a_newer_telegram_click() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));

        activation.request(2);
        activation.request(3);
        let telegram = activation.finish(3, TELEGRAM, |previous| {
            assert_eq!(previous, Some(TELEGRAM));
            Ok(())
        });
        let late_discord = activation.finish(2, DISCORD, |_| panic!("stale view shown"));

        assert_eq!(telegram.active, Some(TELEGRAM));
        assert_eq!(late_discord.active, Some(TELEGRAM));
    }

    #[test]
    fn delayed_delivery_and_repeated_clicks_cannot_win_over_newer_ids() {
        let mut activation = Activation::default();
        assert!(activation.request(2));
        assert!(!activation.request(1));
        assert!(!activation.request(2));
        assert!(activation.request(3));
        activation.finish(2, DISCORD, |_| panic!("older click shown"));
        assert_eq!(
            activation.finish(3, DISCORD, |_| Ok(())).active,
            Some(DISCORD)
        );
    }

    #[test]
    fn rapid_switch_through_three_services_keeps_the_latest_choice() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, DISCORD, |_| Ok(()));

        activation.request(2);
        activation.request(3);
        activation.request(4);
        let discord = activation.finish(4, DISCORD, |previous| {
            assert_eq!(previous, Some(DISCORD));
            Ok(())
        });
        let late_whatsapp = activation.finish(2, WHATSAPP, |_| panic!("stale WhatsApp view shown"));
        let late_telegram = activation.finish(3, TELEGRAM, |_| panic!("stale Telegram view shown"));

        assert_eq!(discord.active, Some(DISCORD));
        assert_eq!(late_whatsapp.active, Some(DISCORD));
        assert_eq!(late_telegram.active, Some(DISCORD));
    }

    #[test]
    fn failure_preserves_the_active_service_and_allows_retry() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));

        activation.request(2);
        let failed = activation.finish(2, DISCORD, |_| Err("creation failed".into()));
        assert_eq!(failed.active, Some(TELEGRAM));
        assert_eq!(failed.error.as_deref(), Some("creation failed"));

        activation.request(3);
        let retry = activation.finish(3, DISCORD, |previous| {
            assert_eq!(previous, Some(TELEGRAM));
            Ok(())
        });
        assert_eq!(retry.active, Some(DISCORD));
        assert!(retry.error.is_none());
    }

    #[test]
    fn a_slow_classroom_open_cannot_replace_a_newer_chat_selection() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.request(2);
        activation.finish(2, TELEGRAM, |_| Ok(()));
        let late = activation.finish(1, Service::Classroom.first(), |_| {
            panic!("stale Classroom shown")
        });
        assert_eq!(late.active, Some(TELEGRAM));
    }

    #[test]
    fn delayed_work_chat_cannot_replace_a_newer_selection() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.request(2);
        activation.finish(2, Service::Teams.first(), |_| Ok(()));
        let late = activation.finish(1, Service::Slack.first(), |_| panic!("stale Slack shown"));
        assert_eq!(late.active, Some(Service::Teams.first()));
    }

    #[test]
    fn settings_supersedes_pending_activation_and_restores_the_previous_service() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        activation.request(2);

        let settings = activation.set_settings(3, true, |previous| {
            assert_eq!(previous, Some(TELEGRAM));
            Ok(())
        });
        assert!(settings.settings_open);
        assert!(
            activation
                .finish(2, DISCORD, |_| panic!("late service covered Settings"))
                .settings_open
        );

        let restored = activation.set_settings(4, false, |previous| {
            assert_eq!(previous, Some(TELEGRAM));
            Ok(())
        });
        assert!(!restored.settings_open);
        assert_eq!(restored.active, Some(TELEGRAM));
    }

    #[test]
    fn a_service_selection_leaves_settings_only_when_the_view_is_ready() {
        let mut activation = Activation::default();
        activation.set_settings(1, true, |_| Ok(()));
        activation.request(3);
        assert!(
            activation
                .set_settings(2, false, |_| panic!("stale Settings close"))
                .settings_open
        );
        assert!(
            activation
                .finish(3, DISCORD, |_| Err("could not show view".into()))
                .settings_open
        );

        activation.request(4);
        let opened = activation.finish(4, DISCORD, |_| Ok(()));
        assert!(!opened.settings_open);
        assert_eq!(opened.active, Some(DISCORD));
    }

    #[test]
    fn locking_clears_the_selection_and_drops_a_service_that_was_still_opening() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        activation.set_settings(2, true, |_| Ok(()));
        activation.request(3);
        // A pane was open, but the service behind it is what comes back.
        assert_eq!(activation.suspend(), Some(TELEGRAM));
        let late = activation.finish(3, DISCORD, |_| panic!("shown after locking"));
        assert!(late.active.is_none() && !late.settings_open && late.error.is_none());

        // The next request needs no special id.
        assert!(activation.request(4));
        let back = activation.finish(4, TELEGRAM, |previous| {
            assert_eq!(previous, None);
            Ok(())
        });
        assert_eq!(back.active, Some(TELEGRAM));
        assert_eq!(activation.suspend(), Some(TELEGRAM));
        assert_eq!(activation.suspend(), None);
    }

    #[test]
    fn removing_the_active_service_returns_to_the_start_screen() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, Service::Messenger.first(), |_| Ok(()));
        activation.set_settings(2, true, |_| Ok(()));
        activation.forget(TELEGRAM);
        assert_eq!(activation.active, Some(Service::Messenger.first()));
        activation.forget(Service::Messenger.first());
        let closed = activation.set_settings(3, false, |active| {
            assert_eq!(active, None);
            Ok(())
        });
        assert!(closed.active.is_none() && !closed.settings_open);
        activation.request(4);
        assert_eq!(
            activation.finish(4, TELEGRAM, |_| Ok(())).active,
            Some(TELEGRAM)
        );
    }

    #[test]
    fn downloads_replaces_settings_and_closing_settings_keeps_downloads() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        assert!(activation.set_settings(2, true, |_| Ok(())).settings_open);

        let downloads = activation.set_overlay(3, Overlay::Downloads, true, |active, target| {
            assert_eq!(active, Some(TELEGRAM));
            assert_eq!(target, Some(Overlay::Downloads));
            Ok(())
        });
        assert!(downloads.downloads_open && !downloads.settings_open);

        let unchanged = activation.set_settings(4, false, |_| panic!("Downloads closed"));
        assert!(unchanged.downloads_open);

        let restored = activation.set_overlay(5, Overlay::Downloads, false, |_, target| {
            assert_eq!(target, None);
            Ok(())
        });
        assert!(!restored.downloads_open && !restored.settings_open);
        assert_eq!(restored.active, Some(TELEGRAM));
    }

    #[test]
    fn the_history_covers_a_service_until_it_closes_or_another_one_opens() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        let covered = activation.set_overlay(2, Overlay::History, true, |_, _| Ok(()));
        assert!(covered.history_open && !covered.settings_open && !covered.downloads_open);
        assert_eq!(activation.visible(), None);

        activation.set_overlay(3, Overlay::History, false, |_, _| Ok(()));
        assert_eq!(activation.visible(), Some(TELEGRAM));

        activation.set_overlay(4, Overlay::History, true, |_, _| Ok(()));
        activation.request(5);
        let opened = activation.finish(5, DISCORD, |_| Ok(()));
        assert!(!opened.history_open);
        assert_eq!(activation.visible(), Some(DISCORD));
        // The shell's own request to uncover may come after that.
        let late = activation.set_overlay(6, Overlay::History, false, |_, _| {
            panic!("nothing left to uncover")
        });
        assert_eq!(late.active, Some(DISCORD));
    }

    #[test]
    fn the_update_popup_hides_the_service_and_leaves_the_pane_under_it() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        activation.set_popup(Popup::Update, true);
        assert_eq!(activation.visible(), None);
        assert_eq!(activation.uncovered(), Some(TELEGRAM));

        activation.set_popup(Popup::Update, false);
        activation.set_settings(2, true, |_| Ok(()));
        activation.set_popup(Popup::Update, true);
        assert!(activation.current().settings_open);
        assert_eq!(activation.uncovered(), None);

        activation.suspend();
        assert!(!activation.update_open);
    }

    #[test]
    fn the_dial_hides_the_service_until_it_closes() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        activation.set_popup(Popup::Dnd, true);
        assert_eq!(activation.visible(), None);
        assert_eq!(activation.active, Some(TELEGRAM));

        // Another service can be chosen meanwhile, from a banner. It waits too.
        activation.request(2);
        activation.finish(2, DISCORD, |_| Ok(()));
        assert_eq!(activation.visible(), None);
        activation.set_popup(Popup::Dnd, false);
        assert_eq!(activation.visible(), Some(DISCORD));

        // Over a pane, closing it leaves the pane there.
        activation.set_settings(3, true, |_| Ok(()));
        activation.set_popup(Popup::Dnd, true);
        assert!(activation.current().settings_open);
        activation.set_popup(Popup::Dnd, false);
        assert_eq!(activation.visible(), None);
        activation.set_settings(4, false, |_| Ok(()));

        // Both popups have to be gone.
        activation.set_popup(Popup::Dnd, true);
        activation.set_popup(Popup::Update, true);
        activation.set_popup(Popup::Update, false);
        assert_eq!(activation.visible(), None);

        // Locking closes it.
        activation.suspend();
        assert!(!activation.popup_open());
    }

    #[test]
    fn the_palette_and_the_support_card_hide_the_service_until_both_have_gone() {
        let mut activation = Activation::default();
        activation.request(1);
        activation.finish(1, TELEGRAM, |_| Ok(()));
        for card in [Popup::Palette, Popup::Support] {
            activation.set_popup(card, true);
            assert!(activation.card_open() && activation.popup_open());
            assert_eq!(activation.visible(), None);
            assert_eq!(activation.active, Some(TELEGRAM));
            activation.set_popup(card, false);
            assert!(!activation.card_open());
            assert_eq!(activation.visible(), Some(TELEGRAM));
        }

        // One takes the other's place: the page stays hidden in between.
        activation.set_popup(Popup::Palette, true);
        activation.set_popup(Popup::Support, true);
        activation.set_popup(Popup::Palette, false);
        assert_eq!(activation.visible(), None);
        activation.set_popup(Popup::Dnd, true);
        activation.set_popup(Popup::Support, false);
        assert!(!activation.card_open());
        assert_eq!(activation.visible(), None);
        activation.set_popup(Popup::Dnd, false);
        assert_eq!(activation.visible(), Some(TELEGRAM));

        // A service chosen in the palette opens under it.
        activation.set_popup(Popup::Palette, true);
        activation.request(2);
        activation.finish(2, DISCORD, |_| Ok(()));
        assert_eq!(activation.visible(), None);
        activation.set_popup(Popup::Palette, false);
        assert_eq!(activation.visible(), Some(DISCORD));

        // Over a pane, closing it leaves the pane there.
        activation.set_settings(3, true, |_| Ok(()));
        activation.set_popup(Popup::Palette, true);
        activation.set_popup(Popup::Palette, false);
        assert!(activation.current().settings_open);

        // Locking closes both.
        activation.set_popup(Popup::Palette, true);
        activation.set_popup(Popup::Support, true);
        activation.suspend();
        assert!(!activation.card_open() && !activation.popup_open());
    }
}
