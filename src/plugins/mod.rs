//! Plugins. Each one hooks REST calls (requests and responses) and/or gateway traffic (server events
//! and what the client sends), through the same [`Val`] type whatever the encoding.

use crate::config::{Config, Paths};
use crate::state::Account;
use crate::val::Val;

mod anonymise_file_names;
mod auto_dnd_while_playing;
mod better_sessions;
mod clear_urls;
mod custom_idle;
mod custom_rpc;
pub mod dearrow;
mod disable_call_idle;
mod edit_users;
mod experiments;
mod fake_nitro;
mod fake_profile_themes;
mod game_activity;
mod i_love_spam;
mod ignore_activities;
mod image_link;
mod message_link_embeds;
mod message_logger;
pub mod music_rich_presence;
mod no_blocked_messages;
mod no_profile_themes;
mod no_track;
mod one_ping_per_dm;
pub mod open_in_app;
mod override_forum_defaults;
mod relationship_notifier;
mod send_timestamps;
mod silent_message_toggle;
mod silent_typing;
mod spotify_share_commands;
mod summaries;
pub mod text_replace;
mod unindent;
mod vc_narrator;

pub use fake_profile_themes::encode as theme_code;

pub struct Cx<'a> {
    pub cfg: &'a Config,
    pub account: &'a mut Account,
    pub paths: &'a Paths,
}

/// A REST request on its way to Discord. `route` is the path without the `/api/vN` prefix.
#[derive(Default)]
pub struct Request {
    pub method: String,
    pub route: String,
    pub body: Option<Val>,
    pub body_changed: bool,
    /// Set by `silent_message_toggle` when its button should go back to off.
    pub spent: bool,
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
        cfg.plugins.enabled(self.info().id).unwrap_or(false)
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

/// Plugins that only change what Discord's window shows or does: all of the work is in `src/client/`.
/// ID, Vencord name and description.
const IN_CLIENT: [(&str, &str, &str); 83] = [
    (
        "pin_dms",
        "PinDMs",
        "Right-click a DM to pin it in a named, coloured section at the top of the list",
    ),
    (
        "view_raw",
        "ViewRaw",
        "See and copy the raw text and data of messages, users, servers and channels",
    ),
    (
        "preview_message",
        "PreviewMessage",
        "A button next to the chat box shows your message as others would see it",
    ),
    (
        "jump_to_top",
        "JumpToTop",
        "A button above the chat jumps to its first message",
    ),
    (
        "view_icons",
        "ViewIcons",
        "Right-click a user, server or group to see its avatar, icon or banner in full size",
    ),
    (
        "server_info",
        "ServerInfo",
        "Right-click a server for its details; shows member counts above the member list",
    ),
    (
        "permissions_viewer",
        "PermissionsViewer",
        "Right-click a user, server or channel to see its roles and permissions",
    ),
    (
        "media_links",
        "MediaLinks",
        "Download voice messages, search for an image, copy emoji and sticker links, see file names",
    ),
    (
        "platform_indicators",
        "PlatformIndicators",
        "Icons show whether someone is on desktop, mobile, web or a console",
    ),
    (
        "user_voice_show",
        "UserVoiceShow",
        "An icon shows who is in a voice channel; click it to go there",
    ),
    (
        "show_timeout_duration",
        "ShowTimeoutDuration",
        "Shows next to someone's name how much longer they're timed out",
    ),
    (
        "message_latency",
        "MessageLatency",
        "A clock marks messages that took long to send",
    ),
    (
        "friends_since",
        "FriendsSince",
        "Profiles of friends show since when you're friends",
    ),
    (
        "mutual_group_dms",
        "MutualGroupDMs",
        "Profiles list the group DMs you share",
    ),
    (
        "review_db",
        "ReviewDB",
        "Profiles show reviews from ReviewDB (sends the user's ID to it)",
    ),
    (
        "call_timer",
        "CallTimer",
        "Shows how long you've been in a call",
    ),
    (
        "show_me_your_name",
        "ShowMeYourName",
        "Usernames next to nicknames in chat",
    ),
    (
        "blur_nsfw",
        "BlurNSFW",
        "Blurs pictures in age-restricted channels until you point at them",
    ),
    (
        "reveal_all_spoilers",
        "RevealAllSpoilers",
        "Ctrl+click a spoiler to open all in that message, Ctrl+Shift+click for the whole chat",
    ),
    (
        "no_reply_mention",
        "NoReplyMention",
        "Replies start with the mention off; Shift+click Reply to start with it on",
    ),
    (
        "custom_commands",
        "CustomCommands",
        "Your own / commands that send a text you've saved",
    ),
    (
        "voice_messages",
        "VoiceMessages",
        "Turns on Discord's own voice message recorder (in the + menu, or Alt+R)",
    ),
    (
        "typing_indicator",
        "TypingIndicator",
        "Channels in the list show who is typing in them",
    ),
    (
        "typing_tweaks",
        "TypingTweaks",
        "Avatars and role colours in the line that says who is typing",
    ),
    (
        "no_typing_animation",
        "NoTypingAnimation",
        "Discord's typing dots stand still, which saves some processor time",
    ),
    (
        "character_counter",
        "CharacterCounter",
        "Counts the characters in the chat box",
    ),
    (
        "ctrl_enter_send",
        "CtrlEnterSend",
        "Ctrl+Enter sends your message; Enter alone starts a new line",
    ),
    (
        "gif_paste",
        "GifPaste",
        "A GIF you pick goes into the chat box as a link instead of being sent at once",
    ),
    (
        "no_masked_url_paste",
        "NoMaskedUrlPaste",
        "Pasting a link over selected text replaces the text instead of linking it",
    ),
    (
        "better_upload_button",
        "BetterUploadButton",
        "The + button uploads a file at once; right-click it for its menu",
    ),
    (
        "quick_reply",
        "QuickReply",
        "Ctrl+Up/Down picks a message to reply to, with Shift one of yours to edit",
    ),
    (
        "message_click_actions",
        "MessageClickActions",
        "Double-click a message to reply to it, or to edit your own",
    ),
    (
        "quick_mention",
        "QuickMention",
        "A button on messages mentions their author",
    ),
    (
        "hide_media",
        "HideMedia",
        "A button on messages hides their pictures, videos and embeds",
    ),
    (
        "role_color_everywhere",
        "RoleColorEverywhere",
        "Role colours in mentions, voice channels and the member list's headings",
    ),
    (
        "irc_colors",
        "IrcColors",
        "Everyone gets a name colour of their own",
    ),
    (
        "mention_avatars",
        "MentionAvatars",
        "Mentions show the person's avatar",
    ),
    (
        "force_owner_crown",
        "ForceOwnerCrown",
        "The server owner always has a crown, also if there are admin roles",
    ),
    (
        "reply_timestamp",
        "ReplyTimestamp",
        "Replies show when the message they answer was sent",
    ),
    (
        "image_zoom",
        "ImageZoom",
        "Hold the mouse on an opened picture to magnify it; scroll to zoom",
    ),
    (
        "picture_in_picture",
        "PictureInPicture",
        "A button on videos plays them in a small window of their own",
    ),
    (
        "unlocked_avatar_zoom",
        "UnlockedAvatarZoom",
        "Zoom in much further when you crop a new avatar",
    ),
    (
        "always_animate",
        "AlwaysAnimate",
        "Animated avatars, banners and status emoji move all the time",
    ),
    (
        "bigger_stream_preview",
        "BiggerStreamPreview",
        "Right-click someone who streams to see the preview in full size",
    ),
    (
        "no_mosaic",
        "NoMosaic",
        "Pictures in a message are shown one by one instead of in a grid",
    ),
    (
        "copy_file_contents",
        "CopyFileContents",
        "A button on text files copies what's in them",
    ),
    (
        "better_folders",
        "BetterFolders",
        "Servers of open folders get a column of their own",
    ),
    (
        "plain_folder_icon",
        "PlainFolderIcon",
        "Folders show a folder icon instead of small server icons",
    ),
    (
        "server_list_indicators",
        "ServerListIndicators",
        "Shows how many friends are online (and your number of servers) in the server list",
    ),
    (
        "muted_servers_activity_badge",
        "MutedServersActivityBadge",
        "Muted servers show the icon for voice chats and activities too",
    ),
    (
        "no_pending_count",
        "NoPendingCount",
        "Hides the numbers for friend requests, message requests and Nitro offers",
    ),
    (
        "no_system_badge",
        "NoSystemBadge",
        "No unread number on Discord's taskbar and tray icon",
    ),
    (
        "favorite_emoji_first",
        "FavoriteEmojiFirst",
        "Your favourite emoji come first when you type `:`",
    ),
    (
        "no_server_emojis",
        "NoServerEmojis",
        "Leaves server emoji out of the list you get when you type `:`",
    ),
    (
        "more_quick_reactions",
        "MoreQuickReactions",
        "More quick reactions on messages",
    ),
    (
        "super_reaction_tweaks",
        "SuperReactionTweaks",
        "Choose how many super reactions play at once",
    ),
    (
        "show_all_message_buttons",
        "ShowAllMessageButtons",
        "Messages show all their buttons without holding Shift",
    ),
    (
        "always_expand_roles",
        "AlwaysExpandRoles",
        "Profiles show all roles at once",
    ),
    (
        "always_trust",
        "AlwaysTrust",
        "No more warnings about links and downloads",
    ),
    (
        "no_unblock_to_jump",
        "NoUnblockToJump",
        "Jump to messages of people you blocked without unblocking them",
    ),
    (
        "no_onboarding_delay",
        "NoOnboardingDelay",
        "Skips the wait when you join a server with a welcome screen",
    ),
    ("no_f1", "NoF1", "F1 no longer opens Discord's help page"),
    (
        "keep_current_channel",
        "KeepCurrentChannel",
        "Opens the channel you were in after a restart or a change of account",
    ),
    (
        "voice_chat_double_click",
        "VoiceChatDoubleClick",
        "Join voice channels with a double click",
    ),
    (
        "volume_booster",
        "VolumeBooster",
        "Turn people and streams up beyond 200%",
    ),
    (
        "notification_volume",
        "NotificationVolume",
        "A volume for Discord's own sounds, apart from voice",
    ),
    (
        "secret_ring_tone_enabler",
        "SecretRingToneEnabler",
        "Always plays the rare version of the ringtone",
    ),
    (
        "dont_round_my_timestamps",
        "DontRoundMyTimestamps",
        "\"7 days ago\" is never rounded up to \"a week ago\" too soon",
    ),
    (
        "streamer_mode_on_stream",
        "StreamerModeOnStream",
        "Streamer mode goes on while you stream",
    ),
    (
        "color_sighted",
        "ColorSighted",
        "Status dots are all round, as they were before the shapes",
    ),
    (
        "better_role_dot",
        "BetterRoleDot",
        "Click a role's dot to copy its colour; dots and coloured names together if you like",
    ),
    (
        "better_role_context",
        "BetterRoleContext",
        "Edit a role, copy its colour or see its icon from its right-click menu",
    ),
    (
        "replace_google_search",
        "ReplaceGoogleSearch",
        "Search for selected text with the search engine of your choice",
    ),
    (
        "fix_codeblock_gap",
        "FixCodeblockGap",
        "No empty line between a code block and the text below it",
    ),
    (
        "sticker_paste",
        "StickerPaste",
        "A sticker you pick waits in the chat box instead of being sent right away",
    ),
    (
        "fix_images_quality",
        "FixImagesQuality",
        "Pictures load in full quality, which uses more data",
    ),
    (
        "account_panel_server_profile",
        "AccountPanelServerProfile",
        "Right-click your account panel to see your profile in this server",
    ),
    (
        "show_hidden_things",
        "ShowHiddenThings",
        "See who's timed out and whether invites are paused without being a moderator",
    ),
    (
        "better_gif_picker",
        "BetterGifPicker",
        "The GIF picker opens with your favourites",
    ),
    (
        "loading_quotes",
        "LoadingQuotes",
        "Other lines on Discord's loading screen, your own too",
    ),
    (
        "no_middle_click_paste",
        "NoMiddleClickPaste",
        "The middle mouse button doesn't paste (Linux)",
    ),
    (
        "client_theme",
        "ClientTheme",
        "Give all of Discord a colour of your choice",
    ),
    ("oneko", "oneko", "A cat follows your mouse"),
];

struct InClient(usize);

impl Plugin for InClient {
    fn info(&self) -> Info {
        let (id, vencord, about) = IN_CLIENT[self.0];
        Info { id, vencord, about }
    }
}

pub fn all() -> Vec<Box<dyn Plugin>> {
    let mut all: Vec<Box<dyn Plugin>> = vec![
        Box::new(no_track::NoTrack),
        Box::new(silent_typing::SilentTyping),
        // Before the plugins that hide games, so it still sees them.
        Box::new(auto_dnd_while_playing::AutoDndWhilePlaying),
        Box::new(image_link::ImageLink),
        Box::new(message_link_embeds::MessageLinkEmbeds),
        Box::new(message_logger::MessageLogger::default()),
        Box::new(dearrow::Dearrow::default()),
        Box::new(fake_nitro::FakeNitro),
        Box::new(relationship_notifier::RelationshipNotifier::default()),
        Box::new(open_in_app::OpenInApp),
        Box::new(game_activity::GameActivityToggle),
        Box::new(unindent::Unindent),
        Box::new(clear_urls::ClearUrls::default()),
        Box::new(send_timestamps::SendTimestamps),
        Box::new(silent_message_toggle::SilentMessageToggle),
        Box::new(ignore_activities::IgnoreActivities),
        Box::new(experiments::Experiments),
        Box::new(spotify_share_commands::SpotifyShareCommands::default()),
        Box::new(disable_call_idle::DisableCallIdle),
        Box::new(better_sessions::BetterSessions),
        Box::new(custom_idle::CustomIdle::default()),
        Box::new(custom_rpc::CustomRpc),
        Box::new(music_rich_presence::MusicRichPresence),
        Box::new(fake_profile_themes::FakeProfileThemes),
        Box::new(no_profile_themes::NoProfileThemes),
        Box::new(i_love_spam::ILoveSpam),
        Box::new(no_blocked_messages::NoBlockedMessages::default()),
        Box::new(one_ping_per_dm::OnePingPerDm::default()),
        Box::new(summaries::Summaries),
        Box::new(edit_users::EditUsers),
        Box::new(vc_narrator::VcNarrator::default()),
        Box::new(text_replace::TextReplace),
        Box::new(override_forum_defaults::OverrideForumDefaults),
        Box::new(anonymise_file_names::AnonymiseFileNames),
    ];
    all.extend((0..IN_CLIENT.len()).map(|i| Box::new(InClient(i)) as Box<dyn Plugin>));
    all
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

/// The message in a new-message or edit event.
pub fn event_message(d: &mut Dispatch) -> Option<&mut Val> {
    matches!(d.event(), Some("MESSAGE_CREATE" | "MESSAGE_UPDATE"))
        .then(|| d.data())
        .flatten()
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
                cfg.plugins.enabled(p.info().id).is_some(),
                "{} has no config section",
                p.info().id
            );
        }
    }
}
