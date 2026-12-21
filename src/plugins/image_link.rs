//! Keep the link visible when a message is only a link to an image (Vencord: ImageLink).
//!
//! The client hides the text when it is nothing but that link, so an invisible character is added after
//! it. Not on your own messages, where it would end up in your edits.

use super::{Cx, Dispatch, Info, Plugin, event_message, is_history};
use crate::config::Config;
use crate::val::Val;

pub struct ImageLink;

fn edit(cx: &Cx, msg: &mut Val) -> bool {
    let Some(text) = msg.str_at(&["content"]) else {
        return false;
    };
    let link = text.starts_with("https://") || text.starts_with("http://");
    if !link || text.contains(char::is_whitespace) || cx.account.is_me(msg.id_at(&["author", "id"]))
    {
        return false;
    }
    let text = format!("{text} \u{200b}");
    msg.set("content", Val::Str(text));
    true
}

impl Plugin for ImageLink {
    fn info(&self) -> Info {
        Info {
            id: "image_link",
            vencord: "ImageLink",
            about: "Messages that are only an image link still show the link",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.image_link.enabled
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
    fn only_touches_bare_links() {
        let mut w = World::new();
        let mut run = |text: &str| {
            let mut m = j(&format!(r#"{{"author":{{"id":"2"}},"content":"{text}"}}"#));
            edit(&w.cx(), &mut m)
        };
        assert!(run("https://example.com/a.png"));
        assert!(!run("look https://example.com/a.png"));
        assert!(!run("hello"));
    }
}
