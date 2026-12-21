//! Links to everything in a message (Vencord: VoiceDownload, CopyStickerLinks, CopyEmojiMarkdown,
//! ImageFilename and ReverseImageSearch): reply to it with `/links`. You get its files by name (voice
//! messages too), stickers and emoji, and image search links for the pictures.

use super::{Cx, Info, Plugin, Request, command, message_route_channel, replied, reply};
use crate::config::Config;
use crate::val::Val;
use crate::web::encode;
use regex::Regex;
use std::sync::LazyLock;

pub struct MediaLinks;

static EMOJI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<(a?):(\w+):(\d+)>").unwrap());

const SEARCH: [(&str, &str); 4] = [
    ("Google", "https://lens.google.com/uploadbyurl?url="),
    (
        "Yandex",
        "https://yandex.com/images/search?rpt=imageview&url=",
    ),
    ("SauceNAO", "https://saucenao.com/search.php?url="),
    ("TinEye", "https://www.tineye.com/search?url="),
];

fn link(name: &str, url: &str) -> String {
    // Brackets in a name would end the link early.
    let name = name.replace(['[', ']', '`'], "");
    format!("[{name}](<{url}>)")
}

fn image(name: &str, url: &str) -> String {
    let search: Vec<_> = SEARCH
        .iter()
        .map(|(n, base)| link(n, &format!("{base}{}", encode(url))))
        .collect();
    format!("{} (search: {})", link(name, url), search.join(", "))
}

fn collect(m: &Val, out: &mut Vec<String>) {
    let list = |key: &str| m.get(key).map(Val::as_list).unwrap_or_default();
    for f in list("attachments") {
        let Some(url) = f.str_at(&["url"]) else {
            continue;
        };
        let name = f.str_at(&["filename"]).unwrap_or("file");
        let picture = f
            .str_at(&["content_type"])
            .is_some_and(|t| t.starts_with("image/"));
        out.push(if picture {
            image(name, url)
        } else {
            link(name, url)
        });
    }
    for e in list("embeds") {
        for key in ["image", "thumbnail"] {
            if let Some(url) = e.str_at(&[key, "url"]) {
                out.push(image("picture", url));
            }
        }
    }
    for s in list("sticker_items") {
        if let (Some(id), Some(name)) = (s.id_at(&["id"]), s.str_at(&["name"])) {
            let ext = match s.get("format_type").and_then(Val::as_i64) {
                Some(3) => "json",
                Some(4) => "gif",
                _ => "png",
            };
            let url = format!("https://media.discordapp.net/stickers/{id}.{ext}?size=4096");
            out.push(format!("Sticker {}", link(name, &url)));
        }
    }
    for c in EMOJI.captures_iter(m.str_at(&["content"]).unwrap_or("")) {
        let ext = if &c[1] == "a" { "gif" } else { "png" };
        let url = format!("https://cdn.discordapp.com/emojis/{}.{ext}", &c[3]);
        let line = format!("Emoji {} `{}`", link(&c[2], &url), &c[0]);
        if !out.contains(&line) {
            out.push(line);
        }
    }
    // A forwarded message has its content one level down.
    for s in list("message_snapshots") {
        if let Some(m) = s.get("message") {
            collect(m, out);
        }
    }
}

impl Plugin for MediaLinks {
    fn info(&self) -> Info {
        Info {
            id: "media_links",
            vencord: "VoiceDownload, CopyStickerLinks, CopyEmojiMarkdown, ImageFilename, ReverseImageSearch",
            about: "Reply to a message with /links for links to its files, stickers and emoji",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.media_links.enabled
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
        let (channel, _) = command(req, "/links")?;
        let text = match replied(cx.account, req) {
            Ok(m) => {
                let mut out = Vec::new();
                collect(m, &mut out);
                if out.is_empty() {
                    out.push("That message has no files, stickers or custom emoji.".into());
                }
                out.join("\n")
            }
            Err(e) => e.into(),
        };
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn lists_files_stickers_and_emoji() {
        let mut w = World::new();
        assert!(
            w.command(&MediaLinks, "/links")
                .unwrap()
                .contains("hasn't seen")
        );
        w.account.see(&j(
            r#"{"id":"500","content":"<a:hop:77> <a:hop:77>",
                "attachments":[{"filename":"voice-message.ogg","content_type":"audio/ogg","url":"https://cdn/v.ogg?ex=1"},
                    {"filename":"a[1].png","content_type":"image/png","url":"https://cdn/a.png?x=1&y"}],
                "sticker_items":[{"id":"70","name":"wave","format_type":4}]}"#,
        ));
        let text = w.command(&MediaLinks, "/links").unwrap();
        let l: Vec<&str> = text.lines().collect();
        assert_eq!(l.len(), 4, "{text}");
        assert_eq!(l[0], "[voice-message.ogg](<https://cdn/v.ogg?ex=1>)");
        assert!(l[1].starts_with("[a1.png](<https://cdn/a.png?x=1&y>) (search: [Google]("));
        assert!(l[1].contains("url=https%3A%2F%2Fcdn%2Fa.png%3Fx%3D1%26y>"));
        assert!(l[2].contains("/stickers/70.gif"));
        assert_eq!(
            l[3],
            "Emoji [hop](<https://cdn.discordapp.com/emojis/77.gif>) `<a:hop:77>`"
        );
    }
}
