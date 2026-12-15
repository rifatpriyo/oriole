// Wall-clock time: deadlines that survive sleep, and times as Windows writes them.
//
// A plain sleep can stop counting while the PC is asleep. `Timer` waits in
// short steps and compares with the clock each time, so a deadline that passed
// during sleep is acted on within a few seconds of waking.

use std::{
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const STEP: Duration = Duration::from_secs(5);

/// Milliseconds since the Unix epoch, as JavaScript counts them.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_millis() as u64)
}

pub fn minutes(minutes: u32) -> u64 {
    u64::from(minutes) * 60_000
}

/// One pending deadline. Starting it again, or cancelling it, drops the last one.
#[derive(Default)]
pub struct Timer(Arc<AtomicU64>);

impl Timer {
    pub fn cancel(&self) {
        self.0.fetch_add(1, Ordering::AcqRel);
    }

    /// Runs `action` on its own thread once the clock reaches `deadline`.
    pub fn start(&self, deadline: u64, action: impl FnOnce() + Send + 'static) {
        let current = Arc::clone(&self.0);
        let mine = current.fetch_add(1, Ordering::AcqRel) + 1;
        std::thread::spawn(move || {
            loop {
                if current.load(Ordering::Acquire) != mine {
                    return;
                }
                let left = deadline.saturating_sub(now());
                if left == 0 {
                    break;
                }
                std::thread::sleep(STEP.min(Duration::from_millis(left)));
            }
            // A cancel that arrived just now still wins.
            if current
                .compare_exchange(mine, mine + 1, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                action();
            }
        });
    }
}

/// 8:00 tomorrow, local time.
pub fn tomorrow_morning() -> Option<u64> {
    #[cfg(windows)]
    {
        windows::tomorrow_at(8)
    }
    #[cfg(target_os = "macos")]
    {
        macos::tomorrow_at(8)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

/// Times as Windows writes them, for what the shell counts down to. One call
/// covers the whole dial, so turning it never waits for an answer.
#[tauri::command]
pub fn clock_labels(times: Vec<u64>) -> Vec<String> {
    times.into_iter().take(100).map(short_time).collect()
}

/// A time of day as Windows' regional settings write it, such as "3:45 PM".
pub fn short_time(time: u64) -> String {
    #[cfg(windows)]
    if let Some(text) = windows::short_time(time) {
        return text;
    }
    #[cfg(target_os = "macos")]
    return macos::short_time(time);
    #[cfg(not(target_os = "macos"))]
    {
        let minutes = time / 60_000 % (24 * 60);
        format!("{:02}:{:02}", minutes / 60, minutes % 60)
    }
}

#[cfg(target_os = "macos")]
mod macos;

#[cfg(windows)]
mod windows {
    use std::ptr::null;

    use windows_sys::Win32::{
        Foundation::{FILETIME, SYSTEMTIME},
        Globalization::{GetTimeFormatEx, TIME_NOSECONDS},
        System::{
            SystemInformation::GetLocalTime,
            Time::{
                FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime,
                TzSpecificLocalTimeToSystemTime,
            },
        },
    };

    /// FILETIME counts 100 ns ticks from 1601; this is 1970 on that scale.
    const UNIX_EPOCH_TICKS: u64 = 116_444_736_000_000_000;
    const TICKS_PER_MS: u64 = 10_000;
    const TICKS_PER_DAY: u64 = 24 * 60 * 60 * 1000 * TICKS_PER_MS;

    fn to_ticks(time: &SYSTEMTIME) -> Option<u64> {
        let mut file = FILETIME::default();
        (unsafe { SystemTimeToFileTime(time, &mut file) } != 0)
            .then(|| u64::from(file.dwHighDateTime) << 32 | u64::from(file.dwLowDateTime))
    }

    fn from_ticks(ticks: u64) -> Option<SYSTEMTIME> {
        let file = FILETIME {
            dwLowDateTime: ticks as u32,
            dwHighDateTime: (ticks >> 32) as u32,
        };
        let mut time = SYSTEMTIME::default();
        (unsafe { FileTimeToSystemTime(&file, &mut time) } != 0).then_some(time)
    }

    pub(super) fn tomorrow_at(hour: u16) -> Option<u64> {
        let mut today = SYSTEMTIME::default();
        unsafe { GetLocalTime(&mut today) };
        // Only the date matters here, so the clock change never gets in the way.
        let next = from_ticks(to_ticks(&today)? + TICKS_PER_DAY)?;
        let local = SYSTEMTIME {
            wHour: hour,
            wMinute: 0,
            wSecond: 0,
            wMilliseconds: 0,
            ..next
        };
        let mut universal = SYSTEMTIME::default();
        if unsafe { TzSpecificLocalTimeToSystemTime(null(), &local, &mut universal) } == 0 {
            return None;
        }
        Some(to_ticks(&universal)?.checked_sub(UNIX_EPOCH_TICKS)? / TICKS_PER_MS)
    }

    pub(super) fn short_time(time: u64) -> Option<String> {
        let universal = from_ticks(time.checked_mul(TICKS_PER_MS)? + UNIX_EPOCH_TICKS)?;
        let mut local = SYSTEMTIME::default();
        let mut text = [0u16; 80];
        let length = unsafe {
            if SystemTimeToTzSpecificLocalTime(null(), &universal, &mut local) == 0 {
                return None;
            }
            // No locale name means the person's own regional settings.
            GetTimeFormatEx(
                null(),
                TIME_NOSECONDS,
                &local,
                null(),
                text.as_mut_ptr(),
                text.len() as i32,
            )
        };
        // The length counts the final NUL.
        let length = usize::try_from(length).ok()?.checked_sub(1)?;
        Some(String::from_utf16_lossy(&text[..length]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn a_timer_fires_once_and_only_for_its_latest_deadline() {
        let timer = Timer::default();
        let (sender, fired) = mpsc::channel();
        let replaced = sender.clone();
        timer.start(now() + 40, move || replaced.send("replaced").unwrap());
        let latest = sender.clone();
        timer.start(now() + 60, move || latest.send("latest").unwrap());
        assert_eq!(fired.recv_timeout(Duration::from_secs(5)), Ok("latest"));
        assert!(fired.recv_timeout(Duration::from_millis(150)).is_err());

        timer.start(now() + 40, move || sender.send("cancelled").unwrap());
        timer.cancel();
        assert!(fired.recv_timeout(Duration::from_millis(150)).is_err());
    }

    #[cfg(any(windows, target_os = "macos"))]
    #[test]
    fn tomorrow_morning_is_within_the_next_day_and_a_half() {
        let ahead = tomorrow_morning().unwrap() - now();
        // From 7 to 33 hours: 8:00 is 8 hours after midnight, give or take a clock change.
        assert!((minutes(7 * 60)..=minutes(33 * 60)).contains(&ahead));
        assert!(!short_time(now()).is_empty());
    }
}
