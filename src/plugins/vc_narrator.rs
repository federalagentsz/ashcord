//! Hear who joins and leaves your voice channel (Vencord: VcNarrator), in your system's own voice:
//! speech-dispatcher or espeak on Linux, the built-in voices on Windows and macOS.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::Config;
use crate::val::Val;
use std::sync::Mutex;

#[derive(Default)]
pub struct VcNarrator {
    /// The voice channel this client is in (not one you joined from your phone).
    mine: Mutex<Option<u64>>,
}

/// Names are other people's text: keep only what can be read out.
fn speakable(name: &str) -> String {
    let s: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || " .,'_".contains(*c))
        .take(60)
        .collect();
    match s.trim() {
        "" => "Someone".into(),
        s => s.into(),
    }
}

impl VcNarrator {
    fn line(&self, cx: &Cx, d: &Val) -> Option<String> {
        let a = &cx.account;
        let user = d.id_at(&["user_id"])?;
        let now = d.id_at(&["channel_id"]);
        let channel = |id: u64| a.channel_names.get(&id).map(|n| speakable(n));
        let mut mine = self.mine.lock().unwrap();
        if a.is_me(Some(user)) {
            if d.str_at(&["session_id"]) != a.session_id.as_deref() {
                return None;
            }
            let before = std::mem::replace(&mut *mine, now);
            return match (before, now) {
                (b, n) if b == n => None,
                (_, None) => Some("You left".into()),
                (_, Some(n)) => Some(match channel(n) {
                    Some(c) => format!("You joined {c}"),
                    None => "You joined".into(),
                }),
            };
        }
        let (mine, before) = ((*mine)?, a.voice_before);
        if before == now || (before != Some(mine) && now != Some(mine)) {
            return None;
        }
        let nick = d.str_at(&["member", "nick"]).map(str::to_string);
        let who = speakable(&nick.unwrap_or_else(|| a.name_of(user)));
        Some(match now {
            None => format!("{who} left"),
            Some(n) if n == mine => format!("{who} joined"),
            Some(n) => match channel(n) {
                Some(c) => format!("{who} moved to {c}"),
                None => format!("{who} left"),
            },
        })
    }
}

impl Plugin for VcNarrator {
    fn info(&self) -> Info {
        Info {
            id: "vc_narrator",
            vencord: "VcNarrator",
            about: "Says out loud who joins and leaves your voice channel",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.vc_narrator.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        match d.event() {
            Some("READY") => *self.mine.lock().unwrap() = None,
            Some("VOICE_STATE_UPDATE") => {
                if let Some(line) = d.payload.get("d").and_then(|v| self.line(cx, v)) {
                    crate::notify::speak(&line);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn narrates_only_your_channel() {
        let mut w = World::new();
        let p = VcNarrator::default();
        w.account.track(
            "READY",
            &j(r#"{"session_id":"s","user":{"id":"1","username":"me"},"users":[{"id":"2","username":"-bo🔥"}],
                "guilds":[{"id":"10","channels":[{"id":"11","name":"Lounge"},{"id":"12","name":"AFK"}]}]}"#),
        );
        let mut say = |user: &str, channel: &str, session: &str| {
            let v = j(&format!(
                r#"{{"user_id":"{user}","channel_id":{channel},"session_id":"{session}"}}"#
            ));
            w.account.track("VOICE_STATE_UPDATE", &v);
            p.line(&w.cx(), &v)
        };
        assert_eq!(say("2", "\"11\"", "x"), None, "you're not in voice");
        assert_eq!(say("1", "\"12\"", "phone"), None, "another device");
        assert_eq!(say("1", "\"11\"", "s").unwrap(), "You joined Lounge");
        assert_eq!(say("1", "\"11\"", "s"), None, "only muted");
        assert_eq!(say("2", "\"12\"", "x").unwrap(), "bo moved to AFK");
        assert_eq!(say("2", "null", "x"), None, "left another channel");
        assert_eq!(say("2", "\"11\"", "x").unwrap(), "bo joined");
        assert_eq!(say("2", "null", "x").unwrap(), "bo left");
        assert_eq!(speakable("🔥"), "Someone");
    }
}
