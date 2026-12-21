//! See how a message will look before sending it (Vencord: PreviewMessage): `/preview your text` shows it
//! to you only. Vencord has a button next to the message box.

use super::{Cx, Info, Plugin, Request, command, message_route_channel, reply};
use crate::config::Config;

pub struct PreviewMessage;

impl Plugin for PreviewMessage {
    fn info(&self) -> Info {
        Info {
            id: "preview_message",
            vencord: "PreviewMessage",
            about: "/preview your text shows how the message will look, only to you",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.preview_message.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, _cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, text) = command(req, "/preview")?;
        let text = if text.is_empty() {
            "Type the message after `/preview`."
        } else {
            &text
        };
        reply(req, channel, text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn answers_only_the_command() {
        let mut w = World::new();
        let mut run = |text: &str| {
            let mut req = Request {
                method: "POST".into(),
                route: "/channels/11/messages".into(),
                body: Some(j(&format!(r#"{{"content":"{text}"}}"#))),
                body_changed: false,
                reply: None,
            };
            PreviewMessage.on_request(&mut w.cx(), &mut req)?;
            Some(req.reply?.str_at(&["content"])?.to_string())
        };
        assert_eq!(run("/preview **hey** you").unwrap(), "**hey** you");
        assert_eq!(run("/previews"), None);
        assert_eq!(run("not a /preview x"), None);
    }
}
