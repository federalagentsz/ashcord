//! See what someone really typed (Vencord: ViewRaw). Reply to a message with `/raw` and you get its text
//! in a code block that only you can see. Vencord has a button and also shows the message's data.

use super::{
    Cx, Dispatch, Info, Plugin, Request, command, is_history, message_route_channel, reply,
};
use crate::config::Config;
use crate::val::Val;

pub struct ViewRaw;

fn raw(cx: &Cx, req: &Request) -> String {
    let Some(id) = req
        .body
        .as_ref()
        .and_then(|b| b.id_at(&["message_reference", "message_id"]))
    else {
        return "Reply to a message with `/raw` to see its text as it was typed.".into();
    };
    match cx.account.seen(id).and_then(|m| m.str_at(&["content"])) {
        Some("") => "That message has no text.".into(),
        Some(text) => {
            // A zero-width space keeps code blocks in the message from closing this one.
            let text: String = text
                .replace("```", "`\u{200b}``")
                .chars()
                .take(3900)
                .collect();
            format!("```\n{text}\n```")
        }
        None => {
            "Ashcord hasn't seen that message. Press Ctrl+R, open the channel and try again.".into()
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
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if matches!(d.event(), Some("MESSAGE_CREATE" | "MESSAGE_UPDATE"))
            && let Some(m) = d.data()
        {
            cx.account.see(m);
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        is_history(method, route)
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        if is_history(method, route) {
            for m in body.as_list() {
                cx.account.see(m);
            }
        }
        false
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

    #[test]
    fn shows_the_text_of_the_message_replied_to() {
        let mut w = World::new();
        let mut page = j(r#"[{"id":"500","content":"**hi** ```x```"}]"#);
        ViewRaw.on_response(&mut w.cx(), "GET", "/channels/11/messages", &mut page);
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/11/messages".into(),
            body: Some(j(
                r#"{"content":"/raw","nonce":"7","message_reference":{"message_id":"500"}}"#,
            )),
            body_changed: false,
            reply: None,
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
