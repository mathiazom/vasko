use crate::config::Weekday;
use jiff::{civil, tz::TimeZone, ZonedDateTime};
use std::time::Duration;

pub fn join_human_readable(items: &[String]) -> String {
    match items.len() {
        0 => String::new(),
        1 => items[0].clone(),
        _ => format!(
            "{} og {}",
            items[..items.len() - 1].join(", "),
            items[items.len() - 1]
        ),
    }
}

pub fn weekday_to_jiff(weekday: &Weekday) -> civil::Weekday {
    match weekday {
        Weekday::Monday => civil::Weekday::Monday,
        Weekday::Tuesday => civil::Weekday::Tuesday,
        Weekday::Wednesday => civil::Weekday::Wednesday,
        Weekday::Thursday => civil::Weekday::Thursday,
        Weekday::Friday => civil::Weekday::Friday,
        Weekday::Saturday => civil::Weekday::Saturday,
        Weekday::Sunday => civil::Weekday::Sunday,
    }
}

fn from_local_isoywdhm_opt(
    year: i16,
    week: u8,
    weekday: civil::Weekday,
    hour: u8,
    min: u8,
) -> Option<ZonedDateTime> {
    let date = civil::ISOWeekDate::new(year, week.try_into().ok()?, weekday).ok()?;
    let time = civil::Time::new(hour.try_into().ok()?, min.try_into().ok()?, 0, 0).ok()?;
    date.date()
        .to_datetime(time)
        .to_zoned_datetime(TimeZone::system())
        .ok()
}

pub fn from_next_local_isowdhm_opt(
    week: u8,
    weekday: civil::Weekday,
    hour: u8,
    min: u8,
) -> Option<ZonedDateTime> {
    let now = ZonedDateTime::now();
    let current_year = now.year();
    let mut datetime = from_local_isoywdhm_opt(current_year, week, weekday, hour, min)?;
    if week < now.iso_week_date().week() as u8 && datetime <= now {
        datetime = from_local_isoywdhm_opt(current_year + 1, week, weekday, hour, min)?;
    }
    Some(datetime)
}

pub fn duration_until_datetime(date_time: &ZonedDateTime) -> Option<Duration> {
    let until = ZonedDateTime::now().duration_until(date_time);
    if until.as_secs() <= 0 {
        return None;
    }
    Some(Duration::from_secs(until.as_secs() as u64))
}
