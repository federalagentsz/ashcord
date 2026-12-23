# Changelog

All notable changes to this project are listed here ([Keep a Changelog](https://keepachangelog.com), [SemVer](https://semver.org)).

## [Unreleased]

- Fixed: Discord was slow through Ashcord on a real internet connection. Ashcord only spoke HTTP/1.1, so
  the client loaded six things at a time and everything else waited. It now uses HTTP/2 on both sides,
  as Discord does without Ashcord.
- Fixed: when the connection to Discord dropped for a moment, files that were loading failed, which could
  leave a part of Discord such as the settings empty. Ashcord now asks for them again, as a browser does.
- 14 more plugins from Vencord: `better_role_dot`, `better_role_context`, `replace_google_search`,
  `fix_codeblock_gap`, `sticker_paste`, `fix_images_quality`, `account_panel_server_profile`,
  `show_hidden_things`, `better_gif_picker`, `open_in_app`, `loading_quotes`, `no_middle_click_paste`,
  `client_theme` and `oneko`.
- Most plugins that had fewer options than Vencord's now have them, on the settings page and in
  `config.toml`, and `ashcord import-vencord` brings your Vencord choices over.
- Faster: Ashcord now changes Discord's code once, on its way to the window, instead of in the window at
  every start. The window can cache the result, so Discord starts as fast as without Ashcord.
- Faster: requests and events no longer wait about 8 ms each while Ashcord looks up which plugins are on.
- `ashcord selftest` names the plugins that don't fit the current version of Discord.
- Fixed: `anonymise_file_names` also hides the original name in the upload step, not only in the message.
- Fixed: `relationship_notifier` now reports being removed from a group DM.
- Fixed: `fake_profile_themes` colours the whole profile, not only the banner.
- New plugins, ported from Vencord to the network layer: `clear_urls`, `send_timestamps`,
  `silent_message_toggle`, `ignore_activities`, `experiments`, `spotify_share_commands`,
  `friends_since`, `mutual_group_dms`, `voice_messages`, `disable_call_idle`
  and `better_sessions`. `ashcord import-vencord` brings over their Vencord settings.
- More Vencord ports: `anonymise_file_names`, `auto_dnd_while_playing`, `custom_idle`, `custom_rpc`,
  `fake_profile_themes`, `no_profile_themes`, `i_love_spam`, `no_blocked_messages`,
  `no_reply_mention`, `one_ping_per_dm`, `text_replace`, `custom_commands` and
  `override_forum_defaults`.
- `ashcord theme-code <primary> <accent>` prints the invisible About Me code that
  `fake_profile_themes` (and Vencord's FakeProfileThemes) read as a profile theme.
- `pin_dms`: right-click a DM to pin it in a named, coloured, collapsible section, like Vencord's PinDMs.
  `ashcord import-vencord` brings over your
  Vencord sections, and `ashcord selftest` checks that the changes fit the current Discord.
- And more: `summaries`, `platform_indicators`, `user_voice_show`,
  `show_timeout_duration`, `show_me_your_name`, `edit_users`, `message_link_embeds`, `view_raw`,
  `preview_message`, `server_info`, `vc_narrator`, `media_links`, `view_icons`, `permissions_viewer`,
  `call_timer`, `jump_to_top` and `review_db`.
- Plugins look and work like Vencord's in today's desktop client: buttons by the chat box, on messages and
  in the toolbar, menu items, icons next to names, dialogs, profile sections, and a settings page under
  **Discord's settings → Ashcord → Plugins**. `ui = false` turns all of it off.
- `silent_message_toggle` now starts as a button that's off; before, switching the plugin on made
  messages silent.
- 48 plugins that change Discord's own parts, like Vencord's: `typing_indicator`, `typing_tweaks`,
  `no_typing_animation`, `character_counter`, `ctrl_enter_send`, `gif_paste`, `no_masked_url_paste`,
  `better_upload_button`, `quick_reply`, `message_click_actions`, `quick_mention`, `hide_media`,
  `role_color_everywhere`, `irc_colors`, `mention_avatars`, `force_owner_crown`, `reply_timestamp`,
  `image_zoom`, `picture_in_picture`, `unlocked_avatar_zoom`, `always_animate`, `bigger_stream_preview`,
  `no_mosaic`, `copy_file_contents`, `better_folders`, `plain_folder_icon`, `server_list_indicators`,
  `muted_servers_activity_badge`, `no_pending_count`, `no_system_badge`, `favorite_emoji_first`,
  `no_server_emojis`, `more_quick_reactions`, `super_reaction_tweaks`, `show_all_message_buttons`,
  `always_expand_roles`, `always_trust`, `no_unblock_to_jump`, `no_onboarding_delay`, `no_f1`,
  `keep_current_channel`, `voice_chat_double_click`, `volume_booster`, `notification_volume`,
  `secret_ring_tone_enabler`, `dont_round_my_timestamps`, `streamer_mode_on_stream`, `color_sighted`.
- `dearrow`, `music_rich_presence`, `blur_nsfw`, `reveal_all_spoilers`, `image_link`, `message_latency`.
- `review_db`, `dearrow` and `music_rich_presence` ask other services for data. They never
  use a token or API key, are off by default, and `docs/PLUGINS.md` says what each one sends.
- After an update, new plugins are added to the end of an existing `config.toml`, switched off.
- Fake Nitro also sends stickers from other servers, as linked images.
- Fixed: a client with cached server data only gets what changed from Discord, so Ashcord didn't know
  those servers' emoji, names and channels. Fake Nitro then replaced a server's own emoji with links.
  Ashcord now asks for the full data on the first connection after it starts or its config changes
  (that connection loads a little slower), which also clears what a plugin left in the client's cache.
- NoTrack: `allow_badge_tracking` (on by default, as in Vencord) lets the game and stream events that
  badges and quests count through. Everything else is still blocked.
- Message logger: **Clear Deleted Messages** when you right-click a message, DM, group or channel. Deleted
  text is red with the `overlay` style too, and changing the style also changes messages already on screen.
- Fixed on macOS: `ashcord launch` opens Discord as an app of its own. Started from the terminal directly,
  macOS kept it from its own files ("Operation not permitted").
- Plugins can change API answers (`on_response`), not just read them.

- Windows: `ashcord` and `ashcord launch` run in the notification area, and `ashcord service`
  installs and manages a Windows service that the tray controls.
- Linux: `ashcord tray` runs Ashcord from a tray icon with no terminal; its menu launches Discord,
  switches plugins, opens the config and turns start-at-login on or off. `ashcord desktop install`
  adds an app menu entry and starts the tray at login.
- Linux: `ashcord service` runs the proxy as a systemd user service, with the same options as on
  Windows (`install --auto-start --tray-at-logon`, `start`, `stop`, `status`, `uninstall`). With the
  service installed, the tray controls it instead of running its own proxy.

- New local CAs also exclude every IP address. The DNS name constraint alone left addresses open, so a
  leaked CA key could still sign for a site reached by address (`https://192.168.1.1`). A CA made by
  v0.1.0 keeps its old constraint: to renew it run `ashcord untrust`, delete `ca.pem` and `ca.key`
  (`ashcord paths` shows where), then `ashcord setup`.
- Unindent: a code block with a blank line made of no-break or other wide spaces no longer crashes the
  request (and, with it, every plugin until Ashcord was restarted).
- `logs/messages.jsonl` is created readable by its owner only (Linux, macOS).

## [0.1.0] - 2026-11-10

- First release.
