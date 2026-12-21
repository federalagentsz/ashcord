# Plugins

Ashcord can change Discord in three places. Which one a plugin needs decides when it can exist:

| Layer | What it touches | Works with | Status |
|---|---|---|---|
| **Network** | API requests, API responses, gateway events, what the client sends | any client, today's and Phoenix | live (v0.1) |
| **Theme** | colours, fonts, spacing | Phoenix, if its themes are data files (GPUI/Zed style) | waits for Phoenix |
| **Hooks** | the client's own code: buttons, menus, panels | today's desktop client (patched as it loads); Phoenix, per release | started: `pin_dms` |

Today's Electron client already has Vencord for the theme and hook layers. Ashcord's network plugins
work alongside it, so you can run both. The exception is `pin_dms`: it changes the same code as Vencord's
PinDMs, so turn on only one of them.

**How `pin_dms` changes the client:** Discord's window loads its page and code from discord.com, through
Ashcord. While the plugin is on, Ashcord adds one script to that page and a few calls to it in Discord's
code (`src/client.rs`, `src/client.js`). When a Discord update no longer fits, the code goes through
untouched, you get a notification, and the sections stay away until Ashcord is updated.
`ashcord selftest` checks the current version.

## Shipped (network layer)

| Ashcord | Vencord | What it does |
|---|---|---|
| `no_track` | NoTrack | Answers Discord's analytics (`/science`, `/metrics`) and crash reports locally, so nothing is sent. On by default. `allow_badge_tracking` (on, as in Vencord) still lets through the game and stream events that badges and quests count. |
| `silent_typing` | SilentTyping | Your typing indicator is never sent. |
| `message_logger` | MessageLogger | Deleted messages stay on screen under a "deleted" line; edited messages show their earlier versions. Saved to `logs/messages.jsonl` too (`ashcord log`). Your own messages are ignored by default. |
| `fake_nitro` | FakeNitro | Emoji you can't use (other servers, animated, DMs) are sent as small linked images, and so are stickers from other servers (animated PNG ones don't move; Lottie ones can't be sent). The pickers are unlocked by telling the client it has Nitro. |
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
| `anonymise_file_names` | AnonymiseFileNames | Files you upload are sent under a random 7-character name, keeping the extension and any `SPOILER_` prefix. |
| `auto_dnd_while_playing` | AutoDNDWhilePlaying | While a game is in your status, others see you as Do Not Disturb (`status` to pick another). Your own client still notifies you; invisible is left alone. |
| `custom_idle` | CustomIdle | The client never switches you to Idle on its own; it keeps the status you picked. Vencord's custom timeout isn't included. |
| `custom_rpc` | CustomRPC | Adds a rich presence of your own to your status (name, details, state, asset keys, elapsed time, buttons) from `config.toml`. Images must be asset keys of your application; image links aren't supported. |
| `fake_profile_themes` | FakeProfileThemes | Profile colours hidden in an About Me (Vencord's invisible "3y3" code) are shown as a real profile theme. `ashcord theme-code <primary> <accent>` prints the code to paste. |
| `no_profile_themes` | NoProfileThemes | Other people's profile themes are removed, so profiles use the default colours. |
| `i_love_spam` | iLoveSpam | Messages from accounts Discord flagged as likely spammers show normally instead of hidden. |
| `no_blocked_messages` | NoBlockedMessages | New messages from people you blocked are dropped instead of showing "1 blocked message". Older history still shows the placeholder. |
| `no_reply_mention` | NoReplyMention | Replies you send don't ping the person you reply to. There's no per-user exception list. |
| `one_ping_per_dm` | OnePingPerDM | In a DM only the first unread message notifies; the rest arrive silently until you read the DM. `allow_mentions` lets messages that mention you through. |
| `text_replace` | TextReplace | Replaces text in messages you send, by plain or regex rules from `config.toml`. |
| `custom_commands` | CustomCommands | A message that is exactly `/name` is replaced by the tag text you saved under that name. No arguments, no private replies. |
| `override_forum_defaults` | OverrideForumDefaults | Forum and media channels open in the layout (`list`/`gallery`) and sort order (`activity`/`created`) you choose. |
| `pin_dms` | PinDMs | Named, coloured, collapsible sections at the top of the DM list. Right-click a DM → **Pin DMs** to make a section or add to one; right-click a section's name to edit, move or delete it. `order = "custom"` lets you move the DMs in a section too. Changes the desktop client's own code (see below). Sections live in `config.toml`, not on your account. |
| `summaries` | Summaries | Switches on Discord's AI conversation summaries for every server. Discord makes them, so quiet servers may have none. |
| `platform_indicators` | PlatformIndicators | Profiles get an "Online on desktop, mobile" line under About Me. Only you see it. |
| `user_voice_show` | UserVoiceShow | Profiles get an "In voice: Lounge (Server)" line. Only you see it. |
| `show_timeout_duration` | ShowTimeoutDuration | Server profiles of timed-out members say until when, and how long is left. |
| `show_me_your_name` | ShowMeYourName | Usernames next to nicknames on servers (`mode`: `user-nick`, `nick-user` or `user`), in chat, the member list and mentions. DMs stay as they are. If you moderate: the "change nickname" box starts with the combined name. |
| `edit_users` | EditUsers | Your own names for people, by user ID under `[plugins.edit_users.names]`. Only you see them. Avatars, banners and colours can't be changed from here. |
| `message_link_embeds` | MessageLinkEmbeds | Message links show a preview of the message, if your client has loaded it since Ashcord started (the last 3000 are kept). Vencord fetches the others; Ashcord makes no requests with your account. |
| `view_raw` | ViewRaw | Reply to a message with `/raw` to get its text as typed, visible only to you. |
| `preview_message` | PreviewMessage | `/preview your text` shows how the message will look, only to you. Attachments aren't included. |
| `server_info` | ServerInfo, MemberCount | `/serverinfo` in a server channel lists its owner, age, members (and how many are online), boosts, emoji and stickers. |
| `vc_narrator` | VcNarrator | Says out loud who joins, leaves or moves in your voice channel, with the system's voice (Linux needs `spd-say` or `espeak`). The spoken texts, voice and speed can't be changed, and it doesn't announce muting. |
| `media_links` | VoiceDownload, CopyStickerLinks, CopyEmojiMarkdown, ImageFilename, ReverseImageSearch | Reply to a message with `/links` for links to its files by name (voice messages too), stickers and emoji, plus image search links for its pictures. |
| `view_icons` | ViewIcons, CopyUserURLs | `/icon @someone` (or as a reply) gives their full-size avatar, banner and profile link; `/icon` gives the server's. A banner only shows once you've opened that profile. |
| `permissions_viewer` | PermissionsViewer | `/permissions @someone` lists their roles and what they may do in this channel; on its own, yours. Works for people whose roles your client has loaded. |
| `call_timer` | CallTimer | `/calltime` says since when you've been in the call. |
| `jump_to_top` | JumpToTop | `/top` gives a link to the channel's first message. |
| `review_db` | ReviewDB | `/reviews @someone` shows their latest reviews. Their user ID goes to ReviewDB. Reading only. |
| `dearrow` | Dearrow | YouTube previews get the titles people suggest on DeArrow. The video's ID goes to `sponsor.ajay.app`. Thumbnails aren't changed. |
| `music_rich_presence` | MusicRichPresence | Your status shows the song you play, from ListenBrainz (`username`). Not Last.fm, which needs an API key. No album art or links. |
| `blur_nsfw` | BlurNSFW | Uploads in age-restricted channels and their threads are blurred until you click them. Pictures from links aren't. |
| `reveal_all_spoilers` | RevealAllSpoilers | Other people's spoilers are always open. In Vencord they open when you Ctrl+click one, so `import-vencord` doesn't switch this on. |
| `image_link` | ImageLink | Messages that are only an image link still show the link (not your own). |
| `message_latency` | MessageLatency | A small line under messages that took 2 seconds (`seconds`) or more to send. Only on messages that arrive while you're online. |

The `/commands` above are answered by Ashcord and never sent to Discord. If a bot on that server has a command of
the same name, your client may pick the bot's instead.

After you switch a plugin on or off, press Ctrl+R in Discord: the ones that change server data, profiles
or names apply to what your client loads from then on.

## Planned

**Network layer, doable but not built:** petpet as an `ashcord` command, Fake Nitro stream
quality. FriendInvites, NewGuildSettings, PauseInvitesForever, ValidReply and
ValidUser all need Ashcord to call Discord's API with your token on its own, which it deliberately
never does; they'd need that rule relaxed first. AppleMusicRichPresence would have to read the Music app
on a Mac.

Translate needs an API key for any translator that allows this use, and Ashcord doesn't take keys.

USRBG and Decor can't work from here: the client loads their pictures itself, from image servers that
Ashcord's certificate leaves alone on purpose.

**Theme layer (Phoenix):** FixDiscordCss, FixCodeblockGap, ShikiCodeblocks, NoMosaic, ClientTheme,
ColorSighted, BetterRoleDot, HideMedia, IrcColors, RoleColorEverywhere,
ServerListIndicators, ThemeAttributes, DontRoundMyTimestamps, NoSystemBadge, NoPendingCount,
MutedServersActivityBadge, custom themes.

**Hook layer:** everything that only changes the client's UI (possible in today's client the way
`pin_dms` does it, one plugin at a time; not built yet): ImageZoom, UnlockedAvatarZoom,
PictureInPicture, BiggerStreamPreview, AccountPanelServerProfile, ReplyTimestamp, SortFriendRequests,
PlainFolderIcon, BetterUploadButton, VolumeBooster, SpotifyControls, BetterSettings,
MessageClickActions, FavoriteGifSearch, GifPaste, GreetStickerPicker, AlwaysExpandRoles,
ForceOwnerCrown, FullUserInChatbox, MentionAvatars, TypingIndicator, TypingTweaks, NoTypingAnimation,
ShowHiddenThings, ImplicitRelationships, OpenInApp, NoF1, BetterGifAltText, PermissionFreeWill,
AddAttachments, AlwaysAnimate, AlwaysTrust, BetterFolders, BetterGifPicker, BetterNotesBox,
BetterRoleContext, BetterSearch, CharacterCounter, CopyFileContents, CtrlEnterSend, DirectFileDownload,
ExpressionManager, FavoriteEmojiFirst, FullSearchContext, KeepCurrentChannel, LoadingQuotes,
MoreQuickReactions, NoMaskedUrlPaste, NoMiddleClickPaste, NoOnboardingDelay, NoServerEmojis,
NotificationVolume, NoUnblockToJump, oneko, QuickMention, QuickReply, ReadAllNotificationsButton,
ReplaceGoogleSearch, SecretRingToneEnabler, ShowAllMessageButtons, ShowConnections, StickerPaste,
StreamerModeOnStream, SuperReactionTweaks, UnsuppressEmbeds, UserMessagesPronouns, VoiceChatDoubleClick,
WhoReacted, XSOverlay; and the UI halves of the plugins above (the SendTimestamps picker, the
VoiceMessages recorder, the DM-call idle kick, the BetterSessions Devices page, the CustomRPC and
TextReplace settings pages).

These were looked at for a network-level version and don't have a sound one. ShowHiddenThings and
PermissionFreeWill would need fake permissions, which make the client attempt actions Discord then
refuses. ForceOwnerCrown would need the admin roles changed that make the client hide the crown, which
changes permissions too. NoServerEmojis and FavoriteEmojiFirst would mean editing the emoji lists, which
also breaks emoji in messages and reactions. ShowConnections is already on screen. GifProviderSwitcher
has nothing left to switch: the client no longer picks the provider.

**Not needed / out of scope:** the Vencord `*API` plugins (BadgeAPI, ChatInputButtonAPI, CommandsAPI,
ContextMenuAPI, DynamicImageModalAPI, MemberListDecoratorsAPI, MessageAccessoriesAPI,
MessageDecorationsAPI, MessageEventsAPI, MessagePopoverAPI, MessageUpdaterAPI, NoticesAPI,
ServerListAPI, UserSettingsAPI), Settings, SupportHelper, CrashHandler, ConcatenatedComponentExtractor,
VencordToolbox, StartupTimings, ReactErrorDecoder, ConsoleJanitor and ConsoleShortcuts are Vencord's
own plumbing for patching and debugging the web client. Ashcord's `Plugin` hooks do the same jobs for
its plugins: `on_request` is MessageEvents, gateway rewrites are MessageUpdater, `notify` is Notices.
F8Break and NoDevtoolsWarning are about the Electron devtools. FixImagesQuality is about image URLs the
client builds itself. FixYoutubeEmbeds, BetterYouTubeEmbeds and FixSpotifyEmbeds change YouTube's and
Spotify's players, which Ashcord deliberately never opens up (its certificate only covers Discord). Also
YoutubeAdblock and SpotifyCrack (YouTube- and Spotify-side, not Discord's). NoDefaultHangStatus
isn't in the Vencord build this port worked from.

## Writing a plugin

A plugin is a Rust type implementing `plugins::Plugin` (see `src/plugins/mod.rs`): it can answer or
change API requests and API answers, change, add or drop gateway events, and change what the client
sends. Gateway payloads arrive as one `Val` type whether the client uses JSON or ETF, so a plugin is
written once. Each plugin gets a section in `config.toml` and tests next to its code.
