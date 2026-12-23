//! Preview linked messages (Vencord: MessageLinkEmbeds).
//!
//! Vencord fetches the linked message. Ashcord makes no requests of its own with your account, so it can
//! only preview messages your client has already loaded since Ashcord started (the last few thousand).

use super::{Cx, Dispatch, Info, Plugin, is_history};
use crate::config::Config;
use crate::state::Account;
use crate::val::Val;
use regex::Regex;
use serde_json::json;
use std::sync::LazyLock;

pub struct MessageLinkEmbeds;

static LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"https?://(?:\w+\.)?discord(?:app)?\.com/channels/(?:\d+|@me)/\d+/(\d+)").unwrap()
});
const MAX: usize = 5;
const SUPPRESS_EMBEDS: i64 = 4;

fn embed(a: &Account, link: &str, m: &Val) -> Val {
    let author = m.id_at(&["author", "id"]);
    let icon = author
        .zip(m.str_at(&["author", "avatar"]))
        .map(|(id, h)| format!("https://cdn.discordapp.com/avatars/{id}/{h}.webp?size=64"));
    let files = m.get("attachments").map(Val::as_list).unwrap_or_default();
    let image = files.iter().find(|f| {
        f.str_at(&["content_type"])
            .is_some_and(|t| t.starts_with("image/"))
    });
    let mut text: String = m
        .str_at(&["content"])
        .unwrap_or("")
        .chars()
        .take(1000)
        .collect();
    if text.is_empty() && image.is_none() {
        text = "*(no text)*".into();
    }
    let channel = m.id_at(&["channel_id"]).unwrap_or(0);
    let place = match a.channel_names.get(&channel) {
        Some(n) => format!("#{n}"),
        None => "Direct message".into(),
    };
    let mut e = json!({
        "type": "rich", "description": text, "color": 0x5865F2,
        "author": {"name": author.map(|u| a.name_of(u)), "url": link, "icon_url": icon, "proxy_icon_url": icon},
        "footer": {"text": place},
        "timestamp": m.str_at(&["timestamp"]),
    });
    if let Some(i) = image {
        e["image"] = json!({
            "url": i.str_at(&["url"]), "proxy_url": i.str_at(&["proxy_url"]),
            "width": i.get("width").and_then(Val::as_i64), "height": i.get("height").and_then(Val::as_i64),
        });
    }
    Val::from_json(e)
}

/// Whether messages of this server, channel or user may be shown as a preview.
fn wanted(o: &crate::config::MessageLinkEmbeds, a: &Account, m: &Val) -> bool {
    let channel = m.id_at(&["channel_id"]);
    let server = channel.and_then(|c| a.channel_guild.get(&c).copied());
    let ids = [server, channel, m.id_at(&["author", "id"])];
    let there = ids
        .into_iter()
        .flatten()
        .any(|id| o.list.contains(&id.to_string()));
    there == (o.list_mode == "whitelist")
}

fn add_previews(cx: &Cx, msg: &mut Val) -> bool {
    let (a, o) = (&cx.account, &cx.cfg.plugins.message_link_embeds);
    let flags = msg.get("flags").and_then(Val::as_i64).unwrap_or(0);
    let Some(text) = msg
        .str_at(&["content"])
        .filter(|_| flags & SUPPRESS_EMBEDS == 0)
    else {
        return false;
    };
    let mut done = Vec::new();
    let mut new = Vec::new();
    for c in LINK.captures_iter(text) {
        let id: u64 = c[1].parse().unwrap_or(0);
        if done.contains(&id) || new.len() == MAX {
            continue;
        }
        done.push(id);
        new.extend(
            a.seen(id)
                .filter(|m| wanted(o, a, m))
                .map(|m| embed(a, &c[0], m)),
        );
    }
    if new.is_empty() {
        return false;
    }
    let mut embeds = msg
        .get("embeds")
        .map(Val::as_list)
        .unwrap_or_default()
        .to_vec();
    embeds.extend(new);
    msg.set("embeds", Val::List(embeds));
    true
}

impl Plugin for MessageLinkEmbeds {
    fn info(&self) -> Info {
        Info {
            id: "message_link_embeds",
            vencord: "MessageLinkEmbeds",
            about: "Message links show a preview, if your client has loaded that message before",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.message_link_embeds.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn needs_messages(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if matches!(d.event(), Some("MESSAGE_CREATE" | "MESSAGE_UPDATE"))
            && let Some(m) = d.data()
        {
            d.changed |= add_previews(cx, m);
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        is_history(method, route)
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        if !is_history(method, route) {
            return false;
        }
        let list = body.as_list_mut().map(|l| l.iter_mut());
        list.into_iter()
            .flatten()
            .fold(false, |any, m| add_previews(cx, m) | any)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn previews_messages_seen_before() {
        let mut w = World::new();
        let p = MessageLinkEmbeds;
        w.dispatch(
            &p,
            r#"{"op":0,"t":"MESSAGE_CREATE","d":{"id":"500","channel_id":"11","guild_id":"10","content":"the plan",
                "author":{"id":"2","username":"bo","avatar":"abc"},"embeds":[]}}"#,
        );
        let mut page = j(
            r#"[{"id":"501","content":"see https://discord.com/channels/10/11/500 and https://discord.com/channels/10/11/999","embeds":[]},
                {"id":"502","content":"https://discord.com/channels/10/11/500","flags":4,"embeds":[]}]"#,
        );
        assert!(p.on_response(&mut w.cx(), "GET", "/channels/11/messages", &mut page));
        let l = page.as_list();
        let e = l[0].get("embeds").unwrap().as_list();
        assert_eq!(e.len(), 1, "999 was never loaded");
        assert_eq!(e[0].str_at(&["description"]), Some("the plan"));
        assert_eq!(e[0].str_at(&["author", "name"]), Some("bo"));
        assert!(
            l[1].get("embeds").unwrap().as_list().is_empty(),
            "suppressed"
        );
    }
}
