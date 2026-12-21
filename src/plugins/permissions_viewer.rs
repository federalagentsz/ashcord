//! See someone's roles and what they may do in a channel (Vencord: PermissionsViewer): `/permissions
//! @someone`, or `/permissions` for yourself. Vencord shows it in profiles and the channel menu.

use super::show_me_your_name::{each_member, has_members};
use super::{
    Cx, Dispatch, Info, Plugin, Request, command, message_route_channel, reply, target_user,
};
use crate::config::Config;
use crate::val::Val;
use std::collections::HashMap;
use std::sync::Mutex;

const ADMINISTRATOR: u64 = 1 << 3;
const NAMES: [(u32, &str); 43] = [
    (3, "Administrator"),
    (10, "View Channel"),
    (4, "Manage Channels"),
    (28, "Manage Roles"),
    (30, "Manage Expressions"),
    (7, "View Audit Log"),
    (19, "View Insights"),
    (29, "Manage Webhooks"),
    (5, "Manage Server"),
    (0, "Create Invite"),
    (26, "Change Nickname"),
    (27, "Manage Nicknames"),
    (1, "Kick Members"),
    (2, "Ban Members"),
    (40, "Timeout Members"),
    (11, "Send Messages"),
    (38, "Send Messages in Threads"),
    (35, "Create Public Threads"),
    (36, "Create Private Threads"),
    (14, "Embed Links"),
    (15, "Attach Files"),
    (6, "Add Reactions"),
    (18, "Use External Emoji"),
    (37, "Use External Stickers"),
    (17, "Mention Everyone"),
    (13, "Manage Messages"),
    (34, "Manage Threads"),
    (16, "Read Message History"),
    (12, "Send TTS Messages"),
    (46, "Send Voice Messages"),
    (49, "Create Polls"),
    (31, "Use App Commands"),
    (39, "Use Activities"),
    (20, "Connect"),
    (21, "Speak"),
    (9, "Video"),
    (25, "Use Voice Activity"),
    (8, "Priority Speaker"),
    (22, "Mute Members"),
    (23, "Deafen Members"),
    (24, "Move Members"),
    (32, "Request to Speak"),
    (33, "Manage Events"),
];

#[derive(Default)]
struct Known {
    /// Server → role → its permissions (the server's own ID is @everyone).
    roles: HashMap<u64, HashMap<u64, u64>>,
    /// Channel → (role or user, allowed, denied).
    overwrites: HashMap<u64, Vec<(u64, u64, u64)>>,
    /// Channel → the one it's in (a thread's channel).
    parents: HashMap<u64, u64>,
    /// (server, user) → roles.
    members: HashMap<(u64, u64), Vec<u64>>,
}

fn bits(v: &Val, key: &str) -> u64 {
    let v = v.get(key);
    v.and_then(Val::as_str)
        .and_then(|s| s.parse().ok())
        .or_else(|| v.and_then(Val::as_i64).map(|n| n as u64))
        .unwrap_or(0)
}

impl Known {
    fn role(&mut self, guild: u64, r: &Val) {
        if let Some(id) = r.id_at(&["id"]) {
            let roles = self.roles.entry(guild).or_default();
            roles.insert(id, bits(r, "permissions"));
        }
    }

    fn channel(&mut self, c: &Val) {
        let Some(id) = c.id_at(&["id"]) else { return };
        if let Some(p) = c.id_at(&["parent_id"]) {
            self.parents.insert(id, p);
        }
        if let Some(l) = c.get("permission_overwrites") {
            let one = |o: &Val| Some((o.id_at(&["id"])?, bits(o, "allow"), bits(o, "deny")));
            let l = l.as_list().iter().filter_map(one).collect();
            self.overwrites.insert(id, l);
        }
    }

    fn guild(&mut self, g: &Val) {
        let Some(id) = g.id_at(&["id"]) else { return };
        let list = |path: &[&str]| g.at(path).map(Val::as_list).unwrap_or_default();
        for path in [&["roles"][..], &["partial_updates", "roles"]] {
            list(path).iter().for_each(|r| self.role(id, r));
        }
        for path in [
            &["channels"][..],
            &["threads"],
            &["partial_updates", "channels"],
        ] {
            list(path).iter().for_each(|c| self.channel(c));
        }
    }

    /// What Discord's documentation says a member may do in a channel.
    fn permissions(&self, guild: u64, channel: u64, owner: bool, user: u64) -> Option<u64> {
        let roles = self.roles.get(&guild)?;
        let mine = self.members.get(&(guild, user))?;
        let of = |id: &u64| roles.get(id).copied().unwrap_or(0);
        let mut p = mine.iter().map(of).fold(of(&guild), |a, b| a | b);
        if owner || p & ADMINISTRATOR != 0 {
            return Some(u64::MAX);
        }
        let parent = || self.overwrites.get(self.parents.get(&channel)?);
        let Some(ows) = self.overwrites.get(&channel).or_else(parent) else {
            return Some(p);
        };
        let everyone = |id: u64| id == guild;
        let role = |id: u64| id != guild && mine.contains(&id);
        let me = |id: u64| id == user;
        for applies in [&everyone as &dyn Fn(u64) -> bool, &role, &me] {
            let (mut allow, mut deny) = (0, 0);
            for (_, a, d) in ows.iter().filter(|o| applies(o.0)) {
                allow |= a;
                deny |= d;
            }
            p = p & !deny | allow;
        }
        Some(p)
    }
}

#[derive(Default)]
pub struct PermissionsViewer {
    known: Mutex<Known>,
}

impl PermissionsViewer {
    fn describe(&self, cx: &Cx, guild: u64, channel: u64, user: u64) -> String {
        let k = self.known.lock().unwrap();
        let owner = cx.account.guild_info.get(&guild).and_then(|i| i.owner) == Some(user);
        let Some(p) = k.permissions(guild, channel, owner, user) else {
            return format!(
                "Ashcord hasn't seen <@{user}>'s roles yet. Open the member list, or wait until they write something."
            );
        };
        let names = |has: bool| {
            let l: Vec<_> = NAMES
                .iter()
                .filter(|(bit, _)| (p >> bit & 1 == 1) == has)
                .map(|(_, n)| *n)
                .collect();
            if l.is_empty() {
                "nothing".into()
            } else {
                l.join(", ")
            }
        };
        let mut out = vec![format!("<@{user}> in <#{channel}>")];
        let roles = &k.members[&(guild, user)];
        if !roles.is_empty() {
            let l: Vec<_> = roles.iter().map(|r| format!("<@&{r}>")).collect();
            out.push(format!("**Roles:** {}", l.join(" ")));
        }
        if owner {
            out.push("**Server owner:** may do everything".into());
        } else if p == u64::MAX {
            out.push("**Administrator:** may do everything".into());
        } else {
            out.push(format!("**May:** {}", names(true)));
            out.push(format!("**May not:** {}", names(false)));
        }
        out.join("\n")
    }
}

impl Plugin for PermissionsViewer {
    fn info(&self) -> Info {
        Info {
            id: "permissions_viewer",
            vencord: "PermissionsViewer",
            about: "/permissions @someone shows their roles and what they may do in the channel",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.permissions_viewer.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn needs_messages(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let mut k = self.known.lock().unwrap();
        let t = d.event().unwrap_or("").to_string();
        let Some(v) = d.data() else { return };
        let mut add = |guild: Option<u64>, v: &mut Val| {
            each_member(v, cx.account, &mut |w, m| {
                if let (Some(g), Some(r)) = (guild, m.get("roles")) {
                    let r = r.as_list().iter().filter_map(Val::snowflake).collect();
                    k.members.insert((g, w.id), r);
                }
            });
        };
        if t == "READY" {
            let guilds: Vec<_> = v
                .get("guilds")
                .map(Val::as_list)
                .unwrap_or_default()
                .iter()
                .map(|g| g.id_at(&["id"]))
                .collect();
            // One list of members for each server, in the same order.
            let lists = v.get_mut("merged_members").and_then(Val::as_list_mut);
            for (g, list) in guilds.into_iter().zip(lists.into_iter().flatten()) {
                add(g, list);
            }
            let guilds = v.get("guilds").map(Val::as_list).unwrap_or_default();
            guilds.iter().for_each(|g| k.guild(g));
            return;
        }
        let guild = v.id_at(&["guild_id"]);
        match t.as_str() {
            "GUILD_CREATE" => {
                add(v.id_at(&["id"]), v);
                k.guild(v);
            }
            "GUILD_UPDATE" => k.guild(v),
            "GUILD_ROLE_CREATE" | "GUILD_ROLE_UPDATE" => {
                if let (Some(g), Some(r)) = (guild, v.get("role")) {
                    k.role(g, r);
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "THREAD_CREATE" => k.channel(v),
            _ if has_members(Some(&t)) => add(guild, v),
            _ => {}
        }
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, args) = command(req, "/permissions")?;
        let user = target_user(cx.account, req, &args).or(cx.account.user_id);
        let text = match (cx.account.channel_guild.get(&channel), user) {
            (Some(g), Some(u)) => self.describe(cx, *g, channel, u),
            _ => "Send `/permissions` in a server's channel.".into(),
        };
        reply(req, channel, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn follows_discords_rules() {
        let mut w = World::new();
        let p = PermissionsViewer::default();
        // @everyone may view (1024) and send (2048); role 20 may manage messages (8192); 21 is admin.
        w.dispatch(
            &p,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1","username":"me"},
                "guilds":[{"id":"9","channels":[]},{"id":"10","properties":{"owner_id":"5"},
                    "roles":[{"id":"10","permissions":"3072"},{"id":"20","permissions":"8192"},{"id":"21","permissions":"8"}],
                    "channels":[{"id":"11","permission_overwrites":[
                        {"id":"10","type":0,"allow":"0","deny":"2048"},{"id":"20","type":0,"allow":"2048","deny":"8192"},
                        {"id":"3","type":1,"allow":"16384","deny":"1024"}]}],
                    "threads":[{"id":"12","parent_id":"11"}]}],
                "merged_members":[[],[{"user_id":"1","roles":["20"]}]]}}"#,
        );
        w.dispatch(
            &p,
            r#"{"op":0,"t":"MESSAGE_CREATE","d":{"id":"500","guild_id":"10","channel_id":"11","content":"",
                "author":{"id":"3","username":"cy"},"member":{"roles":[]}}}"#,
        );
        let k = p.known.lock().unwrap();
        assert_eq!(
            k.permissions(10, 11, false, 1),
            Some(3072),
            "role overwrites"
        );
        assert_eq!(k.permissions(10, 12, false, 1), Some(3072), "thread");
        assert_eq!(k.permissions(10, 99, false, 1), Some(3072 | 8192));
        assert_eq!(
            k.permissions(10, 11, false, 3),
            Some(16384),
            "own overwrite"
        );
        assert_eq!(k.permissions(10, 11, true, 3), Some(u64::MAX));
        assert_eq!(k.permissions(10, 11, false, 4), None, "roles not seen");
        drop(k);
        let me = w.command(&p, "/permissions <@1>").unwrap();
        assert!(me.contains("**Roles:** <@&20>\n**May:** View Channel, Send Messages\n"));
        let author = w.command(&p, "/permissions").unwrap();
        assert!(
            author.starts_with("<@3>"),
            "the author of the message replied to"
        );
    }
}
