//! Show messages from "likely spammers" (Vencord: iLoveSpam).
//!
//! Discord flags some accounts as likely spammers and your client hides their messages behind a
//! warning. Ashcord clears that flag on message authors, live and in history you load.

use super::{Cx, Dispatch, Info, Plugin, message_route_channel};
use crate::config::Config;
use crate::val::Val;

pub struct ILoveSpam;

/// User flag SPAMMER.
const SPAMMER: i64 = 1 << 20;

pub fn unflag(message: &mut Val) -> bool {
    let mut changed = false;
    for path in [&["author"][..], &["referenced_message", "author"][..]] {
        let Some(author) = path.iter().try_fold(&mut *message, |v, k| v.get_mut(k)) else {
            continue;
        };
        for k in ["public_flags", "flags"] {
            if let Some(f) = author.get(k).and_then(Val::as_i64)
                && f & SPAMMER != 0
            {
                author.set(k, Val::Int(f & !SPAMMER));
                changed = true;
            }
        }
    }
    changed
}

impl Plugin for ILoveSpam {
    fn info(&self) -> Info {
        Info {
            id: "i_love_spam",
            vencord: "iLoveSpam",
            about: "Don't hide messages from accounts Discord marks as likely spammers",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.i_love_spam.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        if matches!(d.event(), Some("MESSAGE_CREATE" | "MESSAGE_UPDATE"))
            && let Some(m) = d.data()
            && unflag(m)
        {
            d.changed = true;
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        method == "GET" && route.ends_with("/messages") && message_route_channel(route).is_some()
    }
    fn on_response(&self, _cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        if !self.wants_response(method, route) {
            return false;
        }
        body.as_list_mut()
            .map(|l| l.iter_mut().fold(false, |c, m| unflag(m) | c))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn clears_spammer_flag() {
        let mut w = World::new();
        let d = w.dispatch(
            &ILoveSpam,
            r#"{"op":0,"t":"MESSAGE_CREATE","d":{"id":"5","author":{"id":"2","public_flags":1048832}}}"#,
        );
        assert_eq!(
            d.payload.at(&["d", "author", "public_flags"]),
            Some(&Val::Int(256))
        );
        let mut hist = j(
            r#"[{"author":{"id":"2","public_flags":1048576}},{"author":{"id":"3","public_flags":0}}]"#,
        );
        assert!(ILoveSpam.on_response(&mut w.cx(), "GET", "/channels/9/messages", &mut hist));
        assert_eq!(
            hist.as_list()[0].at(&["author", "public_flags"]),
            Some(&Val::Int(0))
        );
    }
}
