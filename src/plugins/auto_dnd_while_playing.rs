//! Do Not Disturb while you play (Vencord: AutoDNDWhilePlaying).
//!
//! While your status lists a game, it's sent as `status` (DND by default) instead of online or idle.
//! When the game closes, your next status update goes out as you set it. Invisible is left alone.
//! Vencord changes your Discord setting itself; Ashcord changes what others see, so your own client
//! still shows your usual status and doesn't mute its own notifications.

use super::{Cx, Info, Plugin, presence};
use crate::config::Config;
use crate::val::Val;

pub struct AutoDndWhilePlaying;

pub fn apply(status: &str, payload: &mut Val) -> bool {
    let Some(d) = presence(payload) else {
        return false;
    };
    let playing = d.get("activities").is_some_and(|a| {
        a.as_list()
            .iter()
            .any(|x| x.get("type").and_then(Val::as_i64) == Some(0))
    });
    let now = d.str_at(&["status"]);
    if !playing || now == Some("invisible") || now == Some(status) {
        return false;
    }
    let v = d
        .get("status")
        .map(|v| v.str_like(status))
        .unwrap_or(Val::Str(status.into()));
    d.set("status", v);
    true
}

impl Plugin for AutoDndWhilePlaying {
    fn info(&self) -> Info {
        Info {
            id: "auto_dnd_while_playing",
            vencord: "AutoDNDWhilePlaying",
            about: "Your status shows Do Not Disturb while you're playing a game",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.auto_dnd_while_playing.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_send(&self, cx: &mut Cx, payload: &mut Val) -> bool {
        apply(&cx.cfg.plugins.auto_dnd_while_playing.status, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::j;

    #[test]
    fn dnd_only_while_playing() {
        let mut p = j(r#"{"op":3,"d":{"status":"online","activities":[{"type":0,"name":"CS2"}]}}"#);
        assert!(apply("dnd", &mut p));
        assert_eq!(p.str_at(&["d", "status"]), Some("dnd"));
        let mut p =
            j(r#"{"op":3,"d":{"status":"online","activities":[{"type":2,"name":"Spotify"}]}}"#);
        assert!(!apply("dnd", &mut p));
        let mut p =
            j(r#"{"op":3,"d":{"status":"invisible","activities":[{"type":0,"name":"CS2"}]}}"#);
        assert!(!apply("dnd", &mut p));
    }
}
