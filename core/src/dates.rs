//! Dates from `.nfo` files and from Syncthing's index, as text or as seconds.

pub fn is_date(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
}

fn is_time(text: &str) -> bool {
    text.len() == 8
        && text.bytes().enumerate().all(|(i, b)| if i == 2 || i == 5 { b == b':' } else { b.is_ascii_digit() })
}

/// `YYYY-MM-DD HH:MM:SS`, or "" when unknown.
pub fn timestamp(text: &str) -> String {
    let text = text.trim();
    let Some(day) = text.get(..10).filter(|d| is_date(d) && *d >= "1900") else {
        return String::new();
    };
    let time = text.get(11..19).filter(|t| is_time(t)).unwrap_or("00:00:00");
    format!("{day} {time}")
}

/// Seconds since 1970 of an RFC 3339 date: the same whatever time zone it is written in.
pub fn seconds(text: &str) -> Option<i64> {
    let (day, time) = (text.get(..10).filter(|d| is_date(d))?, text.get(11..19).filter(|t| is_time(t))?);
    let number = |part: &str| part.parse::<i64>().ok();
    let (year, month, date) = (number(&day[..4])?, number(&day[5..7])?, number(&day[8..])?);
    let zone = text[19..].trim_start_matches(|c: char| c == '.' || c.is_ascii_digit());
    let offset = match *zone.as_bytes().first()? {
        b'Z' => 0,
        sign @ (b'+' | b'-') => {
            let minutes = number(zone.get(1..3)?)? * 60 + number(zone.get(4..6)?)?;
            if sign == b'-' {
                -minutes
            } else {
                minutes
            }
        }
        _ => return None,
    };
    // Days in the proleptic Gregorian calendar, years starting in March.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    let days = 365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + date - 1 - 719_468;
    let clock = number(&time[..2])? * 3600 + number(&time[3..5])? * 60 + number(&time[6..])?;
    Some(days * 86_400 + clock - offset * 60)
}
