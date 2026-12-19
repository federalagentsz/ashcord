//! Drop new messages from people you blocked (Vencord: NoBlockedMessages).
//!
//! Instead of "1 blocked message", new messages from blocked users never reach your client. Older
//! messages loaded from history still show as blocked: removing them from history pages would make
//! your client think it reached the start of the channel.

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
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        let mut blocked = self.blocked.lock().unwrap();
        let p = &d.payload;
        let is_blocked = |r: &Val| r.get("type").and_then(Val::as_i64) == Some(BLOCKED);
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
                if p.id_at(&["d", "author", "id"])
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
        w.dispatch(&p, r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"relationships":[{"id":"2","type":2},{"id":"3","type":1}]}}"#);
        let msg = |a: &str| {
            format!(r#"{{"op":0,"t":"MESSAGE_CREATE","d":{{"id":"9","author":{{"id":"{a}"}}}}}}"#)
        };
        assert!(w.dispatch(&p, &msg("2")).drop);
        assert!(!w.dispatch(&p, &msg("3")).drop);
        w.dispatch(&p, r#"{"op":0,"t":"RELATIONSHIP_REMOVE","d":{"id":"2"}}"#);
        assert!(!w.dispatch(&p, &msg("2")).drop);
    }
}
