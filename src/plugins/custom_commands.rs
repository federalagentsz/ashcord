//! Your own text shortcuts (Vencord: CustomCommands / tags).
//!
//! Each `[plugins.custom_commands.tags]` entry is a shortcut: send exactly `/name` and the stored
//! text goes out instead. Vencord's arguments and "only visible to you" replies need its UI.
//!
//! ```toml
//! [plugins.custom_commands.tags]
//! rules = "Read #rules before posting, thanks!"
//! ```

use super::{Cx, Info, Plugin, Request, message_route_channel, outgoing_text};
use crate::config::Config;
use crate::val::Val;

pub struct CustomCommands;

impl Plugin for CustomCommands {
    fn info(&self) -> Info {
        Info {
            id: "custom_commands",
            vencord: "CustomCommands",
            about: "Send /name and your saved text for it goes out instead",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.custom_commands.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        if req.method != "POST" {
            return None;
        }
        let tags = &cx.cfg.plugins.custom_commands.tags;
        let (body, text) = outgoing_text(req)?;
        let saved = tags.get(text.trim().strip_prefix('/')?)?;
        body.set("content", Val::Str(saved.clone()));
        req.body_changed = true;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn expands_tags() {
        let mut w = World::new();
        w.cfg
            .plugins
            .custom_commands
            .tags
            .insert("rules".into(), "Read #rules".into());
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/1/messages".into(),
            body: Some(j(r#"{"content":"/rules"}"#)),
            body_changed: false,
            reply: None,
        };
        CustomCommands.on_request(&mut w.cx(), &mut req);
        assert_eq!(req.body.unwrap().str_at(&["content"]), Some("Read #rules"));
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/1/messages".into(),
            body: Some(j(r#"{"content":"/nope"}"#)),
            body_changed: false,
            reply: None,
        };
        CustomCommands.on_request(&mut w.cx(), &mut req);
        assert!(!req.body_changed);
    }
}
