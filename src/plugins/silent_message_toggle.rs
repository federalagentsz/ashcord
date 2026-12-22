//! Send messages silently, without pinging anyone's notifications (Vencord: SilentMessageToggle).
//!
//! Vencord adds a button to the chat bar. Here the switch is the plugin itself: while it's on, messages
//! you send are marked silent, the same as starting them with `@silent`. Flip it with
//! `ashcord toggle silent_message_toggle` or the tray. With `auto_disable` (the default, as in Vencord)
//! it turns itself off again after one message.

use super::{Cx, Info, Plugin, Request, message_route_channel};
use crate::config::Config;
use crate::val::Val;

/// Message flag SUPPRESS_NOTIFICATIONS.
const SILENT: i64 = 1 << 12;

pub struct SilentMessageToggle;

fn is_send(method: &str, route: &str) -> bool {
    // Only new messages: an edit can't change notifications that were already sent.
    method == "POST"
        && message_route_channel(route).is_some()
        && route.trim_end_matches('/').ends_with("/messages")
}

pub fn make_silent(body: &mut Val) -> bool {
    let flags = body.get("flags").and_then(Val::as_i64).unwrap_or(0);
    if flags & SILENT != 0 {
        return false;
    }
    body.set("flags", Val::Int(flags | SILENT));
    true
}

impl Plugin for SilentMessageToggle {
    fn info(&self) -> Info {
        Info {
            id: "silent_message_toggle",
            vencord: "SilentMessageToggle",
            about: "A button next to the chat box sends your next message without a notification",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.silent_message_toggle.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        is_send(method, route)
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        if !is_send(&req.method, &req.route) {
            return None;
        }
        let o = &cx.cfg.plugins.silent_message_toggle;
        if o.active {
            req.body_changed |= make_silent(req.body.as_mut()?);
            req.spent = o.auto_disable;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    fn send(body: &str) -> Request {
        Request {
            method: "POST".into(),
            route: "/channels/5/messages".into(),
            body: Some(j(body)),
            ..Default::default()
        }
    }

    #[test]
    fn only_new_messages() {
        assert!(is_send("POST", "/channels/5/messages"));
        assert!(!is_send("PATCH", "/channels/5/messages/6"));
        assert!(!is_send("POST", "/channels/5/messages/6"));
    }

    #[test]
    fn marks_silent_while_the_button_is_on() {
        let mut w = World::new();
        let p = SilentMessageToggle;
        let mut req = send(r#"{"content":"hi","flags":4}"#);
        p.on_request(&mut w.cx(), &mut req);
        assert!(!req.body_changed && !req.spent);

        w.cfg.plugins.silent_message_toggle.active = true;
        p.on_request(&mut w.cx(), &mut req);
        assert!(req.body_changed && req.spent);
        assert_eq!(req.body.unwrap().get("flags"), Some(&Val::Int(4100)));

        w.cfg.plugins.silent_message_toggle.auto_disable = false;
        let mut req = send(r#"{"content":"hi"}"#);
        p.on_request(&mut w.cx(), &mut req);
        assert!(req.body_changed && !req.spent);
    }
}
