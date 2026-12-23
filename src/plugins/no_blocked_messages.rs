//! Drop new messages from people you blocked (Vencord: NoBlockedMessages).
//!
//! New messages from people you blocked (or ignore) never reach your client. Older ones, loaded from
//! history, stay: without them your client would think it reached the start of the channel. Their
//! "1 blocked message" lines are hidden in `src/client/tweaks.js`.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::Config;
use crate::val::Val;
use std::collections::HashSet;
use std::sync::Mutex;

#[derive(Default)]
pub struct NoBlockedMessages {
    blocked: Mutex<HashSet<u64>>,
}

/// Relationship type BLOCKED.
const BLOCKED: i64 = 2;

/// Whether someone is blocked, or ignored if that counts too.
fn unwanted(r: &Val, ignored: bool) -> bool {
    r.get("type").and_then(Val::as_i64) == Some(BLOCKED)
        || (ignored && r.get("user_ignored").and_then(Val::as_bool) == Some(true))
}

impl Plugin for NoBlockedMessages {
    fn info(&self) -> Info {
        Info {
            id: "no_blocked_messages",
            vencord: "NoBlockedMessages",
            about: "New messages from blocked users don't show at all",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.no_blocked_messages.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let mut blocked = self.blocked.lock().unwrap();
        let p = &d.payload;
        let o = &cx.cfg.plugins.no_blocked_messages;
        let is_blocked = |r: &Val| unwanted(r, o.ignored_users);
        match d.event() {
            Some("READY") => {
                *blocked = p
                    .at(&["d", "relationships"])
                    .map(Val::as_list)
                    .unwrap_or_default()
                    .iter()
                    .filter(|r| is_blocked(r))
                    .filter_map(|r| r.id_at(&["id"]))
                    .collect();
            }
            Some("RELATIONSHIP_ADD" | "RELATIONSHIP_UPDATE") => {
                if let (Some(r), Some(id)) = (p.get("d"), p.id_at(&["d", "id"])) {
                    if is_blocked(r) {
                        blocked.insert(id);
                    } else {
                        blocked.remove(&id);
                    }
                }
            }
            Some("RELATIONSHIP_REMOVE") => {
                if let Some(id) = p.id_at(&["d", "id"]) {
                    blocked.remove(&id);
                }
            }
            Some("MESSAGE_CREATE")
                if o.drop_new
                    && p.id_at(&["d", "author", "id"])
                        .is_some_and(|a| blocked.contains(&a)) =>
            {
                d.drop = true;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn drops_blocked_authors() {
        let mut w = World::new();
        let p = NoBlockedMessages::default();
        w.dispatch(&p, r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"relationships":[{"id":"2","type":2},{"id":"3","type":1},{"id":"4","type":0,"user_ignored":true}]}}"#);
        let msg = |a: &str| {
            format!(r#"{{"op":0,"t":"MESSAGE_CREATE","d":{{"id":"9","author":{{"id":"{a}"}}}}}}"#)
        };
        assert!(w.dispatch(&p, &msg("2")).drop);
        assert!(!w.dispatch(&p, &msg("3")).drop);
        assert!(w.dispatch(&p, &msg("4")).drop);
        w.dispatch(&p, r#"{"op":0,"t":"RELATIONSHIP_REMOVE","d":{"id":"2"}}"#);
        assert!(!w.dispatch(&p, &msg("2")).drop);
    }
}
