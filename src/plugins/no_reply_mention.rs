//! Replies don't ping by default (Vencord: NoReplyMention).
//!
//! Replies you send go out with the "mention" switch off, so the person you reply to isn't pinged.
//! Vencord's exception list needs to know whose message you reply to, which the request doesn't say.

use super::{Cx, Info, Plugin, Request};
use crate::config::Config;
use crate::val::Val;

pub struct NoReplyMention;

fn is_send(method: &str, route: &str) -> bool {
    let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
    method == "POST" && matches!(seg.as_slice(), ["channels", _, "messages"])
}

pub fn unping(body: &mut Val) -> bool {
    if body
        .get("message_reference")
        .is_none_or(|r| matches!(r, Val::Null))
    {
        return false;
    }
    let mut am = match body.get("allowed_mentions") {
        Some(m @ Val::Map(_)) => m.clone(),
        // Without the field Discord pings everything mentioned; keep that, minus the reply.
        _ => Val::from_json(serde_json::json!({ "parse": ["users", "roles", "everyone"] })),
    };
    if am.get("replied_user").and_then(Val::as_bool) == Some(false) {
        return false;
    }
    am.set("replied_user", Val::Bool(false));
    body.set("allowed_mentions", am);
    true
}

impl Plugin for NoReplyMention {
    fn info(&self) -> Info {
        Info {
            id: "no_reply_mention",
            vencord: "NoReplyMention",
            about: "Replies you send don't ping the person you reply to",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.no_reply_mention.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        is_send(method, route)
    }
    fn on_request(&self, _cx: &mut Cx, req: &mut Request) -> Option<u16> {
        if is_send(&req.method, &req.route) {
            let body = req.body.as_mut()?;
            req.body_changed |= unping(body);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::j;

    #[test]
    fn turns_off_reply_ping() {
        let mut b = j(
            r#"{"content":"hi","message_reference":{"message_id":"5"},"allowed_mentions":{"parse":["users"],"replied_user":true}}"#,
        );
        assert!(unping(&mut b));
        assert_eq!(
            b.at(&["allowed_mentions", "replied_user"]),
            Some(&Val::Bool(false))
        );
        assert_eq!(
            b.at(&["allowed_mentions", "parse"])
                .unwrap()
                .as_list()
                .len(),
            1
        );
        let mut b = j(r#"{"content":"hi","message_reference":{"message_id":"5"}}"#);
        assert!(unping(&mut b));
        assert_eq!(
            b.at(&["allowed_mentions", "parse"])
                .unwrap()
                .as_list()
                .len(),
            3
        );
        assert!(!unping(&mut j(r#"{"content":"not a reply"}"#)));
    }
}
