// The plugins that are buttons, menu items, icons and the like. Each section names its Vencord counterpart
// through the plugin's ID; what they do on the network side is in src/plugins/.

const currentUser = () => store("UserStore").getCurrentUser();
const guildOf = id => store("GuildStore").getGuild(id);
const nameOf = user => user?.globalName ?? user?.global_name ?? user?.username ?? "Unknown user";
const DISCORD_EPOCH = 1420070400000;
const createdAt = id => Number(BigInt(id) >> 22n) + DISCORD_EPOCH;
const date = t => new Date(t).toLocaleDateString(undefined, { dateStyle: "long" });
const dateTime = t => new Date(t).toLocaleString(undefined, { dateStyle: "long", timeStyle: "short" });
const picture = (path, id, hash, size = 4096) =>
  `https://cdn.discordapp.com/${path}/${id}/${hash}.${hash.startsWith("a_") ? "gif" : "png"}?size=${size}`;
const avatarOf = (user, size) => user.avatar ? picture("avatars", user.id, user.avatar, size)
  : `https://cdn.discordapp.com/embed/avatars/${user.discriminator > 0 ? user.discriminator % 5 : Number((BigInt(user.id) >> 22n) % 6n)}.png`;
const facts = rows => el("dl", {}, rows.filter(r => r && r[1] != null && r[1] !== "").flatMap(([k, v]) => [el("dt", {}, k), el("dd", {}, String(v))]));

function length(seconds, words) {
  const s = Math.max(0, Math.floor(seconds));
  const two = n => String(n).padStart(2, "0");
  const [d, h, m] = [Math.floor(s / 86400), Math.floor(s / 3600) % 24, Math.floor(s / 60) % 60];
  if (words) return [[d, "d"], [h, "h"], [m, "m"], [s % 60, "s"]].filter(([n, unit]) => n || unit === "s").map(p => p.join("")).join(" ");
  return `${d ? `${d}d ` : ""}${two(h)}:${two(m)}:${two(s % 60)}`;
}
/** Whether one of `ids` is in a list of IDs from the settings. */
const listed = (list, ...ids) => ids.some(id => id && list.includes(id));
/** "2 days", "5 minutes": the biggest unit only. */
function roughly(ms) {
  const [n, unit] = [[86400e3, "day"], [3600e3, "hour"], [60e3, "minute"], [1e3, "second"]].map(([u, name]) => [Math.round(ms / u), name]).find(([n]) => n >= 1) ?? [0, "second"];
  return `${n} ${unit}${n === 1 ? "" : "s"}`;
}

// ---- Places for buttons and icons ----

const ICONS = {
  raw: "M9.4 6.6 4 12l5.4 5.4L8 18.8 1.2 12 8 5.2l1.4 1.4Zm5.2 0L20 12l-5.4 5.4 1.4 1.4 6.8-6.8L16 5.2l-1.4 1.4Z",
  eye: "M12 5C6.5 5 2.7 9 1.3 12 2.7 15 6.5 19 12 19s9.300-4 10.700-7C21.300 9 17.500 5 12 5Zm0 11.500a4.500 4.500 0 1 1 0-9 4.500 4.500 0 0 1 0 9Zm0-2.500a2 2 0 1 0 0-4 2 2 0 0 0 0 4Z",
  keyboard: "M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7c0-1.100.900-2 2-2Zm1 3v2h2V8H5Zm4 0v2h2V8H9Zm4 0v2h2V8h-2Zm4 0v2h2V8h-2ZM5 11.500v2h2v-2H5Zm4 0v2h2v-2H9Zm4 0v2h2v-2h-2Zm4 0v2h2v-2h-2ZM8 15v2h8v-2H8Z",
  bell: "M12 2a1.500 1.500 0 0 0-1.500 1.500v.700A6 6 0 0 0 6 10v5l-2 2v1h16v-1l-2-2v-5a6 6 0 0 0-4.500-5.800v-.700A1.500 1.500 0 0 0 12 2ZM9.500 19.500a2.500 2.500 0 0 0 5 0h-5Z",
  slash: "M20.600 2 22 3.400 3.400 22 2 20.600 20.600 2Z",
  clock: "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Zm0 2.200a7.800 7.800 0 1 1 0 15.600 7.800 7.800 0 0 1 0-15.600ZM11 7v5.500l4.300 3 1.200-1.700-3.500-2.400V7h-2Z",
  up: "M12 3 4 11l1.500 1.500L11 7v14h2V7l5.500 5.500L20 11l-8-8Z",
  game: "M7.500 6h9A5.500 5.500 0 0 1 22 11.500l.500 4a2.700 2.700 0 0 1-4.800 2L15.500 15h-7l-2.200 2.500a2.700 2.700 0 0 1-4.800-2l.500-4A5.500 5.500 0 0 1 7.500 6ZM7 8.500v1.500H5.500v2H7v1.500h2V12h1.500v-2H9V8.500H7Zm8.500 1a1 1 0 1 0 0 2 1 1 0 0 0 0-2Zm2.500 2a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z",
  speaker: "M11 4 6.500 8H3v8h3.500L11 20V4Zm3 4v2a2 2 0 0 1 0 4v2a4 4 0 0 0 0-8Zm0-4v2a6 6 0 0 1 0 12v2a8 8 0 0 0 0-16Z",
  desktop: "M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2h-6v2h3v2H7v-2h3v-2H4a2 2 0 0 1-2-2V5c0-1.100.900-2 2-2Zm0 2v10h16V5H4Z",
  mobile: "M8 1h8a2 2 0 0 1 2 2v18a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V3c0-1.100.900-2 2-2Zm0 4v13h8V5H8Zm4 14.500a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z",
  web: "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20Zm-1 2.300v3.200H8.300C8.900 5.900 9.900 4.700 11 4.300Zm2 0c1.100.400 2.100 1.600 2.700 3.200H13V4.300ZM4.500 9.500h2.900a17 17 0 0 0 0 5H4.500a8 8 0 0 1 0-5Zm5 0H11v5H9.500a15 15 0 0 1 0-5Zm3.500 0h1.500a15 15 0 0 1 0 5H13v-5Zm3.600 0h2.900a8 8 0 0 1 0 5h-2.900a17 17 0 0 0 0-5ZM8.300 16.500H11v3.200c-1.100-.400-2.100-1.600-2.700-3.200Zm4.700 0h2.700c-.600 1.600-1.600 2.800-2.700 3.200v-3.200Z",
  console: "M3 6h18v12H3V6Zm4 3v2H5v2h2v2h2v-2h2v-2H9V9H7Zm9 1a1 1 0 1 0 0 2 1 1 0 0 0 0-2Zm2.500 2.500a1 1 0 1 0 0 2 1 1 0 0 0 0-2Z",
  at: "M12 2a10 10 0 1 0 5.500 18.350l-1.100-1.700A8 8 0 1 1 20 12v1.200a1.500 1.500 0 0 1-3 0V7.500h-2v.700a5 5 0 1 0 .600 7A3.500 3.500 0 0 0 22 13.200V12A10 10 0 0 0 12 2Zm0 7a3 3 0 1 1 0 6 3 3 0 0 1 0-6Z",
  picture: "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6c0-1.100.900-2 2-2Zm4 3a2 2 0 1 0 0 4 2 2 0 0 0 0-4ZM4.500 18h15l-5-7-3.500 4.700L8.500 13l-4 5Z",
  pip: "M3 4h18a1 1 0 0 1 1 1v6h-2V6H4v12h6v2H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Zm10 9h8a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1v-5a1 1 0 0 1 1-1Z",
  copy: "M8 2h11a2 2 0 0 1 2 2v12h-2V4H8V2ZM5 6h9a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8c0-1.100.900-2 2-2Zm0 2v12h9V8H5Z",
  download: "M11 3h2v9l3.500-3.500L18 10l-6 6-6-6 1.500-1.500L11 12V3ZM4 18h16v2.500H4V18Z",
};

document.head.append(el("style", {}, `
  .ashcord-in-chat { width: 32px; height: 32px; align-self: flex-start; margin-top: 12px; }
  .ashcord-in-toolbar { width: 32px; height: 32px; }
  .ashcord-in-popover { width: 32px; height: 32px; }
  .ashcord-in-popover:hover { background: var(--background-mod-subtle, #8883); }
  .ashcord-in-panel { width: 32px; height: 32px; }
  .ashcord-marks { display: inline-flex; align-items: center; gap: 2px; margin-inline-start: 4px; vertical-align: middle; flex: none; }
  .ashcord-marks svg { display: block; }
  .ashcord-marks button { padding: 0; background: none; color: inherit; cursor: pointer; }
  .ashcord-muted { color: var(--text-muted, #949ba4); font-size: 12px; font-weight: 400; }`));

// Next to the chat box.
patch("silent_message_toggle", '"appLauncher")', /0===(\i)\.length(?=\)\?null:)/, "(window.ashcord.chatButtons($1,arguments[0]),$&)");
const chatButtons = [];
hook("chatButtons", (list, props) => {
  if (!props.channel || !props.type?.submit && !props.type?.emojis) return;
  list.unshift(...chatButtons.filter(b => on(b.plugin)).map(b => safe(b.Button, { channel: props.channel })));
});
function StateButton({ plugin, label, d }) {
  useSettings();
  const { active } = options(plugin);
  return button(plugin, `${label}: ${active ? "on" : "off"}`, active ? [d, ICONS.slash] : d, () => set(plugin, { active: !active }),
    `ashcord-in-chat ${active ? "ashcord-active" : ""}`, { "aria-pressed": active });
}

// On a message, when the mouse is over it.
patch("view_raw", '"conversation-more-menu"', /(\i)\?\(0,\i\.jsxs\)\(\i\.Fragment,\{children:\[\i&&\i\?\(0,\i\.jsx\)\(\i\.\i,\{label:\i\.intl\.string\(\i\.\i\.zBoHlf\)/,
  "window.ashcord.popover(arguments[0]),$&");
const popoverButtons = [({ message }) => {
  if (!on("view_raw")) return null;
  const view = () => viewRaw("Message", message), copyIt = e => { e.preventDefault(); copy(message.content); };
  const left = options("view_raw").click_method === "left";
  return button("raw", left ? "View Raw (right-click: copy the text)" : "Copy Raw Text (right-click: view)", ICONS.raw, left ? view : copyIt, "ashcord-in-popover",
    { onContextMenu: left ? copyIt : e => { e.preventDefault(); view(); } });
}];
hook("popover", props => popoverButtons.map(make => make(props)));

// After a name in the member list, the DM list and profiles.
patch("platform_indicators", '"QuestMembersListPopout"', /(jsxs\)\(\i\.Fragment,\{children:\[)(\(0,\i\.jsx\)\(\i,\{user:(\i)\}\),\(0,\i\.jsx\)\(\i,\{isOwner:)/, "$1window.ashcord.marks($3?.id),$2");
patch("platform_indicators", "PrivateChannel.renderAvatar", /decorators:(\i\.isSystemDM\(\)\?.{0,120}?:null)(?=,withDisplayNameStyles)/, "decorators:[window.ashcord.marks(arguments[0].user?.id),$1]");
patch("platform_indicators", ".t.GI2A8C", /displayNameTrailing:(\i)\}\);return/, "displayNameTrailing:[$1,window.ashcord.marks(arguments[0].user?.id,'profile')]});return");
hook("marks", (id, place = "list") => id ? safe(Marks, { id, place }) : null);
function Marks({ id, place }) {
  useSettings();
  return h("span", { className: "ashcord-marks" },
    on("platform_indicators") && options("platform_indicators")[place] && safe(Platforms, { id }),
    on("user_voice_show") && options("user_voice_show")[place === "list" ? "member_list" : place] && safe(InVoice, { id }));
}

// After the name above a message.
patch("message_latency", "showCommunicationDisabledStyles", /\(0,\i\.jsx\)\("span",\{id:\i,className:\i,children:\i\}\)(?=,\i&&!\i)/, "$&,window.ashcord.messageHeader(arguments[0].message)");
hook("messageHeader", message => safe(MessageMarks, { message }));
function MessageMarks({ message }) {
  useSettings();
  return h(React.Fragment, null,
    h(Marks, { id: message.author.id, place: "messages" }),
    on("show_timeout_duration") && safe(Timeout, { message }),
    on("message_latency") && safe(Latency, { message }));
}

// In profiles, under the "About me".
patch("friends_since", "userBio:n,setLineClamp:!1", /(\i\.d\(\i,\{\},\{A:)(\i)\}\)(?=\}[,}])/, "$1window.ashcord.bio($2)})");
hook("bio", Bio => props => h(React.Fragment, null, h(Bio, props), props.userId && safe(ProfileExtra, { id: props.userId })), Bio => Bio, true);
function ProfileExtra({ id }) {
  useSettings();
  const parts = [on("friends_since") && FriendsSince, on("mutual_group_dms") && MutualGroups, on("review_db") && Reviews].filter(Boolean);
  return h("div", { className: "ashcord-profile" }, parts.map(p => safe(p, { id })));
}
document.head.append(el("style", {}, `
  .ashcord-profile { display: flex; flex-direction: column; gap: 12px; font-size: 14px; color: var(--text-default, inherit); }
  .ashcord-profile:empty { display: none; }
  .ashcord-profile h3 { margin-bottom: 4px; font-size: 12px; font-weight: 600; color: var(--text-strong, inherit); }
  .ashcord-profile button { display: block; padding: 2px 0; background: none; color: inherit; font: inherit; cursor: pointer; text-align: start; }
  .ashcord-profile button:hover { text-decoration: underline; }`));
const section = (title, ...children) => h("section", null, h("h3", null, title), ...children);

// ---- view_raw ----

const PRIVATE = new Set(["email", "phone", "mfaEnabled", "personalConnectionId", "ageVerificationStatus", "customRenderedContent"]);
function viewRaw(kind, thing) {
  const { sort_keys, strip_private } = options("view_raw");
  const plain = v => (typeof v === "bigint" ? String(v) : v instanceof Set ? [...v] : v instanceof Map ? Object.fromEntries(v) : v);
  const sorted = v => (sort_keys && v && typeof v === "object" && !Array.isArray(v) ? Object.fromEntries(Object.entries(v).sort(([a], [b]) => (a < b ? -1 : 1))) : v);
  const json = JSON.stringify(thing, (k, v) => (strip_private && PRIVATE.has(k) ? undefined : sorted(plain(v))), 4);
  const text = kind === "Message" ? thing.content : null;
  dialog(`${kind} data`, [
    text && el("h2", {}, "Content"), text && el("pre", {}, text),
    el("h2", {}, "Data"), el("pre", {}, json),
  ], [text && ["Copy content", () => { copy(text); return false; }], ["Copy data", () => { copy(json); return false; }], ["Close"]].filter(Boolean), true);
}
menu("view_raw", ["message", "message-actions"], t => options("view_raw").message_menu && item("raw", "View Raw", () => viewRaw("Message", t.message)));
menu("view_raw", ["user-context", "user-profile-overflow-menu"], t => t.user && item("raw", "View Raw", () => viewRaw("User", t.user)));
menu("view_raw", ["guild-context", "guild-header-popout"], t => t.guild && item("raw", "View Raw", () => viewRaw("Server", t.guild)));
menu("view_raw", ["channel-context", "thread-context", "gdm-context"], t => t.channel && item("raw", "View Raw", () => viewRaw("Channel", t.channel)));

// ---- preview_message ----

const draftOf = channel => store("DraftStore").getDraft(channel.id, 0);
const uploadsOf = channel => store("UploadAttachmentStore").getUploads(channel.id, 0);
chatButtons.push({
  plugin: "preview_message",
  Button: function Preview({ channel }) {
    const something = useStores(["DraftStore", "UploadAttachmentStore"], () => !!draftOf(channel).trim() || uploadsOf(channel).length > 0);
    return something && button("preview", "Preview message", ICONS.eye, () => preview(channel), "ashcord-in-chat");
  },
});
async function preview(channel) {
  const me = currentUser();
  const attachments = await Promise.all(uploadsOf(channel).map(async (u, i) => {
    const { file } = u.item;
    const url = URL.createObjectURL(file);
    const size = await createImageBitmap(file).catch(() => null);
    return { id: String(i), filename: u.filename, size: file.size, content_type: file.type, url, proxy_url: `${url}#`, width: size?.width, height: size?.height, spoiler: u.spoiler };
  }));
  const now = new Date();
  flux().dispatch({
    type: "MESSAGE_CREATE", channelId: channel.id, optimistic: false, isPushNotification: false, sendMessageOptions: {},
    message: {
      id: String(BigInt(now - DISCORD_EPOCH) << 22n), channel_id: channel.id, type: 0, flags: 64, content: draftOf(channel), timestamp: now.toISOString(),
      author: { id: me.id, username: me.username, global_name: me.globalName, avatar: me.avatar, discriminator: me.discriminator, bot: me.bot },
      attachments, embeds: [], components: [], mentions: [], mention_roles: [], mention_everyone: false, pinned: false, tts: false, edited_timestamp: null, state: "SENT",
    },
  });
}

// ---- silent_typing, silent_message_toggle, game_activity_toggle ----

chatButtons.push({ plugin: "silent_typing", Button: function SilentTyping() { return h(StateButton, { plugin: "silent_typing", label: "Hide typing", d: ICONS.keyboard }); } });
chatButtons.push({ plugin: "silent_message_toggle", Button: function SilentMessage() { return h(StateButton, { plugin: "silent_message_toggle", label: "Silent messages", d: ICONS.bell }); } });
onStart(() => flux().subscribe("MESSAGE_CREATE", ({ message, optimistic }) => {
  const o = options("silent_message_toggle");
  // Ashcord switches it off itself after one message; this is for the button.
  if (o.active && o.auto_disable && !optimistic && message.flags & 4096 && message.author?.id === currentUser()?.id) {
    o.active = false;
    changed();
  }
}));

patch("game_activity_toggle", "accountContainerRef", /this\.renderNameZone\(\i\),/, "$&window.ashcord.panel(),");
hook("panel", () => safe(GameActivity, {}));
function GameActivity() {
  useSettings();
  if (!on("game_activity_toggle")) return null;
  const { active: hidden, hide_listening } = options("game_activity_toggle");
  return button("game", `${hidden ? "Show" : "Hide"} the game I'm playing (right-click: ${hide_listening ? "show" : "hide"} my music)`, hidden ? [ICONS.game, ICONS.slash] : ICONS.game,
    () => set("game_activity_toggle", { active: !hidden }), `ashcord-in-panel ${hidden ? "ashcord-active" : ""}`,
    { "aria-pressed": hidden, onContextMenu: e => { e.preventDefault(); set("game_activity_toggle", { hide_listening: !hide_listening }); } });
}

// ---- send_timestamps ----

const STAMPS = [["", "Default"], ["t", "Time"], ["T", "Time with seconds"], ["d", "Date"], ["D", "Long date"], ["f", "Date and time"], ["F", "Day, date and time"], ["R", "Relative (in 2 hours)"]];
function pickTimestamp() {
  const now = new Date(Date.now() - new Date().getTimezoneOffset() * 60e3);
  const time = el("input", { type: "datetime-local", id: "ashcord-time", value: now.toISOString().slice(0, 16), required: true });
  const kind = el("select", { id: "ashcord-kind" }, STAMPS.map(([value, name]) => el("option", { value }, name)));
  dialog("Insert timestamp", [
    el("p", { className: "ashcord-muted" }, "Everyone sees it in their own time zone."),
    el("label", { htmlFor: "ashcord-time" }, "Date and time"), time,
    el("label", { htmlFor: "ashcord-kind" }, "Shown as"), kind,
  ], [["Cancel"], ["Insert", () => insertText(`<t:${Math.floor(new Date(time.value) / 1000)}${kind.value && `:${kind.value}`}> `), "brand"]]);
}
chatButtons.push({ plugin: "send_timestamps", Button: function Timestamp() { return button("stamp", "Insert timestamp", ICONS.clock, pickTimestamp, "ashcord-in-chat"); } });

// ---- jump_to_top ----

patch("jump_to_top", "Missing channel in Channel.renderHeaderToolbar", /let (\i)=\[\];if\((\i)\.isSystemDM\(\)\)return \1;/, "let $1=[window.ashcord.toolbar($2)];if($2.isSystemDM())return $1;");
hook("toolbar", channel => on("jump_to_top")
  ? button("top", "Jump to the first message", ICONS.up, () => goTo(`/channels/${channel.guild_id ?? "@me"}/${channel.id}/${channel.id}`), "ashcord-in-toolbar") : null);

// ---- view_icons ----

function viewPicture(title, url) {
  const box = dialog(title, [el("img", { src: url, alt: title, style: { display: "block", maxWidth: "100%", maxHeight: "60vh", margin: "12px auto 0", borderRadius: "8px" } })],
    [["Copy link", () => { copy(url); return false; }], ["Open in browser", () => { window.open(url, "_blank"); return false; }], ["Close"]], true);
  return box;
}
/** The picture in the format and size of your choice. Moving pictures and Discord's own ones have just one. */
const wanted = url => {
  const { format, size } = options("view_icons");
  return url.includes("/embed/") ? url : url.replace(/size=\d+/, `size=${size}`).replace(".png?", `.${format}?`);
};
patch("view_icons", ".VIEW_AVATAR,", /(null!=(\i)\.user\.avatar\|\|\2\.user\.hasAvatarForGuild\((\i)\)\?)(\i)(:void 0)/, "$1window.ashcord.openAvatar($4,$2,$3)$5");
// Only in the full profile: in the small one a click opens the full one.
hook("openAvatar", (own, { user, onOpenProfile }, guildId) => (own || onOpenProfile || !on("view_icons") || !options("view_icons").click_avatar ? own
  : () => viewPicture(`Avatar of ${nameOf(user)}`, wanted(serverAvatar(user, guildId) ?? avatarOf(user)))), own => own);
const serverAvatar = (user, guildId) => {
  const { avatar } = (guildId && store("GuildMemberStore").getMember(guildId, user.id)) || {};
  return avatar && picture(`guilds/${guildId}/users/${user.id}`, "avatars", avatar);
};
menu("view_icons", ["user-context", "user-profile-overflow-menu"], ({ user, guildId }) => {
  if (!user) return null;
  const inGuild = serverAvatar(user, guildId), decoration = user.avatarDecorationData?.asset;
  const banner = store("UserProfileStore").getUserProfile(user.id)?.banner;
  return [
    item("avatar", "View Avatar", () => viewPicture(`Avatar of ${nameOf(user)}`, wanted(avatarOf(user)))),
    inGuild && item("server-avatar", "View Server Avatar", () => viewPicture(`Server avatar of ${nameOf(user)}`, wanted(inGuild))),
    decoration && item("decoration", "View Avatar Decoration", () => viewPicture(`Avatar decoration of ${nameOf(user)}`, `https://cdn.discordapp.com/avatar-decoration-presets/${decoration}.png?size=240`)),
    banner && item("banner", "View Banner", () => viewPicture(`Banner of ${nameOf(user)}`, wanted(picture("banners", user.id, banner)))),
    item("user-url", "Copy User URL", () => copy(`https://discord.com/users/${user.id}`)),
  ];
});
menu("view_icons", ["guild-context", "guild-header-popout"], ({ guild }) => guild && [
  guild.icon && item("icon", "View Icon", () => viewPicture(`Icon of ${guild.name}`, wanted(picture("icons", guild.id, guild.icon)))),
  guild.banner && item("banner", "View Banner", () => viewPicture(`Banner of ${guild.name}`, wanted(picture("banners", guild.id, guild.banner)))),
]);
menu("view_icons", ["gdm-context"], ({ channel }) => channel?.icon && item("icon", "View Icon", () => viewPicture(`Icon of ${channel.name}`, wanted(picture("channel-icons", channel.id, channel.icon)))));

// ---- server_info ----

function serverInfo(guild) {
  const count = store("GuildMemberCountStore");
  const members = store("GuildMemberStore"), users = store("UserStore"), channels = store("GuildChannelStore").getChannels(guild.id);
  const joined = members.getMember(guild.id, currentUser().id)?.joinedAt ?? guild.joinedAt;
  const here = ids => ids.filter(id => members.isMember(guild.id, id)).map(id => nameOf(users.getUser(id)));
  const relations = store("RelationshipStore");
  const friends = here(relations.getFriendIDs()), blocked = here(relations.getBlockedIDs?.() ?? []);
  const people = (title, names) => names.length > 0 && [el("h2", {}, `${title} (${names.length})`), el("p", {}, names.join(", "))];
  dialog(guild.name, [
    guild.description && el("p", {}, guild.description),
    facts([
      ["Owner", nameOf(users.getUser(guild.ownerId)) === "Unknown user" ? guild.ownerId : nameOf(users.getUser(guild.ownerId))],
      ["Created", date(createdAt(guild.id))], ["You joined", joined && date(joined)],
      ["Members", count.getMemberCount(guild.id)?.toLocaleString()], ["Online", count.getOnlineCount(guild.id)?.toLocaleString()],
      ["Channels", (channels.SELECTABLE?.length ?? 0) + (channels.VOCAL?.length ?? 0)],
      ["Roles", Object.keys(store("GuildRoleStore").getRolesSnapshot(guild.id) ?? {}).length - 1],
      ["Boosts", guild.premiumSubscriberCount != null && `${guild.premiumSubscriberCount} (level ${guild.premiumTier ?? 0})`],
      ["Invite link", guild.vanityURLCode && `discord.gg/${guild.vanityURLCode}`],
      ["Verification", ["None", "Low", "Medium", "High", "Highest"][guild.verificationLevel]],
      ["Language", guild.preferredLocale], ["Server ID", guild.id],
    ]),
    people("Friends here", friends), people("Blocked users here", blocked),
  ]);
}
menu("server_info", ["guild-context", "guild-header-popout"], ({ guild }) => guild && item("info", "Server Info", () => serverInfo(guild)));

// The member count is above the member list (Vencord: MemberCount).
patch("server_info", '"---list-spacer-top"', /children:\[(\i\.useMemo\(\(\)=>\(0,\i\.jsx\)\(\i,\{id:\i,role:\i,"aria-label":\i,"aria-multiselectable")/, "children:[window.ashcord.memberCount(arguments[0]),$1");
hook("memberCount", props => /\bmembers/.test(props.className ?? "") && on("server_info") && options("server_info").member_list ? safe(MemberCount, {}) : null);
// And in the tooltip of a server.
patch("server_info", '("GuildTooltip")', /(\.isViewingRoles\((\i)\.id\).{0,900}?variant:"body-xs\/normal",children:.{0,60}?\}\):\i\?\?\i)(?=\]\}\))/, "$1,window.ashcord.guildCount($2.id)");
hook("guildCount", of => on("server_info") && options("server_info").tooltip ? safe(MemberCount, { of }) : null);
function MemberCount({ of }) {
  const [all, online, voice] = useStores(["SelectedGuildStore", "GuildMemberCountStore", "VoiceStateStore"], () => {
    const id = of ?? store("SelectedGuildStore").getGuildId(), count = store("GuildMemberCountStore");
    return id ? [count.getMemberCount(id), count.getOnlineCount(id), options("server_info").voice_activity ? Object.keys(store("VoiceStateStore").getVoiceStates(id)).length : 0] : [];
  });
  if (all == null) return null;
  const dot = color => h("span", { style: { display: "inline-block", width: 8, height: 8, margin: "0 6px 1px 0", borderRadius: "50%", background: color } });
  return h("div", { className: "ashcord-muted", style: { display: "flex", justifyContent: "center", gap: 16, padding: of ? "6px 0 0" : "16px 8px 0" } },
    online != null && h("span", { title: "Online" }, dot("#23a55a"), online.toLocaleString()),
    h("span", { title: "Members" }, dot("#80848e"), all.toLocaleString()),
    voice > 0 && h("span", { title: "In voice", style: { display: "inline-flex", alignItems: "center", gap: 4 } }, icon(ICONS.speaker, 14), voice.toLocaleString()));
}

// ---- permissions_viewer ----

const PERMISSIONS = [
  [3, "Administrator"], [10, "View Channel"], [4, "Manage Channels"], [28, "Manage Roles"], [43, "Create Expressions"], [30, "Manage Expressions"],
  [7, "View Audit Log"], [19, "View Server Insights"], [29, "Manage Webhooks"], [5, "Manage Server"], [0, "Create Invite"], [26, "Change Nickname"],
  [27, "Manage Nicknames"], [1, "Kick Members"], [2, "Ban Members"], [40, "Timeout Members"], [11, "Send Messages"], [38, "Send Messages in Threads"],
  [35, "Create Public Threads"], [36, "Create Private Threads"], [14, "Embed Links"], [15, "Attach Files"], [6, "Add Reactions"], [18, "Use External Emoji"],
  [37, "Use External Stickers"], [17, "Mention Everyone"], [13, "Manage Messages"], [34, "Manage Threads"], [16, "Read Message History"],
  [12, "Send Text-to-Speech Messages"], [46, "Send Voice Messages"], [49, "Create Polls"], [31, "Use Application Commands"], [39, "Use Activities"],
  [50, "Use External Apps"], [20, "Connect"], [21, "Speak"], [9, "Video"], [42, "Use Soundboard"], [45, "Use External Sounds"], [25, "Use Voice Activity"],
  [8, "Priority Speaker"], [22, "Mute Members"], [23, "Deafen Members"], [24, "Move Members"], [32, "Request to Speak"], [44, "Create Events"], [33, "Manage Events"],
];
const allows = (bits, bit) => (BigInt(bits ?? 0) >> BigInt(bit) & 1n) === 1n;
const rolesOf = guildId => Object.values(store("GuildRoleStore").getRolesSnapshot(guildId) ?? {})
  .sort((a, b) => (b.position - a.position) * (options("permissions_viewer").sort === "lowest" ? -1 : 1));

/** On the left whose permissions there are (`rows`: [name, color, lines]), on the right those of the chosen one. */
function permissionsDialog(title, rows) {
  const right = el("div", { style: { flex: "2 1 0", minWidth: "0" } });
  const left = el("div", { style: { flex: "1 1 0", minWidth: "0" } });
  const show = i => {
    [...left.children].forEach((b, n) => { b.style.background = n === i ? "#8883" : "none"; b.ariaPressed = n === i; });
    right.replaceChildren(...rows[i][2].map(([state, name, why]) => el("div", { style: { display: "flex", gap: "8px", padding: "4px 0" } },
      el("span", { style: { color: { "✓": "#23a55a", "✗": "#f23f42" }[state] ?? "inherit", width: "16px" }, "aria-label": { "✓": "Allowed", "✗": "Denied" }[state] ?? "Not set" }, state),
      el("span", {}, name), why && el("span", { className: "ashcord-muted" }, why))));
  };
  left.append(...rows.map(([name, color], i) => el("button", {
    type: "button", onclick: () => show(i),
    style: { display: "block", width: "100%", padding: "8px", borderRadius: "6px", color: color ?? "inherit", font: "inherit", textAlign: "start", cursor: "pointer", overflowWrap: "anywhere" },
  }, name)));
  const box = dialog(title, [rows.length ? el("div", { style: { display: "flex", gap: "16px", marginTop: "12px" } }, left, right) : el("p", {}, "This channel has no permissions of its own.")], undefined, true);
  if (rows.length) show(0);
  return box;
}
const roleLines = role => PERMISSIONS.map(([bit, name]) => [allows(role.permissions, bit) ? "✓" : "✗", name]);
function guildPermissions(guild) {
  permissionsDialog(`Permissions in ${guild.name}`, rolesOf(guild.id).map(r => [r.name, r.colorString, roleLines(r)]));
}
function userPermissions(user, guildId) {
  const guild = guildOf(guildId);
  const has = new Set([...store("GuildMemberStore").getMember(guildId, user.id).roles, guildId]);
  const roles = rolesOf(guildId).filter(r => has.has(r.id));
  const owner = guild.ownerId === user.id;
  const total = PERMISSIONS.map(([bit, name]) => {
    const from = roles.filter(r => allows(r.permissions, bit) || allows(r.permissions, 3));
    return [owner || from.length ? "✓" : "✗", name, owner ? "as the owner" : from.length ? `from ${from.map(r => r.name).join(", ")}` : null];
  });
  permissionsDialog(`Permissions of ${nameOf(user)}`, [["All roles together", null, total], ...roles.map(r => [r.name, r.colorString, roleLines(r)])]);
}
function channelPermissions(channel) {
  const order = new Map(rolesOf(channel.guild_id).map((r, i) => [r.id, [i, r]]));
  const own = Object.values(channel.permissionOverwrites ?? {}).sort((a, b) => (order.get(a.id)?.[0] ?? 1e3) - (order.get(b.id)?.[0] ?? 1e3));
  permissionsDialog(`Permissions in #${channel.name}`, own.map(o => {
    const role = order.get(o.id)?.[1];
    return [role?.name ?? nameOf(store("UserStore").getUser(o.id)), role?.colorString,
      PERMISSIONS.map(([bit, name]) => [allows(o.allow, bit) ? "✓" : allows(o.deny, bit) ? "✗" : "–", name])];
  }));
}
menu("permissions_viewer", ["user-context", "user-profile-overflow-menu"], ({ user, guildId }) =>
  user && guildId && store("GuildMemberStore").getMember(guildId, user.id) && item("permissions", "Permissions", () => userPermissions(user, guildId)));
menu("permissions_viewer", ["guild-context", "guild-header-popout"], ({ guild }) => guild && item("permissions", "Permissions", () => guildPermissions(guild)));
menu("permissions_viewer", ["channel-context"], ({ channel }) => channel?.guild_id && item("permissions", "Permissions", () => channelPermissions(channel)));

// ---- media_links ----

const SEARCHES = {
  "Google Lens": "https://lens.google.com/uploadbyurl?url=", Yandex: "https://yandex.com/images/search?rpt=imageview&url=", Bing: "https://www.bing.com/images/search?view=detailv2&iss=sbi&q=imgurl:",
  SauceNAO: "https://saucenao.com/search.php?url=", IQDB: "https://iqdb.org/?url=", TinEye: "https://www.tineye.com/search?url=",
};
menu("media_links", ["message", "image-context"], t => {
  const url = t.mediaItem?.url ?? t.itemSrc ?? t.src;
  const kind = t.favoriteableType;
  return [
    kind === "emoji" && t.favoriteableName && item("emoji", "Copy Emoji Markdown", () => {
      const name = t.favoriteableName.replaceAll(":", "").replace(/~\d+$/, "");
      const animated = store("EmojiStore").getCustomEmojiById(t.favoriteableId)?.animated ?? /\.gif|animated=true/.test(t.itemSrc ?? "");
      copy(t.favoriteableId ? `<${animated ? "a" : ""}:${name}:${t.favoriteableId}>` : `:${name}:`);
    }),
    kind === "sticker" && t.favoriteableId && item("sticker", "Copy Sticker Link", () => copy(`https://media.discordapp.net/stickers/${t.favoriteableId}.png?size=4096`)),
    url && !kind && item("search", "Search Image", undefined, {
      children: [...Object.entries(SEARCHES).map(([name, at]) => item(`search-${name}`, name, () => window.open(at + encodeURIComponent(url), "_blank")))],
    }),
  ];
});
// Voice messages get a download button (Vencord: VoiceDownload), pictures their file name (ImageFilename).
patch("media_links", ".t.LgCPMt", /(onVolumeShow:\i,onVolumeHide:\i\}\))(,\i\]\}\)\}\)\}\))/, "$1,window.ashcord.voiceDownload(arguments[0].src)$2");
hook("voiceDownload", src => on("media_links") && src
  ? h("a", { key: "ashcord-voice", className: "ashcord-button", href: src, download: "voice-message.ogg", target: "_blank", rel: "noreferrer", "aria-label": "Download voice message", title: "Download voice message", onClick: e => e.stopPropagation() }, icon(ICONS.download, 18)) : null);
patch("media_links", '"data-role":"img","data-safe-src":', /href:(\i),ref:\i,(?="data-role":"img")/, "$&title:window.ashcord.fileName($1),");
hook("fileName", url => on("media_links") ? decodeURIComponent(new URL(url).pathname.split("/").pop()) || undefined : undefined, () => undefined);

// ---- platform_indicators, user_voice_show ----

const STATUS = { online: "#23a55a", idle: "#f0b232", dnd: "#f23f42", streaming: "#593695" };
const DEVICES = { desktop: "Desktop", mobile: "Mobile", web: "Web", embedded: "Console" };
function Platforms({ id }) {
  const status = useStores(["PresenceStore"], () => store("PresenceStore").getClientStatus(id) ?? null);
  if (!status) return null;
  return h(React.Fragment, null, Object.entries(DEVICES).filter(([d]) => status[d] && status[d] !== "offline").map(([d, name]) =>
    h("span", { key: d, role: "img", "aria-label": `${name}: ${status[d]}`, title: `${name}: ${status[d]}`, style: { color: STATUS[status[d]] ?? "inherit" } }, icon(ICONS[d === "embedded" ? "console" : d], 16))));
}
function InVoice({ id }) {
  const [channelId, name, guild] = useStores(["VoiceStateStore"], () => {
    const { channelId } = store("VoiceStateStore").getVoiceStateForUser(id) ?? {};
    const channel = channelId && store("ChannelStore").getChannel(channelId);
    if (!channel || (channel.guild_id && !store("PermissionStore").can(1n << 10n, channel))) return [];
    return [channelId, channel.name || "a call", channel.guild_id ?? null];
  });
  if (!channelId) return null;
  const text = `In voice: ${name}${guild ? ` (${guildOf(guild)?.name})` : ""}`;
  return h("button", { type: "button", "aria-label": text, title: text, onClick: e => { e.stopPropagation(); e.preventDefault(); goTo(`/channels/${guild ?? "@me"}/${channelId}`); } }, icon(ICONS.speaker, 16));
}

// ---- show_timeout_duration, message_latency ----

function Timeout({ message }) {
  const until = useStores(["GuildMemberStore"], () => {
    const guild = store("ChannelStore").getChannel(message.channel_id)?.guild_id;
    return (guild && store("GuildMemberStore").getMember(guild, message.author.id)?.communicationDisabledUntil) ?? null;
  });
  const left = until ? new Date(until) - Date.now() : 0;
  if (left <= 0) return null;
  return h("span", { className: "ashcord-marks ashcord-muted", title: `Timed out until ${dateTime(until)} (${roughly(left)} left)` }, icon(ICONS.clock, 14), options("show_timeout_duration").style === "inline" && `${roughly(left)} left`);
}
const OLD_ANDROID = 1471228928;
function Latency({ message: m }) {
  const o = options("message_latency");
  if (m.author.bot || (o.ignore_self && m.author.id === currentUser()?.id) || !/^\d{17,20}$/.test(m.nonce ?? "")) return null;
  let late = createdAt(m.id) - createdAt(m.nonce);
  // Discord's old Android app counts from another day, 17 days off.
  const oldApp = o.detect_old_android && -late > OLD_ANDROID - 86400e3;
  if (oldApp) late += OLD_ANDROID;
  // Over a day apart it isn't a time at all: some clients send other numbers here.
  if (Math.abs(late) < o.seconds * 1000 || Math.abs(late) > 86400e3) return null;
  const time = o.show_millis ? `${(Math.abs(late) / 1000).toFixed(3)} seconds` : roughly(Math.abs(late));
  const text = (late > 0 ? `This message was sent with a delay of ${time}` : `This person's clock is ${time} ahead`) + (oldApp ? ", from an old version of Discord for Android" : "");
  return h("span", { className: "ashcord-marks", role: "img", "aria-label": text, title: text, style: { color: late > 10e3 ? STATUS.dnd : STATUS.idle } }, icon(ICONS.clock, 14));
}

// ---- friends_since, mutual_group_dms, review_db ----

function FriendsSince({ id }) {
  const since = useStores(["RelationshipStore"], () => store("RelationshipStore").isFriend(id) ? store("RelationshipStore").getSince(id) : null);
  return since && section("Friends Since", date(since));
}
function MutualGroups({ id }) {
  const groups = store("ChannelStore").getSortedPrivateChannels().filter(c => c.type === 3 && c.recipients.includes(id));
  if (!groups.length || id === currentUser()?.id) return null;
  const title = c => c.name || c.recipients.map(r => nameOf(store("UserStore").getUser(r))).join(", ");
  return section(`Mutual Groups — ${groups.length}`, groups.map(c => h("button", { key: c.id, type: "button", onClick: () => goTo(`/channels/@me/${c.id}`) }, title(c))));
}
const reviews = new Map();
function Reviews({ id }) {
  const [found, setFound] = React.useState(reviews.get(id));
  React.useEffect(() => {
    if (reviews.has(id)) return;
    let gone = false;
    send("GET", `reviews/${id}`).then(r => r.json()).then(r => {
      reviews.set(id, r);
      if (!gone) setFound(r);
    }).catch(() => { if (!gone) setFound({ failed: true }); });
    return () => { gone = true; };
  }, [id]);
  if (!found) return null;
  // Type 3 are ReviewDB's own notices.
  const { hide_blocked, hide_timestamps, show_warning } = options("review_db");
  const list = (found.reviews ?? []).filter(r => r.type !== 3 && !(hide_blocked && store("RelationshipStore").isBlocked(String(r.sender?.discordID))));
  const title = found.failed ? "Reviews couldn't be loaded" : list.length ? `Show ${found.reviewCount ?? list.length} reviews` : "No reviews yet";
  return section("User Reviews", h("button", {
    type: "button", disabled: !list.length,
    onClick: () => dialog("User reviews", [show_warning && el("p", { className: "ashcord-muted" }, "Reviews are written by other people. Be kind, and don't take them too seriously."),
      ...list.map(r => el("p", {}, el("b", {}, `${r.sender?.username ?? "Someone"}: `), r.comment, !hide_timestamps && r.timestamp > 0 && el("span", { className: "ashcord-muted" }, ` ${date(r.timestamp * 1000)}`)))]),
  }, title));
}

// ---- call_timer ----

let call = { id: null, since: 0 };
function noteCall() {
  const id = store("SelectedChannelStore").getVoiceChannelId() ?? null;
  if (id !== call.id) call = { id, since: Date.now() };
}
onStart(() => { noteCall(); store("SelectedChannelStore").addChangeListener(noteCall); });
patch("call_timer", "VOICE_PANEL_INTRODUCTION)", /(lineClamp:1,children:)(\i)(\}\)\}\)\}\)\}\)\}\)\}function \i\(\)\{\i\.\i\(\i\.\i\.VOICE_PANEL_INTRODUCTION\))/, "$1[$2,window.ashcord.callTimer()]$3");
hook("callTimer", () => on("call_timer") ? safe(CallTimer, {}) : null);
function CallTimer() {
  const [, tick] = React.useReducer(n => n + 1, 0);
  React.useEffect(() => { const t = setInterval(tick, 1000); return () => clearInterval(t); }, []);
  return call.id && h("span", { style: { marginInlineStart: 6, fontVariantNumeric: "tabular-nums" } }, length((Date.now() - call.since) / 1000, options("call_timer").format === "human"));
}

// ---- show_me_your_name ----

patch("show_me_your_name", '="SYSTEM_TAG"', /(onContextMenu:\i,children:)(\i\?\(0,\i\.jsx\)\(\i\.\i,\{userName:\i,.{0,200}?\}\):\i)(?=,"data-text":)/, "$1window.ashcord.userName($2,arguments[0])");
hook("userName", (shown, { author, message, channel, isRepliedMessage }) => {
  const { mode, friend_nicknames, display_names, in_replies } = options("show_me_your_name");
  if (!on("show_me_your_name") || (isRepliedMessage && !in_replies)) return shown;
  const username = (display_names && message.author.globalName) || message.author.username;
  const friend = friend_nicknames !== "dms" && channel?.guild_id && store("RelationshipStore").getNickname(message.author.id);
  // In servers: before the name people have there, or only if they have none.
  const swap = friend && (friend_nicknames === "always" || !memberOf(channel.guild_id, message.author.id)?.nick);
  const nick = swap ? friend : author.nick;
  if (swap) shown = nick;
  if (!username || nick.toLowerCase() === username.toLowerCase()) return shown;
  if (mode === "user") return username;
  const second = text => h("span", { key: "ashcord-name", style: { marginInlineStart: 4, color: "var(--text-muted, #949ba4)", fontWeight: 400 } }, text);
  return mode === "nick-user" ? [shown, second(username)] : [username, second(nick)];
}, shown => shown);

// ---- edit_users ----

menu("edit_users", ["user-context", "user-profile-overflow-menu"], ({ user }) => user && item("edit-user", "Edit User", () => {
  const name = el("input", { type: "text", id: "ashcord-name", value: options("edit_users").names[user.id] ?? "", placeholder: user.username, maxLength: 64, autocomplete: "off" });
  dialog(`Edit ${user.username}`, [
    el("label", { htmlFor: "ashcord-name" }, "Name"), name,
    el("p", { className: "ashcord-muted" }, "Only you see it. Leave it empty for their own name. Discord reloads to show the change."),
  ], [["Cancel"], ["Save and reload", () => {
    const { [user.id]: _, ...names } = options("edit_users").names;
    set("edit_users", { names: name.value.trim() ? { ...names, [user.id]: name.value.trim() } : names });
    saving.then(() => location.reload());
  }, "brand"]]);
}));

// ---- message_logger ----

// Ashcord keeps deleted messages by turning the deletion into an edit that sets this flag.
const DELETED = 1 << 30;
const deleted = el("style", {}), rowOf = (channel, id) => `#chat-messages-${channel}-${id}`;
document.head.append(deleted, el("style", {}, ".ashcord-edit { color: var(--text-muted, #949ba4); }"));
const edits = new Map(), deletedRows = new Set();
/** Deleted text is red in both styles; "overlay" has a red background too, and so do messages without text. */
const drawDeleted = () => {
  const { enabled, delete_style } = options("message_logger");
  deleted.textContent = enabled ? [...deletedRows].map(row => `${row} [id^="message-content-"], ${row} [id^="message-content-"] * { color: #f0474a !important; }
${row} img, ${row} video { opacity: .5; }
${row}${delete_style === "overlay" ? "" : ':not(:has([id^="message-content-"] > *))'} { background: #f23f4226; }`).join("\n") : "";
};
onStart(() => {
  subscribe(drawDeleted);
  flux().subscribe("MESSAGE_UPDATE", ({ message: m }) => {
    if (!(m.flags & DELETED)) return;
    deletedRows.add(rowOf(m.channel_id, m.id));
    drawDeleted();
  });
});
/** Take a deleted message off the screen for good. */
const forget = m => {
  edits.delete(m.id);
  deletedRows.delete(rowOf(m.channel_id, m.id));
  flux().dispatch({ type: "MESSAGE_DELETE", channelId: m.channel_id, id: m.id, mlDeleted: true });
};
const clearDeleted = channel => {
  const gone = channel ? store("MessageStore").getMessages(channel.id).toArray().filter(m => m.flags & DELETED) : [];
  return gone.length > 0 && item("clear-deleted", `Clear Deleted Messages (${gone.length})`, () => {
    gone.forEach(forget);
    drawDeleted();
  }, { color: "danger" });
};
menu("message_logger", ["channel-context", "thread-context", "gdm-context"], ({ channel }) => clearDeleted(channel));
// Someone's menu in a server is about them, not about the channel you're in.
menu("message_logger", ["user-context"], ({ channel }) => !channel?.guild_id && clearDeleted(channel));
onStart(() => flux().addInterceptor(({ type, message: m }) => {
  if (type !== "MESSAGE_UPDATE" || typeof m?.content !== "string" || !on("message_logger")) return false;
  const old = store("MessageStore").getMessage(m.channel_id, m.id);
  const o = options("message_logger");
  if (!old || !o.show_edits || old.content === m.content || m.flags & 64 || (o.ignore_self && old.author.id === currentUser()?.id) || (o.ignore_bots && old.author.bot)) return false;
  edits.set(m.id, [...(edits.get(m.id) ?? []), { content: old.content, at: old.editedTimestamp ?? old.timestamp }]);
  return false;
}));
patch("message_logger", ".SEND_FAILED,", /(\]:\i\.isUnsupported\}\),children:\[)/, "$1window.ashcord.edits(arguments[0].message),");
hook("edits", message => {
  const list = on("message_logger") && edits.get(message.id);
  return list ? h(React.Fragment, { key: "ashcord-edits" }, list.map((e, i) =>
    h("div", { key: i, className: "ashcord-edit", title: dateTime(e.at) }, e.content, h("span", { className: "ashcord-muted" }, " (edited)")))) : null;
});
menu("message_logger", ["message", "message-actions"], ({ message: m }) => [
  edits.has(m.id) && item("history", "Message Edit History", () => dialog("Edit history",
    [...edits.get(m.id), { content: m.content, at: m.editedTimestamp ?? Date.now() }].flatMap(e => [el("h2", {}, dateTime(e.at)), el("pre", {}, e.content)]))),
  (m.flags & DELETED || edits.has(m.id)) && item("forget", "Remove Message History", () => {
    if (m.flags & DELETED) return forget(m);
    edits.delete(m.id);
    // Drawn again without its old versions.
    flux().dispatch({ type: "MESSAGE_UPDATE", message: { id: m.id, channel_id: m.channel_id, flags: m.flags } });
  }, { color: "danger" }),
  clearDeleted(store("ChannelStore").getChannel(m.channel_id)),
]);

// ---- blur_nsfw ----

document.head.append(el("style", {}, `
  body.ashcord-nsfw [id^="chat-messages-"] .imageWrapper :is(img, video) { filter: blur(var(--ashcord-blur, 10px)); transition: filter .2s; }
  body.ashcord-nsfw [id^="chat-messages-"] .imageWrapper:hover :is(img, video), body.ashcord-nsfw [id^="chat-messages-"] .imageWrapper:focus-within :is(img, video) { filter: none; }`));
onStart(() => {
  const check = () => {
    const channels = store("ChannelStore"), channel = channels.getChannel(store("SelectedChannelStore").getChannelId());
    const { enabled, amount, ignored_channels } = options("blur_nsfw");
    document.body?.classList.toggle("ashcord-nsfw", enabled && !!(channel?.nsfw || channels.getChannel(channel?.parent_id)?.nsfw) && !listed(ignored_channels, channel.id, channel.parent_id));
    document.body?.style.setProperty("--ashcord-blur", `${amount}px`);
  };
  store("SelectedChannelStore").addChangeListener(check);
  subscribe(check);
  check();
});

// ---- voice_messages ----

// Discord's desktop app has a recorder that it only shows to some people.
patch("voice_messages", "desktop-voice-message-recording", /A:(\i),R:"VoiceMessageRecording"/, 'A:window.ashcord.recorder($1),R:"VoiceMessageRecording"');
hook("recorder", experiment => {
  for (const name of ["getConfig", "useConfig"]) {
    const own = experiment[name];
    if (own) experiment[name] = (...args) => { const config = own.apply(experiment, args); return on("voice_messages") ? { ...config, enabled: true } : config; };
  }
  return experiment;
}, experiment => experiment, true);

// ---- reveal_all_spoilers ----

// Ctrl+click a spoiler to open all in that message, Ctrl+Shift+click for all in the chat.
let revealing = false;
document.addEventListener("click", e => {
  if (revealing || !e.ctrlKey || !on("reveal_all_spoilers")) return;
  const spoiler = e.target.closest?.('[role="button"][aria-expanded="false"][aria-label]');
  const row = spoiler?.closest('[id^="chat-messages-"]');
  if (!row) return;
  e.preventDefault();
  e.stopPropagation();
  revealing = true;
  const label = spoiler.getAttribute("aria-label");
  for (const s of (e.shiftKey ? row.parentElement : row).querySelectorAll('[role="button"][aria-expanded="false"]')) if (s.getAttribute("aria-label") === label) s.click();
  revealing = false;
}, true);

// ---- no_reply_mention ----

patch("no_reply_mention", ".shiftKey&&!", /channel:(\i),message:(\i),shouldMention:(!\i\.shiftKey&&!(\i))(?=,showMentionToggle:)/g, "channel:$1,message:$2,shouldMention:window.ashcord.replyPings($3,$4,$2,$1)");
hook("replyPings", (ping, mine, message, channel) => (mine ? ping : pingsBy(message, channel, !ping)), ping => ping);
/** Whether a reply to `message` pings, with or without Shift. */
function pingsBy(message, channel, shift) {
  if (!on("no_reply_mention")) return !shift;
  const { users, roles, ping_listed, inverse_shift } = options("no_reply_mention");
  const known = listed(users, message.author.id) || memberOf(channel.guild_id, message.author.id)?.roles.some(r => roles.includes(r));
  const pings = !!known === ping_listed;
  return shift ? inverse_shift && !pings : pings;
}

// ---- custom_commands, spotify_share_commands, silent_typing: the "/" list ----

patch("custom_commands", 'location:"getBuiltInCommands"', /let (\i)=(\i\?\i:\i),(?=\i=\i\.getConfig\(\{location:"getBuiltInCommands"\}\))/, "let $1=window.ashcord.commands($2),");
let made, madeAt;
hook("commands", list => {
  if (madeAt !== version) {
    madeAt = version;
    made = commands(list.find(c => c.untranslatedName === "shrug"));
  }
  return [...list, ...made];
}, list => list);
/** Ours, in the shape of Discord's /shrug: it has an optional message and sends the text it gives back. */
function commands(like) {
  const make = (name, about, execute, message) => ({
    ...like, id: `-ashcord-${name}`, untranslatedName: name, displayName: name, untranslatedDescription: about, displayDescription: about,
    options: message ? like.options : [], execute,
  });
  const text = (name, about, required = true) => ({ ...like.options[0], name, displayName: name, untranslatedName: name, description: about, displayDescription: about, untranslatedDescription: about, required });
  const value = (given, name) => given.find(o => o.name === name)?.value;
  // {{who}} and {{who=everyone}} in a tag are things to fill in, the second with a value of its own.
  const BLANK = /\{\{\s*([^{}=]+?)\s*(?:=([^{}]*))?\}\}/g;
  const tag = (name, content) => {
    const blanks = [...new Map([...content.matchAll(BLANK)].map(([, key, own]) => [key.toLowerCase().replace(/[^\p{L}\p{N}_-]/gu, "-"), own])).entries()];
    return {
      ...make(name, content.slice(0, 100), given => ({ content: content.replaceAll("\\n", "\n").replace(BLANK, (_, key, own) => value(given, key.toLowerCase().replace(/[^\p{L}\p{N}_-]/gu, "-")) ?? own ?? "") })),
      options: blanks.sort((a, b) => (a[1] == null ? 0 : 1) - (b[1] == null ? 0 : 1)).map(([key, own]) => text(key, own == null ? key : `${key} (${own} if left out)`, own == null)),
    };
  };
  const save = tags => set("custom_commands", { tags });
  const tagTools = [
    { ...make("tag-create", "Make a command that sends a text", given => {
      const name = value(given, "name").trim().toLowerCase().replace(/[^\p{L}\p{N}_-]/gu, "-");
      save({ ...options("custom_commands").tags, [name]: value(given, "text") });
    }), inputType: 0, options: [text("name", "The command, without /"), text("text", "What it sends. {{name}} is something to fill in, \\n a new line")] },
    { ...make("tag-delete", "Remove a command of yours", given => {
      const { [value(given, "name").trim()]: _, ...tags } = options("custom_commands").tags;
      save(tags);
    }), inputType: 0, options: [text("name", "The command, without /")] },
  ];
  // Ashcord swaps these for the link as the message goes out.
  const spotify = kind => make(kind, `Send the ${kind} you're listening to on Spotify`,
    o => ({ content: `/${kind} ${o.find(o => o.name === "message")?.value ?? ""}`.trim() }), true);
  return [
    ...(on("custom_commands") ? [...Object.entries(options("custom_commands").tags).map(([name, content]) => tag(name, content)), ...tagTools] : []),
    ...(on("spotify_share_commands") ? ["track", "album", "artist"].map(spotify) : []),
    // 0: a command that sends nothing.
    ...(on("silent_typing") ? [{ ...make("silenttype", "Hide or show that you're typing", () => set("silent_typing", { active: !options("silent_typing").active })), inputType: 0 }] : []),
  ];
}
