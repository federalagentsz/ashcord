//! `config.toml`: listen address, which hosts to intercept and the plugin switches. Reloaded live.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Where the local proxy listens. Keep it on 127.0.0.1.
    pub listen: String,
    /// Hosts whose HTTPS traffic Ashcord opens up (`*.` and `-*` wildcards allowed). Everything else is
    /// tunnelled through untouched, e.g. the CDN, media and voice.
    pub intercept: Vec<String>,
    /// Add Ashcord's buttons, menus and settings page to the desktop client.
    pub ui: bool,
    pub plugins: Plugins,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            listen: "127.0.0.1:18463".into(),
            intercept: vec![
                "discord.com".into(),
                "canary.discord.com".into(),
                "ptb.discord.com".into(),
                "discordapp.com".into(),
                "gateway.discord.gg".into(),
                "gateway-*.discord.gg".into(),
            ],
            ui: true,
            plugins: Plugins::default(),
        }
    }
}

macro_rules! plugins {
    ($($id:ident: $options:ty,)*) => {
        #[derive(Clone, Debug, Default, Serialize, Deserialize)]
        #[serde(default)]
        pub struct Plugins {
            $(pub $id: $options,)*
        }

        impl Plugins {
            /// Whether a plugin is on. Asked for every request and event, so it has to be quick.
            pub fn enabled(&self, id: &str) -> Option<bool> {
                match id {
                    $(stringify!($id) => Some(self.$id.enabled),)*
                    _ => None,
                }
            }
        }
    };
}

plugins! {
    no_track: NoTrack,
    silent_typing: SilentTyping,
    message_logger: MessageLogger,
    fake_nitro: FakeNitro,
    relationship_notifier: RelationshipNotifier,
    game_activity_toggle: GameActivityToggle,
    unindent: Toggle,
    clear_urls: ClearUrls,
    send_timestamps: SendTimestamps,
    silent_message_toggle: SilentMessageToggle,
    ignore_activities: IgnoreActivities,
    experiments: Toggle,
    spotify_share_commands: Toggle,
    friends_since: Toggle,
    mutual_group_dms: Toggle,
    voice_messages: Toggle,
    disable_call_idle: Toggle,
    better_sessions: Toggle,
    anonymise_file_names: AnonymiseFileNames,
    auto_dnd_while_playing: AutoDnd,
    custom_idle: CustomIdle,
    custom_rpc: CustomRpc,
    fake_profile_themes: FakeProfileThemes,
    no_profile_themes: Toggle,
    i_love_spam: Toggle,
    no_blocked_messages: NoBlockedMessages,
    no_reply_mention: NoReplyMention,
    one_ping_per_dm: OnePingPerDm,
    text_replace: TextReplace,
    custom_commands: CustomCommands,
    override_forum_defaults: OverrideForumDefaults,
    pin_dms: PinDms,
    summaries: Toggle,
    platform_indicators: PlatformIndicators,
    user_voice_show: UserVoiceShow,
    show_timeout_duration: ShowTimeoutDuration,
    show_me_your_name: ShowMeYourName,
    edit_users: EditUsers,
    message_link_embeds: MessageLinkEmbeds,
    view_raw: ViewRaw,
    preview_message: Toggle,
    server_info: ServerInfo,
    vc_narrator: VcNarrator,
    blur_nsfw: BlurNsfw,
    reveal_all_spoilers: Toggle,
    image_link: Toggle,
    message_latency: MessageLatency,
    jump_to_top: Toggle,
    call_timer: CallTimer,
    media_links: Toggle,
    view_icons: ViewIcons,
    permissions_viewer: PermissionsViewer,
    review_db: ReviewDb,
    dearrow: Dearrow,
    music_rich_presence: Music,
    typing_indicator: TypingIndicator,
    typing_tweaks: TypingTweaks,
    no_typing_animation: Toggle,
    character_counter: Toggle,
    ctrl_enter_send: Toggle,
    gif_paste: Toggle,
    no_masked_url_paste: Toggle,
    better_upload_button: Toggle,
    quick_reply: QuickReply,
    message_click_actions: MessageClickActions,
    quick_mention: Toggle,
    hide_media: Toggle,
    role_color_everywhere: RoleColorEverywhere,
    irc_colors: IrcColors,
    mention_avatars: MentionAvatars,
    force_owner_crown: Toggle,
    reply_timestamp: Toggle,
    image_zoom: ImageZoom,
    picture_in_picture: PictureInPicture,
    unlocked_avatar_zoom: Toggle,
    always_animate: Toggle,
    bigger_stream_preview: Toggle,
    no_mosaic: NoMosaic,
    copy_file_contents: Toggle,
    better_folders: BetterFolders,
    plain_folder_icon: Toggle,
    server_list_indicators: ServerListIndicators,
    muted_servers_activity_badge: Toggle,
    no_pending_count: NoPendingCount,
    no_system_badge: Toggle,
    favorite_emoji_first: Toggle,
    no_server_emojis: NoServerEmojis,
    more_quick_reactions: MoreQuickReactions,
    super_reaction_tweaks: SuperReactionTweaks,
    show_all_message_buttons: Toggle,
    always_expand_roles: Toggle,
    always_trust: AlwaysTrust,
    no_unblock_to_jump: Toggle,
    no_onboarding_delay: Toggle,
    no_f1: Toggle,
    keep_current_channel: Toggle,
    voice_chat_double_click: Toggle,
    volume_booster: VolumeBooster,
    notification_volume: NotificationVolume,
    secret_ring_tone_enabler: SecretRing,
    dont_round_my_timestamps: Toggle,
    streamer_mode_on_stream: Toggle,
    color_sighted: Toggle,
    better_role_dot: BetterRoleDot,
    better_role_context: BetterRoleContext,
    replace_google_search: ReplaceGoogleSearch,
    fix_codeblock_gap: Toggle,
    sticker_paste: Toggle,
    fix_images_quality: FixImagesQuality,
    account_panel_server_profile: AccountPanelServerProfile,
    show_hidden_things: ShowHiddenThings,
    better_gif_picker: Toggle,
    open_in_app: OpenInApp,
    loading_quotes: LoadingQuotes,
    no_middle_click_paste: Toggle,
    client_theme: ClientTheme,
    oneko: Toggle,
}

/// Plugins that start switched off and have a few options: `name: type = default`.
macro_rules! with_options {
    ($($plugin:ident { $($(#[$about:meta])* $option:ident: $type:ty = $default:expr,)* })*) => {$(
        #[derive(Clone, Debug, Serialize, Deserialize)]
        #[serde(default)]
        pub struct $plugin {
            pub enabled: bool,
            $($(#[$about])* pub $option: $type,)*
        }

        impl Default for $plugin {
            fn default() -> Self {
                $plugin { enabled: false, $($option: $default,)* }
            }
        }
    )*};
}

with_options! {
    BetterRoleDot {
        /// Role dots and coloured names at the same time.
        both_styles: bool = false,
        /// Dots you can click in profiles too.
        profile: bool = true,
    }
    BetterRoleContext {
        format: String = "png".into(),
    }
    ReplaceGoogleSearch {
        /// `menu` offers all of them, `custom` is the one below.
        engine: String = "menu".into(),
        custom_name: String = String::new(),
        /// The text goes at the end.
        custom_url: String = String::new(),
    }
    FixImagesQuality {
        /// The file as it was uploaded, whatever its size.
        original_in_chat: bool = false,
    }
    AccountPanelServerProfile {
        /// Swap them: a normal click shows the server profile.
        server_first: bool = false,
    }
    ShowHiddenThings {
        timeouts: bool = true,
        invites_paused: bool = true,
    }
    OpenInApp {
        spotify: bool = true,
        steam: bool = true,
        epic: bool = true,
        tidal: bool = true,
        apple_music: bool = true,
    }
    LoadingQuotes {
        own: Vec<String> = Vec::new(),
        ashcord: bool = true,
        discord: bool = false,
        /// Also in place of the special ones Discord shows during events.
        replace_events: bool = true,
    }
    ClientTheme {
        color: String = "#5865f2".into(),
        /// 0 to 100.
        strength: u32 = 40,
    }
    TypingIndicator {
        avatars: bool = true,
        /// Also for the channel you have open.
        current_channel: bool = true,
        muted_channels: bool = false,
        /// The three moving dots.
        dots: bool = true,
        ignored_users: bool = false,
        blocked_users: bool = false,
    }
    RoleColorEverywhere {
        /// Tint the text of messages too.
        messages: bool = false,
        /// How strong that tint is, in percent.
        message_saturation: u32 = 40,
        /// In mentions, also while you write one.
        chat_mentions: bool = true,
        /// The names of roles in the member list.
        member_list: bool = true,
        voice_users: bool = true,
        /// The list of who reacted.
        reactors: bool = true,
    }
    IrcColors {
        member_list: bool = true,
        /// Only colour people without a role colour.
        keep_role_colors: bool = false,
        /// Only in DMs, not in servers.
        only_in_dms: bool = false,
        /// In percent.
        lightness: u32 = 70,
        /// In percent.
        saturation: u32 = 90,
        /// Any text; another one gives everybody another colour.
        seed: String = String::new(),
    }
    ImageZoom {
        /// How many times bigger.
        zoom: f64 = 2.0,
        /// Of the magnifying glass, in pixels.
        size: u32 = 250,
        /// How much one step of the wheel changes.
        zoom_speed: f64 = 0.5,
        /// Scrolling up zooms in.
        invert_scroll: bool = true,
        /// Remember the zoom and size you scrolled to.
        save_values: bool = true,
        /// Sharp pixels instead of smooth ones.
        nearest_neighbour: bool = false,
        /// A square glass instead of a round one.
        square: bool = false,
    }
    BetterFolders {
        /// Opening a folder closes the others.
        close_others: bool = false,
        /// Show open folders in a column of their own.
        sidebar: bool = true,
        sidebar_anim: bool = true,
        /// Going to a server outside folders closes all of them.
        close_all_folders: bool = false,
        /// So does the home button.
        close_all_home_button: bool = false,
        /// Going to a server closes the folder it's in.
        close_server_folder: bool = false,
        /// Going to a server opens the folder it's in.
        force_open: bool = false,
        /// The folder's icon above its servers in the column: `always`, `more_than_one` (open) or `never`.
        show_folder_icon: String = "always".into(),
    }
    ServerListIndicators {
        /// `friends`, `servers` or `both`.
        mode: String = "friends".into(),
    }
    NoPendingCount {
        friend_requests: bool = true,
        message_requests: bool = true,
        nitro_offers: bool = true,
    }
    NoServerEmojis {
        /// `unicode` (none from servers) or `current` (only the server you're in).
        mode: String = "unicode".into(),
    }
    MoreQuickReactions {
        count: u32 = 5,
    }
    SuperReactionTweaks {
        limit: u32 = 20,
        /// Show all of them.
        unlimited: bool = false,
        /// The reaction picker starts with super reactions (needs Nitro).
        by_default: bool = false,
    }
    AlwaysTrust {
        links: bool = true,
        files: bool = true,
    }
    VolumeBooster {
        /// 2 = up to 400%.
        multiplier: u32 = 2,
    }
    NotificationVolume {
        /// 0 to 100.
        volume: u32 = 100,
    }
    QuickReply {
        /// Whether the reply pings: `follow` (as no_reply_mention says), `on` or `off`.
        mention: String = "follow".into(),
        /// Pass over messages of people you blocked or ignore.
        skip_blocked: bool = true,
    }
    MessageClickActions {
        edit: bool = true,
        reply: bool = true,
        /// Only with Shift or Ctrl held.
        require_modifier: bool = false,
    }
    NoReplyMention {
        /// User and role IDs with a rule of their own.
        users: Vec<String> = Vec::new(),
        roles: Vec<String> = Vec::new(),
        /// True: only those are pinged. False: everyone but those.
        ping_listed: bool = true,
        /// Holding Shift turns the ping around, instead of only turning it off.
        inverse_shift: bool = true,
    }
    AnonymiseFileNames {
        /// `random`, `consistent` (always the same name) or `timestamp`.
        method: String = "random".into(),
        random_length: u32 = 7,
        consistent_name: String = "image".into(),
    }
    ShowTimeoutDuration {
        /// `inline` or `tooltip` (only when the mouse is over the icon).
        style: String = "inline".into(),
    }
    BlurNsfw {
        /// In pixels.
        amount: u32 = 10,
        /// IDs of channels or categories.
        ignored_channels: Vec<String> = Vec::new(),
    }
    NoBlockedMessages {
        /// New messages never reach the client.
        drop_new: bool = true,
        /// Also for people you ignore.
        ignored_users: bool = true,
    }
    ViewRaw {
        /// Which click on the button opens the window, `left` or `right`. The other one copies.
        click_method: String = "left".into(),
        message_menu: bool = true,
        /// In alphabetical order.
        sort_keys: bool = true,
        /// Leave out your email address, phone number and the like.
        strip_private: bool = true,
    }
    PictureInPicture {
        loop_video: bool = true,
    }
    NoMosaic {
        /// Videos stay in the message instead of opening big.
        inline_video: bool = true,
    }
    PlatformIndicators {
        /// The member list and your DMs.
        list: bool = true,
        profile: bool = true,
        messages: bool = true,
        /// The phone shape next to the picture also when idle or on Do Not Disturb.
        color_mobile: bool = true,
    }
    UserVoiceShow {
        member_list: bool = true,
        profile: bool = true,
        messages: bool = true,
    }
    MentionAvatars {
        /// The @ before the name.
        show_at: bool = true,
    }
    ReviewDb {
        hide_timestamps: bool = false,
        /// Reviews by people you blocked.
        hide_blocked: bool = true,
        /// A reminder to be kind above the reviews.
        show_warning: bool = true,
    }
    PermissionsViewer {
        /// Which role comes first: `highest` or `lowest`.
        sort: String = "highest".into(),
    }
    ViewIcons {
        /// Of pictures that don't move: `png`, `webp` or `jpg`.
        format: String = "png".into(),
        size: u32 = 4096,
        /// Click the picture in a full profile to open it.
        click_avatar: bool = true,
    }
    FakeProfileThemes {
        /// Someone with both real and fake colours shows the real ones.
        nitro_first: bool = true,
    }
    ServerInfo {
        /// The member count above the member list.
        member_list: bool = true,
        /// And in the tooltip of servers.
        tooltip: bool = true,
        /// With how many people are in voice.
        voice_activity: bool = true,
    }
    TypingTweaks {
        avatars: bool = true,
        role_colors: bool = true,
        /// "A, B, and 3 others are typing".
        alternative_formatting: bool = true,
    }
    CallTimer {
        /// `stopwatch` (01:02:03) or `human` (1h 2m 3s).
        format: String = "stopwatch".into(),
    }
    VcNarrator {
        /// The name of one of your system's voices; empty for the usual one.
        voice: String = String::new(),
        /// 1 = normal speed.
        rate: f64 = 1.0,
        /// 0 to 1.
        volume: f64 = 1.0,
        /// Your name instead of "You".
        say_own_name: bool = false,
        /// Leave out letters that aren't Latin.
        latin_only: bool = false,
        /// What to say; empty for nothing.
        join_message: String = "{{USER}} joined".into(),
        leave_message: String = "{{USER}} left".into(),
        move_message: String = "{{USER}} moved to {{CHANNEL}}".into(),
        /// These four are about you alone.
        mute_message: String = "{{USER}} muted".into(),
        unmute_message: String = "{{USER}} unmuted".into(),
        deafen_message: String = "{{USER}} deafened".into(),
        undeafen_message: String = "{{USER}} undeafened".into(),
    }
    SecretRing {
        /// Only "Snow Halation".
        only_snow: bool = false,
    }
    CustomIdle {
        /// Until you go idle; 0 for never.
        minutes: f64 = 0.0,
        /// Stay idle after you come back, until you choose another status.
        remain_in_idle: bool = false,
    }
    MessageLinkEmbeds {
        /// `blacklist` (not those) or `whitelist` (only those).
        list_mode: String = "blacklist".into(),
        /// IDs of servers, channels or users.
        list: Vec<String> = Vec::new(),
    }
    Dearrow {
        /// `everything`, `titles` or `thumbnails`.
        replace: String = "everything".into(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageLatency {
    pub enabled: bool,
    /// Mark messages that took at least this long.
    pub seconds: u32,
    /// Down to the millisecond.
    pub show_millis: bool,
    /// Not on your own messages.
    pub ignore_self: bool,
    /// Tell late messages from old Android apps, which send wrong times.
    pub detect_old_android: bool,
}

impl Default for MessageLatency {
    fn default() -> Self {
        MessageLatency {
            enabled: false,
            seconds: 2,
            show_millis: false,
            ignore_self: true,
            detect_old_android: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Music {
    pub enabled: bool,
    /// Your ListenBrainz user name.
    pub username: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PinDms {
    pub enabled: bool,
    /// Order of the DMs in a category: "last_message" or "custom" (move them from their menu).
    pub order: String,
    /// DMs pinned by the old `/pin` command. They go into a category the first time Discord loads.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub channels: Vec<String>,
    /// Your categories, by account ID.
    pub categories: BTreeMap<String, Vec<PinCategory>>,
}

impl Default for PinDms {
    fn default() -> Self {
        PinDms {
            enabled: false,
            order: "last_message".into(),
            channels: Vec::new(),
            categories: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PinCategory {
    pub id: String,
    pub name: String,
    /// "#rrggbb"
    pub color: String,
    pub collapsed: bool,
    /// Channel IDs.
    pub channels: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ShowMeYourName {
    pub enabled: bool,
    /// "user-nick", "nick-user" or "user" (username only).
    pub mode: String,
    /// Nicknames you gave friends: "dms", "always" (before server nicknames) or "fallback" (after them).
    pub friend_nicknames: String,
    /// Display names in place of usernames.
    pub display_names: bool,
    /// Also above replies.
    pub in_replies: bool,
}

impl Default for ShowMeYourName {
    fn default() -> Self {
        ShowMeYourName {
            enabled: false,
            mode: "user-nick".into(),
            friend_nicknames: "dms".into(),
            display_names: false,
            in_replies: false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EditUsers {
    pub enabled: bool,
    /// User ID → the name you want to see.
    pub names: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AutoDnd {
    pub enabled: bool,
    /// Status while a game is running: "dnd", "idle" or "invisible".
    pub status: String,
}

impl Default for AutoDnd {
    fn default() -> Self {
        AutoDnd {
            enabled: false,
            status: "dnd".into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomRpc {
    pub enabled: bool,
    /// Your application's ID from the Discord developer portal (needed for images).
    pub application_id: String,
    /// The activity name ("Playing <name>").
    pub name: String,
    /// 0 playing, 1 streaming, 2 listening, 3 watching, 5 competing.
    pub kind: u8,
    pub details: String,
    pub state: String,
    /// Image asset keys uploaded to the application, or `mp:external/...` links.
    pub large_image: String,
    pub large_text: String,
    pub small_image: String,
    pub small_text: String,
    /// Show "elapsed" time counting from when Ashcord started.
    pub show_elapsed: bool,
    /// Up to two buttons.
    pub buttons: Vec<RpcButton>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RpcButton {
    pub label: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct OnePingPerDm {
    pub enabled: bool,
    /// Still ping for messages that @mention you.
    pub allow_mentions: bool,
    /// Still ping for @everyone and @here in groups.
    pub allow_everyone: bool,
    /// "both", "user" (DMs with one person) or "group".
    pub channels: String,
}

impl Default for OnePingPerDm {
    fn default() -> Self {
        OnePingPerDm {
            enabled: false,
            allow_mentions: false,
            allow_everyone: false,
            channels: "both".into(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TextReplace {
    pub enabled: bool,
    /// Applied in order to messages you send or edit.
    pub rules: Vec<ReplaceRule>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplaceRule {
    pub find: String,
    pub replace: String,
    /// `find` is a regular expression (`$1` in `replace` is its first group).
    pub regex: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomCommands {
    pub enabled: bool,
    /// Command name → the text it sends.
    pub tags: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct OverrideForumDefaults {
    pub enabled: bool,
    /// "list" or "gallery".
    pub layout: String,
    /// "activity" (latest activity) or "created" (creation date).
    pub sort_order: String,
}

impl Default for OverrideForumDefaults {
    fn default() -> Self {
        OverrideForumDefaults {
            enabled: false,
            layout: "list".into(),
            sort_order: "activity".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct NoTrack {
    pub enabled: bool,
    /// Still let through the few analytics events Discord counts for badges and quests (hours played,
    /// hours streamed). Everything else is still blocked.
    pub allow_badge_tracking: bool,
}

impl Default for NoTrack {
    fn default() -> Self {
        NoTrack {
            enabled: true,
            allow_badge_tracking: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ClearUrls {
    pub enabled: bool,
    /// Also use the full ClearURLs rule list (downloaded from GitHub, cached for a week). Without it,
    /// Ashcord's built-in rules for the common trackers still apply.
    pub download_rules: bool,
}

impl Default for ClearUrls {
    fn default() -> Self {
        ClearUrls {
            enabled: false,
            download_rules: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SilentMessageToggle {
    pub enabled: bool,
    /// The state of the button next to the chat box.
    pub active: bool,
    /// Turn the switch off again after one silent message.
    pub auto_disable: bool,
}

impl Default for SilentMessageToggle {
    fn default() -> Self {
        SilentMessageToggle {
            enabled: false,
            active: false,
            auto_disable: true,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct IgnoreActivities {
    pub enabled: bool,
    /// Hide every activity of a kind. "Playing" covers games and most Rich Presence.
    pub ignore_playing: bool,
    pub ignore_streaming: bool,
    /// Usually Spotify.
    pub ignore_listening: bool,
    pub ignore_watching: bool,
    pub ignore_competing: bool,
    /// Activities to hide whatever their kind: application IDs or names (case doesn't matter).
    pub hide: Vec<String>,
    /// Activities to keep even when their kind is hidden: application IDs or names.
    pub always_show: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SilentTyping {
    pub enabled: bool,
    /// The state of the button next to the chat box.
    pub active: bool,
}

impl Default for SilentTyping {
    fn default() -> Self {
        SilentTyping {
            enabled: false,
            active: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GameActivityToggle {
    pub enabled: bool,
    /// The state of the button next to your name: on = your game is hidden.
    pub active: bool,
    /// Right-click hides only your music (Spotify and the like).
    pub hide_listening: bool,
}

impl Default for GameActivityToggle {
    fn default() -> Self {
        GameActivityToggle {
            enabled: false,
            active: true,
            hide_listening: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SendTimestamps {
    pub enabled: bool,
    /// Also turn times like `12:30` (in backticks) into timestamps as you send them.
    pub replace_times: bool,
}

impl Default for SendTimestamps {
    fn default() -> Self {
        SendTimestamps {
            enabled: false,
            replace_times: true,
        }
    }
}

/// A plugin with no options, off by default.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Toggle<D: DefaultOn = Off> {
    pub enabled: bool,
    #[serde(skip)]
    _d: std::marker::PhantomData<D>,
}

pub trait DefaultOn: Clone + std::fmt::Debug {
    const ON: bool;
}
#[derive(Clone, Debug, Default)]
pub struct Off;
impl DefaultOn for Off {
    const ON: bool = false;
}

impl<D: DefaultOn> Default for Toggle<D> {
    fn default() -> Self {
        Toggle {
            enabled: D::ON,
            _d: std::marker::PhantomData,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageLogger {
    pub enabled: bool,
    /// Keep your own deleted and edited messages as they are.
    pub ignore_self: bool,
    pub ignore_bots: bool,
    /// How deleted messages look: "text" (red text) or "overlay" (red text and background).
    pub delete_style: String,
    /// Show earlier versions with edited messages.
    pub show_edits: bool,
    /// How many recent messages to remember (needed to show a message after it's deleted).
    pub cache_size: usize,
    /// Also append deleted and edited messages to logs/messages.jsonl (`ashcord log` shows them).
    pub write_log: bool,
}

impl Default for MessageLogger {
    fn default() -> Self {
        MessageLogger {
            enabled: false,
            ignore_self: true,
            ignore_bots: false,
            delete_style: "text".into(),
            show_edits: true,
            cache_size: 5000,
            write_log: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct FakeNitro {
    pub enabled: bool,
    /// Tell the client you have Nitro so its pickers offer every emoji.
    pub unlock_pickers: bool,
    /// Emoji size in pixels for the links that replace emoji you can't use.
    pub emoji_size: u32,
    /// Send `[name](link)` instead of the bare link.
    pub hyperlinks: bool,
    pub emojis: bool,
    pub stickers: bool,
    /// Sticker size in pixels.
    pub sticker_size: u32,
    /// The text of those links. `{{NAME}}` is the emoji's or sticker's name.
    pub hyperlink_text: String,
    /// Show such links in messages (by you and others) as real emoji...
    pub transform_emojis: bool,
    /// ...and stickers...
    pub transform_stickers: bool,
    /// ...also when there's other text around them.
    pub transform_compound: bool,
}

impl Default for FakeNitro {
    fn default() -> Self {
        FakeNitro {
            enabled: false,
            unlock_pickers: true,
            emoji_size: 48,
            hyperlinks: true,
            emojis: true,
            stickers: true,
            sticker_size: 160,
            hyperlink_text: "{{NAME}}".into(),
            transform_emojis: true,
            transform_stickers: true,
            transform_compound: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RelationshipNotifier {
    pub enabled: bool,
    pub friends: bool,
    pub friend_requests: bool,
    pub servers: bool,
    pub groups: bool,
    /// Also tell what happened while Discord was closed.
    pub offline_removals: bool,
}

impl Default for RelationshipNotifier {
    fn default() -> Self {
        RelationshipNotifier {
            enabled: false,
            friends: true,
            friend_requests: true,
            servers: true,
            groups: true,
            offline_removals: true,
        }
    }
}

#[derive(Clone)]
pub struct Paths {
    pub config: PathBuf,
    pub data: PathBuf,
}

impl Paths {
    pub fn resolve() -> Paths {
        let config = std::env::var_os("ASHCORD_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::config_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("ashcord")
                    .join("config.toml")
            });
        let data = std::env::var_os("ASHCORD_DATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                dirs::data_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("ashcord")
            });
        Paths { config, data }
    }

    pub fn message_log(&self) -> PathBuf {
        self.data.join("logs").join("messages.jsonl")
    }
}

impl Config {
    /// Load the config, writing the defaults first if there is none.
    pub fn load_or_init(path: &Path) -> Result<Config> {
        if !path.exists() {
            let c = Config::default();
            c.save(path)?;
            return Ok(c);
        }
        let c = Config::load(path)?;
        if let Err(e) = c.add_missing_plugins(path) {
            tracing::warn!("new plugins not added to {}: {e:#}", path.display());
        }
        Ok(c)
    }

    /// Append the plugins that a config from an older version doesn't list yet. The rest of the file,
    /// comments included, stays as it is.
    fn add_missing_plugins(&self, path: &Path) -> Result<()> {
        let text = std::fs::read_to_string(path)?;
        let listed: toml::Table = toml::from_str(&text)?;
        let listed = listed.get("plugins").and_then(toml::Value::as_table);
        let mut missing = toml::Table::try_from(&self.plugins)?;
        missing.retain(|name, _| listed.is_none_or(|l| !l.contains_key(name)));
        if missing.is_empty() {
            return Ok(());
        }
        let new = toml::Table::from_iter([("plugins".to_string(), missing.into())]);
        let text = format!("{}\n\n{}", text.trim_end(), toml::to_string_pretty(&new)?);
        toml::from_str::<Config>(&text)?;
        std::fs::write(path, text)?;
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Config> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let body = toml::to_string_pretty(self)?;
        let text = format!(
            "# Ashcord config. Changes apply live (no restart), except `listen`.\n\
             # Plugins: `ashcord plugins`; switch with `ashcord enable NAME` / `ashcord disable NAME`.\n\n{body}"
        );
        std::fs::write(path, text)?;
        Ok(())
    }

    /// Change some of a plugin's settings.
    pub fn set_plugin(
        &mut self,
        name: &str,
        set: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<()> {
        let mut v = serde_json::to_value(&self.plugins)?;
        let p = v
            .get_mut(name)
            .and_then(serde_json::Value::as_object_mut)
            .with_context(|| format!("no plugin named {name} (see `ashcord plugins`)"))?;
        p.extend(set.clone());
        self.plugins = serde_json::from_value(v)?;
        Ok(())
    }

    pub fn switch_plugin(&mut self, name: &str, on: bool) -> Result<()> {
        self.set_plugin(
            name,
            &[("enabled".to_string(), on.into())].into_iter().collect(),
        )
    }

    pub fn intercepts(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        self.intercept.iter().any(|p| host_matches(p, &host))
    }
}

/// `discord.com`, `*.discord.com` (subdomains only) or `gateway-*.discord.gg` (one label wildcard).
pub fn host_matches(pattern: &str, host: &str) -> bool {
    let p = pattern.to_ascii_lowercase();
    if let Some(suffix) = p.strip_prefix("*.") {
        return host.ends_with(&format!(".{suffix}"));
    }
    if let Some((pre, post)) = p.split_once('*') {
        return host.len() > pre.len() + post.len()
            && host.starts_with(pre)
            && host.ends_with(post)
            && !host[pre.len()..host.len() - post.len()].contains('.');
    }
    p == host
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_new_plugins_to_an_old_file() {
        let path = std::env::temp_dir().join(format!("ashcord-old-{}.toml", std::process::id()));
        let old =
            "# mine\nlisten = \"127.0.0.1:1\"\n\n[plugins.message_logger]\nenabled = true # keep\n";
        std::fs::write(&path, old).unwrap();
        Config::load_or_init(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(old.trim_end()));
        assert!(text.contains("\n[plugins.pin_dms]\n"));
        let c = Config::load(&path).unwrap();
        assert!(c.plugins.message_logger.enabled && c.listen == "127.0.0.1:1");
        // Nothing left to add: the file isn't touched again.
        Config::load_or_init(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn host_patterns() {
        assert!(host_matches("discord.com", "discord.com"));
        assert!(!host_matches("discord.com", "cdn.discord.com"));
        assert!(host_matches("*.discord.com", "canary.discord.com"));
        assert!(!host_matches("*.discord.com", "discord.com"));
        assert!(host_matches(
            "gateway-*.discord.gg",
            "gateway-us-east1-c.discord.gg"
        ));
        assert!(!host_matches(
            "gateway-*.discord.gg",
            "gateway-x.evil.discord.gg"
        ));
        let c = Config::default();
        assert!(c.intercepts("Gateway.Discord.gg."));
        assert!(!c.intercepts("cdn.discordapp.com"));
        assert!(!c.intercepts("media.discordapp.net"));
    }

    #[test]
    fn defaults_and_toggles_roundtrip() {
        let mut c = Config::default();
        assert_eq!(c.plugins.enabled("no_track"), Some(true));
        assert_eq!(c.plugins.enabled("message_logger"), Some(false));
        c.switch_plugin("message_logger", true).unwrap();
        assert!(c.plugins.message_logger.enabled && c.plugins.message_logger.show_edits);
        assert!(c.switch_plugin("nope", true).is_err());
        let text = toml::to_string_pretty(&c).unwrap();
        let back: Config = toml::from_str(&text).unwrap();
        assert!(back.plugins.message_logger.enabled);
        assert!(back.plugins.no_track.enabled);
        // A config that leaves things out gets the defaults.
        let sparse: Config = toml::from_str("[plugins.unindent]\nenabled = true\n").unwrap();
        assert!(sparse.plugins.no_track.enabled && sparse.plugins.unindent.enabled);
        assert!(sparse.plugins.no_track.allow_badge_tracking);
        // Configs written before NoTrack had options still load.
        let old: Config = toml::from_str("[plugins.no_track]\nenabled = false\n").unwrap();
        assert!(!old.plugins.no_track.enabled && old.plugins.no_track.allow_badge_tracking);
    }
}
