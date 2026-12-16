// The same two answers from macOS: the calendar knows about clock changes, and
// the date formatter follows Settings → General → Language & Region and the
// 24-hour time switch.

use objc2_foundation::{
    NSCalendar, NSCalendarOptions, NSCalendarUnit, NSDate, NSDateFormatter, NSDateFormatterStyle,
    NSLocale, NSTimeZone,
};

pub(super) fn tomorrow_at(hour: isize) -> Option<u64> {
    // The time zone is cached until asked to look again, as after a journey.
    NSTimeZone::resetSystemTimeZone();
    let calendar = NSCalendar::currentCalendar();
    let next_day = calendar.dateByAddingUnit_value_toDate_options(
        NSCalendarUnit::Day,
        1,
        &NSDate::now(),
        NSCalendarOptions::empty(),
    )?;
    let morning = calendar.dateBySettingHour_minute_second_ofDate_options(
        hour,
        0,
        0,
        &next_day,
        NSCalendarOptions::empty(),
    )?;
    let milliseconds = (morning.timeIntervalSince1970() * 1000.0).round();
    (milliseconds > 0.0).then_some(milliseconds as u64)
}

pub(super) fn short_time(time: u64) -> String {
    NSTimeZone::resetSystemTimeZone();
    let formatter = NSDateFormatter::new();
    // Follows a change in System Settings while oriole runs.
    formatter.setLocale(Some(&NSLocale::autoupdatingCurrentLocale()));
    formatter.setTimeStyle(NSDateFormatterStyle::ShortStyle);
    formatter.setDateStyle(NSDateFormatterStyle::NoStyle);
    let date = NSDate::dateWithTimeIntervalSince1970(time as f64 / 1000.0);
    formatter.stringFromDate(&date).to_string()
}
