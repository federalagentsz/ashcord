//! Plugins. Each one hooks REST calls (requests and responses) and/or gateway traffic (server events
//! and what the client sends), through the same [`Val`] type whatever the encoding.

use crate::config::{Config, Paths};
use crate::state::Account;
use crate::val::Val;

mod anonymise_file_names;
mod auto_dnd_while_playing;
mod better_sessions;
mod blur_nsfw;
mod call_timer;
mod clear_urls;
mod custom_commands;
mod custom_idle;
mod custom_rpc;
mod dearrow;
mod disable_call_idle;
mod edit_users;
mod experiments;
mod fake_nitro;
mod fake_profile_themes;
mod friends_since;
mod game_activity;
mod i_love_spam;
mod ignore_activities;
mod image_link;
mod jump_to_top;
mod media_links;
mod message_latency;
mod message_link_embeds;
mod message_logger;
pub mod music_rich_presence;
mod mutual_group_dms;
mod no_blocked_messages;
mod no_profile_themes;
mod no_reply_mention;
mod no_track;
mod one_ping_per_dm;
mod override_forum_defaults;
mod permissions_viewer;
mod pin_dms;
mod platform_indicators;
mod preview_message;
mod relationship_notifier;
mod reveal_all_spoilers;
mod review_db;
mod send_timestamps;
mod server_info;
mod show_me_your_name;
mod show_timeout_duration;
mod silent_message_toggle;
mod silent_typing;
mod spotify_share_commands;
mod summaries;
mod text_replace;
mod unindent;
mod user_voice_show;
mod vc_narrator;
mod view_icons;
mod view_raw;
mod voice_messages;

pub use fake_profile_themes::encode as theme_code;

pub struct Cx<'a> {
    pub cfg: &'a Config,
    pub account: &'a mut Account,
    pub paths: &'a Paths,
}

/// Text that takes a while to get (from another service).
pub type Later = std::pin::Pin<Box<dyn Future<Output = String> + Send>>;

/// A REST request on its way to Discord. `route` is the path without the `/api/vN` prefix.
#[derive(Default)]
pub struct Request {
    pub method: String,
    pub route: String,
    pub body: Option<Val>,
    pub body_changed: bool,
    /// The answer to give with the status `on_request` returns (none = an empty answer).
    pub reply: Option<Val>,
    /// Waited for, then put in `reply` as its text.
    pub later: Option<Later>,
}

/// One server → client gateway payload. Plugins may change it, add payloads after it, or drop it.
pub struct Dispatch {
    pub payload: Val,
    pub extra: Vec<Val>,
    pub changed: bool,
    pub drop: bool,
}

impl Dispatch {
    pub fn event(&self) -> Option<&str> {
        self.payload.str_at(&["t"])
    }
    pub fn data(&mut self) -> Option<&mut Val> {
        self.payload.get_mut("d")
    }
    /// Replace this event with another event type and data, keeping the sequence number.
    pub fn rewrite(&mut self, t: &str, d: Val) {
        let tv = self
            .payload
            .get("t")
            .map(|v| v.str_like(t))
            .unwrap_or(Val::Str(t.into()));
        self.payload.set("t", tv);
        self.payload.set("d", d);
        self.changed = true;
    }
}

pub struct Info {
    pub id: &'static str,
    pub vencord: &'static str,
    pub about: &'static str,
}

pub trait Plugin: Send + Sync {
    fn info(&self) -> Info;
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugin_enabled(self.info().id).unwrap_or(false)
    }
    /// Whether this plugin needs the gateway decoded at all (decoding costs a little CPU).
    fn uses_gateway(&self) -> bool {
        false
    }
    /// Whether this plugin looks up messages with [`Account::seen`].
    fn needs_messages(&self) -> bool {
        false
    }
    /// Whether the request body (JSON) is needed for this route.
    fn wants_request(&self, _method: &str, _route: &str) -> bool {
        false
    }
    /// Return `Some(status)` to answer locally instead of sending the request to Discord.
    fn on_request(&self, _cx: &mut Cx, _req: &mut Request) -> Option<u16> {
        None
    }
    fn wants_response(&self, _method: &str, _route: &str) -> bool {
        false
    }
    /// Read, and optionally change, a JSON answer from the API. Return true if it was changed.
    fn on_response(&self, _cx: &mut Cx, _method: &str, _route: &str, _body: &mut Val) -> bool {
        false
    }
    fn on_dispatch(&self, _cx: &mut Cx, _d: &mut Dispatch) {}
    /// A payload the client sends (op + data). Return true if it was changed.
    fn on_send(&self, _cx: &mut Cx, _payload: &mut Val) -> bool {
        false
    }
}

pub fn all() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(no_track::NoTrack),
        Box::new(silent_typing::SilentTyping),
        // Before the plugins that hide games, so it still sees them.
        Box::new(auto_dnd_while_playing::AutoDndWhilePlaying),
        Box::new(view_raw::ViewRaw),
        Box::new(blur_nsfw::BlurNsfw),
        // After blur_nsfw: with both on, spoilers are open.
        Box::new(reveal_all_spoilers::RevealAllSpoilers),
        Box::new(image_link::ImageLink),
        Box::new(message_link_embeds::MessageLinkEmbeds),
        Box::new(message_logger::MessageLogger::default()),
        // After message_logger, so it doesn't log the added line.
        Box::new(message_latency::MessageLatency),
        Box::new(dearrow::Dearrow::default()),
        Box::new(fake_nitro::FakeNitro),
        Box::new(relationship_notifier::RelationshipNotifier),
        Box::new(game_activity::GameActivityToggle),
        Box::new(unindent::Unindent),
        Box::new(clear_urls::ClearUrls::default()),
        Box::new(send_timestamps::SendTimestamps),
        Box::new(silent_message_toggle::SilentMessageToggle::default()),
        Box::new(ignore_activities::IgnoreActivities),
        Box::new(experiments::Experiments),
        Box::new(spotify_share_commands::SpotifyShareCommands::default()),
        Box::new(friends_since::FriendsSince::default()),
        Box::new(mutual_group_dms::MutualGroupDms),
        Box::new(voice_messages::VoiceMessages::default()),
        Box::new(disable_call_idle::DisableCallIdle),
        Box::new(better_sessions::BetterSessions),
        Box::new(custom_idle::CustomIdle::default()),
        Box::new(custom_rpc::CustomRpc),
        Box::new(music_rich_presence::MusicRichPresence),
        Box::new(fake_profile_themes::FakeProfileThemes),
        Box::new(no_profile_themes::NoProfileThemes),
        Box::new(i_love_spam::ILoveSpam),
        Box::new(no_blocked_messages::NoBlockedMessages::default()),
        Box::new(no_reply_mention::NoReplyMention),
        Box::new(one_ping_per_dm::OnePingPerDm::default()),
        // Before the plugins that rewrite what you send: these commands never go out.
        Box::new(pin_dms::PinDms::default()),
        Box::new(jump_to_top::JumpToTop),
        Box::new(call_timer::CallTimer::default()),
        Box::new(media_links::MediaLinks),
        Box::new(view_icons::ViewIcons::default()),
        Box::new(permissions_viewer::PermissionsViewer::default()),
        Box::new(review_db::ReviewDb),
        Box::new(server_info::ServerInfo),
        Box::new(summaries::Summaries),
        Box::new(platform_indicators::PlatformIndicators::default()),
        Box::new(user_voice_show::UserVoiceShow),
        Box::new(show_timeout_duration::ShowTimeoutDuration),
        Box::new(show_me_your_name::ShowMeYourName),
        // After show_me_your_name, so a name you chose wins.
        Box::new(edit_users::EditUsers),
        Box::new(vc_narrator::VcNarrator::default()),
        Box::new(custom_commands::CustomCommands),
        Box::new(text_replace::TextReplace),
        Box::new(override_forum_defaults::OverrideForumDefaults),
        // After the plugins that rewrite what you send, so the preview shows their work.
        Box::new(preview_message::PreviewMessage),
        // After voice_messages, which looks uploads up by their original name.
        Box::new(anonymise_file_names::AnonymiseFileNames),
    ]
}

/// The message content of a send or edit (`POST`/`PATCH /channels/{id}/messages`), for plugins that
/// rewrite what you type. Returns the body and its text.
pub fn outgoing_text(req: &mut Request) -> Option<(&mut Val, String)> {
    if !matches!(req.method.as_str(), "POST" | "PATCH")
        || message_route_channel(&req.route).is_none()
    {
        return None;
    }
    let body = req.body.as_mut()?;
    let text = body.str_at(&["content"])?.to_string();
    Some((body, text))
}

/// What follows `name` if `req` sends a new message that is that command: `/pin`, `/preview some text`.
pub fn command(req: &Request, name: &str) -> Option<(u64, String)> {
    if req.method != "POST" || !req.route.trim_end_matches('/').ends_with("/messages") {
        return None;
    }
    let channel = message_route_channel(&req.route)?;
    let rest = req
        .body
        .as_ref()?
        .str_at(&["content"])?
        .strip_prefix(name)?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace))
        .then(|| (channel, rest.trim().to_string()))
}

/// Answer a message you send with one only you can see, instead of sending it. It has the shape of the
/// client's own local bot messages (user 1).
pub fn reply(req: &mut Request, channel: u64, text: &str) -> Option<u16> {
    let now = chrono::Utc::now();
    let id = ((now.timestamp_millis() - DISCORD_EPOCH_MS) << 22).to_string();
    let nonce = req.body.as_ref().and_then(|b| b.str_at(&["nonce"]));
    req.reply = Some(Val::from_json(serde_json::json!({
        "id": id, "nonce": nonce, "type": 0, "flags": 64, "channel_id": channel.to_string(),
        "content": text, "timestamp": now.to_rfc3339(), "edited_timestamp": null,
        "author": {"id": "1", "username": "Ashcord", "discriminator": "0000", "avatar": "clyde", "bot": true},
        "attachments": [], "embeds": [], "components": [], "mentions": [], "mention_roles": [],
        "mention_everyone": false, "pinned": false, "tts": false,
    })));
    Some(200)
}

/// The message that a command was sent as a reply to, or what to tell the user.
pub fn replied<'a>(account: &'a Account, req: &Request) -> Result<&'a Val, &'static str> {
    let id = req
        .body
        .as_ref()
        .and_then(|b| b.id_at(&["message_reference", "message_id"]))
        .ok_or("Send this as a reply to a message.")?;
    account
        .seen(id)
        .ok_or("Ashcord hasn't seen that message. Press Ctrl+R, open the channel and try again.")
}

/// Who a command is about: a mention or user ID after it, or the author of the message it replies to.
pub fn target_user(account: &Account, req: &Request, args: &str) -> Option<u64> {
    let id = args
        .trim_start_matches(['<', '@', '!'])
        .trim_end_matches('>');
    id.parse()
        .ok()
        .or_else(|| replied(account, req).ok()?.id_at(&["author", "id"]))
}

/// The message in a new-message or edit event.
pub fn event_message(d: &mut Dispatch) -> Option<&mut Val> {
    matches!(d.event(), Some("MESSAGE_CREATE" | "MESSAGE_UPDATE"))
        .then(|| d.data())
        .flatten()
}

const DISCORD_EPOCH_MS: i64 = 1_420_070_400_000;

/// When a Discord ID was made.
pub fn created_at(id: u64) -> Option<chrono::DateTime<chrono::Utc>> {
    chrono::DateTime::from_timestamp_millis((id >> 22) as i64 + DISCORD_EPOCH_MS)
}

/// The messages in an event or API answer that carries some.
pub fn is_history(method: &str, route: &str) -> bool {
    method == "GET"
        && message_route_channel(route).is_some()
        && route.trim_end_matches('/').ends_with("/messages")
}

/// The data of a presence update you send (op 3), if `payload` is one.
pub fn presence(payload: &mut Val) -> Option<&mut Val> {
    if payload.get("op").and_then(Val::as_i64) != Some(3) {
        return None;
    }
    payload.get_mut("d")
}

/// The user id of a profile request (`GET /users/{id}/profile`).
pub fn profile_route_user(method: &str, route: &str) -> Option<u64> {
    let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
    match (method, seg.as_slice()) {
        ("GET", ["users", id, "profile"]) => id.parse().ok(),
        _ => None,
    }
}

/// Add a line under the "About me" a profile answer shows (the server profile's, if it has one).
pub fn add_profile_line(profile: &mut Val, line: &str) {
    for path in [&["user_profile"][..], &["guild_member_profile"][..]] {
        let Some(p) = path.iter().try_fold(&mut *profile, |v, k| v.get_mut(k)) else {
            continue;
        };
        let bio = p.str_at(&["bio"]).unwrap_or("").to_string();
        if path[0] == "guild_member_profile" && bio.is_empty() {
            continue; // An empty server bio shows the main one.
        }
        let joined = if bio.is_empty() {
            line.to_string()
        } else {
            format!("{bio}\n\n{line}")
        };
        p.set("bio", Val::Str(joined));
    }
}

/// `/api/v9/channels/1/messages` → `/channels/1/messages`; other paths stay as they are.
pub fn route_of(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("/api/") {
        if let Some((ver, tail)) = rest.split_once('/')
            && ver.len() > 1
            && ver.starts_with('v')
            && ver[1..].chars().all(|c| c.is_ascii_digit())
        {
            return format!("/{tail}");
        }
        return format!("/{rest}");
    }
    path.to_string()
}

/// Channel id from `/channels/{id}/messages` (and `/channels/{id}/messages/{mid}`).
pub fn message_route_channel(route: &str) -> Option<u64> {
    let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
    match seg.as_slice() {
        ["channels", id, "messages"] | ["channels", id, "messages", _] => id.parse().ok(),
        _ => None,
    }
}

#[cfg(test)]
pub mod testing {
    use super::*;

    pub fn j(s: &str) -> Val {
        Val::from_json(serde_json::from_str(s).unwrap())
    }

    pub struct World {
        pub cfg: Config,
        pub account: Account,
        pub paths: Paths,
    }

    impl World {
        pub fn new() -> World {
            let dir = std::env::temp_dir().join(format!(
                "ashcord-test-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            World {
                cfg: Config::default(),
                account: Account::default(),
                paths: Paths {
                    config: dir.join("config.toml"),
                    data: dir,
                },
            }
        }
        pub fn cx(&mut self) -> Cx<'_> {
            Cx {
                cfg: &self.cfg,
                account: &mut self.account,
                paths: &self.paths,
            }
        }
        pub fn dispatch(&mut self, p: &dyn Plugin, payload: &str) -> Dispatch {
            let mut d = Dispatch {
                payload: j(payload),
                extra: vec![],
                changed: false,
                drop: false,
            };
            if let (Some(t), Some(data)) =
                (d.event().map(str::to_string), d.payload.get("d").cloned())
            {
                self.account.track(&t, &data);
                if t.starts_with("MESSAGE_") {
                    self.account.see(&data);
                }
            }
            p.on_dispatch(&mut self.cx(), &mut d);
            d
        }
        /// Send `text` in channel 11 as a reply to message 500, and get the plugin's local answer.
        pub fn command(&mut self, p: &dyn Plugin, text: &str) -> Option<String> {
            let mut req = Request {
                method: "POST".into(),
                route: "/channels/11/messages".into(),
                body: Some(Val::from_json(serde_json::json!({
                    "content": text, "message_reference": {"message_id": "500"},
                }))),
                ..Default::default()
            };
            p.on_request(&mut self.cx(), &mut req)?;
            Some(req.reply?.str_at(&["content"])?.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes() {
        assert_eq!(
            route_of("/api/v9/channels/1/messages"),
            "/channels/1/messages"
        );
        assert_eq!(route_of("/api/science"), "/science");
        assert_eq!(route_of("/assets/app.js"), "/assets/app.js");
        assert_eq!(message_route_channel("/channels/42/messages"), Some(42));
        assert_eq!(message_route_channel("/channels/42/messages/7"), Some(42));
        assert_eq!(message_route_channel("/channels/42/typing"), None);
    }

    #[test]
    fn ids_are_unique() {
        let mut ids: Vec<_> = all().iter().map(|p| p.info().id).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
        let cfg = Config::default();
        for p in all() {
            assert!(
                cfg.plugin_enabled(p.info().id).is_some(),
                "{} has no config section",
                p.info().id
            );
        }
    }
}
