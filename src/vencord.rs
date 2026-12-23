//! Bring over your Vencord (or Vesktop / Equicord) plugin choices.

use crate::config::Config;
use anyhow::{Context, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub fn find() -> Option<PathBuf> {
    let base = dirs::config_dir()?;
    ["Vencord", "vesktop", "Equicord", "equibop"]
        .iter()
        .map(|d| base.join(d).join("settings").join("settings.json"))
        .find(|p| p.is_file())
}

/// Apply the matching plugins from a Vencord settings.json. Returns what changed, for printing.
pub fn import(path: &Path, cfg: &mut Config) -> Result<Vec<String>> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path)?)
        .with_context(|| format!("parsing {}", path.display()))?;
    let plugins = v.get("plugins").context("no plugins in that file")?;
    let on = |name: &str| {
        plugins
            .get(name)
            .and_then(|p| p.get("enabled"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    };
    let opt = |name: &str, key: &str| plugins.get(name).and_then(|p| p.get(key)).cloned();
    let before = cfg.clone();

    cfg.plugins.no_track.enabled = on("NoTrack");
    if let Some(b) = opt("NoTrack", "allowBadgeTracking").and_then(|v| v.as_bool()) {
        cfg.plugins.no_track.allow_badge_tracking = b;
    }
    cfg.plugins.silent_typing.enabled = on("SilentTyping");
    cfg.plugins.unindent.enabled = on("Unindent");
    let p = &mut cfg.plugins;
    p.clear_urls.enabled = on("ClearURLs");
    p.send_timestamps.enabled = on("SendTimestamps");
    if let Some(b) = opt("SendTimestamps", "replaceMessageContents").and_then(|v| v.as_bool()) {
        p.send_timestamps.replace_times = b;
    }
    p.silent_message_toggle.enabled = on("SilentMessageToggle");
    if let Some(b) = opt("SilentMessageToggle", "autoDisable").and_then(|v| v.as_bool()) {
        p.silent_message_toggle.auto_disable = b;
    }
    p.reveal_all_spoilers.enabled = on("RevealAllSpoilers");
    p.experiments.enabled = on("Experiments");
    p.spotify_share_commands.enabled = on("SpotifyShareCommands");
    p.friends_since.enabled = on("FriendsSince");
    p.mutual_group_dms.enabled = on("MutualGroupDMs");
    p.voice_messages.enabled = on("VoiceMessages");
    p.disable_call_idle.enabled = on("DisableCallIdle");
    p.better_sessions.enabled = on("BetterSessions");
    p.anonymise_file_names.enabled = on("AnonymiseFileNames")
        && opt("AnonymiseFileNames", "anonymiseByDefault").and_then(|v| v.as_bool()) != Some(false);
    p.auto_dnd_while_playing.enabled = on("AutoDNDWhilePlaying");
    if let Some(s) =
        opt("AutoDNDWhilePlaying", "statusToSet").and_then(|v| v.as_str().map(str::to_string))
    {
        p.auto_dnd_while_playing.status = s;
    }
    p.custom_idle.enabled = on("CustomIdle");
    p.fake_profile_themes.enabled = on("FakeProfileThemes");
    p.no_profile_themes.enabled = on("NoProfileThemes");
    p.i_love_spam.enabled = on("iLoveSpam");
    p.no_blocked_messages.enabled = on("NoBlockedMessages");
    p.no_reply_mention.enabled = on("NoReplyMention");
    p.one_ping_per_dm.enabled = on("OnePingPerDM");
    if let Some(b) = opt("OnePingPerDM", "allowMentions").and_then(|v| v.as_bool()) {
        p.one_ping_per_dm.allow_mentions = b;
    }
    p.override_forum_defaults.enabled = on("OverrideForumDefaults");
    if let Some(n) = opt("OverrideForumDefaults", "defaultLayout").and_then(|v| v.as_i64()) {
        p.override_forum_defaults.layout = if n == 2 { "gallery" } else { "list" }.into();
    }
    if let Some(n) = opt("OverrideForumDefaults", "defaultSortOrder").and_then(|v| v.as_i64()) {
        p.override_forum_defaults.sort_order = if n == 1 { "created" } else { "activity" }.into();
    }
    p.summaries.enabled = on("Summaries");
    p.platform_indicators.enabled = on("PlatformIndicators");
    p.user_voice_show.enabled = on("UserVoiceShow");
    p.show_timeout_duration.enabled = on("ShowTimeoutDuration");
    p.message_link_embeds.enabled = on("MessageLinkEmbeds");
    p.view_raw.enabled = on("ViewRaw");
    p.preview_message.enabled = on("PreviewMessage");
    p.server_info.enabled = on("ServerInfo") || on("MemberCount");
    p.vc_narrator.enabled = on("VcNarrator");
    let mode = opt("ShowMeYourName", "mode").and_then(|v| v.as_str().map(str::to_string));
    // "nick" shows names as Discord does.
    p.show_me_your_name.enabled = on("ShowMeYourName") && mode.as_deref() != Some("nick");
    if let Some(m) = mode.filter(|m| m != "nick") {
        p.show_me_your_name.mode = m;
    }
    p.edit_users.enabled = on("EditUsers");
    if let Some(users) = opt("EditUsers", "users").and_then(|v| v.as_object().cloned()) {
        for (id, u) in users {
            if let Some(n) = u.get("username").and_then(Value::as_str)
                && !n.is_empty()
            {
                p.edit_users.names.insert(id, n.to_string());
            }
        }
    }
    p.blur_nsfw.enabled = on("BlurNSFW");
    p.image_link.enabled = on("ImageLink");
    p.jump_to_top.enabled = on("JumpToTop");
    p.call_timer.enabled = on("CallTimer");
    p.media_links.enabled = [
        "VoiceDownload",
        "CopyStickerLinks",
        "CopyEmojiMarkdown",
        "ImageFilename",
        "ReverseImageSearch",
    ]
    .into_iter()
    .any(on);
    p.view_icons.enabled = on("ViewIcons") || on("CopyUserURLs");
    p.permissions_viewer.enabled = on("PermissionsViewer");
    p.review_db.enabled = on("ReviewDB");
    p.dearrow.enabled = on("Dearrow");
    p.message_latency.enabled = on("MessageLatency");
    p.music_rich_presence.enabled = on("MusicRichPresence");
    if let Some(n) = opt("MessageLatency", "latency").and_then(|v| v.as_u64()) {
        p.message_latency.seconds = n as u32;
    }
    let text = |name: &str, key: &str| opt(name, key)?.as_str().map(str::to_string);
    // Only ListenBrainz: Last.fm needs an API key, and Ashcord doesn't take keys.
    p.music_rich_presence.enabled &=
        text("MusicRichPresence", "scrobblerBackend").as_deref() == Some("listenbrainz");
    p.music_rich_presence.username = text("MusicRichPresence", "username").unwrap_or_default();
    p.pin_dms.enabled = on("PinDMs");
    if opt("PinDMs", "pinOrder").and_then(|v| v.as_i64()) == Some(1) {
        p.pin_dms.order = "custom".into();
    }
    // Categories by account. The colour is a number there.
    if let Some(all) = opt("PinDMs", "userBasedCategoryList").and_then(|v| v.as_object().cloned()) {
        for (user, mut list) in all {
            let cats = list.as_array_mut().into_iter().flatten();
            for c in cats.filter_map(Value::as_object_mut) {
                let color = c.get("color").and_then(Value::as_u64).unwrap_or(0x99aab5);
                c.insert("color".into(), format!("#{color:06x}").into());
            }
            let mine = p.pin_dms.categories.entry(user).or_default();
            // Categories made in Ashcord stay.
            if mine.is_empty() {
                *mine = serde_json::from_value(list).unwrap_or_default();
            }
        }
    }
    for (slot, name) in [
        (&mut p.typing_indicator.enabled, "TypingIndicator"),
        (&mut p.typing_tweaks.enabled, "TypingTweaks"),
        (&mut p.no_typing_animation.enabled, "NoTypingAnimation"),
        (&mut p.character_counter.enabled, "CharacterCounter"),
        (&mut p.ctrl_enter_send.enabled, "CtrlEnterSend"),
        (&mut p.gif_paste.enabled, "GifPaste"),
        (&mut p.no_masked_url_paste.enabled, "NoMaskedUrlPaste"),
        (&mut p.better_upload_button.enabled, "BetterUploadButton"),
        (&mut p.quick_reply.enabled, "QuickReply"),
        (&mut p.message_click_actions.enabled, "MessageClickActions"),
        (&mut p.quick_mention.enabled, "QuickMention"),
        (&mut p.hide_media.enabled, "HideMedia"),
        (&mut p.role_color_everywhere.enabled, "RoleColorEverywhere"),
        (&mut p.irc_colors.enabled, "IrcColors"),
        (&mut p.mention_avatars.enabled, "MentionAvatars"),
        (&mut p.force_owner_crown.enabled, "ForceOwnerCrown"),
        (&mut p.reply_timestamp.enabled, "ReplyTimestamp"),
        (&mut p.image_zoom.enabled, "ImageZoom"),
        (&mut p.picture_in_picture.enabled, "PictureInPicture"),
        (&mut p.unlocked_avatar_zoom.enabled, "UnlockedAvatarZoom"),
        (&mut p.always_animate.enabled, "AlwaysAnimate"),
        (&mut p.bigger_stream_preview.enabled, "BiggerStreamPreview"),
        (&mut p.no_mosaic.enabled, "NoMosaic"),
        (&mut p.copy_file_contents.enabled, "CopyFileContents"),
        (&mut p.better_folders.enabled, "BetterFolders"),
        (&mut p.plain_folder_icon.enabled, "PlainFolderIcon"),
        (
            &mut p.server_list_indicators.enabled,
            "ServerListIndicators",
        ),
        (
            &mut p.muted_servers_activity_badge.enabled,
            "MutedServersActivityBadge",
        ),
        (&mut p.no_pending_count.enabled, "NoPendingCount"),
        (&mut p.no_system_badge.enabled, "NoSystemBadge"),
        (&mut p.favorite_emoji_first.enabled, "FavoriteEmojiFirst"),
        (&mut p.no_server_emojis.enabled, "NoServerEmojis"),
        (&mut p.more_quick_reactions.enabled, "MoreQuickReactions"),
        (&mut p.super_reaction_tweaks.enabled, "SuperReactionTweaks"),
        (
            &mut p.show_all_message_buttons.enabled,
            "ShowAllMessageButtons",
        ),
        (&mut p.always_expand_roles.enabled, "AlwaysExpandRoles"),
        (&mut p.always_trust.enabled, "AlwaysTrust"),
        (&mut p.no_unblock_to_jump.enabled, "NoUnblockToJump"),
        (&mut p.no_onboarding_delay.enabled, "NoOnboardingDelay"),
        (&mut p.no_f1.enabled, "NoF1"),
        (&mut p.keep_current_channel.enabled, "KeepCurrentChannel"),
        (
            &mut p.voice_chat_double_click.enabled,
            "VoiceChatDoubleClick",
        ),
        (&mut p.volume_booster.enabled, "VolumeBooster"),
        (&mut p.notification_volume.enabled, "NotificationVolume"),
        (
            &mut p.secret_ring_tone_enabler.enabled,
            "SecretRingToneEnabler",
        ),
        (
            &mut p.dont_round_my_timestamps.enabled,
            "DontRoundMyTimestamps",
        ),
        (
            &mut p.streamer_mode_on_stream.enabled,
            "StreamerModeOnStream",
        ),
        (&mut p.color_sighted.enabled, "ColorSighted"),
        (&mut p.better_role_dot.enabled, "BetterRoleDot"),
        (&mut p.better_role_context.enabled, "BetterRoleContext"),
        (&mut p.replace_google_search.enabled, "ReplaceGoogleSearch"),
        (&mut p.fix_codeblock_gap.enabled, "FixCodeblockGap"),
        (&mut p.sticker_paste.enabled, "StickerPaste"),
        (&mut p.fix_images_quality.enabled, "FixImagesQuality"),
        (
            &mut p.account_panel_server_profile.enabled,
            "AccountPanelServerProfile",
        ),
        (&mut p.show_hidden_things.enabled, "ShowHiddenThings"),
        (&mut p.better_gif_picker.enabled, "BetterGifPicker"),
        (&mut p.open_in_app.enabled, "OpenInApp"),
        (&mut p.loading_quotes.enabled, "LoadingQuotes"),
        (&mut p.no_middle_click_paste.enabled, "NoMiddleClickPaste"),
        (&mut p.client_theme.enabled, "ClientTheme"),
        (&mut p.oneko.enabled, "oneko"),
    ] {
        *slot = on(name);
    }
    let yes = |name: &str, key: &str| opt(name, key).and_then(|v| v.as_bool());
    let number = |name: &str, key: &str| opt(name, key).and_then(|v| v.as_f64());
    for (slot, name, key) in [
        (
            &mut p.typing_indicator.current_channel,
            "TypingIndicator",
            "includeCurrentChannel",
        ),
        (
            &mut p.typing_indicator.muted_channels,
            "TypingIndicator",
            "includeMutedChannels",
        ),
        (
            &mut p.role_color_everywhere.messages,
            "RoleColorEverywhere",
            "colorChatMessages",
        ),
        (
            &mut p.irc_colors.member_list,
            "IrcColors",
            "memberListColors",
        ),
        (
            &mut p.irc_colors.keep_role_colors,
            "IrcColors",
            "applyColorOnlyToUsersWithoutColor",
        ),
        (
            &mut p.better_folders.close_others,
            "BetterFolders",
            "closeOthers",
        ),
        (
            &mut p.no_pending_count.friend_requests,
            "NoPendingCount",
            "hideFriendRequestsCount",
        ),
        (
            &mut p.no_pending_count.message_requests,
            "NoPendingCount",
            "hideMessageRequestsCount",
        ),
        (
            &mut p.no_pending_count.nitro_offers,
            "NoPendingCount",
            "hidePremiumOffersCount",
        ),
        (&mut p.always_trust.links, "AlwaysTrust", "domain"),
        (&mut p.always_trust.files, "AlwaysTrust", "file"),
    ] {
        if let Some(b) = yes(name, key) {
            *slot = b;
        }
    }
    for (slot, name, key) in [
        (&mut p.image_zoom.size, "ImageZoom", "size"),
        (
            &mut p.more_quick_reactions.count,
            "MoreQuickReactions",
            "reactionCount",
        ),
        (
            &mut p.super_reaction_tweaks.limit,
            "SuperReactionTweaks",
            "superReactionPlayingLimit",
        ),
        (
            &mut p.volume_booster.multiplier,
            "VolumeBooster",
            "multiplier",
        ),
        (
            &mut p.notification_volume.volume,
            "NotificationVolume",
            "notificationVolume",
        ),
    ] {
        if let Some(n) = number(name, key) {
            *slot = n as u32;
        }
    }
    if let Some(n) = number("ImageZoom", "zoom") {
        p.image_zoom.zoom = n;
    }
    // 1 = servers, 2 = friends, 3 = both.
    if let Some(n) = number("ServerListIndicators", "mode") {
        p.server_list_indicators.mode =
            ["friends", "servers", "friends", "both"][n as usize % 4].into();
    }

    for (ours, name, theirs) in OPTIONS {
        if let Some(v) = opt(name, theirs) {
            set_option(p, ours, v);
        }
    }

    if text("NoServerEmojis", "shownEmojis").as_deref() == Some("currentServer") {
        p.no_server_emojis.mode = "current".into();
    }
    // CustomRPC profiles, TextReplace rules and CustomCommands tags live in Vencord's data store,
    // not settings.json, so set those up in config.toml.

    let ia = &mut cfg.plugins.ignore_activities;
    ia.enabled = on("IgnoreActivities");
    for (key, slot) in [
        ("ignorePlaying", &mut ia.ignore_playing),
        ("ignoreStreaming", &mut ia.ignore_streaming),
        ("ignoreListening", &mut ia.ignore_listening),
        ("ignoreWatching", &mut ia.ignore_watching),
        ("ignoreCompeting", &mut ia.ignore_competing),
    ] {
        if let Some(b) = opt("IgnoreActivities", key).and_then(|v| v.as_bool()) {
            *slot = b;
        }
    }
    if let Some(ids) =
        opt("IgnoreActivities", "idsList").and_then(|v| v.as_str().map(str::to_string))
    {
        let ids: Vec<String> = ids
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        // listMode 1 = blacklist (hide these), otherwise whitelist (keep these).
        match opt("IgnoreActivities", "listMode").and_then(|v| v.as_i64()) {
            Some(1) => ia.hide = ids,
            _ => ia.always_show = ids,
        }
    }
    // Activities ignored from Vencord's UI are stored by ID (or game path); keep the IDs.
    if let Some(list) =
        opt("IgnoreActivities", "ignoredActivities").and_then(|v| v.as_array().cloned())
    {
        for a in list {
            if let Some(id) = a.get("id").and_then(|i| i.as_str())
                && id.chars().all(|c| c.is_ascii_digit())
                && !ia.hide.iter().any(|h| h == id)
            {
                ia.hide.push(id.to_string());
            }
        }
    }

    let ml = &mut cfg.plugins.message_logger;
    ml.enabled = on("MessageLogger");
    if let Some(b) = opt("MessageLogger", "ignoreSelf").and_then(|v| v.as_bool()) {
        ml.ignore_self = b;
    }
    if let Some(b) = opt("MessageLogger", "ignoreBots").and_then(|v| v.as_bool()) {
        ml.ignore_bots = b;
    }
    if let Some(s) =
        opt("MessageLogger", "deleteStyle").and_then(|v| v.as_str().map(str::to_string))
    {
        ml.delete_style = s;
    }

    let fnit = &mut cfg.plugins.fake_nitro;
    fnit.enabled = on("FakeNitro");
    if let Some(n) = opt("FakeNitro", "emojiSize").and_then(|v| v.as_u64()) {
        fnit.emoji_size = n as u32;
    }
    if let Some(b) = opt("FakeNitro", "useHyperLinks").and_then(|v| v.as_bool()) {
        fnit.hyperlinks = b;
    }

    let rn = &mut cfg.plugins.relationship_notifier;
    rn.enabled = on("RelationshipNotifier");
    for (key, slot) in [
        ("friends", &mut rn.friends),
        ("friendRequestCancels", &mut rn.friend_requests),
        ("servers", &mut rn.servers),
        ("groups", &mut rn.groups),
    ] {
        if let Some(b) = opt("RelationshipNotifier", key).and_then(|v| v.as_bool()) {
            *slot = b;
        }
    }
    // GameActivityToggle's on/off state lives in Discord's own settings, so it isn't copied.
    let ids = [
        "no_track",
        "silent_typing",
        "unindent",
        "message_logger",
        "fake_nitro",
        "relationship_notifier",
        "clear_urls",
        "send_timestamps",
        "silent_message_toggle",
        "reveal_all_spoilers",
        "ignore_activities",
        "experiments",
        "spotify_share_commands",
        "friends_since",
        "mutual_group_dms",
        "voice_messages",
        "disable_call_idle",
        "better_sessions",
        "anonymise_file_names",
        "auto_dnd_while_playing",
        "custom_idle",
        "fake_profile_themes",
        "no_profile_themes",
        "i_love_spam",
        "no_blocked_messages",
        "no_reply_mention",
        "one_ping_per_dm",
        "override_forum_defaults",
        "pin_dms",
        "summaries",
        "platform_indicators",
        "user_voice_show",
        "show_timeout_duration",
        "show_me_your_name",
        "edit_users",
        "message_link_embeds",
        "view_raw",
        "preview_message",
        "server_info",
        "vc_narrator",
        "blur_nsfw",
        "image_link",
        "message_latency",
        "jump_to_top",
        "call_timer",
        "media_links",
        "view_icons",
        "permissions_viewer",
        "review_db",
        "dearrow",
        "music_rich_presence",
        "typing_indicator",
        "typing_tweaks",
        "no_typing_animation",
        "character_counter",
        "ctrl_enter_send",
        "gif_paste",
        "no_masked_url_paste",
        "better_upload_button",
        "quick_reply",
        "message_click_actions",
        "quick_mention",
        "hide_media",
        "role_color_everywhere",
        "irc_colors",
        "mention_avatars",
        "force_owner_crown",
        "reply_timestamp",
        "image_zoom",
        "picture_in_picture",
        "unlocked_avatar_zoom",
        "always_animate",
        "bigger_stream_preview",
        "no_mosaic",
        "copy_file_contents",
        "better_folders",
        "plain_folder_icon",
        "server_list_indicators",
        "muted_servers_activity_badge",
        "no_pending_count",
        "no_system_badge",
        "favorite_emoji_first",
        "no_server_emojis",
        "more_quick_reactions",
        "super_reaction_tweaks",
        "show_all_message_buttons",
        "always_expand_roles",
        "always_trust",
        "no_unblock_to_jump",
        "no_onboarding_delay",
        "no_f1",
        "keep_current_channel",
        "voice_chat_double_click",
        "volume_booster",
        "notification_volume",
        "secret_ring_tone_enabler",
        "dont_round_my_timestamps",
        "streamer_mode_on_stream",
        "color_sighted",
    ];
    Ok(ids
        .iter()
        .filter_map(|id| {
            let now = cfg.plugins.enabled(id)?;
            (before.plugins.enabled(id) != Some(now))
                .then(|| format!("{id}: {}", if now { "on" } else { "off" }))
        })
        .collect())
}

/// Options that mean the same in both: our `plugin.option`, Vencord's plugin and its option.
const OPTIONS: &[(&str, &str, &str)] = &[
    (
        "account_panel_server_profile.server_first",
        "AccountPanelServerProfile",
        "prioritizeServerProfile",
    ),
    (
        "better_role_context.format",
        "BetterRoleContext",
        "roleIconFileFormat",
    ),
    ("better_role_dot.both_styles", "BetterRoleDot", "bothStyles"),
    (
        "better_role_dot.profile",
        "BetterRoleDot",
        "copyRoleColorInProfilePopout",
    ),
    (
        "fix_images_quality.original_in_chat",
        "FixImagesQuality",
        "originalImagesInChat",
    ),
    (
        "loading_quotes.replace_events",
        "LoadingQuotes",
        "replaceEvents",
    ),
    ("open_in_app.spotify", "OpenInApp", "spotify"),
    ("open_in_app.steam", "OpenInApp", "steam"),
    ("open_in_app.epic", "OpenInApp", "epic"),
    ("open_in_app.tidal", "OpenInApp", "tidal"),
    ("open_in_app.apple_music", "OpenInApp", "itunes"),
    (
        "replace_google_search.engine",
        "ReplaceGoogleSearch",
        "replacementEngine",
    ),
    (
        "replace_google_search.custom_name",
        "ReplaceGoogleSearch",
        "customEngineName",
    ),
    (
        "replace_google_search.custom_url",
        "ReplaceGoogleSearch",
        "customEngineURL",
    ),
    (
        "show_hidden_things.timeouts",
        "ShowHiddenThings",
        "showTimeouts",
    ),
    (
        "show_hidden_things.invites_paused",
        "ShowHiddenThings",
        "showInvitesPaused",
    ),
    (
        "anonymise_file_names.method",
        "AnonymiseFileNames",
        "method",
    ),
    (
        "anonymise_file_names.random_length",
        "AnonymiseFileNames",
        "randomisedLength",
    ),
    (
        "anonymise_file_names.consistent_name",
        "AnonymiseFileNames",
        "consistent",
    ),
    ("better_folders.sidebar", "BetterFolders", "sidebar"),
    (
        "better_folders.sidebar_anim",
        "BetterFolders",
        "sidebarAnim",
    ),
    (
        "better_folders.close_all_folders",
        "BetterFolders",
        "closeAllFolders",
    ),
    (
        "better_folders.close_all_home_button",
        "BetterFolders",
        "closeAllHomeButton",
    ),
    (
        "better_folders.close_server_folder",
        "BetterFolders",
        "closeServerFolder",
    ),
    ("better_folders.force_open", "BetterFolders", "forceOpen"),
    (
        "better_folders.show_folder_icon",
        "BetterFolders",
        "showFolderIcon",
    ),
    ("blur_nsfw.amount", "BlurNSFW", "blurAmount"),
    ("blur_nsfw.ignored_channels", "BlurNSFW", "ignoredChannels"),
    ("call_timer.format", "CallTimer", "format"),
    ("custom_idle.minutes", "CustomIdle", "idleTimeout"),
    ("custom_idle.remain_in_idle", "CustomIdle", "remainInIdle"),
    ("dearrow.replace", "Dearrow", "replaceElements"),
    ("fake_nitro.emojis", "FakeNitro", "enableEmojiBypass"),
    ("fake_nitro.stickers", "FakeNitro", "enableStickerBypass"),
    ("fake_nitro.sticker_size", "FakeNitro", "stickerSize"),
    ("fake_nitro.hyperlink_text", "FakeNitro", "hyperLinkText"),
    (
        "fake_nitro.transform_emojis",
        "FakeNitro",
        "transformEmojis",
    ),
    (
        "fake_nitro.transform_stickers",
        "FakeNitro",
        "transformStickers",
    ),
    (
        "fake_nitro.transform_compound",
        "FakeNitro",
        "transformCompoundSentence",
    ),
    (
        "fake_profile_themes.nitro_first",
        "FakeProfileThemes",
        "nitroFirst",
    ),
    ("image_zoom.zoom_speed", "ImageZoom", "zoomSpeed"),
    ("image_zoom.invert_scroll", "ImageZoom", "invertScroll"),
    ("image_zoom.save_values", "ImageZoom", "saveZoomValues"),
    (
        "image_zoom.nearest_neighbour",
        "ImageZoom",
        "nearestNeighbour",
    ),
    ("image_zoom.square", "ImageZoom", "square"),
    ("irc_colors.only_in_dms", "IrcColors", "applyColorOnlyInDms"),
    ("irc_colors.lightness", "IrcColors", "lightness"),
    ("irc_colors.saturation", "IrcColors", "saturation"),
    ("irc_colors.seed", "IrcColors", "seed"),
    ("mention_avatars.show_at", "MentionAvatars", "showAtSymbol"),
    (
        "message_click_actions.edit",
        "MessageClickActions",
        "enableDoubleClickToEdit",
    ),
    (
        "message_click_actions.reply",
        "MessageClickActions",
        "enableDoubleClickToReply",
    ),
    (
        "message_click_actions.require_modifier",
        "MessageClickActions",
        "requireModifier",
    ),
    (
        "message_latency.show_millis",
        "MessageLatency",
        "showMillis",
    ),
    (
        "message_latency.ignore_self",
        "MessageLatency",
        "ignoreSelf",
    ),
    (
        "message_latency.detect_old_android",
        "MessageLatency",
        "detectDiscordKotlin",
    ),
    (
        "message_link_embeds.list_mode",
        "MessageLinkEmbeds",
        "listMode",
    ),
    ("message_link_embeds.list", "MessageLinkEmbeds", "idList"),
    (
        "no_blocked_messages.drop_new",
        "NoBlockedMessages",
        "ignoreMessages",
    ),
    (
        "no_blocked_messages.ignored_users",
        "NoBlockedMessages",
        "applyToIgnoredUsers",
    ),
    ("no_mosaic.inline_video", "NoMosaic", "inlineVideo"),
    ("no_reply_mention.users", "NoReplyMention", "userList"),
    ("no_reply_mention.roles", "NoReplyMention", "roleList"),
    (
        "no_reply_mention.ping_listed",
        "NoReplyMention",
        "shouldPingListed",
    ),
    (
        "no_reply_mention.inverse_shift",
        "NoReplyMention",
        "inverseShiftReply",
    ),
    (
        "one_ping_per_dm.allow_everyone",
        "OnePingPerDM",
        "allowEveryone",
    ),
    (
        "one_ping_per_dm.channels",
        "OnePingPerDM",
        "channelToAffect",
    ),
    (
        "permissions_viewer.sort",
        "PermissionsViewer",
        "permissionsSortOrder",
    ),
    ("picture_in_picture.loop_video", "PictureInPicture", "loop"),
    ("platform_indicators.list", "PlatformIndicators", "list"),
    (
        "platform_indicators.profile",
        "PlatformIndicators",
        "badges",
    ),
    (
        "platform_indicators.messages",
        "PlatformIndicators",
        "messages",
    ),
    (
        "platform_indicators.color_mobile",
        "PlatformIndicators",
        "colorMobileIndicator",
    ),
    ("quick_reply.mention", "QuickReply", "shouldMention"),
    (
        "quick_reply.skip_blocked",
        "QuickReply",
        "ignoreBlockedAndIgnored",
    ),
    (
        "relationship_notifier.offline_removals",
        "RelationshipNotifier",
        "offlineRemovals",
    ),
    ("review_db.hide_timestamps", "ReviewDB", "hideTimestamps"),
    ("review_db.hide_blocked", "ReviewDB", "hideBlockedUsers"),
    ("review_db.show_warning", "ReviewDB", "showWarning"),
    (
        "role_color_everywhere.chat_mentions",
        "RoleColorEverywhere",
        "chatMentions",
    ),
    (
        "role_color_everywhere.member_list",
        "RoleColorEverywhere",
        "memberList",
    ),
    (
        "role_color_everywhere.voice_users",
        "RoleColorEverywhere",
        "voiceUsers",
    ),
    (
        "role_color_everywhere.reactors",
        "RoleColorEverywhere",
        "reactorsList",
    ),
    (
        "role_color_everywhere.message_saturation",
        "RoleColorEverywhere",
        "messageSaturation",
    ),
    (
        "secret_ring_tone_enabler.only_snow",
        "SecretRingToneEnabler",
        "onlySnow",
    ),
    ("server_info.member_list", "MemberCount", "memberList"),
    ("server_info.tooltip", "MemberCount", "toolTip"),
    ("server_info.voice_activity", "MemberCount", "voiceActivity"),
    (
        "show_me_your_name.friend_nicknames",
        "ShowMeYourName",
        "friendNicknames",
    ),
    (
        "show_me_your_name.display_names",
        "ShowMeYourName",
        "displayNames",
    ),
    (
        "show_me_your_name.in_replies",
        "ShowMeYourName",
        "inReplies",
    ),
    (
        "show_timeout_duration.style",
        "ShowTimeoutDuration",
        "displayStyle",
    ),
    (
        "super_reaction_tweaks.unlimited",
        "SuperReactionTweaks",
        "unlimitedSuperReactionPlaying",
    ),
    (
        "super_reaction_tweaks.by_default",
        "SuperReactionTweaks",
        "superReactByDefault",
    ),
    (
        "typing_indicator.ignored_users",
        "TypingIndicator",
        "includeIgnoredUsers",
    ),
    (
        "typing_indicator.blocked_users",
        "TypingIndicator",
        "includeBlockedUsers",
    ),
    ("typing_tweaks.avatars", "TypingTweaks", "showAvatars"),
    (
        "typing_tweaks.role_colors",
        "TypingTweaks",
        "showRoleColors",
    ),
    (
        "typing_tweaks.alternative_formatting",
        "TypingTweaks",
        "alternativeFormatting",
    ),
    (
        "user_voice_show.member_list",
        "UserVoiceShow",
        "showInMemberList",
    ),
    (
        "user_voice_show.profile",
        "UserVoiceShow",
        "showInUserProfileModal",
    ),
    (
        "user_voice_show.messages",
        "UserVoiceShow",
        "showInMessages",
    ),
    ("vc_narrator.rate", "VcNarrator", "rate"),
    ("vc_narrator.volume", "VcNarrator", "volume"),
    ("vc_narrator.say_own_name", "VcNarrator", "sayOwnName"),
    ("vc_narrator.latin_only", "VcNarrator", "latinOnly"),
    ("vc_narrator.join_message", "VcNarrator", "joinMessage"),
    ("vc_narrator.leave_message", "VcNarrator", "leaveMessage"),
    ("vc_narrator.move_message", "VcNarrator", "moveMessage"),
    ("vc_narrator.mute_message", "VcNarrator", "muteMessage"),
    ("vc_narrator.unmute_message", "VcNarrator", "unmuteMessage"),
    ("vc_narrator.deafen_message", "VcNarrator", "deafenMessage"),
    (
        "vc_narrator.undeafen_message",
        "VcNarrator",
        "undeafenMessage",
    ),
    ("view_icons.format", "ViewIcons", "format"),
    ("view_icons.size", "ViewIcons", "imgSize"),
    ("view_raw.click_method", "ViewRaw", "clickMethod"),
    ("view_raw.message_menu", "ViewRaw", "messageContextMenu"),
    ("view_raw.sort_keys", "ViewRaw", "sortKeys"),
    ("view_raw.strip_private", "ViewRaw", "stripSensitiveData"),
];

/// Vencord's name for a choice → ours, where they differ.
const CHOICES: &[(&str, &[(&str, &str)])] = &[
    ("replace_google_search.engine", &[("off", "menu")]),
    (
        "anonymise_file_names.method",
        &[("0", "random"), ("1", "consistent"), ("2", "timestamp")],
    ),
    (
        "better_folders.show_folder_icon",
        &[("0", "never"), ("1", "always"), ("2", "more_than_one")],
    ),
    (
        "dearrow.replace",
        &[("0", "everything"), ("1", "titles"), ("2", "thumbnails")],
    ),
    (
        "one_ping_per_dm.channels",
        &[
            ("both_dms", "both"),
            ("user_dm", "user"),
            ("group_dm", "group"),
        ],
    ),
    (
        "permissions_viewer.sort",
        &[("0", "highest"), ("1", "lowest")],
    ),
    (
        "quick_reply.mention",
        &[("0", "off"), ("1", "on"), ("2", "follow")],
    ),
    ("show_timeout_duration.style", &[("ssalggnikool", "inline")]),
    (
        "view_raw.click_method",
        &[("Left", "left"), ("Right", "right")],
    ),
];

/// Set one option from Vencord's value. One that doesn't fit is left as it was.
fn set_option(p: &mut crate::config::Plugins, ours: &str, v: Value) {
    let plain = v.as_str().map_or_else(|| v.to_string(), str::to_string);
    let choice = CHOICES.iter().find(|c| c.0 == ours);
    let choice = choice.and_then(|c| c.1.iter().find(|(theirs, _)| *theirs == plain));
    let (plugin, option) = ours.split_once('.').unwrap();
    let Ok(mut all) = serde_json::to_value(&*p) else {
        return;
    };
    let slot = &mut all[plugin][option];
    let words = || plain.split(|c: char| c == ',' || c.is_whitespace());
    *slot = match (&*slot, choice) {
        (_, Some((_, ours))) => (*ours).into(),
        // Lists of IDs are one text there.
        (Value::Array(_), _) => words().filter(|w| !w.is_empty()).collect::<Vec<_>>().into(),
        (Value::Number(n), _) if !n.is_f64() => match plain.parse::<f64>() {
            Ok(n) => (n as u64).into(),
            Err(_) => return,
        },
        _ => v,
    };
    if let Ok(changed) = serde_json::from_value(all) {
        *p = changed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_matching_plugins() {
        let p = std::env::temp_dir().join(format!("ashcord-vencord-{}.json", std::process::id()));
        std::fs::write(&p, r#"{"plugins":{"NoTrack":{"enabled":true},"MessageLogger":{"enabled":true,"ignoreSelf":false,"deleteStyle":"overlay"},
            "FakeNitro":{"enabled":true,"emojiSize":64},"ShikiCodeblocks":{"enabled":true},
            "SendTimestamps":{"enabled":true,"replaceMessageContents":false},"ClearURLs":{"enabled":true},
            "IgnoreActivities":{"enabled":true,"ignoreListening":true,"listMode":1,"idsList":"1, 2",
                "ignoredActivities":[{"id":"3","name":"x","type":0},{"id":"C:\\game.exe","name":"y","type":0}]},
            "SilentMessageToggle":{"enabled":true},"CustomIdle":{"enabled":true,"idleTimeout":10},
            "PinDMs":{"enabled":true,"userBasedCategoryList":{"1":[{"id":"a","name":"x","color":1752220,"channels":["20","21"]}]}},
            "EditUsers":{"enabled":true,"users":{"2":{"username":"Dentist"},"3":{"username":""}}},
            "ShowMeYourName":{"enabled":true,"mode":"nick"},
            "VoiceDownload":{"enabled":true},"ViewIcons":{"enabled":true,"imgSize":"1024"},
            "NoReplyMention":{"enabled":true,"userList":"5, 6"},"QuickReply":{"enabled":true,"shouldMention":0},
            "MusicRichPresence":{"enabled":true,"scrobblerBackend":"listenbrainz","username":"me","apiKey":"k3y-of-mine"},
            "BetterFolders":{"enabled":true,"closeOthers":true},"ImageZoom":{"enabled":true,"zoom":2.5,"size":300},
            "ServerListIndicators":{"enabled":true,"mode":3},"NoServerEmojis":{"enabled":true,"shownEmojis":"currentServer"},
            "OverrideForumDefaults":{"enabled":true,"defaultLayout":2}}}"#).unwrap();
        let mut c = Config::default();
        let changes = import(&p, &mut c).unwrap();
        assert!(c.plugins.message_logger.enabled && !c.plugins.message_logger.ignore_self);
        assert_eq!(c.plugins.fake_nitro.emoji_size, 64);
        assert!(!c.plugins.silent_typing.enabled);
        assert!(changes.contains(&"message_logger: on".to_string()));
        assert!(c.plugins.clear_urls.enabled && c.plugins.send_timestamps.enabled);
        assert!(!c.plugins.send_timestamps.replace_times);
        assert!(c.plugins.better_folders.enabled && c.plugins.better_folders.close_others);
        assert_eq!(
            (c.plugins.image_zoom.zoom, c.plugins.image_zoom.size),
            (2.5, 300)
        );
        assert_eq!(c.plugins.server_list_indicators.mode, "both");
        assert_eq!(c.plugins.no_server_emojis.mode, "current");
        assert!(!c.plugins.always_trust.enabled);
        let silent = &c.plugins.silent_message_toggle;
        assert!(
            silent.enabled && !silent.active,
            "the button, not silent messages"
        );
        assert_eq!(c.plugins.message_logger.delete_style, "overlay");
        assert!(c.plugins.custom_idle.enabled && c.plugins.custom_idle.minutes == 10.0);
        let first = &c.plugins;
        assert_eq!(first.view_icons.size, 1024);
        assert_eq!(first.no_reply_mention.users, ["5", "6"]);
        assert_eq!(first.quick_reply.mention, "off");
        // Every pair names an option that exists.
        let all = serde_json::to_value(first).unwrap();
        for (ours, ..) in OPTIONS {
            let (plugin, option) = ours.split_once('.').unwrap();
            assert!(all[plugin].get(option).is_some(), "{ours}");
        }
        assert_eq!(c.plugins.override_forum_defaults.layout, "gallery");
        let pins = &c.plugins.pin_dms.categories["1"][0];
        assert_eq!(pins.channels, ["20", "21"]);
        assert_eq!((pins.name.as_str(), pins.color.as_str()), ("x", "#1abc9c"));
        assert_eq!(c.plugins.edit_users.names.len(), 1);
        assert!(!c.plugins.show_me_your_name.enabled);
        assert!(c.plugins.media_links.enabled);
        assert!(c.plugins.music_rich_presence.enabled);
        assert_eq!(c.plugins.music_rich_presence.username, "me");
        assert!(
            !format!("{c:?}").contains("k3y-of-mine"),
            "keys stay in Vencord"
        );
        let ia = &c.plugins.ignore_activities;
        assert!(ia.enabled && ia.ignore_listening && !ia.ignore_playing);
        assert_eq!(ia.hide, ["1", "2", "3"]);
        std::fs::remove_file(p).ok();
    }
}
