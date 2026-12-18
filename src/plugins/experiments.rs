//! Unlock Discord's experiments and developer settings (Vencord: Experiments).
//!
//! Discord's client turns on its developer mode (the Experiments tab, the developer options under
//! Settings) when the signed-in user has the staff flag. Vencord patches that check; here the flag is
//! set on your own user as the client receives it. Nothing is sent to Discord, so it changes only what
//! your client shows, and it applies from the next connection (Ctrl+R).

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::Config;
use crate::val::Val;

pub struct Experiments;

/// User flag STAFF.
const STAFF: i64 = 1;

fn mark_staff(user: &mut Val) -> bool {
    let flags = user.get("flags").and_then(Val::as_i64).unwrap_or(0);
    if flags & STAFF != 0 {
        return false;
    }
    user.set("flags", Val::Int(flags | STAFF));
    true
}

impl Plugin for Experiments {
    fn info(&self) -> Info {
        Info {
            id: "experiments",
            vencord: "Experiments",
            about: "Unlock the Experiments tab and Discord's developer settings",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.experiments.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let mine = match d.event() {
            Some("READY") => d.data().and_then(|x| x.get_mut("user")),
            Some("USER_UPDATE") if cx.account.is_me(d.payload.id_at(&["d", "id"])) => d.data(),
            _ => None,
        };
        if let Some(user) = mine
            && mark_staff(user)
        {
            d.changed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn sets_staff_flag_on_own_user_only() {
        let mut w = World::new();
        let d = w.dispatch(
            &Experiments,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1","flags":32}}}"#,
        );
        assert!(d.changed);
        assert_eq!(d.payload.at(&["d", "user", "flags"]), Some(&Val::Int(33)));
        let d = w.dispatch(
            &Experiments,
            r#"{"op":0,"t":"USER_UPDATE","d":{"id":"1","flags":0}}"#,
        );
        assert_eq!(d.payload.at(&["d", "flags"]), Some(&Val::Int(1)));
        let d = w.dispatch(
            &Experiments,
            r#"{"op":0,"t":"USER_UPDATE","d":{"id":"2","flags":0}}"#,
        );
        assert!(!d.changed);
    }
}
