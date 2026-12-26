//! The browser's time zone, which pages send as `tz` when they ask for days or months, like `America/Toronto`.

use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;

/// Whether `name` is a time zone.
pub fn exists(name: &str) -> bool {
    TimeZone::get(name).is_ok()
}

/// The time zone called `name`; UTC without one, or when it's unknown.
pub fn named(name: Option<&str>) -> TimeZone {
    name.and_then(|name| TimeZone::get(name).ok()).unwrap_or(TimeZone::UTC)
}

/// When the day starts there; `None` for the dates that the calendar can't hold.
pub fn start_of(day: Date, time_zone: &TimeZone) -> Option<Timestamp> {
    Some(day.to_zoned_datetime(time_zone.clone()).ok()?.timestamp())
}
