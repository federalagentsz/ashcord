//! Spoilers are always open (Vencord: RevealAllSpoilers). Vencord reveals a whole message or chat when you
//! Ctrl+click one spoiler; from here they can only be open from the start. Your own messages keep theirs,
//! so editing one doesn't remove them.

use super::blur_nsfw::mark_uploads;
use super::{Cx, Dispatch, Info, Plugin, event_message, is_history};
use crate::config::Config;
use crate::val::Val;
use regex::{Captures, Regex};
use std::sync::LazyLock;

pub struct RevealAllSpoilers;

/// Code blocks and inline code (kept as they are), or a spoiler.
static SPOILER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)```.*?```|`[^`]*`|\|\|(.+?)\|\|").unwrap());

fn edit(cx: &Cx, msg: &mut Val) -> bool {
    if cx.account.is_me(msg.id_at(&["author", "id"])) {
        return false;
    }
    let mut changed = mark_uploads(msg, false);
    if let Some(text) = msg.str_at(&["content"]) {
        let open = SPOILER
            .replace_all(text, |c: &Captures| {
                c.get(1).unwrap_or(c.get(0).unwrap()).as_str().to_string()
            })
            .into_owned();
        if open != text {
            msg.set("content", Val::Str(open));
            changed = true;
        }
    }
    changed
}

impl Plugin for RevealAllSpoilers {
    fn info(&self) -> Info {
        Info {
            id: "reveal_all_spoilers",
            vencord: "RevealAllSpoilers",
            about: "Spoilers are always open",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.reveal_all_spoilers.enabled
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
    use crate::plugins::testing::{World, j};

    #[test]
    fn opens_other_peoples_spoilers() {
        let mut w = World::new();
        w.account.user_id = Some(1);
        let mut m = j(
            r#"{"author":{"id":"2"},"content":"he ||dies|| `a||b||c`","attachments":[{"flags":8}]}"#,
        );
        assert!(edit(&w.cx(), &mut m));
        assert_eq!(m.str_at(&["content"]), Some("he dies `a||b||c`"));
        let f = &m.get("attachments").unwrap().as_list()[0];
        assert_eq!(f.get("flags"), Some(&Val::Int(0)));
        let mut mine = j(r#"{"author":{"id":"1"},"content":"||x||"}"#);
        assert!(!edit(&w.cx(), &mut mine));
    }
}
