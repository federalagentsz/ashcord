//! Never go idle on your own (Vencord: CustomIdle, with auto-idle turned off).
//!
//! After 10 minutes without input your client switches you to idle. Ashcord sends your chosen status
//! instead, so you stay online (or DND) until you change it yourself. Setting idle by hand still works.
//! Vencord's other timeouts are a client timer Ashcord can't change, so it's off or Discord's 10 minutes.

use super::{Cx, Info, Plugin, presence};
use crate::config::Config;
use crate::val::Val;
use std::sync::Mutex;

#[derive(Default)]
pub struct CustomIdle {
    /// The last status you chose yourself.
    chosen: Mutex<Option<String>>,
}

impl CustomIdle {
    pub fn apply(&self, payload: &mut Val) -> bool {
        let Some(d) = presence(payload) else {
            return false;
        };
        let auto_idle = d.get("afk").and_then(Val::as_bool) == Some(true)
            && d.str_at(&["status"]) == Some("idle");
        let mut chosen = self.chosen.lock().unwrap();
        if !auto_idle {
            *chosen = d.str_at(&["status"]).map(str::to_string);
            return false;
        }
        let Some(keep) = chosen.as_deref().filter(|s| *s != "idle") else {
            return false;
        };
        let v = d
            .get("status")
            .map(|v| v.str_like(keep))
            .unwrap_or(Val::Str(keep.into()));
        d.set("status", v);
        d.set("afk", Val::Bool(false));
        true
    }
}

impl Plugin for CustomIdle {
    fn info(&self) -> Info {
        Info {
            id: "custom_idle",
            vencord: "CustomIdle",
            about: "Choose after how long you go idle, or never do",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.custom_idle.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_send(&self, cx: &mut Cx, payload: &mut Val) -> bool {
        // With a time of your own, the client's timer does it (`idleAfter` in `src/client/tweaks.js`).
        cx.cfg.plugins.custom_idle.minutes == 0.0 && self.apply(payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::j;

    #[test]
    fn keeps_your_status_when_away() {
        let p = CustomIdle::default();
        assert!(!p.apply(&mut j(r#"{"op":3,"d":{"status":"dnd","afk":false}}"#)));
        let mut away = j(r#"{"op":3,"d":{"status":"idle","afk":true,"since":1}}"#);
        assert!(p.apply(&mut away));
        assert_eq!(away.str_at(&["d", "status"]), Some("dnd"));
        assert_eq!(away.at(&["d", "afk"]), Some(&Val::Bool(false)));
        // Idle chosen by hand stays idle.
        assert!(!p.apply(&mut j(r#"{"op":3,"d":{"status":"idle","afk":false}}"#)));
        assert!(!p.apply(&mut j(r#"{"op":3,"d":{"status":"idle","afk":true}}"#)));
    }
}
