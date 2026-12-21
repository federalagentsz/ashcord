//! See which voice channel someone is in (Vencord: UserVoiceShow), as a line under their About Me.
//! Discord only tells your client about servers you're in too.

use super::{Cx, Info, Plugin, add_profile_line, profile_route_user};
use crate::config::Config;
use crate::val::Val;

pub struct UserVoiceShow;

impl Plugin for UserVoiceShow {
    fn info(&self) -> Info {
        Info {
            id: "user_voice_show",
            vencord: "UserVoiceShow",
            about: "Profiles show which voice channel someone is in",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.user_voice_show.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        let a = &cx.account;
        let Some(channel) = profile_route_user(method, route).and_then(|u| a.voice.get(&u)) else {
            return false;
        };
        let line = match (
            a.channel_names.get(channel),
            a.channel_guild
                .get(channel)
                .and_then(|g| a.guild_names.get(g)),
        ) {
            (Some(c), Some(g)) => format!("In voice: {c} ({g})"),
            (None, Some(g)) => format!("In voice on {g}"),
            _ => "In a call".into(),
        };
        add_profile_line(body, &line);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn names_the_channel() {
        let mut w = World::new();
        w.dispatch(
            &UserVoiceShow,
            r#"{"op":0,"t":"GUILD_CREATE","d":{"id":"10","properties":{"name":"Ember"},
                "channels":[{"id":"11","name":"Lounge"}],"voice_states":[{"user_id":"2","channel_id":"11"}]}}"#,
        );
        let mut prof = j(r#"{"user_profile":{"bio":""}}"#);
        assert!(UserVoiceShow.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
        assert_eq!(
            prof.str_at(&["user_profile", "bio"]),
            Some("In voice: Lounge (Ember)")
        );
        assert!(!UserVoiceShow.on_response(&mut w.cx(), "GET", "/users/3/profile", &mut prof));
    }
}
