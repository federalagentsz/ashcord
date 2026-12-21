//! Hide images in age-restricted channels until you click them (Vencord: BlurNSFW).
//!
//! Marks uploads there as spoilers, so Discord itself blurs them. Pictures from links can't be marked.

use super::{Cx, Dispatch, Info, Plugin, event_message, is_history};
use crate::config::Config;
use crate::val::Val;

pub struct BlurNsfw;

pub const IS_SPOILER: i64 = 1 << 3;

/// Set the spoiler mark of every upload in a message.
pub fn mark_uploads(msg: &mut Val, spoiler: bool) -> bool {
    let mut changed = false;
    let files = msg.get_mut("attachments").and_then(Val::as_list_mut);
    for f in files.into_iter().flatten() {
        let old = f.get("flags").and_then(Val::as_i64).unwrap_or(0);
        let new = if spoiler {
            old | IS_SPOILER
        } else {
            old & !IS_SPOILER
        };
        if new != old {
            f.set("flags", Val::Int(new));
            changed = true;
        }
    }
    changed
}

fn edit(cx: &Cx, msg: &mut Val) -> bool {
    let channel = msg.id_at(&["channel_id"]);
    channel.is_some_and(|c| cx.account.nsfw.contains(&c)) && mark_uploads(msg, true)
}

impl Plugin for BlurNsfw {
    fn info(&self) -> Info {
        Info {
            id: "blur_nsfw",
            vencord: "BlurNSFW",
            about: "Images in age-restricted channels stay blurred until you click them",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.blur_nsfw.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if let Some(m) = event_message(d) {
            d.changed |= edit(cx, m);
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        is_history(method, route)
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        is_history(method, route)
            && body
                .as_list_mut()
                .is_some_and(|l| l.iter_mut().fold(false, |any, m| edit(cx, m) | any))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn marks_uploads_in_nsfw_channels_and_their_threads() {
        let mut w = World::new();
        w.dispatch(
            &BlurNsfw,
            r#"{"op":0,"t":"GUILD_CREATE","d":{"id":"10","channels":[{"id":"11","nsfw":true},{"id":"12"}],
                "threads":[{"id":"13","parent_id":"11"}]}}"#,
        );
        for (channel, flags) in [("11", 9), ("12", 1), ("13", 9)] {
            let d = w.dispatch(
                &BlurNsfw,
                &format!(
                    r#"{{"op":0,"t":"MESSAGE_CREATE","d":{{"id":"1","channel_id":"{channel}","attachments":[{{"flags":1}}]}}}}"#
                ),
            );
            let f = &d.payload.at(&["d", "attachments"]).unwrap().as_list()[0];
            assert_eq!(f.get("flags"), Some(&Val::Int(flags)), "{channel}");
        }
    }
}
