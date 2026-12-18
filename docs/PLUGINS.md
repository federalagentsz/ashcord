# Plugins

Ashcord can change Discord in three places. Which one a plugin needs decides when it can exist:

| Layer | What it touches | Works with | Status |
|---|---|---|---|
| **Network** | API requests, API responses, gateway events, what the client sends | any client, today's and Phoenix | live (v0.1) |
| **Theme** | colours, fonts, spacing | Phoenix, if its themes are data files (GPUI/Zed style) | waits for Phoenix |
| **Hooks** | the client's own code: buttons, menus, panels | Phoenix, per release | waits for Phoenix |

Today's Electron client already has Vencord for the theme and hook layers. Ashcord's network plugins
work alongside it, so you can run both.

## Shipped (network layer)

| Ashcord | Vencord | What it does |
|---|---|---|
| `no_track` | NoTrack | Answers Discord's analytics (`/science`, `/metrics`) and crash reports locally, so nothing is sent. On by default. `allow_badge_tracking` (on, as in Vencord) still lets through the game and stream events that badges and quests count. |
| `silent_typing` | SilentTyping | Your typing indicator is never sent. |
| `message_logger` | MessageLogger | Deleted messages stay on screen under a "deleted" line; edited messages show their earlier versions. Saved to `logs/messages.jsonl` too (`ashcord log`). Your own messages are ignored by default. |
| `fake_nitro` | FakeNitro | Emoji you can't use (other servers, animated, DMs) are sent as small linked images. The pickers are unlocked by telling the client it has Nitro. |
| `relationship_notifier` | RelationshipNotifier | Desktop notification when someone unfriends you, cancels or declines a friend request, or removes you from a server or group DM. Your own actions aren't reported. |
| `game_activity_toggle` | GameActivityToggle | While on, the game you're playing isn't in your status. `ashcord toggle game_activity_toggle` flips it and re-sends your status at once. |
| `unindent` | Unindent | Strips the shared indentation from code blocks you send. |
| `clear_urls` | ClearURLs | Strips tracking parameters (`utm_*`, `si`, `fbclid`, …) from links you send or edit. Built-in rules, plus the full ClearURLs list (downloaded in the background, cached for a week; `download_rules = false` to skip). |
| `send_timestamps` | SendTimestamps | `` `17:30` `` or `` `5:30pm` `` in backticks becomes a `<t:…:t>` timestamp, read in your computer's time zone (a time already past means tomorrow). The date picker button is UI and isn't included. |
| `silent_message_toggle` | SilentMessageToggle | While on, messages you send are silent (like `@silent`). Flip it with `ashcord toggle silent_message_toggle` or the tray; with `auto_disable` (default) it turns off after one message. |
| `ignore_activities` | IgnoreActivities | Keeps activities out of your status: whole kinds (`ignore_playing`, `ignore_listening`, …) or single ones by application ID or name (`hide`), with exceptions (`always_show`). Re-sends your status when the settings change. |
| `experiments` | Experiments | Your client gets the staff flag on your own user, which unlocks the Experiments tab and developer settings. Only your client sees it. Applies after Ctrl+R. |
| `spotify_share_commands` | SpotifyShareCommands | Send `/track`, `/album` or `/artist` (optionally with text after it) and it goes out as a link to what you're playing on Spotify, from any of your devices. Refused (shown as failed) if nothing is playing. |
| `friends_since` | FriendsSince | Friends' profiles get a "Friends since 4 March 2021" line under About Me. Only you see it. |
| `mutual_group_dms` | MutualGroupDMs | Profiles get a "Mutual group DMs: …" line under About Me. Only you see it. |
| `voice_messages` | VoiceMessages | Attach one Opus `.ogg` file and send `/voice`: it goes out as a voice message. The length shown is estimated from the file size and the waveform is flat (Ashcord never sees the audio). There's no recorder. |
| `disable_call_idle` | DisableCallIdle | Your client is told every server's AFK timeout is 24 days, so it never moves you to the AFK channel. The 3-minute kick when alone in a DM call is a client timer and isn't covered. |
| `better_sessions` | BetterSessions | Desktop notification the first time your account comes online on a new kind of device (client and OS, remembered in `known-sessions.txt`). Session names and timestamps on the Devices page are UI and aren't included. |

## Planned

**Network layer, doable now:** iLoveSpam (clear the spammer flag so those messages show), Translate
(incoming text through a translation backend you choose), MessageLinkEmbeds (inline previews of linked
messages), FriendInvites and petpet as `ashcord` commands, Fake Nitro stickers and stream quality.

**Theme layer (Phoenix):** FixDiscordCss, FixCodeblockGap, ShikiCodeblocks-style highlighting, NoMosaic,
custom themes.

**Hook layer (Phoenix):** everything that only changes the client's UI: PermissionsViewer, ServerInfo,
MemberCount, PlatformIndicators, ShowTimeoutDuration, ViewIcons, ImageZoom, UnlockedAvatarZoom,
PictureInPicture, BiggerStreamPreview, CallTimer, AccountPanelServerProfile, ReplyTimestamp, PinDMs,
SortFriendRequests, PlainFolderIcon, BetterUploadButton, VoiceDownload, VolumeBooster, SpotifyControls,
ReviewDB, BetterSettings, MessageClickActions, FavoriteGifSearch, GifPaste, GreetStickerPicker,
AlwaysExpandRoles, ForceOwnerCrown, FullUserInChatbox, MentionAvatars, TypingIndicator, TypingTweaks,
NoTypingAnimation, ShowHiddenThings, ImplicitRelationships, OpenInApp, NoF1, BetterGifAltText,
PermissionFreeWill; and the UI halves of the plugins above (the SendTimestamps picker, the
VoiceMessages recorder, the DM-call idle kick, the BetterSessions Devices page).

These were looked at for a network-level version and don't have a sound one: their data is either
already on screen (MemberCount, PlatformIndicators, ShowTimeoutDuration) or the only network trick
would break something else. ShowHiddenThings and PermissionFreeWill would need fake permissions, which
make the client attempt actions Discord then refuses. PinDMs would need fake message IDs, which break
unread markers and notifications.

**Not needed / out of scope:** the Vencord `*API` plugins (BadgeAPI, ChatInputButtonAPI, CommandsAPI,
ContextMenuAPI, DynamicImageModalAPI, MemberListDecoratorsAPI, MessageAccessoriesAPI,
MessageDecorationsAPI, MessageEventsAPI, MessagePopoverAPI, MessageUpdaterAPI, NoticesAPI,
UserSettingsAPI), Settings, SupportHelper, CrashHandler and ConcatenatedComponentExtractor are Vencord's
own plumbing for patching the web client. Ashcord's `Plugin` hooks do the same jobs for its plugins:
`on_request` is MessageEvents, gateway rewrites are MessageUpdater, `notify` is Notices. F8Break and
NoDevtoolsWarning are about the Electron devtools. FixImagesQuality is about image URLs the client
builds itself. FixYoutubeEmbeds,
BetterYouTubeEmbeds and FixSpotifyEmbeds change YouTube's and Spotify's players, which Ashcord
deliberately never opens up (its certificate only covers Discord). Also YoutubeAdblock, SpotifyCrack
(Spotify-side, not Discord's) and ValidUser (web-client cache quirk).

## Writing a plugin

A plugin is a Rust type implementing `plugins::Plugin` (see `src/plugins/mod.rs`): it can answer or
change API requests and API answers, change, add or drop gateway events, and change what the client
sends. Gateway payloads arrive as one `Val` type whether the client uses JSON or ETF, so a plugin is
written once. Each plugin gets a section in `config.toml` and tests next to its code.
