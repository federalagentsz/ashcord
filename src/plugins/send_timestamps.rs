//! Turn times you write in backticks into Discord timestamps (Vencord: SendTimestamps).
//!
//! `` `17:30` ``, `` `5:30pm` `` or `` `12:00 AM` `` in a message you send becomes `<t:…:t>`, which every
//! reader sees in their own time zone. The time is read in your computer's time zone; a time that has
//! already passed today means tomorrow. The date picker
//! is in `src/client/plugins.js`.

use super::{Cx, Info, Plugin, Request, message_route_channel, outgoing_text};
use crate::config::Config;
use crate::val::Val;
use chrono::{DateTime, Days, Local, NaiveTime, TimeZone};
use regex::{Captures, Regex};
use std::sync::LazyLock;

pub struct SendTimestamps;

static TIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)`(\d{1,2}):(\d{2}) ?(am|pm)?`").unwrap());

/// Hour and minute of a written time, or `None` if it isn't one (`25:00`, `13:00 PM`).
fn clock(h: u32, m: u32, ampm: Option<&str>) -> Option<(u32, u32)> {
    if m > 59 {
        return None;
    }
    let h = match ampm.map(str::to_ascii_lowercase).as_deref() {
        Some(_) if h > 12 => return None,
        Some("am") => h % 12,
        Some(_) => h % 12 + 12,
        // `24:00` is midnight.
        None if h == 24 && m == 0 => 0,
        None if h > 23 => return None,
        None => h,
    };
    Some((h, m))
}

/// The next time the clock shows `h:m` (today, or tomorrow if that's passed), as a Unix timestamp.
fn next_at<Tz: TimeZone>(now: &DateTime<Tz>, h: u32, m: u32) -> Option<i64> {
    let time = NaiveTime::from_hms_opt(h, m, 0)?;
    let today = now.date_naive();
    // Tomorrow can be 23 or 25 hours away across a DST change, so step the calendar date.
    for day in [today, today.checked_add_days(Days::new(1))?] {
        let Some(at) = now
            .timezone()
            .from_local_datetime(&day.and_time(time))
            .earliest()
        else {
            continue; // That time doesn't exist that day (clocks jumped forward).
        };
        if at.timestamp() >= now.timestamp() {
            return Some(at.timestamp());
        }
    }
    None
}

pub fn replace_times<Tz: TimeZone>(content: &str, now: &DateTime<Tz>) -> String {
    TIME.replace_all(content, |c: &Captures| {
        let (Ok(h), Ok(m)) = (c[1].parse(), c[2].parse()) else {
            return c[0].to_string();
        };
        clock(h, m, c.get(3).map(|x| x.as_str()))
            .and_then(|(h, m)| next_at(now, h, m))
            .map(|t| format!("<t:{t}:t>"))
            .unwrap_or_else(|| c[0].to_string())
    })
    .into_owned()
}

impl Plugin for SendTimestamps {
    fn info(&self) -> Info {
        Info {
            id: "send_timestamps",
            vencord: "SendTimestamps",
            about: "A button inserts a time that everyone sees in their own time zone; `17:30` in backticks works too",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.send_timestamps.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        matches!(method, "POST" | "PATCH") && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (body, text) = outgoing_text(req)?;
        if !cx.cfg.plugins.send_timestamps.replace_times || !text.contains('`') {
            return None;
        }
        let fixed = replace_times(&text, &Local::now());
        if fixed != text {
            body.set("content", Val::Str(fixed));
            req.body_changed = true;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, Utc};

    fn at(rfc3339: &str) -> DateTime<FixedOffset> {
        DateTime::parse_from_rfc3339(rfc3339).unwrap()
    }

    #[test]
    fn reads_times_like_vencord() {
        assert_eq!(clock(12, 0, None), Some((12, 0)));
        assert_eq!(clock(24, 0, None), Some((0, 0)));
        assert_eq!(clock(24, 1, None), None);
        assert_eq!(clock(12, 0, Some("AM")), Some((0, 0)));
        assert_eq!(clock(12, 0, Some("pm")), Some((12, 0)));
        assert_eq!(clock(0, 13, Some("PM")), Some((12, 13)));
        assert_eq!(clock(5, 30, Some("pm")), Some((17, 30)));
        assert_eq!(clock(13, 0, Some("pm")), None);
        assert_eq!(clock(9, 60, None), None);
    }

    #[test]
    fn later_today_or_tomorrow() {
        // 10:00 at UTC+2.
        let now = at("2026-12-18T10:00:00+02:00");
        let later = at("2026-12-18T17:30:00+02:00").timestamp();
        let tomorrow = at("2026-12-19T09:00:00+02:00").timestamp();
        assert_eq!(
            replace_times("meet at `17:30` or `5:30 PM`?", &now),
            format!("meet at <t:{later}:t> or <t:{later}:t>?")
        );
        assert_eq!(replace_times("`9:00am`", &now), format!("<t:{tomorrow}:t>"));
        // Not times, or not in backticks: left alone.
        assert_eq!(
            replace_times("`25:00` 17:30 `abc`", &now),
            "`25:00` 17:30 `abc`"
        );
        let utc = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(
            replace_times("`00:00`", &utc),
            format!("<t:{}:t>", utc.timestamp())
        );
    }
}
