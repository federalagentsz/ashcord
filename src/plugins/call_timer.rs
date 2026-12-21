//! See how long you've been in a call (Vencord: CallTimer): send `/calltime`. Vencord shows a running
//! clock in the voice panel; here Discord's own "5 minutes ago" keeps counting in the answer.

use super::{Cx, Dispatch, Info, Plugin, Request, command, message_route_channel, reply};
use crate::config::Config;
use chrono::Utc;
use std::sync::Mutex;

#[derive(Default)]
pub struct CallTimer {
    /// This client's voice channel and when it joined (Unix time).
    call: Mutex<Option<(u64, i64)>>,
}

impl Plugin for CallTimer {
    fn info(&self) -> Info {
        Info {
            id: "call_timer",
            vencord: "CallTimer",
            about: "/calltime shows how long you have been in the call",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.call_timer.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let ready = d.event() == Some("READY");
        let voice = d.event() == Some("VOICE_STATE_UPDATE");
        let Some(v) = d.data().filter(|_| ready || voice) else {
            return;
        };
        let mut call = self.call.lock().unwrap();
        if ready {
            *call = None;
        } else if cx.account.is_me(v.id_at(&["user_id"]))
            && v.str_at(&["session_id"]) == cx.account.session_id.as_deref()
        {
            let channel = v.id_at(&["channel_id"]);
            if channel != call.map(|c| c.0) {
                *call = channel.map(|c| (c, Utc::now().timestamp()));
            }
        }
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, _cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, _) = command(req, "/calltime")?;
        let text = match *self.call.lock().unwrap() {
            Some((c, since)) => format!("In <#{c}> since <t:{since}:T> (<t:{since}:R>)"),
            None => "You're not in a call.".into(),
        };
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn times_this_clients_call() {
        let mut w = World::new();
        let p = CallTimer::default();
        w.dispatch(
            &p,
            r#"{"op":0,"t":"READY","d":{"session_id":"s","user":{"id":"1","username":"me"}}}"#,
        );
        let mut voice = |channel: &str, session: &str| {
            w.dispatch(
                &p,
                &format!(
                    r#"{{"op":0,"t":"VOICE_STATE_UPDATE","d":{{"user_id":"1","channel_id":{channel},"session_id":"{session}"}}}}"#
                ),
            );
            w.command(&p, "/calltime").unwrap()
        };
        assert_eq!(voice("\"11\"", "phone"), "You're not in a call.");
        assert!(voice("\"11\"", "s").starts_with("In <#11> since <t:"));
        p.call.lock().unwrap().as_mut().unwrap().1 = 5;
        assert!(
            voice("\"11\"", "s").contains("<t:5:R>"),
            "muting keeps the time"
        );
        assert_eq!(voice("null", "s"), "You're not in a call.");
    }
}
