//! The ISO 8601 text of the cells of type `d` (18.17.4 of ECMA-376 Part 1).

use chrono::{NaiveTime, Timelike};
use ironcalc_base::{formatter::dates::ymd_to_serial, types::DateSystem};

const SECONDS_PER_DAY: f64 = 86_400.0;

/// The serial number of a date (`2026-11-06`), a date and time
/// (`2026-11-06T12:00:00.000`) or a time (`12:00:00`, a fraction of a day).
/// None if the text is none of them or the date system does not have the date.
///
/// Keep the wall time when SheetJS appends a final `Z`. Numeric offsets
/// such as `+02:00` are not supported.
pub(super) fn iso_date_to_serial(text: &str, date_system: DateSystem) -> Option<f64> {
    let text = text.strip_suffix('Z').unwrap_or(text);
    match text.split_once('T') {
        Some((date, time)) => Some(parse_date(date, date_system)? + parse_time(time)?),
        None if text.contains(':') => parse_time(text),
        None => parse_date(text, date_system),
    }
}

/// A number of exactly `length` digits
fn parse_digits(text: &str, length: usize) -> Option<u32> {
    if text.len() != length || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// `YYYY-MM-DD`. The parts are not read as a `NaiveDate` because the Excel
/// 1900 system has a 29 February 1900.
fn parse_date(text: &str, date_system: DateSystem) -> Option<f64> {
    let (year, month_day) = text.split_once('-')?;
    let (month, day) = month_day.split_once('-')?;
    let year = parse_digits(year, 4)? as i32;
    let month = parse_digits(month, 2)?;
    let day = parse_digits(day, 2)?;
    let serial = ymd_to_serial(day, month, year, date_system).ok()?;
    Some(serial as f64)
}

/// `hh:mm`, `hh:mm:ss` or `hh:mm:ss.fff`, as a fraction of a day
fn parse_time(text: &str) -> Option<f64> {
    let (hour, minute_second) = text.split_once(':')?;
    let (minute, second) = minute_second
        .split_once(':')
        .unwrap_or((minute_second, "00"));
    let (second, fraction) = match second.split_once('.') {
        Some((second, fraction)) => (second, parse_fraction(fraction)?),
        None => (second, 0.0),
    };
    let time = NaiveTime::from_hms_opt(
        parse_digits(hour, 2)?,
        parse_digits(minute, 2)?,
        parse_digits(second, 2)?,
    )?;
    Some((time.num_seconds_from_midnight() as f64 + fraction) / SECONDS_PER_DAY)
}

/// The digits after the decimal point of the seconds
fn parse_fraction(digits: &str) -> Option<f64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    format!("0.{digits}").parse().ok()
}
