//! One notification per DM until you read it (Vencord: OnePingPerDM).
//!
//! When someone sends several messages in a DM or group DM before you read it, only the first one
//! notifies you; the rest arrive as silent messages. Reading the conversation (or replying) resets it.
//! With `allow_mentions`, messages that @mention you always notify.

use super::{Cx, Dispatch, Info, Plugin, Request};
use crate::config::Config;
use crate::val::Val;
use std::collections::HashSet;
use std::sync::Mutex;

/// Message flag SUPPRESS_NOTIFICATIONS.
const SILENT: i64 = 1 << 12;

#[derive(Default)]
pub struct OnePingPerDm {
    /// DMs with a message you were notified about and haven't read yet.
    pinged: Mutex<HashSet<u64>>,
}

impl Plugin for OnePingPerDm {
    fn info(&self) -> Info {
        Info {
            id: "one_ping_per_dm",
            vencord: "OnePingPerDM",
            about: "Only the first unread message in a DM notifies you",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.one_ping_per_dm.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    /// Reading (ack) or writing in a DM resets it.
    fn on_request(&self, _cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let seg: Vec<&str> = req.route.trim_matches('/').split('/').collect();
        if let ("POST", ["channels", id, "messages", ..]) = (req.method.as_str(), seg.as_slice())
            && let Ok(id) = id.parse::<u64>()
        {
            self.pinged.lock().unwrap().remove(&id);
        }
        None
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let mut pinged = self.pinged.lock().unwrap();
        match d.event() {
            Some("MESSAGE_ACK") => {
                if let Some(c) = d.payload.id_at(&["d", "channel_id"]) {
                    pinged.remove(&c);
                }
            }
            Some("MESSAGE_CREATE") => {
                let p = &d.payload;
                let Some(c) = p.id_at(&["d", "channel_id"]) else {
                    return;
                };
                if p.at(&["d", "guild_id"]).is_some()
                    || cx.account.is_me(p.id_at(&["d", "author", "id"]))
                {
                    return;
                }
                let me = cx.account.user_id;
                let mentions_me = p.at(&["d", "mentions"]).is_some_and(|m| {
                    m.as_list()
                        .iter()
                        .any(|u| u.id_at(&["id"]) == me && me.is_some())
                });
                let o = &cx.cfg.plugins.one_ping_per_dm;
                let everyone =
                    p.at(&["d", "mention_everyone"]).and_then(Val::as_bool) == Some(true);
                let group = cx.account.group_names.contains_key(&c);
                if (o.allow_mentions && mentions_me)
                    || (o.allow_everyone && everyone)
                    || o.channels == if group { "user" } else { "group" }
                {
                    return;
                }
                if pinged.insert(c) {
                    return; // The first one notifies.
                }
                let Some(m) = d.data() else { return };
                let flags = m.get("flags").and_then(Val::as_i64).unwrap_or(0);
                m.set("flags", Val::Int(flags | SILENT));
                d.changed = true;
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    const MSG: &str = r#"{"op":0,"t":"MESSAGE_CREATE","d":{"id":"9","channel_id":"50","author":{"id":"2"},"flags":0,"mentions":[]}}"#;

    #[test]
    fn only_first_pings_until_read() {
        let mut w = World::new();
        w.account.user_id = Some(1);
        let p = OnePingPerDm::default();
        assert!(!w.dispatch(&p, MSG).changed);
        let second = w.dispatch(&p, MSG);
        assert_eq!(second.payload.at(&["d", "flags"]), Some(&Val::Int(SILENT)));
        let mut ack = Request {
            method: "POST".into(),
            route: "/channels/50/messages/9/ack".into(),
            body: None,
            ..Default::default()
        };
        p.on_request(&mut w.cx(), &mut ack);
        assert!(!w.dispatch(&p, MSG).changed);
        // So are DMs with one person, when it's only for groups.
        w.cfg.plugins.one_ping_per_dm.channels = "group".into();
        assert!(!w.dispatch(&p, MSG).changed);
        w.cfg.plugins.one_ping_per_dm.channels = "both".into();
        // Servers are left alone.
        assert!(
            !w.dispatch(
                &p,
                &MSG.replace(
                    r#""channel_id":"50""#,
                    r#""channel_id":"51","guild_id":"7""#
                )
            )
            .changed
        );
    }
}
