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
    /// Whether you're (muted, deafened).
    quiet: Mutex<(bool, bool)>,
}

/// Names are other people's text: keep only what can be read out.
fn speakable(name: &str, latin_only: bool) -> String {
    let latin = |c: char| !latin_only || c < '\u{250}';
    let s: String = name
        .chars()
        .filter(|&c| (c.is_alphanumeric() && latin(c)) || " .,'_".contains(c))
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
        let o = &cx.cfg.plugins.vc_narrator;
        let channel = |id: u64| a.channel_names.get(&id).map(|n| speakable(n, o.latin_only));
        let nick = d.str_at(&["member", "nick"]).map(str::to_string);
        let who = speakable(&nick.unwrap_or_else(|| a.name_of(user)), o.latin_only);
        let fill = |text: &str, who: &str, channel: &str| {
            Some(
                text.replace("{{USER}}", who)
                    .replace("{{CHANNEL}}", channel),
            )
            .filter(|t| !t.trim().is_empty())
        };
        let mut mine = self.mine.lock().unwrap();
        if a.is_me(Some(user)) {
            if d.str_at(&["session_id"]) != a.session_id.as_deref() {
                return None;
            }
            let before = std::mem::replace(&mut *mine, now);
            let is = |key| d.get(key).and_then(Val::as_bool) == Some(true);
            let quiet = (is("self_mute"), is("self_deaf"));
            let was = std::mem::replace(&mut *self.quiet.lock().unwrap(), quiet);
            let you = if o.say_own_name { who.as_str() } else { "You" };
            return match (before, now) {
                (b, n) if b == n => fill(
                    // Deafening mutes too: only the bigger one is said.
                    match (was, quiet) {
                        _ if n.is_none() => "",
                        ((_, false), (_, true)) => &o.deafen_message,
                        ((_, true), (_, false)) => &o.undeafen_message,
                        ((false, _), (true, _)) => &o.mute_message,
                        ((true, _), (false, _)) => &o.unmute_message,
                        _ => "",
                    },
                    you,
                    "",
                ),
                (_, None) => fill(&o.leave_message, you, ""),
                (_, Some(n)) => fill(&o.join_message, you, "")
                    .map(|t| channel(n).map_or(t.clone(), |c| format!("{t} {c}"))),
            };
        }
        let (mine, before) = ((*mine)?, a.voice_before);
        if before == now || (before != Some(mine) && now != Some(mine)) {
            return None;
        }
        match now {
            Some(n) if n == mine => fill(&o.join_message, &who, ""),
            Some(n) if channel(n).is_some() => {
                fill(&o.move_message, &who, &channel(n).unwrap_or_default())
            }
            _ => fill(&o.leave_message, &who, ""),
        }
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
                    crate::notify::speak(&line, &cx.cfg.plugins.vc_narrator);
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
        assert_eq!(say("1", "\"11\"", "s"), None, "nothing changed");
        assert_eq!(
            say("1", "\"11\",\"self_mute\":true,\"self_deaf\":true", "s").unwrap(),
            "You deafened"
        );
        assert_eq!(say("1", "\"11\"", "s").unwrap(), "You undeafened");
        assert_eq!(say("2", "\"12\"", "x").unwrap(), "bo moved to AFK");
        assert_eq!(say("2", "null", "x"), None, "left another channel");
        assert_eq!(say("2", "\"11\"", "x").unwrap(), "bo joined");
        assert_eq!(say("2", "null", "x").unwrap(), "bo left");
        assert_eq!(speakable("🔥", false), "Someone");
        assert_eq!(speakable("Bo Боб", true), "Bo");
    }
}
