//! Send messages silently, without pinging anyone's notifications (Vencord: SilentMessageToggle).
//!
//! Vencord adds a button to the chat bar. Here the switch is the plugin itself: while it's on, messages
//! you send are marked silent, the same as starting them with `@silent`. Flip it with
//! `ashcord toggle silent_message_toggle` or the tray. With `auto_disable` (the default, as in Vencord)
//! it turns itself off again after one message.

use super::{Cx, Info, Plugin, Request, message_route_channel};
use crate::config::Config;
use crate::val::Val;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Message flag SUPPRESS_NOTIFICATIONS.
const SILENT: i64 = 1 << 12;

#[derive(Default)]
pub struct SilentMessageToggle {
    /// When the switch turned itself off. The config file is re-read every two seconds, so for a
    /// moment after that the old config (switch on) is still the one in use.
    spent: Mutex<Option<Instant>>,
}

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
            about: "While on, messages you send don't notify anyone",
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
        let auto = cx.cfg.plugins.silent_message_toggle.auto_disable;
        let mut spent = self.spent.lock().unwrap();
        if auto && spent.is_some_and(|t| t.elapsed() < Duration::from_secs(5)) {
            return None;
        }
        let body = req.body.as_mut()?;
        req.body_changed |= make_silent(body);
        if auto {
            *spent = Some(Instant::now());
            let path = &cx.paths.config;
            let res = Config::load(path).and_then(|mut c| {
                c.plugins.silent_message_toggle.enabled = false;
                c.save(path)
            });
            match res {
                Ok(()) => tracing::info!("silent_message_toggle: sent one silent message, now off"),
                Err(e) => {
                    tracing::warn!("silent_message_toggle: couldn't switch itself off: {e:#}")
                }
            }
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
            body_changed: false,
            reply: None,
        }
    }

    #[test]
    fn only_new_messages() {
        assert!(is_send("POST", "/channels/5/messages"));
        assert!(!is_send("PATCH", "/channels/5/messages/6"));
        assert!(!is_send("POST", "/channels/5/messages/6"));
    }

    #[test]
    fn marks_silent_and_switches_off() {
        let mut w = World::new();
        w.cfg.plugins.silent_message_toggle.enabled = true;
        w.cfg.save(&w.paths.config).unwrap();
        let p = SilentMessageToggle::default();

        let mut req = send(r#"{"content":"hi","flags":0}"#);
        p.on_request(&mut w.cx(), &mut req);
        assert!(req.body_changed);
        assert_eq!(req.body.unwrap().get("flags"), Some(&Val::Int(4096)));
        assert!(
            !Config::load(&w.paths.config)
                .unwrap()
                .plugins
                .silent_message_toggle
                .enabled
        );

        // The next message, sent before the config reload, isn't silenced.
        let mut req = send(r#"{"content":"again"}"#);
        p.on_request(&mut w.cx(), &mut req);
        assert!(!req.body_changed);

        // Without auto_disable every message is silent; other flags are kept.
        w.cfg.plugins.silent_message_toggle.auto_disable = false;
        let mut req = send(r#"{"content":"x","flags":4}"#);
        p.on_request(&mut w.cx(), &mut req);
        assert_eq!(req.body.unwrap().get("flags"), Some(&Val::Int(4100)));
        std::fs::remove_dir_all(&w.paths.data).ok();
    }
}
