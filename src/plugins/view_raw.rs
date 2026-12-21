//! See what someone really typed (Vencord: ViewRaw). Reply to a message with `/raw` and you get its text
//! in a code block that only you can see. Vencord has a button and also shows the message's data.

use super::{Cx, Info, Plugin, Request, command, message_route_channel, replied, reply};
use crate::config::Config;

pub struct ViewRaw;

fn raw(cx: &Cx, req: &Request) -> String {
    let msg = match replied(cx.account, req) {
        Ok(m) => m,
        Err(e) => return e.into(),
    };
    match msg.str_at(&["content"]) {
        None | Some("") => "That message has no text.".into(),
        Some(text) => {
            // A zero-width space keeps code blocks in the message from closing this one.
            let text: String = text
                .replace("```", "`\u{200b}``")
                .chars()
                .take(3900)
                .collect();
            format!("```\n{text}\n```")
        }
    }
}

impl Plugin for ViewRaw {
    fn info(&self) -> Info {
        Info {
            id: "view_raw",
            vencord: "ViewRaw",
            about: "Reply to a message with /raw to see its text as it was typed",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.view_raw.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn needs_messages(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, _) = command(req, "/raw")?;
        let text = raw(cx, req);
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};
    use crate::val::Val;

    #[test]
    fn shows_the_text_of_the_message_replied_to() {
        let mut w = World::new();
        w.account
            .see(&j(r#"{"id":"500","content":"**hi** ```x```"}"#));
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/11/messages".into(),
            body: Some(j(
                r#"{"content":"/raw","nonce":"7","message_reference":{"message_id":"500"}}"#,
            )),
            ..Default::default()
        };
        assert_eq!(ViewRaw.on_request(&mut w.cx(), &mut req), Some(200));
        let r = req.reply.unwrap();
        assert_eq!(
            r.str_at(&["content"]),
            Some("```\n**hi** `\u{200b}``x`\u{200b}``\n```")
        );
        // The client swaps its "sending…" copy for this one by nonce; 64 = only you can see it.
        assert_eq!(r.str_at(&["nonce"]), Some("7"));
        assert_eq!(r.get("flags"), Some(&Val::Int(64)));
    }
}
