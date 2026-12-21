//! Facts about a server (Vencord: ServerInfo and MemberCount): send `/serverinfo` in one of its channels.
//! Vencord opens a window from the server's menu and shows the member count above the member list.

use super::{Cx, Info, Plugin, Request, command, created_at, message_route_channel, reply};
use crate::config::Config;
use crate::state::Account;

pub struct ServerInfo;

fn describe(a: &Account, guild: u64) -> String {
    let mut out = vec![format!(
        "**{}**",
        a.guild_names.get(&guild).map_or("This server", |n| n)
    )];
    if let Some(t) = created_at(guild) {
        out.push(format!("Created <t:{}:D>", t.timestamp()));
    }
    if let Some(i) = a.guild_info.get(&guild) {
        if let Some(o) = i.owner {
            out.push(format!("Owner <@{o}>"));
        }
        match (i.members, i.online) {
            (Some(m), Some(on)) => out.push(format!("{m} members, {on} online")),
            (Some(m), None) => out.push(format!("{m} members")),
            _ => {}
        }
        if let Some(b) = i.boosts {
            out.push(format!("{b} boosts"));
        }
    }
    out.push(format!(
        "{} emoji, {} stickers",
        a.guild_emojis.get(&guild).map_or(0, |e| e.len()),
        a.stickers.values().filter(|s| s.guild == guild).count()
    ));
    out.push(format!("ID `{guild}`"));
    out.join("\n")
}

impl Plugin for ServerInfo {
    fn info(&self) -> Info {
        Info {
            id: "server_info",
            vencord: "ServerInfo, MemberCount",
            about: "/serverinfo shows a server's owner, age, member count and more",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.server_info.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, _) = command(req, "/serverinfo")?;
        let text = match cx.account.channel_guild.get(&channel) {
            Some(g) => describe(cx.account, *g),
            None => "Send `/serverinfo` in a server's channel.".into(),
        };
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn lists_what_is_known() {
        let mut w = World::new();
        w.dispatch(
            &ServerInfo,
            r#"{"op":0,"t":"GUILD_CREATE","d":{"id":"175928847299117063","member_count":5,"premium_subscription_count":2,
                "properties":{"name":"Ember","owner_id":"2"},"emojis":[{"id":"100"}],"stickers":[{"id":"7","name":"s"}]}}"#,
        );
        w.dispatch(
            &ServerInfo,
            r#"{"op":0,"t":"GUILD_MEMBER_LIST_UPDATE","d":{"guild_id":"175928847299117063","member_count":6,"online_count":3}}"#,
        );
        assert_eq!(
            describe(&w.account, 175928847299117063),
            "**Ember**\nCreated <t:1462015105:D>\nOwner <@2>\n6 members, 3 online\n2 boosts\n\
             1 emoji, 1 stickers\nID `175928847299117063`"
        );
    }
}
