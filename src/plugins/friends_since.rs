//! Show since when you've been friends with someone (Vencord: FriendsSince).
//!
//! Vencord adds a section to profiles. Here a line "Friends since 4 March 2021" is added under their
//! About Me as your client receives the profile, so you see it wherever their profile opens. The date is
//! the one Discord keeps for the friendship; nobody else sees the line.

use super::{Cx, Dispatch, Info, Plugin, add_profile_line, profile_route_user};
use crate::config::Config;
use crate::val::Val;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct FriendsSince {
    /// Friend → when the friendship started (as Discord writes it, ISO 8601).
    since: Mutex<HashMap<u64, String>>,
}

pub fn friends_line(since: &str) -> Option<String> {
    let at = chrono::DateTime::parse_from_rfc3339(since).ok()?;
    Some(format!("Friends since {}", at.format("%-d %B %Y")))
}

impl FriendsSince {
    fn learn(&self, r: &Val) {
        let Some(id) = r.id_at(&["id"]).or_else(|| r.id_at(&["user", "id"])) else {
            return;
        };
        let mut since = self.since.lock().unwrap();
        // Type 1 = friend; requests and blocks have dates too, but they aren't friendships.
        match (r.get("type").and_then(Val::as_i64), r.str_at(&["since"])) {
            (Some(1), Some(s)) => {
                since.insert(id, s.to_string());
            }
            _ => {
                since.remove(&id);
            }
        }
    }
}

impl Plugin for FriendsSince {
    fn info(&self) -> Info {
        Info {
            id: "friends_since",
            vencord: "FriendsSince",
            about: "Friends' profiles show since when you've been friends",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.friends_since.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        match d.event() {
            Some("READY") => {
                self.since.lock().unwrap().clear();
                for r in d
                    .payload
                    .at(&["d", "relationships"])
                    .map(Val::as_list)
                    .unwrap_or_default()
                {
                    self.learn(r);
                }
            }
            Some("RELATIONSHIP_ADD" | "RELATIONSHIP_UPDATE") => {
                if let Some(r) = d.payload.get("d") {
                    self.learn(r);
                }
            }
            Some("RELATIONSHIP_REMOVE") => {
                if let Some(id) = d.payload.id_at(&["d", "id"]) {
                    self.since.lock().unwrap().remove(&id);
                }
            }
            _ => {}
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, _cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        let Some(user) = profile_route_user(method, route) else {
            return false;
        };
        let Some(line) = self
            .since
            .lock()
            .unwrap()
            .get(&user)
            .and_then(|s| friends_line(s))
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
    use crate::plugins::testing::{World, j};

    #[test]
    fn adds_the_date_to_friends_profiles() {
        let mut w = World::new();
        let p = FriendsSince::default();
        w.dispatch(
            &p,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"relationships":[
                {"id":"2","type":1,"since":"2021-03-04T12:00:00.000000+00:00"},
                {"id":"3","type":2,"since":"2022-01-01T00:00:00+00:00"}]}}"#,
        );
        let mut prof = j(
            r#"{"user":{"id":"2"},"user_profile":{"bio":"hello"},"guild_member_profile":{"bio":""}}"#,
        );
        assert!(p.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
        assert_eq!(
            prof.str_at(&["user_profile", "bio"]),
            Some("hello\n\nFriends since 4 March 2021")
        );
        assert_eq!(prof.str_at(&["guild_member_profile", "bio"]), Some(""));

        let mut blocked = j(r#"{"user_profile":{"bio":""}}"#);
        assert!(!p.on_response(&mut w.cx(), "GET", "/users/3/profile", &mut blocked));

        w.dispatch(
            &p,
            r#"{"op":0,"t":"RELATIONSHIP_REMOVE","d":{"id":"2","type":1}}"#,
        );
        let mut prof = j(r#"{"user_profile":{"bio":""}}"#);
        assert!(!p.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
    }
}
