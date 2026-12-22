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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Plugins {
    pub no_track: NoTrack,
    pub silent_typing: SilentTyping,
    pub message_logger: MessageLogger,
    pub fake_nitro: FakeNitro,
    pub relationship_notifier: RelationshipNotifier,
    pub game_activity_toggle: GameActivityToggle,
    pub unindent: Toggle,
    pub clear_urls: ClearUrls,
    pub send_timestamps: SendTimestamps,
    pub silent_message_toggle: SilentMessageToggle,
    pub ignore_activities: IgnoreActivities,
    pub experiments: Toggle,
    pub spotify_share_commands: Toggle,
    pub friends_since: Toggle,
    pub mutual_group_dms: Toggle,
    pub voice_messages: Toggle,
    pub disable_call_idle: Toggle,
    pub better_sessions: Toggle,
    pub anonymise_file_names: Toggle,
    pub auto_dnd_while_playing: AutoDnd,
    pub custom_idle: Toggle,
    pub custom_rpc: CustomRpc,
    pub fake_profile_themes: Toggle,
    pub no_profile_themes: Toggle,
    pub i_love_spam: Toggle,
    pub no_blocked_messages: Toggle,
    pub no_reply_mention: Toggle,
    pub one_ping_per_dm: OnePingPerDm,
    pub text_replace: TextReplace,
    pub custom_commands: CustomCommands,
    pub override_forum_defaults: OverrideForumDefaults,
    pub pin_dms: PinDms,
    pub summaries: Toggle,
    pub platform_indicators: Toggle,
    pub user_voice_show: Toggle,
    pub show_timeout_duration: Toggle,
    pub show_me_your_name: ShowMeYourName,
    pub edit_users: EditUsers,
    pub message_link_embeds: Toggle,
    pub view_raw: Toggle,
    pub preview_message: Toggle,
    pub server_info: Toggle,
    pub vc_narrator: Toggle,
    pub blur_nsfw: Toggle,
    pub reveal_all_spoilers: Toggle,
    pub image_link: Toggle,
    pub message_latency: MessageLatency,
    pub jump_to_top: Toggle,
    pub call_timer: Toggle,
    pub media_links: Toggle,
    pub view_icons: Toggle,
    pub permissions_viewer: Toggle,
    pub review_db: Toggle,
    pub dearrow: Toggle,
    pub music_rich_presence: Music,
    pub typing_indicator: TypingIndicator,
    pub typing_tweaks: Toggle,
    pub no_typing_animation: Toggle,
    pub character_counter: Toggle,
    pub ctrl_enter_send: Toggle,
    pub gif_paste: Toggle,
    pub no_masked_url_paste: Toggle,
    pub better_upload_button: Toggle,
    pub quick_reply: Toggle,
    pub message_click_actions: Toggle,
    pub quick_mention: Toggle,
    pub hide_media: Toggle,
    pub role_color_everywhere: RoleColorEverywhere,
    pub irc_colors: IrcColors,
    pub mention_avatars: Toggle,
    pub force_owner_crown: Toggle,
    pub reply_timestamp: Toggle,
    pub image_zoom: ImageZoom,
    pub picture_in_picture: Toggle,
    pub unlocked_avatar_zoom: Toggle,
    pub always_animate: Toggle,
    pub bigger_stream_preview: Toggle,
    pub no_mosaic: Toggle,
    pub copy_file_contents: Toggle,
    pub better_folders: BetterFolders,
    pub plain_folder_icon: Toggle,
    pub server_list_indicators: ServerListIndicators,
    pub muted_servers_activity_badge: Toggle,
    pub no_pending_count: NoPendingCount,
    pub no_system_badge: Toggle,
    pub favorite_emoji_first: Toggle,
    pub no_server_emojis: NoServerEmojis,
    pub more_quick_reactions: MoreQuickReactions,
    pub super_reaction_tweaks: SuperReactionTweaks,
    pub show_all_message_buttons: Toggle,
    pub always_expand_roles: Toggle,
    pub always_trust: AlwaysTrust,
    pub no_unblock_to_jump: Toggle,
    pub no_onboarding_delay: Toggle,
    pub no_f1: Toggle,
    pub keep_current_channel: Toggle,
    pub voice_chat_double_click: Toggle,
    pub volume_booster: VolumeBooster,
    pub notification_volume: NotificationVolume,
    pub secret_ring_tone_enabler: Toggle,
    pub dont_round_my_timestamps: Toggle,
    pub streamer_mode_on_stream: Toggle,
    pub color_sighted: Toggle,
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
    TypingIndicator {
        avatars: bool = true,
        /// Also for the channel you have open.
        current_channel: bool = true,
        muted_channels: bool = false,
    }
    RoleColorEverywhere {
        /// Tint the text of messages too.
        messages: bool = false,
    }
    IrcColors {
        member_list: bool = true,
        /// Only colour people without a role colour.
        keep_role_colors: bool = false,
    }
    ImageZoom {
        /// How many times bigger.
        zoom: f64 = 2.0,
        /// Of the magnifying glass, in pixels.
        size: u32 = 250,
    }
    BetterFolders {
        /// Opening a folder closes the others.
        close_others: bool = false,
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
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct MessageLatency {
    pub enabled: bool,
    /// Mark messages that took at least this long.
    pub seconds: u32,
}

impl Default for MessageLatency {
    fn default() -> Self {
        MessageLatency {
            enabled: false,
            seconds: 2,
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
}

impl Default for ShowMeYourName {
    fn default() -> Self {
        ShowMeYourName {
            enabled: false,
            mode: "user-nick".into(),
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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OnePingPerDm {
    pub enabled: bool,
    /// Still ping for messages that @mention you.
    pub allow_mentions: bool,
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
}

impl Default for GameActivityToggle {
    fn default() -> Self {
        GameActivityToggle {
            enabled: false,
            active: true,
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
}

impl Default for FakeNitro {
    fn default() -> Self {
        FakeNitro {
            enabled: false,
            unlock_pickers: true,
            emoji_size: 48,
            hyperlinks: true,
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
}

impl Default for RelationshipNotifier {
    fn default() -> Self {
        RelationshipNotifier {
            enabled: false,
            friends: true,
            friend_requests: true,
            servers: true,
            groups: true,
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

    /// Plugin switches as plain JSON, for the `enable`/`disable`/`plugins` commands.
    pub fn plugin_enabled(&self, name: &str) -> Option<bool> {
        let v = serde_json::to_value(&self.plugins).ok()?;
        v.get(name)?.get("enabled")?.as_bool()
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
        assert_eq!(c.plugin_enabled("no_track"), Some(true));
        assert_eq!(c.plugin_enabled("message_logger"), Some(false));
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
