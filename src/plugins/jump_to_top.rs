//! Go to the first message of a channel (Vencord: JumpToTop): `/top` gives you a link to it.

use super::{Cx, Info, Plugin, Request, command, message_route_channel, reply};
use crate::config::Config;

pub struct JumpToTop;

impl Plugin for JumpToTop {
    fn info(&self) -> Info {
        Info {
            id: "jump_to_top",
            vencord: "JumpToTop",
            about: "/top gives you a link to the first message of the channel",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.jump_to_top.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, _) = command(req, "/top")?;
        let guild = match cx.account.channel_guild.get(&channel) {
            Some(g) => g.to_string(),
            None => "@me".into(),
        };
        // The client goes to the message closest to this ID; nothing in a channel is older than it.
        let text = format!("https://discord.com/channels/{guild}/{channel}/{channel}");
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn links_to_the_start() {
        let mut w = World::new();
        let mut go = || w.command(&JumpToTop, "/top").unwrap();
        assert_eq!(go(), "https://discord.com/channels/@me/11/11");
        w.account.channel_guild.insert(11, 10);
        let url = w.command(&JumpToTop, "/top").unwrap();
        assert_eq!(url, "https://discord.com/channels/10/11/11");
    }
}
