//! Use any emoji without Nitro (Vencord: FakeNitro). Emoji you can't send for real are swapped for a
//! small linked image just before the message leaves, so they show up for everyone. Stickers from other
//! servers go the same way, except Lottie ones, which have no image. Animated PNG stickers don't move.

use super::{
    Cx, Dispatch, Info, Plugin, Request, event_message, is_history, message_route_channel,
};
use crate::config::{Config, FakeNitro as Options};
use crate::state::Sticker;
use crate::val::Val;
use regex::Regex;
use std::sync::LazyLock;

pub struct FakeNitro;

static EMOJI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<(a?):([A-Za-z0-9_~]{1,64}):(\d{5,25})>").unwrap());

/// Rewrite `<:name:id>` emoji the account can't use in this place. `usable(id)` says which it can.
pub fn rewrite(content: &str, usable: impl Fn(u64) -> bool, o: &Options) -> String {
    EMOJI
        .replace_all(content, |c: &regex::Captures| {
            let id: u64 = c[3].parse().unwrap_or(0);
            if usable(id) {
                return c[0].to_string();
            }
            let (ext, size) = (if &c[1] == "a" { "gif" } else { "webp" }, o.emoji_size);
            let url = format!(
                "https://cdn.discordapp.com/emojis/{id}.{ext}?size={size}&name={}",
                &c[2]
            );
            link(&c[2], url, o)
        })
        .into_owned()
}

/// The link, behind a text of your choice if you like.
fn link(name: &str, url: String, o: &Options) -> String {
    if !o.hyperlinks {
        return url;
    }
    let text = o.hyperlink_text.replace("{{NAME}}", name);
    let text = text.replace(['[', ']'], "");
    let text = if text.trim().is_empty() { name } else { &text };
    format!("[{text}]({url})")
}

fn sticker_link(id: u64, s: &Sticker, o: &Options) -> String {
    let ext = if s.format == 4 { "gif" } else { "png" };
    let url = format!(
        "https://media.discordapp.net/stickers/{id}.{ext}?size={}&name={}",
        o.sticker_size,
        crate::web::encode(&s.name)
    );
    link(&s.name, url, o)
}

/// Swap stickers from other servers for links. Unknown ones (Discord's own packs) stay.
fn replace_stickers(cx: &Cx, guild: Option<u64>, body: &mut Val) -> bool {
    let ids = body
        .get("sticker_ids")
        .map(Val::as_list)
        .unwrap_or_default();
    let (mut keep, mut links) = (Vec::new(), Vec::new());
    for v in ids {
        let id = v.snowflake().unwrap_or(0);
        match cx.account.stickers.get(&id) {
            Some(s) if Some(s.guild) != guild && s.format != 3 => {
                links.push(sticker_link(id, s, &cx.cfg.plugins.fake_nitro));
            }
            _ => keep.push(v.clone()),
        }
    }
    if links.is_empty() {
        return false;
    }
    let text = body.str_at(&["content"]).filter(|t| !t.is_empty());
    links.splice(0..0, text.map(str::to_string));
    body.set("content", Val::Str(links.join("\n")));
    body.set("sticker_ids", Val::List(keep));
    true
}

static EMOJI_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\[[^\[\]]*\]\(<?)?https://(?:cdn\.discordapp\.com|media\.discordapp\.net)/emojis/(\d{5,25})\.(png|webp|gif)(\?[^\s)>]*)?>?\)?").unwrap()
});
static STICKER_LINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\[([^\[\]]*)\]\(<?)?https://media\.discordapp\.net/stickers/(\d{5,25})\.(png|webp|gif)(\?[^\s)>]*)?>?\)?").unwrap()
});
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[?&]name=(\w{1,64})").unwrap());

/// Show links like the ones above as the emoji or sticker they stand for. Like Vencord, only in messages
/// that are nothing else, unless you asked for all of them.
fn restore(m: &mut Val, o: &Options) -> bool {
    let Some(text) = m.str_at(&["content"]).filter(|t| t.contains("https://")) else {
        return false;
    };
    let mut gone = Vec::new();
    let mut now = text.to_string();
    if o.transform_emojis {
        now = EMOJI_LINK
            .replace_all(&now, |c: &regex::Captures| {
                gone.push(c[1].to_string());
                let query = c.get(3).map_or("", |q| q.as_str());
                let name = NAME
                    .captures(query)
                    .map_or("emoji".into(), |n| n[1].to_string());
                let animated = &c[2] == "gif" || query.contains("animated=true");
                format!("<{}:{name}:{}>", if animated { "a" } else { "" }, &c[1])
            })
            .into_owned();
    }
    let mut stickers = Vec::new();
    if o.transform_stickers {
        now = STICKER_LINK
            .replace_all(&now, |c: &regex::Captures| {
                gone.push(c[2].to_string());
                stickers.push(Val::from_json(serde_json::json!({
                    "id": &c[2], "format_type": if &c[3] == "gif" { 4 } else { 1 },
                    "name": c.get(1).map_or("Sticker", |n| n.as_str()),
                })));
                ""
            })
            .into_owned();
    }
    let alone = EMOJI.replace_all(&now, "").trim().is_empty();
    if gone.is_empty() || !(alone || o.transform_compound) {
        return false;
    }
    now = now.trim().to_string();
    // The pictures under the message are the same ones.
    let left = |e: &&Val| {
        !e.str_at(&["url"])
            .is_some_and(|u| gone.iter().any(|id| u.contains(id)))
    };
    let embeds = m.get("embeds").map(Val::as_list).unwrap_or_default();
    let embeds = embeds.iter().filter(left).cloned().collect();
    m.set("embeds", Val::List(embeds));
    m.set("content", Val::Str(now));
    if !stickers.is_empty() {
        let own = m.get("sticker_items").map(Val::as_list).unwrap_or_default();
        let all = own.iter().cloned().chain(stickers).collect();
        m.set("sticker_items", Val::List(all));
    }
    true
}

impl Plugin for FakeNitro {
    fn info(&self) -> Info {
        Info {
            id: "fake_nitro",
            vencord: "FakeNitro",
            about: "Send any emoji or sticker without Nitro (as linked images)",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.fake_nitro.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        matches!(method, "POST" | "PATCH") && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        if !self.wants_request(&req.method, &req.route) || cx.account.premium_type > 0 {
            return None;
        }
        let channel = message_route_channel(&req.route)?;
        let guild = cx.account.channel_guild.get(&channel).copied();
        // Until the gateway's READY has arrived Ashcord doesn't know your servers: leave messages alone.
        cx.account.user_id?;
        let allowed = guild.and_then(|g| cx.account.guild_emojis.get(&g));
        let body = req.body.as_mut()?;
        let o = &cx.cfg.plugins.fake_nitro;
        if o.stickers {
            req.body_changed |= replace_stickers(cx, guild, body);
        }
        let text = body.str_at(&["content"]).filter(|_| o.emojis)?;
        let fixed = rewrite(text, |id| allowed.is_some_and(|set| set.contains(&id)), o);
        if fixed != text {
            body.set("content", Val::Str(fixed));
            req.body_changed = true;
        }
        None
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        is_history(method, route)
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        let list = body.as_list_mut().filter(|_| is_history(method, route));
        list.into_iter()
            .flatten()
            .fold(false, |any, m| restore(m, &cx.cfg.plugins.fake_nitro) | any)
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if let Some(m) = event_message(d) {
            d.changed |= restore(m, &cx.cfg.plugins.fake_nitro);
            return;
        }
        if !cx.cfg.plugins.fake_nitro.unlock_pickers || cx.account.premium_type > 0 {
            return;
        }
        let user_path: &[&str] = match d.event() {
            Some("READY") => &["user"],
            Some("USER_UPDATE") if cx.account.is_me(d.payload.id_at(&["d", "id"])) => &[],
            _ => return,
        };
        let Some(mut user) = d.data() else { return };
        for k in user_path {
            match user.get_mut(k) {
                Some(u) => user = u,
                None => return,
            }
        }
        user.set("premium_type", Val::Int(2));
        d.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn rewrites_only_unusable_emoji() {
        let s = "hi <:ember:111111> and <a:spin:222222>";
        let mut o = Options::default();
        let out = rewrite(s, |id| id == 111111, &o);
        assert_eq!(
            out,
            "hi <:ember:111111> and [spin](https://cdn.discordapp.com/emojis/222222.gif?size=48&name=spin)"
        );
        assert_eq!(
            rewrite("<:x:333333>", |_| false, &{
                (o.emoji_size, o.hyperlinks) = (64, false);
                o
            }),
            "https://cdn.discordapp.com/emojis/333333.webp?size=64&name=x"
        );
    }

    #[test]
    fn links_stickers_from_other_servers() {
        let mut w = World::new();
        w.dispatch(
            &FakeNitro,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"guilds":[
                {"id":"10","channels":[{"id":"11"}],"stickers":[{"id":"70","name":"here","format_type":1}]},
                {"id":"20","stickers":[{"id":"71","name":"wave","format_type":4},{"id":"72","name":"lottie","format_type":3}]}]}}"#,
        );
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/11/messages".into(),
            body: Some(crate::plugins::testing::j(
                r#"{"content":"","sticker_ids":["70","71","72","749054660769218631"]}"#,
            )),
            ..Default::default()
        };
        FakeNitro.on_request(&mut w.cx(), &mut req);
        let b = req.body.unwrap();
        assert!(req.body_changed);
        assert_eq!(
            b.str_at(&["content"]),
            Some("[wave](https://media.discordapp.net/stickers/71.gif?size=160&name=wave)")
        );
        assert_eq!(b.get("sticker_ids").unwrap().as_list().len(), 3);
    }

    #[test]
    fn shows_links_as_what_they_stand_for() {
        let j = crate::plugins::testing::j;
        let mut o = Options::default();
        let mut m = j(
            r#"{"content":"[spin](https://cdn.discordapp.com/emojis/222222.gif?size=48&name=spin)","embeds":[{"url":"https://cdn.discordapp.com/emojis/222222.gif?size=48"},{"url":"https://a.b"}]}"#,
        );
        assert!(restore(&mut m, &o));
        assert_eq!(m.str_at(&["content"]), Some("<a:spin:222222>"));
        assert_eq!(m.get("embeds").unwrap().as_list().len(), 1);
        let mut s = j(
            r#"{"content":"[wave](https://media.discordapp.net/stickers/711111.png?size=160)","embeds":[]}"#,
        );
        assert!(restore(&mut s, &o));
        let sticker = &s.get("sticker_items").unwrap().as_list()[0];
        assert_eq!(sticker.str_at(&["name"]), Some("wave"));
        assert_eq!(s.str_at(&["content"]), Some(""));
        let text =
            r#"{"content":"hi https://cdn.discordapp.com/emojis/222222.webp?size=48&name=x"}"#;
        assert!(!restore(&mut j(text), &o), "with other text it stays");
        o.transform_compound = true;
        assert!(restore(&mut j(text), &o));
        assert!(!restore(&mut j(r#"{"content":"https://a.b"}"#), &o));
    }

    #[test]
    fn end_to_end() {
        let mut w = World::new();
        w.cfg.plugins.fake_nitro.enabled = true;
        let ready = w.dispatch(
            &FakeNitro,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1","premium_type":0},
            "guilds":[{"id":"10","emojis":[{"id":"111111"}],"channels":[{"id":"11"}]}]}}"#,
        );
        assert_eq!(
            ready.payload.at(&["d", "user", "premium_type"]),
            Some(&Val::Int(2))
        );
        assert_eq!(w.account.premium_type, 0, "the real tier is remembered");
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/11/messages".into(),
            body: Some(crate::plugins::testing::j(
                r#"{"content":"<:ember:111111> <:other:999999>","nonce":"1"}"#,
            )),
            ..Default::default()
        };
        FakeNitro.on_request(&mut w.cx(), &mut req);
        assert!(req.body_changed);
        let c = req.body.unwrap().str_at(&["content"]).unwrap().to_string();
        assert!(c.starts_with("<:ember:111111> [other]("), "{c}");
        // Real Nitro: nothing changes.
        w.account.premium_type = 2;
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/11/messages".into(),
            body: Some(crate::plugins::testing::j(
                r#"{"content":"<:other:999999>"}"#,
            )),
            ..Default::default()
        };
        FakeNitro.on_request(&mut w.cx(), &mut req);
        assert!(!req.body_changed);
    }
}
