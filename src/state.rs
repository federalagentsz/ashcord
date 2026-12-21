//! What Ashcord knows about the signed-in account, learned from the gateway: your user, your servers
//! and their emoji, which channel belongs to which server, and names for notifications.

use crate::val::Val;
use lru::LruCache;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Events for the client that belong to no server event; the gateway sends them right away.
#[derive(Default)]
pub struct Outbox {
    queue: Mutex<Vec<Val>>,
    pub ready: tokio::sync::Notify,
}

impl Outbox {
    pub fn push(&self, event: &str, data: Val) {
        self.queue.lock().unwrap().push(Val::Map(vec![
            (Val::Str("op".into()), Val::Int(0)),
            (Val::Str("t".into()), Val::Str(event.into())),
            (Val::Str("s".into()), Val::Null),
            (Val::Str("d".into()), data),
        ]));
        self.ready.notify_one();
    }
    pub fn take(&self) -> Vec<Val> {
        std::mem::take(&mut self.queue.lock().unwrap())
    }
}

/// How many recent messages are kept for the plugins that look one up later.
const SEEN: std::num::NonZeroUsize = std::num::NonZeroUsize::new(3000).unwrap();

#[derive(Default)]
pub struct GuildInfo {
    pub owner: Option<u64>,
    pub members: Option<i64>,
    pub online: Option<i64>,
    pub boosts: Option<i64>,
    /// Image hashes: icon, banner, splash.
    pub images: [Option<String>; 3],
}

pub struct Sticker {
    pub guild: u64,
    pub name: String,
    /// 1 PNG, 2 APNG, 3 Lottie, 4 GIF.
    pub format: i64,
}

#[derive(Default)]
pub struct Account {
    pub user_id: Option<u64>,
    /// The real Nitro tier (0 = none), before Fake Nitro changes what the client sees.
    pub premium_type: i64,
    pub guild_emojis: HashMap<u64, HashSet<u64>>,
    pub channel_guild: HashMap<u64, u64>,
    pub guild_names: HashMap<u64, String>,
    pub group_names: HashMap<u64, String>,
    /// Group DM → the other people in it.
    pub group_members: HashMap<u64, HashSet<u64>>,
    pub user_names: HashMap<u64, String>,
    /// User → username (`user_names` has the display name).
    pub handles: HashMap<u64, String>,
    pub channel_names: HashMap<u64, String>,
    pub guild_info: HashMap<u64, GuildInfo>,
    pub stickers: HashMap<u64, Sticker>,
    pub session_id: Option<String>,
    /// User → the voice channel they're in.
    pub voice: HashMap<u64, u64>,
    /// While a VOICE_STATE_UPDATE is handled: the channel that user was in before it.
    pub voice_before: Option<u64>,
    pub outbox: Arc<Outbox>,
    /// User → avatar hash.
    pub avatars: HashMap<u64, String>,
    /// Age-restricted channels, and the threads in them.
    pub nsfw: HashSet<u64>,
    /// The activity for the song you're listening to (music_rich_presence).
    pub playing: Option<Val>,
    /// A READY has been seen, so partial server data can be merged into what's known.
    synced: bool,
    /// The config changed since the client's cached server data went through the plugins.
    pub stale: bool,
    seen: Option<LruCache<u64, Val>>,
    self_actions: HashMap<String, Instant>,
}

fn display_name(u: &Val) -> Option<String> {
    u.str_at(&["global_name"])
        .or_else(|| u.str_at(&["username"]))
        .map(str::to_string)
}

impl Account {
    pub fn is_me(&self, id: Option<u64>) -> bool {
        id.is_some() && id == self.user_id
    }

    pub fn name_of(&self, user: u64) -> String {
        self.user_names
            .get(&user)
            .cloned()
            .unwrap_or_else(|| format!("user {user}"))
    }

    fn user(&mut self, u: &Val) {
        if let (Some(id), Some(name)) = (u.id_at(&["id"]), display_name(u)) {
            self.user_names.insert(id, name);
            if let Some(h) = u.str_at(&["username"]) {
                self.handles.insert(id, h.to_string());
            }
            if let Some(a) = u.str_at(&["avatar"]) {
                self.avatars.insert(id, a.to_string());
            }
        }
    }

    fn guild(&mut self, g: &Val) {
        let Some(id) = g.id_at(&["id"]) else { return };
        if let Some(name) = g
            .str_at(&["name"])
            .or_else(|| g.str_at(&["properties", "name"]))
        {
            self.guild_names.insert(id, name.to_string());
        }
        if let Some(emojis) = g.get("emojis") {
            self.guild_emojis.insert(
                id,
                emojis
                    .as_list()
                    .iter()
                    .filter_map(|e| e.id_at(&["id"]))
                    .collect(),
            );
        }
        let list = |path: &[&str]| g.at(path).map(Val::as_list).unwrap_or_default();
        // A client with cached data only gets what changed since, under `partial_updates`.
        let emojis = self.guild_emojis.entry(id).or_default();
        emojis.extend(
            list(&["partial_updates", "emojis"])
                .iter()
                .filter_map(|e| e.id_at(&["id"])),
        );
        for e in list(&["partial_updates", "deleted_emoji_ids"]) {
            e.snowflake().map(|e| emojis.remove(&e));
        }
        for s in list(&["stickers"])
            .iter()
            .chain(list(&["partial_updates", "stickers"]))
        {
            self.sticker(id, s);
        }
        for c in list(&["channels"])
            .iter()
            .chain(list(&["threads"]))
            .chain(list(&["partial_updates", "channels"]))
        {
            if let Some(cid) = c.id_at(&["id"]) {
                self.channel_guild.insert(cid, id);
                self.channel(cid, c);
            }
        }
        for v in list(&["voice_states"]) {
            self.voice_state(v);
        }
        let info = self.guild_info.entry(id).or_default();
        let num = |key: &str| {
            g.get(key)
                .or_else(|| g.at(&["properties", key]))
                .and_then(Val::as_i64)
        };
        info.members = num("member_count").or(info.members);
        info.boosts = num("premium_subscription_count").or(info.boosts);
        for (slot, key) in info.images.iter_mut().zip(["icon", "banner", "splash"]) {
            let v = g.get(key).or_else(|| g.at(&["properties", key]));
            if let Some(v) = v {
                *slot = v.as_str().map(str::to_string);
            }
        }
        info.owner = g
            .id_at(&["owner_id"])
            .or_else(|| g.id_at(&["properties", "owner_id"]))
            .or(info.owner);
    }

    fn sticker(&mut self, guild: u64, s: &Val) {
        if let (Some(id), Some(name)) = (s.id_at(&["id"]), s.str_at(&["name"])) {
            let format = s.get("format_type").and_then(Val::as_i64).unwrap_or(1);
            let name = name.to_string();
            self.stickers.insert(
                id,
                Sticker {
                    guild,
                    name,
                    format,
                },
            );
        }
    }

    fn channel(&mut self, id: u64, c: &Val) {
        let parent = c.id_at(&["parent_id"]);
        if c.get("nsfw").and_then(Val::as_bool) == Some(true)
            || parent.is_some_and(|p| self.nsfw.contains(&p))
        {
            self.nsfw.insert(id);
        } else {
            self.nsfw.remove(&id);
        }
        if let Some(n) = c.str_at(&["name"]) {
            self.channel_names.insert(id, n.to_string());
        }
    }

    fn voice_state(&mut self, v: &Val) {
        let Some(user) = v.id_at(&["user_id"]) else {
            return;
        };
        self.voice_before = match v.id_at(&["channel_id"]) {
            Some(c) => self.voice.insert(user, c),
            None => self.voice.remove(&user),
        };
    }

    /// Remember a message, so it can be looked up later by [`Account::seen`].
    pub fn see(&mut self, msg: &Val) {
        if let (Some(id), Some(_)) = (msg.id_at(&["id"]), msg.str_at(&["content"])) {
            self.seen
                .get_or_insert_with(|| LruCache::new(SEEN))
                .put(id, msg.clone());
        }
    }

    pub fn seen(&self, id: u64) -> Option<&Val> {
        self.seen.as_ref()?.peek(&id)
    }

    /// The client's IDENTIFY lists the server data it has cached, and Discord then leaves that out.
    /// When Ashcord doesn't know that data itself, or the plugin settings have changed since it was
    /// cached, ask for all of it (what the client itself sends when its cache is empty).
    pub fn request_full_sync(&self, identify: &mut Val) -> bool {
        if self.synced && !self.stale {
            return false;
        }
        let Some(Val::Map(state)) = identify
            .get_mut("d")
            .and_then(|d| d.get_mut("client_state"))
        else {
            return false;
        };
        state.retain(|(k, _)| k.as_str() == Some("guild_versions"));
        for (_, v) in state {
            *v = Val::map();
        }
        true
    }

    fn private_channel(&mut self, c: &Val) {
        let Some(id) = c.id_at(&["id"]) else { return };
        if c.at(&["type"]).and_then(Val::as_i64) != Some(3) {
            return;
        }
        for r in c.get("recipients").map(Val::as_list).unwrap_or_default() {
            self.user(r);
        }
        // READY lists group members as `recipient_ids` (users separately), events as `recipients`.
        let members: HashSet<u64> = c
            .get("recipient_ids")
            .map(|l| l.as_list().iter().filter_map(Val::snowflake).collect())
            .unwrap_or_else(|| {
                c.get("recipients")
                    .map(Val::as_list)
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|r| r.id_at(&["id"]))
                    .collect()
            });
        let name = c
            .str_at(&["name"])
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| {
                let mut ids: Vec<u64> = members.iter().copied().collect();
                ids.sort();
                let names: Vec<String> = ids
                    .into_iter()
                    .filter_map(|u| self.user_names.get(&u).cloned())
                    .collect();
                if names.is_empty() {
                    "a group DM".into()
                } else {
                    names.join(", ")
                }
            });
        self.group_names.insert(id, name);
        self.group_members.insert(id, members);
    }

    /// Update from a gateway dispatch, before plugins see it.
    pub fn track(&mut self, t: &str, d: &Val) {
        match t {
            "READY" => {
                self.synced = true;
                self.stale = false;
                self.voice.clear();
                self.session_id = d.str_at(&["session_id"]).map(str::to_string);
                if let Some(u) = d.get("user") {
                    self.user_id = u.id_at(&["id"]);
                    self.premium_type = u.at(&["premium_type"]).and_then(Val::as_i64).unwrap_or(0);
                    self.user(u);
                }
                for u in d.get("users").map(Val::as_list).unwrap_or_default() {
                    self.user(u);
                }
                for g in d.get("guilds").map(Val::as_list).unwrap_or_default() {
                    self.guild(g);
                }
                for c in d
                    .get("private_channels")
                    .map(Val::as_list)
                    .unwrap_or_default()
                {
                    self.private_channel(c);
                }
                for r in d.get("relationships").map(Val::as_list).unwrap_or_default() {
                    if let Some(u) = r.get("user") {
                        self.user(u);
                    }
                }
            }
            "READY_SUPPLEMENTAL" => {
                for g in d.get("guilds").map(Val::as_list).unwrap_or_default() {
                    for v in g.get("voice_states").map(Val::as_list).unwrap_or_default() {
                        self.voice_state(v);
                    }
                }
            }
            "VOICE_STATE_UPDATE" => {
                if let Some(u) = d.at(&["member", "user"]) {
                    self.user(u);
                }
                self.voice_state(d);
            }
            "GUILD_CREATE" | "GUILD_UPDATE" => self.guild(d),
            "GUILD_STICKERS_UPDATE" => {
                if let Some(g) = d.id_at(&["guild_id"]) {
                    self.stickers.retain(|_, s| s.guild != g);
                    for s in d.get("stickers").map(Val::as_list).unwrap_or_default() {
                        self.sticker(g, s);
                    }
                }
            }
            "GUILD_MEMBER_LIST_UPDATE" => {
                if let Some(g) = d.id_at(&["guild_id"]) {
                    let info = self.guild_info.entry(g).or_default();
                    let num = |k: &str| d.get(k).and_then(Val::as_i64);
                    info.members = num("member_count").or(info.members);
                    info.online = num("online_count").or(info.online);
                }
            }
            "GUILD_EMOJIS_UPDATE" => {
                if let Some(g) = d.id_at(&["guild_id"]) {
                    let ids = d.get("emojis").map(Val::as_list).unwrap_or_default();
                    self.guild_emojis
                        .insert(g, ids.iter().filter_map(|e| e.id_at(&["id"])).collect());
                }
            }
            "CHANNEL_CREATE" | "CHANNEL_UPDATE" | "THREAD_CREATE" | "THREAD_UPDATE"
            | "MESSAGE_CREATE" => {
                let cid = if t == "MESSAGE_CREATE" {
                    d.id_at(&["channel_id"])
                } else {
                    d.id_at(&["id"])
                };
                match (cid, d.id_at(&["guild_id"])) {
                    (Some(c), Some(g)) => {
                        self.channel_guild.insert(c, g);
                        if t != "MESSAGE_CREATE" {
                            self.channel(c, d);
                        }
                    }
                    _ if t.starts_with("CHANNEL") => self.private_channel(d),
                    _ => {}
                }
                if let Some(a) = d.get("author") {
                    self.user(a);
                }
            }
            "THREAD_LIST_SYNC" => {
                let g = d.id_at(&["guild_id"]);
                for th in d.get("threads").map(Val::as_list).unwrap_or_default() {
                    if let (Some(c), Some(g)) =
                        (th.id_at(&["id"]), g.or_else(|| th.id_at(&["guild_id"])))
                    {
                        self.channel_guild.insert(c, g);
                    }
                }
            }
            "CHANNEL_RECIPIENT_ADD" | "CHANNEL_RECIPIENT_REMOVE" => {
                if let (Some(c), Some(u)) = (d.id_at(&["channel_id"]), d.get("user")) {
                    self.user(u);
                    if let (Some(set), Some(uid)) =
                        (self.group_members.get_mut(&c), u.id_at(&["id"]))
                    {
                        if t == "CHANNEL_RECIPIENT_ADD" {
                            set.insert(uid);
                        } else {
                            set.remove(&uid);
                        }
                    }
                }
            }
            "CHANNEL_DELETE" if d.id_at(&["guild_id"]).is_none() => {
                if let Some(c) = d.id_at(&["id"]) {
                    self.group_members.remove(&c);
                    self.group_names.remove(&c);
                }
            }
            "RELATIONSHIP_ADD" => {
                if let Some(u) = d.get("user") {
                    self.user(u);
                }
            }
            "USER_UPDATE" if self.is_me(d.id_at(&["id"])) => {
                if let Some(p) = d.at(&["premium_type"]).and_then(Val::as_i64) {
                    self.premium_type = p;
                }
                self.user(d);
            }
            _ => {}
        }
    }

    /// Remember things you did yourself, so notifications don't report your own actions.
    pub fn record_request(&mut self, method: &str, route: &str, body: Option<&Val>) {
        let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
        let key = match (method, seg.as_slice()) {
            ("DELETE", ["users", "@me", "relationships", id]) => Some(format!("friend:{id}")),
            ("PUT", ["users", "@me", "relationships", id])
                if body.and_then(|b| b.at(&["type"])).and_then(Val::as_i64) == Some(2) =>
            {
                Some(format!("friend:{id}"))
            }
            ("DELETE", ["users", "@me", "guilds", id]) | ("DELETE", ["guilds", id]) => {
                Some(format!("guild:{id}"))
            }
            ("POST", ["guilds", id, "delete"]) => Some(format!("guild:{id}")),
            ("DELETE", ["channels", id]) => Some(format!("group:{id}")),
            _ => None,
        };
        if let Some(k) = key {
            self.self_actions.insert(k, Instant::now());
        }
        self.self_actions
            .retain(|_, t| t.elapsed() < Duration::from_secs(120));
    }

    pub fn did_myself(&self, key: &str) -> bool {
        self.self_actions
            .get(key)
            .is_some_and(|t| t.elapsed() < Duration::from_secs(60))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(s: &str) -> Val {
        Val::from_json(serde_json::from_str(s).unwrap())
    }

    #[test]
    fn learns_from_ready() {
        let mut a = Account::default();
        a.track(
            "READY",
            &j(r#"{"user":{"id":"1","username":"me","premium_type":0},
                  "guilds":[{"id":"10","properties":{"name":"Ember"},"emojis":[{"id":"100"}],"channels":[{"id":"11"}]}],
                  "private_channels":[{"id":"20","type":3,"name":"","recipients":[{"id":"2","username":"bo"}]}],
                  "relationships":[{"id":"3","type":1,"user":{"id":"3","username":"x","global_name":"Ex"}}]}"#),
        );
        assert!(a.is_me(Some(1)));
        assert_eq!(a.channel_guild.get(&11), Some(&10));
        assert!(a.guild_emojis[&10].contains(&100));
        assert_eq!(a.guild_names[&10], "Ember");
        assert_eq!(a.group_names[&20], "bo");
        assert!(a.group_members[&20].contains(&2));
        a.track(
            "CHANNEL_CREATE",
            &j(r#"{"id":"21","type":3,"recipient_ids":["3"]}"#),
        );
        assert_eq!(a.group_names[&21], "Ex");
        a.track(
            "CHANNEL_RECIPIENT_ADD",
            &j(r#"{"channel_id":"21","user":{"id":"4","username":"q"}}"#),
        );
        assert_eq!(a.group_members[&21].len(), 2);
        a.track("CHANNEL_DELETE", &j(r#"{"id":"21","type":3}"#));
        assert!(!a.group_members.contains_key(&21));
        assert_eq!(a.name_of(3), "Ex");
    }

    #[test]
    fn asks_for_everything_until_synced_then_merges_partial_updates() {
        let identify =
            r#"{"op":2,"d":{"client_state":{"guild_versions":{"10":"5"},"read_state_version":7}}}"#;
        let mut a = Account::default();
        let mut p = j(identify);
        assert!(a.request_full_sync(&mut p));
        assert_eq!(
            p.at(&["d", "client_state"]),
            Some(&j(r#"{"guild_versions":{}}"#))
        );
        a.track(
            "READY",
            &j(r#"{"user":{"id":"1","username":"me"},"guilds":[{"id":"10","properties":{"name":"Ember"},
                "emojis":[{"id":"100"},{"id":"101"}],"channels":[{"id":"11","name":"general"}]}]}"#),
        );
        assert!(!a.request_full_sync(&mut j(identify)));
        a.track(
            "READY",
            &j(r#"{"user":{"id":"1","username":"me"},"guilds":[{"id":"10","data_mode":"partial","properties":null,
                "partial_updates":{"emojis":[{"id":"102"}],"deleted_emoji_ids":["100"],"channels":[{"id":"12","name":"new"}]}}]}"#),
        );
        assert_eq!(a.guild_emojis[&10], HashSet::from([101, 102]));
        assert_eq!(a.guild_names[&10], "Ember");
        assert_eq!(a.channel_guild[&12], 10);
        // A config change means the client's cached copies went through other settings.
        a.stale = true;
        assert!(a.request_full_sync(&mut j(identify)));
    }

    #[test]
    fn follows_voice() {
        let mut a = Account::default();
        a.track(
            "VOICE_STATE_UPDATE",
            &j(r#"{"user_id":"2","channel_id":"11"}"#),
        );
        assert_eq!((a.voice.get(&2), a.voice_before), (Some(&11), None));
        a.track(
            "VOICE_STATE_UPDATE",
            &j(r#"{"user_id":"2","channel_id":null}"#),
        );
        assert_eq!((a.voice.get(&2), a.voice_before), (None, Some(11)));
    }

    #[test]
    fn remembers_own_actions() {
        let mut a = Account::default();
        a.record_request("DELETE", "/users/@me/guilds/55", None);
        assert!(a.did_myself("guild:55"));
        assert!(!a.did_myself("guild:56"));
    }
}
