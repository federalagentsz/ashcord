//! See how long someone is timed out for (Vencord: ShowTimeoutDuration), as a line on their server
//! profile. Vencord puts it next to the timeout icon in chat.

use super::{Cx, Info, Plugin, add_profile_line, profile_route_user};
use crate::config::Config;
use crate::val::Val;
use chrono::{DateTime, Local, Utc};

pub struct ShowTimeoutDuration;

fn line(until: &str, now: DateTime<Utc>) -> Option<String> {
    let until = DateTime::parse_from_rfc3339(until).ok()?;
    let min = (until.to_utc() - now).num_minutes() + 1;
    let left = match (min / 1440, min / 60 % 24, min % 60) {
        _ if until <= now => return None,
        (0, 0, m) => format!("{m}m"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, h, _) => format!("{d}d {h}h"),
    };
    let at = until.with_timezone(&Local).format("%-d %b %H:%M");
    Some(format!("Timed out until {at} ({left} left)"))
}

impl Plugin for ShowTimeoutDuration {
    fn info(&self) -> Info {
        Info {
            id: "show_timeout_duration",
            vencord: "ShowTimeoutDuration",
            about: "Server profiles show how long someone is timed out for",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.show_timeout_duration.enabled
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, _cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        if profile_route_user(method, route).is_none() {
            return false;
        }
        let Some(line) = body
            .str_at(&["guild_member", "communication_disabled_until"])
            .and_then(|u| line(u, Utc::now()))
        else {
            return false;
        };
        add_profile_line(body, &line);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down() {
        let now = "2026-12-21T12:00:30Z".parse().unwrap();
        let left = |until| line(until, now).map(|l| l[l.find('(').unwrap()..].to_string());
        assert_eq!(left("2026-12-21T12:05:00+00:00").unwrap(), "(5m left)");
        assert_eq!(left("2026-12-21T14:05:00+00:00").unwrap(), "(2h 5m left)");
        assert_eq!(left("2026-12-23T13:00:30+00:00").unwrap(), "(2d 1h left)");
        assert_eq!(left("2026-12-21T12:00:00+00:00"), None);
    }
}
