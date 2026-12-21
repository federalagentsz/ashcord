//! See which devices someone is on (Vencord: PlatformIndicators).
//!
//! Vencord adds icons next to names. Here profiles get a line "Online on desktop, mobile" under About Me.

use super::{Cx, Dispatch, Info, Plugin, add_profile_line, profile_route_user};
use crate::config::Config;
use crate::val::Val;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct PlatformIndicators {
    on: Mutex<HashMap<u64, String>>,
}

fn devices(client_status: &Val) -> String {
    [
        ("desktop", "desktop"),
        ("web", "web"),
        ("mobile", "mobile"),
        ("embedded", "a console or in-game"),
        ("vr", "VR"),
    ]
    .iter()
    .filter(|(k, _)| client_status.get(k).is_some_and(|v| v.as_str().is_some()))
    .map(|(_, name)| *name)
    .collect::<Vec<_>>()
    .join(", ")
}

impl Plugin for PlatformIndicators {
    fn info(&self) -> Info {
        Info {
            id: "platform_indicators",
            vencord: "PlatformIndicators",
            about: "Profiles show which devices someone is online on",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.platform_indicators.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        if !matches!(
            d.event(),
            Some(
                "READY_SUPPLEMENTAL"
                    | "PRESENCE_UPDATE"
                    | "GUILD_CREATE"
                    | "GUILD_MEMBERS_CHUNK"
                    | "GUILD_MEMBER_LIST_UPDATE"
            )
        ) {
            return;
        }
        let mut on = self.on.lock().unwrap();
        if d.event() == Some("READY_SUPPLEMENTAL") {
            on.clear();
        }
        let Some(data) = d.data() else { return };
        data.walk_maps(&mut |m| {
            let user = m.id_at(&["user", "id"]).or_else(|| m.id_at(&["user_id"]));
            if let (Some(user), Some(status)) = (user, m.get("client_status")) {
                match devices(status) {
                    s if s.is_empty() => on.remove(&user),
                    s => on.insert(user, s),
                };
            }
        });
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, _cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        let on = self.on.lock().unwrap();
        let Some(devices) = profile_route_user(method, route).and_then(|u| on.get(&u)) else {
            return false;
        };
        add_profile_line(body, &format!("Online on {devices}"));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn follows_presences() {
        let mut w = World::new();
        let p = PlatformIndicators::default();
        w.dispatch(
            &p,
            r#"{"op":0,"t":"READY_SUPPLEMENTAL","d":{"merged_presences":{"guilds":[[]],
                "friends":[{"user_id":"2","client_status":{"mobile":"idle","desktop":"online"}}]}}}"#,
        );
        let mut prof = j(r#"{"user_profile":{"bio":""}}"#);
        assert!(p.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
        assert_eq!(
            prof.str_at(&["user_profile", "bio"]),
            Some("Online on desktop, mobile")
        );
        w.dispatch(
            &p,
            r#"{"op":0,"t":"PRESENCE_UPDATE","d":{"user":{"id":"2"},"status":"offline","client_status":{}}}"#,
        );
        assert!(!p.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
    }
}
