//! Don't get moved to the AFK channel for being idle (Vencord: DisableCallIdle, the server half).
//!
//! The AFK move is done by your own client: once you've been idle for the server's AFK timeout, it
//! moves you. Ashcord tells your client every server's timeout is 24 days, so it never does. The real
//! setting on the server is untouched. Vencord's other half, the 3-minute kick when you're alone in a DM
//! call, is a timer inside the client that sends nothing Ashcord could tell apart from you hanging up,
//! so it isn't covered.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::Config;
use crate::val::Val;

pub struct DisableCallIdle;

/// 24 days in seconds: the client works in milliseconds, and this stays under the 2^31 ms timer limit.
const NEVER: i64 = 24 * 24 * 3600;

fn set(t: &mut Val) -> bool {
    let due = t
        .get("afk_timeout")
        .and_then(Val::as_i64)
        .is_some_and(|n| n != NEVER);
    if due {
        t.set("afk_timeout", Val::Int(NEVER));
    }
    due
}

/// READY has the server settings under `properties`, events at the top level.
fn stretch(g: &mut Val) -> bool {
    let top = set(g);
    g.get_mut("properties").is_some_and(set) | top
}

impl Plugin for DisableCallIdle {
    fn info(&self) -> Info {
        Info {
            id: "disable_call_idle",
            vencord: "DisableCallIdle",
            about: "Your client never moves you to the AFK voice channel for being idle",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.disable_call_idle.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        let changed = match (d.event().map(str::to_string).as_deref(), d.data()) {
            (Some("READY"), Some(data)) => data
                .get_mut("guilds")
                .and_then(Val::as_list_mut)
                .map(|l| l.iter_mut().fold(false, |c, g| stretch(g) | c))
                .unwrap_or(false),
            (Some("GUILD_CREATE" | "GUILD_UPDATE"), Some(g)) => stretch(g),
            _ => false,
        };
        d.changed |= changed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn stretches_afk_timeouts() {
        let mut w = World::new();
        let d = w.dispatch(
            &DisableCallIdle,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"guilds":[
                {"id":"10","properties":{"afk_timeout":300}},{"id":"11","afk_timeout":60},{"id":"12"}]}}"#,
        );
        assert!(d.changed);
        let g = d.payload.at(&["d", "guilds"]).unwrap().as_list();
        assert_eq!(
            g[0].at(&["properties", "afk_timeout"]),
            Some(&Val::Int(NEVER))
        );
        assert_eq!(g[1].get("afk_timeout"), Some(&Val::Int(NEVER)));
        assert_eq!(g[2].get("afk_timeout"), None);
        let d = w.dispatch(
            &DisableCallIdle,
            r#"{"op":0,"t":"GUILD_UPDATE","d":{"id":"10","afk_timeout":900}}"#,
        );
        assert_eq!(d.payload.at(&["d", "afk_timeout"]), Some(&Val::Int(NEVER)));
    }
}
