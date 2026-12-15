// When oriole looks for a new version by itself, and when it may say so.
//
// Only rules live here: no clock, no network, no window. updates.rs brings
// those, so every rule can be tested with plain numbers.

use serde::{Deserialize, Serialize};

const HOUR: u64 = 60 * 60 * 1000;
const DAY: u64 = 24 * HOUR;
/// Between two automatic checks.
pub const INTERVAL: u64 = 7 * DAY;
/// After a launch, so a check never competes with loading the services.
pub const START_DELAY: u64 = 90 * 1000;

/// A version the last check found, with what the popup shows about it.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Found {
    pub version: String,
    /// The release notes as written. The shell shows them as text, never as HTML.
    pub notes: Option<String>,
    pub date: Option<String>,
    pub size_bytes: Option<u64>,
}

/// update-check.json. Times are Unix milliseconds.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Saved {
    pub auto: bool,
    pub last_success_ms: Option<u64>,
    pub last_attempt_ms: Option<u64>,
    /// Automatic checks in a row that failed.
    pub failures: u32,
    /// The version the person chose to skip.
    pub skipped: Option<String>,
    /// The version the person put off, until a later automatic check finds it again.
    pub later_version: Option<String>,
    pub later_at_ms: Option<u64>,
    /// The version a Windows banner has already told them about.
    pub announced: Option<String>,
    /// Kept so the title bar can still offer it after oriole was closed. The
    /// next check may be days away.
    pub found: Option<Found>,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            auto: true,
            last_success_ms: None,
            last_attempt_ms: None,
            failures: 0,
            skipped: None,
            later_version: None,
            later_at_ms: None,
            announced: None,
            found: None,
        }
    }
}

impl Saved {
    /// GitHub answered. `scheduled` is false for a check the person asked for.
    pub fn succeeded(&mut self, found: Option<Found>, scheduled: bool, now: u64) {
        self.last_success_ms = Some(now);
        self.last_attempt_ms = Some(now);
        self.failures = 0;
        if let Some(found) = &found {
            // Skipping was about that one version, not the ones after it.
            if self.skipped.as_ref() != Some(&found.version) {
                self.skipped = None;
            }
            // "Later" lasts until an automatic check finds it once more.
            if scheduled || self.later_version.as_ref() != Some(&found.version) {
                self.later_version = None;
                self.later_at_ms = None;
            }
        }
        self.found = found;
    }

    /// An automatic check got no answer.
    pub fn failed(&mut self, now: u64) {
        self.last_attempt_ms = Some(now);
        self.failures = self.failures.saturating_add(1);
    }

    pub fn put_off(&mut self, now: u64) {
        if let Some(found) = &self.found {
            self.later_version = Some(found.version.clone());
            self.later_at_ms = Some(now);
        }
    }

    pub fn skip(&mut self) {
        if let Some(found) = &self.found {
            self.skipped = Some(found.version.clone());
        }
    }

    /// The update the title bar and the tray offer: any that isn't skipped.
    pub fn offered(&self) -> Option<&Found> {
        self.found
            .as_ref()
            .filter(|found| self.skipped.as_ref() != Some(&found.version))
    }

    /// The update that still has to be shown without being asked for.
    pub fn unseen(&self) -> Option<&Found> {
        self.offered()
            .filter(|found| self.later_version.as_ref() != Some(&found.version))
    }
}

/// The wait after this many failures in a row. Being offline at sign-in is
/// common, so the first retry comes soon.
fn retry_after(failures: u32) -> u64 {
    match failures {
        0 => 0,
        1 => HOUR,
        2 => 4 * HOUR,
        3 => 12 * HOUR,
        _ => DAY,
    }
}

/// When to check next: never, while turned off. A time that has passed means
/// now. Asked again and again rather than once, so a clock that was changed or
/// a PC that slept can't leave it waiting for the wrong moment.
///
/// `not_before` covers the delay after a launch. `interval` is `INTERVAL`,
/// except in a debug build that shortens it.
pub fn next_check_at(now: u64, saved: &Saved, not_before: u64, interval: u64) -> Option<u64> {
    if !saved.auto {
        return None;
    }
    // A time well in the future means the clock has been turned back since.
    let believable = |time: &u64| *time <= now + DAY;
    let due = saved
        .last_success_ms
        .filter(believable)
        .map_or(now, |time| time + interval);
    let retry = saved
        .last_attempt_ms
        .filter(|time| saved.failures > 0 && believable(time))
        .map_or(0, |time| time + retry_after(saved.failures).min(interval));
    Some(due.max(retry).max(not_before))
}

/// What is going on at the moment the popup could open.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub locked: bool,
    pub dnd: bool,
    /// The window is open, not closed to the tray.
    pub visible: bool,
    /// oriole is the window in front.
    pub active: bool,
    pub popup_open: bool,
    /// The palette or the support card is open.
    pub card_open: bool,
    pub installing: bool,
    /// The person asked for it, with the tray menu or the banner.
    pub requested: bool,
}

/// Whether the popup may open now. Asked for, it only needs to be possible, and
/// the shell waits until a card that is open has gone. By itself, it waits for a
/// calm moment.
pub fn should_show_popup(moment: Moment, saved: &Saved) -> bool {
    if moment.locked || moment.popup_open || !moment.visible {
        return false;
    }
    if moment.requested {
        return saved.found.is_some();
    }
    moment.active
        && !moment.dnd
        && !moment.card_open
        && !moment.installing
        && saved.unseen().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_765_650_000_000;

    fn version(version: &str) -> Option<Found> {
        Some(Found {
            version: version.into(),
            ..Default::default()
        })
    }

    fn checked(ago: u64) -> Saved {
        Saved {
            last_success_ms: Some(NOW - ago),
            last_attempt_ms: Some(NOW - ago),
            ..Default::default()
        }
    }

    fn next(saved: &Saved) -> Option<u64> {
        next_check_at(NOW, saved, 0, INTERVAL)
    }

    #[test]
    fn a_missing_or_empty_file_means_on_and_never_checked() {
        let saved: Saved = serde_json::from_str("{}").unwrap();
        assert_eq!(saved, Saved::default());
        assert!(saved.auto && saved.last_success_ms.is_none());
        let off: Saved = serde_json::from_str(r#"{"auto":false}"#).unwrap();
        assert!(!off.auto);
    }

    #[test]
    fn it_checks_once_a_week_and_after_the_start_delay() {
        let saved = Saved::default();
        assert_eq!(next(&saved), Some(NOW));
        assert_eq!(
            next_check_at(NOW, &saved, NOW + START_DELAY, INTERVAL),
            Some(NOW + START_DELAY)
        );
        assert_eq!(next(&checked(6 * DAY)), Some(NOW + DAY));
        assert!(next(&checked(8 * DAY)).unwrap() < NOW);
    }

    #[test]
    fn turned_off_it_never_checks() {
        let saved = Saved {
            auto: false,
            ..checked(30 * DAY)
        };
        assert_eq!(next(&saved), None);
    }

    #[test]
    fn a_clock_that_was_turned_back_does_not_put_it_off_for_months() {
        let ahead = |by| Saved {
            last_success_ms: Some(NOW + by),
            ..Default::default()
        };
        assert_eq!(next(&ahead(90 * DAY)), Some(NOW));
        // A few hours is an ordinary correction.
        assert_eq!(next(&ahead(HOUR)), Some(NOW + HOUR + INTERVAL));
    }

    #[test]
    fn failures_wait_longer_each_time_and_a_success_starts_over() {
        let mut saved = checked(8 * DAY);
        for wait in [HOUR, 4 * HOUR, 12 * HOUR, DAY, DAY] {
            saved.failed(NOW);
            assert_eq!(next(&saved), Some(NOW + wait));
        }
        saved.succeeded(None, true, NOW);
        assert_eq!(saved.failures, 0);
        assert_eq!(next(&saved), Some(NOW + INTERVAL));
    }

    #[test]
    fn a_short_interval_for_testing_shortens_the_retries_too() {
        let mut saved = Saved::default();
        saved.failed(NOW);
        assert_eq!(next_check_at(NOW, &saved, 0, 20_000), Some(NOW + 20_000));
    }

    #[test]
    fn a_check_by_hand_starts_the_week_again() {
        let mut saved = checked(6 * DAY);
        saved.succeeded(None, false, NOW);
        assert_eq!(next(&saved), Some(NOW + INTERVAL));
    }

    #[test]
    fn a_skipped_version_stays_quiet_until_a_newer_one() {
        let mut saved = Saved::default();
        saved.succeeded(version("0.6.0"), true, NOW);
        assert!(saved.unseen().is_some());
        saved.skip();
        assert!(saved.offered().is_none() && saved.unseen().is_none());
        saved.succeeded(version("0.6.0"), true, NOW);
        assert!(saved.offered().is_none() && saved.found.is_some());
        saved.succeeded(version("0.7.0"), true, NOW);
        assert!(saved.skipped.is_none() && saved.unseen().is_some());
    }

    #[test]
    fn later_lasts_until_the_next_automatic_check() {
        let mut saved = Saved::default();
        saved.succeeded(version("0.6.0"), true, NOW);
        saved.put_off(NOW);
        assert!(saved.offered().is_some() && saved.unseen().is_none());
        // Checking by hand is not a reason to ask again.
        saved.succeeded(version("0.6.0"), false, NOW + HOUR);
        assert!(saved.unseen().is_none());
        saved.succeeded(version("0.6.0"), true, NOW + INTERVAL);
        assert!(saved.unseen().is_some());

        saved.put_off(NOW);
        saved.succeeded(version("0.7.0"), false, NOW + HOUR);
        assert!(saved.unseen().is_some());
    }

    #[test]
    fn the_popup_waits_for_a_calm_moment() {
        let mut saved = Saved::default();
        let calm = Moment {
            locked: false,
            dnd: false,
            visible: true,
            active: true,
            popup_open: false,
            card_open: false,
            installing: false,
            requested: false,
        };
        assert!(!should_show_popup(calm, &saved));
        saved.succeeded(version("0.6.0"), true, NOW);
        assert!(should_show_popup(calm, &saved));
        for busy in [
            Moment {
                locked: true,
                ..calm
            },
            Moment { dnd: true, ..calm },
            Moment {
                visible: false,
                ..calm
            },
            Moment {
                active: false,
                ..calm
            },
            Moment {
                popup_open: true,
                ..calm
            },
            Moment {
                card_open: true,
                ..calm
            },
            Moment {
                installing: true,
                ..calm
            },
        ] {
            assert!(!should_show_popup(busy, &saved), "{busy:?}");
        }
        saved.put_off(NOW);
        assert!(!should_show_popup(calm, &saved));
    }

    #[test]
    fn asked_for_it_opens_even_when_put_off_but_never_while_locked() {
        let mut saved = Saved::default();
        let asked = Moment {
            locked: false,
            dnd: true,
            visible: true,
            active: false,
            popup_open: false,
            card_open: true,
            installing: true,
            requested: true,
        };
        assert!(!should_show_popup(asked, &saved));
        saved.succeeded(version("0.6.0"), true, NOW);
        saved.put_off(NOW);
        assert!(should_show_popup(asked, &saved));
        let locked = Moment {
            locked: true,
            ..asked
        };
        assert!(!should_show_popup(locked, &saved));
    }
}
