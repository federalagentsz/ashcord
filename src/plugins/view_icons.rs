//! Full-size avatars, banners and server icons (Vencord: ViewIcons and CopyUserURLs).
//!
//! `/icon @someone`, or `/icon` as a reply, gives links to that person's avatar, banner and profile;
//! `/icon` on its own gives the server's. Banners only once you've opened that profile.

use super::{
    Cx, Info, Plugin, Request, command, message_route_channel, profile_route_user, reply,
    target_user,
};
use crate::config::Config;
use crate::state::Account;
use crate::val::Val;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct ViewIcons {
    banners: Mutex<HashMap<u64, String>>,
}

fn url(kind: &str, id: u64, hash: &str) -> String {
    let ext = if hash.starts_with("a_") { "gif" } else { "png" };
    format!("https://cdn.discordapp.com/{kind}/{id}/{hash}.{ext}?size=4096")
}

fn server(a: &Account, guild: u64) -> String {
    let images = a.guild_info.get(&guild).map(|i| &i.images);
    let lines: Vec<String> = images
        .into_iter()
        .flatten()
        .zip(["icons", "banners", "splashes"])
        .filter_map(|(hash, kind)| Some(url(kind, guild, hash.as_ref()?)))
        .collect();
    if lines.is_empty() {
        return "This server has no icon.".into();
    }
    lines.join("\n")
}

impl ViewIcons {
    fn user(&self, a: &Account, user: u64) -> String {
        let mut lines = vec![format!("<https://discord.com/users/{user}>")];
        match a.avatars.get(&user) {
            Some(h) => lines.push(url("avatars", user, h)),
            None => lines.push("No avatar (or Ashcord hasn't seen this person yet).".into()),
        }
        if let Some(h) = self.banners.lock().unwrap().get(&user) {
            lines.push(url("banners", user, h));
        }
        lines.join("\n")
    }
}

impl Plugin for ViewIcons {
    fn info(&self) -> Info {
        Info {
            id: "view_icons",
            vencord: "ViewIcons, CopyUserURLs",
            about: "/icon @someone for their full-size avatar, /icon for the server's",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.view_icons.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn needs_messages(&self) -> bool {
        true
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, _cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        if let Some(user) = profile_route_user(method, route) {
            let mut banners = self.banners.lock().unwrap();
            match body.str_at(&["user", "banner"]) {
                Some(h) => banners.insert(user, h.to_string()),
                None => banners.remove(&user),
            };
        }
        false
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, args) = command(req, "/icon")?;
        let a = &cx.account;
        let text = match (target_user(a, req, &args), a.channel_guild.get(&channel)) {
            (Some(u), _) => self.user(a, u),
            (None, Some(g)) if args.is_empty() => server(a, *g),
            _ => "Mention someone: `/icon @name`.".into(),
        };
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn links_people_and_servers() {
        let mut w = World::new();
        let p = ViewIcons::default();
        w.dispatch(
            &p,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1","username":"me"},"users":[{"id":"2","username":"bo","avatar":"a_ff"}],
                "guilds":[{"id":"10","channels":[{"id":"11"}],"properties":{"icon":"abc","banner":null}}]}}"#,
        );
        let mut prof = j(r#"{"user":{"id":"2","banner":"cc"}}"#);
        p.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof);
        assert_eq!(
            w.command(&p, "/icon <@2>").unwrap(),
            "<https://discord.com/users/2>\nhttps://cdn.discordapp.com/avatars/2/a_ff.gif?size=4096\n\
             https://cdn.discordapp.com/banners/2/cc.png?size=4096"
        );
        let icon = "https://cdn.discordapp.com/icons/10/abc.png?size=4096";
        assert_eq!(w.command(&p, "/icon").unwrap(), icon);
        w.account
            .see(&j(r#"{"id":"500","content":"","author":{"id":"2"}}"#));
        assert!(w.command(&p, "/icon").unwrap().contains("avatars/2"));
    }
}
