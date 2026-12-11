//! A UTC time `YYYY-MM-DDTHH:MM:SSZ` as seconds since 1970-01-01T00:00:00Z: the form of a savings line's time.
//! Tested by utc_seconds_tests; since_cutoff_tests covers the date part through `--since YYYY-MM-DD`.

/// Exactly that form, every field digits: a month 1-12, a day within its month (February has 29 days in a year
/// divisible by 4, except a century not divisible by 400), hours 0-23, minutes and seconds 0-59. Anything else is
/// None. A time before 1970 is negative.
pub fn utc_seconds(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() != 20 || [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':'), (19, b'Z')]
        .iter()
        .any(|&(at, mark)| bytes[at] != mark)
    {
        return None;
    }
    let field = |from: usize, to: usize| {
        let part = text.get(from..to)?;
        part.bytes().all(|b| b.is_ascii_digit()).then(|| part.parse::<i64>().ok())?
    };
    let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    if !(1..=12).contains(&month) || day < 1 || day > days_in_month(year, month) {
        return None;
    }
    if hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second)
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Howard Hinnant's days_from_civil: days since 1970-01-01, counting 400-year eras from 0000-03-01 so the leap day
/// ends each year. For January and February of year 0000 the shifted year is -1, so the era takes div_euclid.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
