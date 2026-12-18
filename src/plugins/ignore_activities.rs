//! Keep chosen activities out of your status (Vencord: IgnoreActivities).
//!
//! Applies to your status only; you still see your own activities in Discord. Hide whole kinds
//! (playing, streaming, listening, watching, competing) or single activities by application ID or name.
//! `always_show` keeps an activity even when its kind is hidden (Vencord's whitelist). Your custom
//! status is never touched. Changes apply at once: Ashcord re-sends your status when the config changes.

use super::{Cx, Info, Plugin};
use crate::config::{self, Config};
use crate::val::Val;

pub struct IgnoreActivities;

fn listed(list: &[String], a: &Val) -> bool {
    let id = a.id_at(&["application_id"]).map(|i| i.to_string());
    let name = a.str_at(&["name"]);
    list.iter()
        .map(|s| s.trim())
        .any(|s| id.as_deref() == Some(s) || name.is_some_and(|n| n.eq_ignore_ascii_case(s)))
}

pub fn ignored(o: &config::IgnoreActivities, a: &Val) -> bool {
    if listed(&o.hide, a) {
        return true;
    }
    let by_kind = match a.get("type").and_then(Val::as_i64) {
        Some(0) => o.ignore_playing,
        Some(1) => o.ignore_streaming,
        Some(2) => o.ignore_listening,
        Some(3) => o.ignore_watching,
        Some(5) => o.ignore_competing,
        _ => false, // 4 = custom status
    };
    by_kind && !listed(&o.always_show, a)
}

/// Drop ignored activities from a presence update (op 3). Returns true if any were dropped.
pub fn filter(o: &config::IgnoreActivities, payload: &mut Val) -> bool {
    if payload.get("op").and_then(Val::as_i64) != Some(3) {
        return false;
    }
    let Some(list) = payload
        .get_mut("d")
        .and_then(|d| d.get_mut("activities"))
        .and_then(Val::as_list_mut)
    else {
        return false;
    };
    let before = list.len();
    list.retain(|a| !ignored(o, a));
    list.len() != before
}

impl Plugin for IgnoreActivities {
    fn info(&self) -> Info {
        Info {
            id: "ignore_activities",
            vencord: "IgnoreActivities",
            about: "Keep chosen activities (or whole kinds) out of your status",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.ignore_activities.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_send(&self, cx: &mut Cx, payload: &mut Val) -> bool {
        filter(&cx.cfg.plugins.ignore_activities, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::j;

    fn presence() -> Val {
        j(r#"{"op":3,"d":{"status":"online","activities":[
            {"type":4,"name":"Custom Status","state":"hi"},
            {"type":0,"name":"Counter-Strike 2","application_id":"1158877933042143272"},
            {"type":0,"name":"Visual Studio Code","application_id":"383226320970055681"},
            {"type":2,"name":"Spotify"}]}}"#)
    }

    fn names(p: &Val) -> Vec<String> {
        p.at(&["d", "activities"])
            .unwrap()
            .as_list()
            .iter()
            .filter_map(|a| a.str_at(&["name"]).map(str::to_string))
            .collect()
    }

    #[test]
    fn hides_by_kind_name_and_id() {
        let mut o = config::IgnoreActivities {
            enabled: true,
            ignore_playing: true,
            always_show: vec!["383226320970055681".into()],
            hide: vec!["spotify".into()],
            ..Default::default()
        };
        let mut p = presence();
        assert!(filter(&o, &mut p));
        assert_eq!(names(&p), ["Custom Status", "Visual Studio Code"]);

        o.ignore_playing = false;
        o.hide = vec!["1158877933042143272".into()];
        let mut p = presence();
        assert!(filter(&o, &mut p));
        assert_eq!(
            names(&p),
            ["Custom Status", "Visual Studio Code", "Spotify"]
        );

        let mut hb = j(r#"{"op":1,"d":5}"#);
        assert!(!filter(&o, &mut hb));
    }
}
