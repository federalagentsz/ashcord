# Plugins

Ashcord can change Discord in three places. Which one a plugin needs decides when it can exist:

| Layer | What it touches | Works with | Status |
|---|---|---|---|
| **Network** | API requests, API responses, gateway events, what the client sends | any client, today's and Phoenix | live (v0.1) |
| **Theme** | colours, fonts, spacing | Phoenix, if its themes are data files (GPUI/Zed style) | waits for Phoenix |
| **Hooks** | the client's own code: buttons, menus, panels | today's desktop client (patched as it loads); Phoenix, per release | live in today's client |

**How Ashcord changes the client:** Discord's window loads its page and code from discord.com, through
Ashcord. Ashcord adds one script to that page (`src/client/`) and one call to it in Discord's code
(`src/client.rs`). The script draws the buttons, menus, icons and dialogs, and the settings page:
**Discord's settings → Ashcord → Plugins**. A change that no longer fits after a Discord update is
skipped, and the settings page marks that plugin. If none fit, you get a notification and Discord runs
untouched. `ashcord selftest` checks the current version. `ui = false` in `config.toml` leaves the client
alone; the plugins that live on the network still work.

If you also run Vencord, turn on each plugin in only one of the two.

## Shipped

| Ashcord | Vencord | What it does |
|---|---|---|
| `no_track` | NoTrack | Answers Discord's analytics (`/science`, `/metrics`) and crash reports locally, so nothing is sent. On by default. `allow_badge_tracking` (on, as in Vencord) still lets through the game and stream events that badges and quests count. |
| `silent_typing` | SilentTyping | A button by the chat box (and `/silenttype`) hides or shows that you're typing. |
| `message_logger` | MessageLogger | Deleted messages stay on screen in red (`delete_style = "overlay"` for a red background); edited ones show their earlier versions above the text. Right-click one to see its history or remove it. Saved to `logs/messages.jsonl` too (`ashcord log`). Your own messages are ignored by default. |
| `fake_nitro` | FakeNitro | Emoji you can't use (other servers, animated, DMs) are sent as small linked images, and so are stickers from other servers (animated PNG ones don't move; Lottie ones can't be sent). The pickers are unlocked by telling the client it has Nitro. |
| `relationship_notifier` | RelationshipNotifier | Desktop notification when someone unfriends you, cancels or declines a friend request, or removes you from a server or group DM. Your own actions aren't reported. |
| `game_activity_toggle` | GameActivityToggle | A button next to your microphone hides or shows the game you're playing. |
| `unindent` | Unindent | Strips the shared indentation from code blocks you send. |
| `clear_urls` | ClearURLs | Strips tracking parameters (`utm_*`, `si`, `fbclid`, …) from links you send or edit. Built-in rules, plus the full ClearURLs list (downloaded in the background, cached for a week; `download_rules = false` to skip). |
| `send_timestamps` | SendTimestamps | A button by the chat box opens a date picker and adds the timestamp to your message. `` `17:30` `` or `` `5:30pm` `` in backticks becomes one too (`replace_times`), in your computer's time zone. |
| `silent_message_toggle` | SilentMessageToggle | A bell button by the chat box makes your messages silent (like `@silent`). With `auto_disable` (default) it turns off after one message. |
| `ignore_activities` | IgnoreActivities | Keeps activities out of your status: whole kinds (`ignore_playing`, `ignore_listening`, …) or single ones by application ID or name (`hide`), with exceptions (`always_show`). Re-sends your status when the settings change. |
| `experiments` | Experiments | Your client gets the staff flag on your own user, which unlocks the Experiments tab and developer settings. Only your client sees it. Applies after Ctrl+R. |
| `spotify_share_commands` | SpotifyShareCommands | `/track`, `/album` and `/artist` send a link to what you're playing on Spotify, from any of your devices. Refused (shown as failed) if nothing is playing. |
| `friends_since` | FriendsSince | Profiles show the date you became friends. |
| `mutual_group_dms` | MutualGroupDMs | Profiles list the group DMs you share; click one to open it. |
| `voice_messages` | VoiceMessages | Switches on Discord's own voice message recorder in the desktop app. Not tried in the desktop app yet. |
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
| `no_reply_mention` | NoReplyMention | Replies start with the ping switched off; Shift+click Reply, or the switch above the chat box, turns it on. There's no per-user exception list. |
| `one_ping_per_dm` | OnePingPerDM | In a DM only the first unread message notifies; the rest arrive silently until you read the DM. `allow_mentions` lets messages that mention you through. |
| `text_replace` | TextReplace | Replaces text in messages you send, by plain or regex rules from `config.toml`. |
| `custom_commands` | CustomCommands | Your own `/name` commands, listed as you type `/`, that send a text you saved. No arguments, no private replies. |
| `override_forum_defaults` | OverrideForumDefaults | Forum and media channels open in the layout (`list`/`gallery`) and sort order (`activity`/`created`) you choose. |
| `pin_dms` | PinDMs | Named, coloured, collapsible sections at the top of the DM list. Right-click a DM → **Pin DMs** to make a section or add to one; right-click a section's name to edit, move or delete it. `order = "custom"` lets you move the DMs in a section too. Changes the desktop client's own code (see below). Sections live in `config.toml`, not on your account. |
| `summaries` | Summaries | Switches on Discord's AI conversation summaries for every server. Discord makes them, so quiet servers may have none. |
| `platform_indicators` | PlatformIndicators | Icons for desktop, mobile, web and console next to names in the member list, DM list, chat and profiles, coloured by status. |
| `user_voice_show` | UserVoiceShow | A speaker icon next to people who are in a voice channel, with its name; click it to go there. |
| `show_timeout_duration` | ShowTimeoutDuration | Timed-out members have a clock and the time left next to their name in chat. |
| `show_me_your_name` | ShowMeYourName | Usernames next to nicknames in chat (`mode`: `user-nick`, `nick-user` or `user`). The member list and DMs stay as they are. |
| `edit_users` | EditUsers | Right-click someone → **Edit User** to give them your own name for them. Only you see it. Avatars, banners and colours can't be changed. |
| `message_link_embeds` | MessageLinkEmbeds | Message links show a preview of the message, if your client has loaded it since Ashcord started (the last 3000 are kept). Vencord fetches the others; Ashcord makes no requests with your account. |
| `view_raw` | ViewRaw | A `<>` button on messages, and **View Raw** in the menus of messages, users, servers and channels, show the text and data with copy buttons. |
| `preview_message` | PreviewMessage | While you type, an eye button shows how the message will look, only to you. Attachments aren't included. |
| `server_info` | ServerInfo, MemberCount | Right-click a server → **Server Info** for its owner, dates, members, boosts and which friends are in it. Online and total members above the member list. |
| `vc_narrator` | VcNarrator | Says out loud who joins, leaves or moves in your voice channel, with the system's voice (Linux needs `spd-say` or `espeak`). The spoken texts, voice and speed can't be changed, and it doesn't announce muting. |
| `media_links` | VoiceDownload, CopyStickerLinks, CopyEmojiMarkdown, ImageFilename, ReverseImageSearch | A download button on voice messages, **Search Image** in a picture's menu, copy items for emoji and stickers, and a picture's file name when you point at it. |
| `view_icons` | ViewIcons, CopyUserURLs | **View Avatar**, **View Icon** and **View Banner** in the menus of users, servers and groups, and **Copy User URL**. |
| `permissions_viewer` | PermissionsViewer | **Permissions** in the menus of members, servers and channels: every role, and what it allows or denies. |
| `call_timer` | CallTimer | How long you've been in the call, under "Voice Connected". |
| `jump_to_top` | JumpToTop | An arrow above the chat jumps to its first message. |
| `review_db` | ReviewDB | Reviews from ReviewDB on profiles. Their user ID goes to ReviewDB when you open a profile. Reading only. |
| `dearrow` | Dearrow | YouTube previews get the titles people suggest on DeArrow. The video's ID goes to `sponsor.ajay.app`. Thumbnails aren't changed. |
| `music_rich_presence` | MusicRichPresence | Your status shows the song you play, from ListenBrainz (`username`). Not Last.fm, which needs an API key. No album art or links. |
| `blur_nsfw` | BlurNSFW | Pictures and videos in age-restricted channels are blurred until you point at them. |
| `reveal_all_spoilers` | RevealAllSpoilers | Ctrl+click a spoiler to open every spoiler in the message; Ctrl+Shift+click opens all of them in the chat. |
| `image_link` | ImageLink | Messages that are only an image link still show the link (not your own). |
| `message_latency` | MessageLatency | A clock next to messages that took 2 seconds (`seconds`) or more to send. |

Most plugins switch on and off at once. The settings page offers a reload for the ones that change what
Discord sends, which apply to what your client loads from then on.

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

**Hook layer:** possible in today's client, one plugin at a time; not built yet: ImageZoom, UnlockedAvatarZoom,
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
WhoReacted, XSOverlay; and the UI halves of the plugins above (the DM-call idle kick and the
BetterSessions Devices page).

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
written once. One that only draws in the client goes in `src/client/plugins.js`, with a line in `IN_CLIENT`. Each plugin gets a section in `config.toml` and tests next to its code.
