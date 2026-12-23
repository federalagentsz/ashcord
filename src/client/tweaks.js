// Plugins that change how Discord's own parts look or behave, rather than adding parts of their own.
// Each patch asks its hook every time, so a plugin switches on and off without a reload.

const memberOf = (guildId, id) => (guildId ? store("GuildMemberStore").getMember(guildId, id) : null);
const guildOfChannel = id => store("ChannelStore").getChannel(id)?.guild_id;
const here = () => store("ChannelStore").getChannel(store("SelectedChannelStore").getChannelId());
const face = (user, size = 16) => h("img", { key: user.id, src: avatarOf(user, size * 2), alt: "", width: size, height: size, className: "ashcord-face" });

document.head.append(el("style", {}, `
  .ashcord-face { border-radius: 50%; vertical-align: middle; flex: none; }
  .ashcord-typing { display: inline-flex; align-items: center; gap: 3px; margin-inline-start: 4px; flex: none; color: var(--text-muted, #949ba4); }
  .ashcord-typing i { width: 4px; height: 4px; border-radius: 50%; background: currentColor; animation: ashcord-typing 1.2s infinite; }
  .ashcord-typing i:nth-of-type(2) { animation-delay: .2s; }
  .ashcord-typing i:nth-of-type(3) { animation-delay: .4s; }
  @keyframes ashcord-typing { 0%, 60%, 100% { opacity: .3; } 30% { opacity: 1; } }
  @media (prefers-reduced-motion: reduce) { .ashcord-typing i { animation: none; } }
  .ashcord-count { position: absolute; inset-inline-end: 12px; bottom: 2px; font-size: 10px; line-height: 1; font-variant-numeric: tabular-nums; pointer-events: none; }
  .ashcord-server-count { width: 100%; color: var(--text-muted, #949ba4); font-size: 11px; font-weight: 600; text-align: center; }
  .ashcord-plain-folder { transform: none !important; }
  .ashcord-plain-folder > :first-child { display: block !important; }
  .ashcord-plain-folder > :last-child:not(:first-child) { display: none; }
  .ashcord-lens { position: fixed; z-index: 10000; border: 2px solid #fff; border-radius: 50%; box-shadow: 0 2px 12px #000a; background-color: #000; background-repeat: no-repeat; pointer-events: none; }`));

// ---- typing_indicator, typing_tweaks ----

const typingIn = (channelId, { ignored_users, blocked_users } = {}) => {
  const relations = store("RelationshipStore"), me = currentUser()?.id;
  return Object.keys(store("TypingStore").getTypingUsers(channelId))
    .filter(id => id !== me && (blocked_users || !relations.isBlocked(id)) && (ignored_users || !relations.isIgnored(id)));
};
const nameIn = (guildId, user) => (guildId ? memberOf(guildId, user.id)?.nick : store("RelationshipStore").getNickname(user.id)) || nameOf(user);

patch("typing_indicator", "UNREAD_IMPORTANT:", /(\{textVariant:\i,channel:(\i),name:.{0,60}?\}\)\}\),)(?=\i\.Children\.count\()/, "$1window.ashcord.typing($2),");
patch("typing_indicator", "M0 15H2c0 1.6569", /(\{thread:(\i),countInVoice:.{0,120}?\}\),)(?=\(0,\i\.jsx\)\(\i,\{thread:\2,tabIndex:)/, "$1window.ashcord.typing($2),");
hook("typing", channel => channel && safe(TypingHere, { channel }));
function TypingHere({ channel }) {
  useSettings();
  const [ids, muted, current] = useStores(["TypingStore", "SelectedChannelStore", "UserGuildSettingsStore"], () => [
    typingIn(channel.id, options("typing_indicator")), store("UserGuildSettingsStore").isChannelMuted(channel.guild_id, channel.id), store("SelectedChannelStore").getChannelId() === channel.id,
  ]);
  const o = options("typing_indicator");
  if (!o.enabled || !ids.length || (muted && !o.muted_channels) || (current && !o.current_channel)) return null;
  const users = ids.map(id => store("UserStore").getUser(id)).filter(Boolean);
  const text = `${users.map(u => nameIn(channel.guild_id, u)).join(", ") || "Someone"} ${users.length > 1 ? "are" : "is"} typing`;
  return h("span", { className: "ashcord-typing", role: "img", "aria-label": text, title: text }, o.avatars && users.slice(0, 3).map(u => face(u)), (o.dots || !o.avatars) && [0, 1, 2].map(i => h("i", { key: i })));
}

patch("typing_tweaks", ".t.Q8lUnE", /("aria-hidden":!0,children:)(\i)(?=\}\)\]\}\);\i=)/, "$1window.ashcord.typingNames($2,arguments[0].channel)");
hook("typingNames", (shown, channel) => {
  if (!on("typing_tweaks") || !channel) return shown;
  const users = typingIn(channel.id).map(id => store("UserStore").getUser(id)).filter(Boolean);
  const { avatars, role_colors, alternative_formatting } = options("typing_tweaks");
  const who = u => h("strong", { key: u.id, style: { color: role_colors ? memberOf(channel.guild_id, u.id)?.colorString : undefined } }, avatars && [face(u), " "], nameIn(channel.guild_id, u));
  if (users.length > 3 && alternative_formatting) return [who(users[0]), ", ", who(users[1]), `, and ${users.length - 2} others are typing…`];
  // Discord's own sentence, in your language, with our names in place of the bold ones.
  if (!Array.isArray(shown) || shown.filter(c => typeof c !== "string").length !== users.length) return shown;
  let i = 0;
  return shown.map(c => (typeof c === "string" ? c : who(users[i++])));
}, shown => shown);

patch("no_typing_animation", "dotCycle:2.8", /(\{focused:\i\}=)(\(0,\i\.\i\)\(\))/g, "$1window.ashcord.dots($2)");
hook("dots", state => (on("no_typing_animation") ? { ...state, focused: false } : state), state => state);

// ---- character_counter, ctrl_enter_send, gif_paste, no_masked_url_paste, better_upload_button ----

patch("character_counter", ".CREATE_FORUM_POST||", /(\(0,\i\.jsx\)\(\i,\{textValue:(\i),editorHeight:\i,channelId:\i\.id\}\),)/, "$1window.ashcord.characters($2),");
hook("characters", text => {
  if (!on("character_counter") || !text) return null;
  const most = currentUser()?.premiumType === 2 ? 4000 : 2000;
  const color = text.length > most * .9 ? STATUS.dnd : text.length > most * .75 ? STATUS.idle : "var(--text-muted, #949ba4)";
  return h("span", { key: "ashcord-count", className: "ashcord-count", style: { color } }, `${text.length}/${most}`);
});
patch("ctrl_enter_send", "hideAutocomplete:", /(\}\(\{editor:\i,channel:\i,disableEnterToSubmit:)(\i)/, "$1window.ashcord.enterBreaks($2)");
hook("enterBreaks", own => own || on("ctrl_enter_send"), own => own);
patch("gif_paste", ".insertGIF(", /(?<=if\()(?=\i\?\.shiftKey===!0\|\|)/, "window.ashcord.pasteGif()||");
hook("pasteGif", () => on("gif_paste"), () => false);
patch("no_masked_url_paste", "setFragmentData:", /if\((?=null!=\i\.selection&&\i\.\i\.isExpanded\(\i\.selection\)\)\{let \i=\i\.\i\.string\()/, "if(!window.ashcord.plainPaste()&&");
hook("plainPaste", () => on("no_masked_url_paste"), () => false);
patch("better_upload_button", '"aria-keyshortcuts":P,noHover:M', /onClick:\i\?void 0:\i,onDoubleClick:\i\?void 0:\i/, "$&,...window.ashcord.uploadButton(arguments[0])");
hook("uploadButton", ({ className, disabled, onClick, onDoubleClick }) =>
  on("better_upload_button") && !disabled && className?.includes("attachButton") && onDoubleClick ? { onClick: onDoubleClick, onDoubleClick: undefined, onContextMenu: onClick } : {}, () => ({}));

// ---- quick_reply, message_click_actions, quick_mention, hide_media ----

const REPLYABLE = new Set([0, 19, 20, 23]);
const maySend = channel => !channel.guild_id || store("PermissionStore").can(1n << 11n, channel);
function replyTo(channel, message, ping = pingsBy(message, channel, false)) {
  const mine = message.author.id === currentUser()?.id;
  flux().dispatch({ type: "CREATE_PENDING_REPLY", channel, message, shouldMention: !mine && ping, showMentionToggle: !!channel.guild_id && !mine });
  focusChat();
}
const startEdit = m => flux().dispatch({ type: "MESSAGE_START_EDIT", channelId: m.channel_id, messageId: m.id, content: m.content });
const focusChat = () => member(find('"ComponentDispatchUtils"'), v => v.dispatchToLastSubscribed).dispatchToLastSubscribed("TEXTAREA_FOCUS");

/** From the message `at` (or from below the last one) one step up or down in `list`: undefined past the last one, null if there's none further up. */
function step(list, at, up) {
  const i = at == null ? list.length : list.findIndex(m => m.id === at);
  return up ? list[(i < 0 ? list.length : i) - 1] ?? null : i < 0 ? undefined : list[i + 1];
}
document.addEventListener("keydown", e => {
  if (!["ArrowUp", "ArrowDown"].includes(e.key) || !(e.ctrlKey || e.metaKey) || e.altKey || !React || !on("quick_reply")) return;
  const channel = here();
  if (!channel || !maySend(channel) || document.querySelector('[aria-modal="true"], dialog[open]')) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  const me = currentUser().id, up = e.key === "ArrowUp", { mention, skip_blocked } = options("quick_reply");
  const list = store("MessageStore").getMessages(channel.id).toArray()
    .filter(m => REPLYABLE.has(m.type) && m.state === "SENT" && !(m.flags & (64 | DELETED)) && (e.shiftKey ? m.author.id === me : !skip_blocked || !store("RelationshipStore").isBlockedOrIgnored(m.author.id)));
  const at = e.shiftKey ? store("EditMessageStore").getEditingMessageId(channel.id) : store("PendingReplyStore").getPendingReply(channel.id)?.message.id;
  const next = step(list, at, up);
  if (next === null || (next === undefined && !at)) return;
  if (!next) {
    flux().dispatch({ type: e.shiftKey ? "MESSAGE_END_EDIT" : "DELETE_PENDING_REPLY", channelId: channel.id });
    return focusChat();
  }
  if (e.shiftKey) startEdit(next); else replyTo(channel, next, mention === "follow" ? undefined : mention === "on");
  document.querySelector(rowOf(channel.id, next.id))?.scrollIntoView({ block: "nearest" });
}, true);

document.addEventListener("dblclick", e => {
  if (!React || !on("message_click_actions")) return;
  const row = e.target.closest?.('[id^="chat-messages-"]');
  if (!row || row.contains(e.target.closest('a, button, input, textarea, video, audio, [role="button"], [role="textbox"], [role="group"]'))) return;
  const [channelId, id] = row.id.split("-").slice(-2);
  const channel = store("ChannelStore").getChannel(channelId), message = store("MessageStore").getMessage(channelId, id);
  if (!channel || !message || message.state !== "SENT" || message.flags & (64 | DELETED) || !REPLYABLE.has(message.type) || !maySend(channel)) return;
  const mine = message.author.id === currentUser().id, { edit, reply, require_modifier } = options("message_click_actions");
  if (!(mine ? edit : reply) || (require_modifier && !e.shiftKey && !e.ctrlKey)) return;
  getSelection()?.removeAllRanges();
  if (mine) startEdit(message); else replyTo(channel, message);
});

popoverButtons.push(({ message, channel }) => on("quick_mention") && message.author.id !== currentUser()?.id && maySend(channel)
  && button("mention", "Quick Mention", ICONS.at, () => insertText(`<@${message.author.id}> `), "ashcord-in-popover"));

const hiddenMedia = new Set(JSON.parse(storage.getItem("ashcord-hidden-media") ?? "[]")), hideRules = el("style", {});
document.head.append(hideRules);
const drawHidden = () => {
  hideRules.textContent = on("hide_media") ? [...hiddenMedia].map(id => `#message-accessories-${id} > :not([id^="message-reactions-"]) { display: none; }`).join("\n") : "";
};
onStart(() => { subscribe(drawHidden); drawHidden(); });
popoverButtons.push(({ message }) => safe(HideMedia, { m: message }));
function HideMedia({ m }) {
  useSettings();
  if (!on("hide_media") || !(m.attachments?.length || m.embeds?.length || m.stickerItems?.length)) return null;
  const hidden = hiddenMedia.has(m.id);
  return button("hide-media", hidden ? "Show Media" : "Hide Media", hidden ? [ICONS.picture, ICONS.slash] : ICONS.picture, () => {
    if (!hiddenMedia.delete(m.id)) hiddenMedia.add(m.id);
    // shortcut: the last 500 are kept, raise it if someone hides more
    storage.setItem("ashcord-hidden-media", JSON.stringify([...hiddenMedia].slice(-500)));
    changed();
  }, "ashcord-in-popover");
}

// ---- Names and colours: role_color_everywhere, irc_colors, mention_avatars, force_owner_crown ----

const colored = place => on("role_color_everywhere") && options("role_color_everywhere")[place];
const roleColor = (place, guildId, id) => (colored(place) ? memberOf(guildId, id)?.colorString : null) ?? undefined;
patch("role_color_everywhere", ".USER_MENTION)", /(getNickname\((\i),\i,(\i)\).{0,250}?,\.\.\.\i,)children:(`@\$\{\i\?\?\i\}`)/, "$1...window.ashcord.mention($3,$2),children:window.ashcord.mentionText($4,$3)");
hook("mention", (user, guildId) => {
  const color = roleColor("chat_mentions", guildId, user.id);
  return color ? { color: parseInt(color.slice(1), 16) } : {};
}, () => ({}));
// The ones in the message you're writing.
patch("role_color_everywhere", '"username",identifiable:', /(\{id:(\i),name:(\i),targetRef:(\i),popoutProps:\i,onContextMenu:\i\}=\i;return\(0,\i\.jsx\)\(\i\.\i,\{ref:\4,)/, "$1...window.ashcord.mention({id:$2}),");
hook("mentionText", (text, user) => (on("mention_avatars") ? [face(user), ` ${options("mention_avatars").show_at ? text : text.slice(1)}`] : text), text => text);
patch("mention_avatars", ".ROLE_MENTION)", /(\{roleId:(\i),channelId:\i,roleName:\i,guildId:(\i),.{0,900}?children:\[)(\i&&null!=)/, "$1window.ashcord.roleIcon($3,$2),$4");
hook("roleIcon", (guildId, id) => {
  const hash = on("mention_avatars") && guildId && id && store("GuildRoleStore").getRole(guildId, id)?.icon;
  return hash ? h("img", { key: "ashcord-role", src: picture("role-icons", id, hash, 32), alt: "", width: 16, height: 16, style: { marginInlineEnd: 4, verticalAlign: "middle" } }) : null;
});
patch("role_color_everywhere", ".MEMBER_LIST_VIEWED,", /\("(?:span|div)",\{(?="aria-hidden":!0,children:\[\i," \\u2014 ",\i\]\}\))/, "$&style:window.ashcord.roleStyle(arguments[0]),");
patch("role_color_everywhere", ".t.Uaqbke,{title:A,count:h}", /\("div",\{(?=className:\i\.\i,"aria-hidden":!0,)/, "$&style:window.ashcord.roleStyle(arguments[0]),");
hook("roleStyle", ({ id, guildId }) => {
  const color = colored("member_list") && guildId && store("GuildRoleStore").getRole(guildId, id)?.colorString;
  return color ? { color } : undefined;
}, () => undefined);
patch("role_color_everywhere", "profileViewedAnalytics:", /\("div",\{(?=className:.{0,90}?,children:\[\i\?\?\i\.\i\.getName\((\i)\),)/, "$&style:window.ashcord.voiceName($1,arguments[0]),");
hook("voiceName", (user, { guildId }) => {
  const color = roleColor("voice_users", guildId ?? here()?.guild_id, user.id);
  return color ? { color } : undefined;
}, () => undefined);
patch("role_color_everywhere", ".SEND_FAILED,", /(\]:(\i)\.isUnsupported\}\),)(?=children:)/, "$1style:window.ashcord.messageStyle($2),");
hook("messageStyle", message => {
  const color = roleColor("messages", guildOfChannel(message.channel_id), message.author.id);
  // Mixed with the usual colour, so dark roles stay readable.
  return color ? { color: `color-mix(in srgb, ${color} ${options("role_color_everywhere").message_saturation}%, var(--text-default, #dfe0e2))` } : undefined;
}, () => undefined);

// Who reacted, and who voted in a poll.
patch("role_color_everywhere", ".MESSAGE_REACTIONS", /(\{tag:"strong",variant:"body-md\/medium",)(?=className:\i\.\i,children:null!=(\i)&&""!==\2.{0,120}?\{user:(\i),)/, "$1style:window.ashcord.reactor($3),");
patch("role_color_everywhere", ".POLL_VOTES)", /(\{user:(\i),channel:\i,messageId:\i\}=.{0,900}?\{variant:"body-md\/normal",)(?=className:)/, "$1style:window.ashcord.reactor($2),");
hook("reactor", user => {
  const color = roleColor("reactors", here()?.guild_id, user.id);
  return color ? { color } : undefined;
}, () => undefined);

/** The same colour for someone everywhere, spread evenly over all of them. */
function ircColor(id) {
  const { seed, saturation, lightness } = options("irc_colors");
  const from = [...seed].reduce((n, c) => (n * 31n + BigInt(c.codePointAt(0))) & 0xffffffffn, BigInt(id));
  return `hsl(${Number(BigInt.asUintN(32, from * 11400714819323198485n >> 32n)) % 360} ${saturation}% ${lightness}%)`;
}
const irc = (own, id, guildId) => (on("irc_colors") && id && !(own && options("irc_colors").keep_role_colors) && !(guildId && options("irc_colors").only_in_dms) ? ircColor(id) : own);
patch("irc_colors", '="SYSTEM_TAG"', /(\{nick:\i,colorString:\i,colorStrings:\i,.{0,60}?\}=)(\i)(?=,)/, "$1window.ashcord.ircAuthor($2,arguments[0])");
hook("ircAuthor", (author, { message }) => {
  const colorString = irc(author.colorString, message.author.id, guildOfChannel(message.channel_id));
  return colorString === author.colorString ? author : { ...author, colorString, colorStrings: null };
}, author => author);
patch("irc_colors", '"QuestMembersListPopout"', /(\{roleName:\i,colorString:)(\i)(,colorStrings:)(\i)/, "$1window.ashcord.ircMember($2,arguments[0])$3window.ashcord.ircGradient($4)");
hook("ircMember", (own, { user, guildId }) => (options("irc_colors").member_list && (guildId || user) ? irc(own, user?.id, guildId) : own), own => own);
hook("ircGradient", own => (on("irc_colors") && options("irc_colors").member_list && !options("irc_colors").only_in_dms && !options("irc_colors").keep_role_colors ? null : own), own => own);

patch("force_owner_crown", '"QuestMembersListPopout"', /(let\{user:(\i),isOwner:\i,lostPermissionTooltipText.{0,300}?\(0,\i\.jsx\)\(\i,\{isOwner:)(\i)/, "$1window.ashcord.crown($3,$2)");
hook("crown", (own, user) => own || (on("force_owner_crown") && !!user && guildOf(store("SelectedGuildStore").getGuildId())?.ownerId === user.id), own => own);

patch("reply_timestamp", ".onClickReply,", /(onMouseLeave:\i\}\),\i,\i,\i)(?=\]\}\))/, "$1,window.ashcord.replyTime(arguments[0].referencedMessage?.message)");
hook("replyTime", message => {
  if (!on("reply_timestamp") || !message?.timestamp) return null;
  const at = new Date(message.timestamp), today = at.toDateString() === new Date().toDateString();
  return h("time", { key: "ashcord-reply-time", className: "ashcord-muted", style: { marginInlineStart: 6, flex: "none" }, dateTime: at.toISOString(), title: dateTime(at) },
    at.toLocaleString(undefined, today ? { timeStyle: "short" } : { dateStyle: "short", timeStyle: "short" }));
});

// ---- Pictures and videos: image_zoom, picture_in_picture, unlocked_avatar_zoom, always_animate, bigger_stream_preview ----

// Hold the mouse on an opened picture for a magnifying glass; scroll to zoom, Shift+scroll for its size.
let lens, lensTimer, lensUsed = false;
function moveLens(e) {
  if (!lens) return;
  const { img, node } = lens, { zoom, size, square, nearest_neighbour } = options("image_zoom"), r = img.getBoundingClientRect();
  Object.assign(node.style, {
    borderRadius: square ? "0" : "50%", imageRendering: nearest_neighbour ? "pixelated" : "auto",
    width: `${size}px`, height: `${size}px`, left: `${e.clientX - size / 2}px`, top: `${e.clientY - size / 2}px`,
    backgroundSize: `${r.width * zoom}px ${r.height * zoom}px`,
    backgroundPosition: `${size / 2 - 2 - (e.clientX - r.left) * zoom}px ${size / 2 - 2 - (e.clientY - r.top) * zoom}px`,
  });
}
function dropLens() {
  clearTimeout(lensTimer);
  if (!lens) return;
  lens.node.remove();
  const { before } = lens, { zoom, size, save_values } = options("image_zoom");
  lens = null;
  if (!save_values) Object.assign(options("image_zoom"), before);
  else if (zoom !== before.zoom || size !== before.size) set("image_zoom", { zoom, size });
}
document.addEventListener("pointerdown", e => {
  lensUsed = false;
  const img = e.target.closest?.('[aria-modal="true"], [role="dialog"]')?.contains(e.target) && e.button === 0 && React && on("image_zoom")
    && document.elementsFromPoint(e.clientX, e.clientY).find(n => n.tagName === "IMG" && n.clientWidth > 200);
  if (!img) return;
  // A short press stays Discord's own click.
  lensTimer = setTimeout(() => {
    lensUsed = true;
    // The full picture instead of the one scaled to fit.
    const url = new URL(img.currentSrc || img.src);
    for (const k of ["width", "height", "format", "quality"]) url.searchParams.delete(k);
    const { zoom, size } = options("image_zoom");
    lens = { img, before: { zoom, size }, node: el("div", { className: "ashcord-lens", style: { backgroundImage: `url("${url}"), url("${img.currentSrc || img.src}")` } }) };
    document.body.append(lens.node);
    moveLens(e);
  }, 150);
}, true);
document.addEventListener("pointermove", moveLens, true);
document.addEventListener("pointerup", dropLens, true);
document.addEventListener("pointercancel", dropLens, true);
document.addEventListener("dragstart", e => { if (lens) e.preventDefault(); else clearTimeout(lensTimer); }, true);
document.addEventListener("click", e => {
  if (!lensUsed) return;
  lensUsed = false;
  e.preventDefault();
  e.stopImmediatePropagation();
}, true);
document.addEventListener("wheel", e => {
  if (!lens) return;
  e.preventDefault();
  e.stopImmediatePropagation();
  const o = options("image_zoom"), by = ((e.deltaY || e.deltaX) < 0) === o.invert_scroll ? o.zoom_speed : -o.zoom_speed;
  if (e.shiftKey) o.size = Math.min(1000, Math.max(100, o.size + Math.round(by * 50)));
  else o.zoom = Math.min(20, Math.max(1, o.zoom + by));
  moveLens(e);
}, { capture: true, passive: false });

patch("picture_in_picture", '["VIDEO","CLIP","AUDIO"]', /children:(\i\.slice\(\i\))\}\)/, "children:[window.ashcord.pip(arguments[0]),...$1]})");
hook("pip", ({ type }) => (on("picture_in_picture") && ["VIDEO", "CLIP"].includes(type) && document.pictureInPictureEnabled
  ? button("pip", "Picture in Picture", ICONS.pip, e => { e.stopPropagation(); popOut(e.currentTarget); }, "") : null));
/** A copy of the video plays in the small window, so it goes on when you leave the channel. */
async function popOut(from) {
  let around = from;
  while (around && !around.querySelector("video")) around = around.parentElement;
  const video = around?.querySelector("video");
  if (!video) return;
  const copied = el("video", { src: video.currentSrc || video.src, currentTime: video.currentTime, volume: video.volume, muted: video.muted, loop: options("picture_in_picture").loop_video, style: { display: "none" } });
  document.body.append(copied);
  const close = () => {
    if (video.isConnected) video.currentTime = copied.currentTime;
    copied.pause();
    copied.remove();
  };
  copied.onleavepictureinpicture = close;
  try {
    video.pause();
    await copied.play();
    await copied.requestPictureInPicture();
  } catch (e) {
    log("picture_in_picture", e);
    close();
  }
}

patch("unlocked_avatar_zoom", "maxValue:2,step:.025", /maxValue:2(?=,step:\.025)/, "maxValue:window.ashcord.avatarZoom()");
hook("avatarZoom", () => (on("unlocked_avatar_zoom") ? 100 : 2), () => 2);

patch("always_animate", "canAnimate:", /canAnimate:(!1|\i(?:&&\i)*)(?=[,}])(?![^(){}]*\}=)/g, "canAnimate:window.ashcord.animate($1)");
patch("always_animate", '"QuestMembersListPopout"', /animateEmoji:(\i)(?=,hideEmoji:)/, "animateEmoji:window.ashcord.animate($1)");
patch("always_animate", ".BADGE_INVERTED_TEXT,", /(guildBanner:\i,animate:)(\i)(?=\}\))/, "$1window.ashcord.animate($2)");
hook("animate", own => own || on("always_animate"), own => own, true);

menu("bigger_stream_preview", ["user-context", "stream-context"], ({ user, stream: at }) => {
  const stream = at ?? (user && store("ApplicationStreamingStore").getAnyStreamForUser(user.id));
  const url = stream && store("ApplicationStreamPreviewStore").getPreviewURL(stream.guildId, stream.channelId, stream.ownerId);
  return url && item("stream-preview", "View Stream Preview", () => viewPicture("Stream preview", url));
});

patch("no_mosaic", '"PLAINTEXT_PREVIEW":"OTHER"', /("IMAGE"===(\i)\|\|"VIDEO"===\2\|\|"CLIP"===\2)/, "(!window.ashcord.noMosaic()&&($1))");
hook("noMosaic", () => on("no_mosaic"), () => false);
patch("no_mosaic", "renderAttachments(", /(proxyURL:(\i)\.proxy_url,url:\2\.url\}\);)(?=return (\i)\.onOpenInMediaViewer=)/, "$1if(window.ashcord.inlineVideo($2))return $3;");
hook("inlineVideo", ({ content_type }) => on("no_mosaic") && options("no_mosaic").inline_video && !content_type?.startsWith("image/"), () => false);

patch("copy_file_contents", '"plaintext-preview-overflow-menu"', /(fileContents:(\i),bytesLeft:(\i)\}\):null,)(?=\(0,\i\.jsx\)\(\i,\{wordWrap:)/g, "$1window.ashcord.copyFile($2,$3),");
// Discord loads only the start of big files, so there's no button for those.
hook("copyFile", (text, left) => (on("copy_file_contents") && text != null && !left
  ? button("copy-file", "Copy File Contents", ICONS.copy, () => copy(text), "") : null));

// ---- The server list: better_folders, plain_folder_icon, server_list_indicators, muted_servers_activity_badge ----

// Servers of open folders go into a second column, drawn by Discord's own function for them.
patch("better_folders", '("guildsnav")', /(className:\i\.\i,barClassName:\i\.\i\}\),)(\(0,\i\.jsxs\)\("div",\{ref:\i,(?:\.\.\.\i,)*role:"tree")(.{0,900}?renderTreeNode:(\i))/, "$1window.ashcord.folders($4),$2$3");
hook("folders", draw => safe(Folders, { draw }));
const inColumn = () => on("better_folders") && options("better_folders").sidebar;
patch("better_folders", '("guildsnav")', /(?=\(0,\i\.jsx\)\(\i,\{\}\),\(0,\i\.jsx\)\(\i,\{guildDiscoveryButton:)/, "window.ashcord.serverCount(),");
patch("better_folders", ".FOLDER_ITEM_ANIMATION_DURATION)", /(\{folderNode:\i,setNodeRef:\i,selected:\i,expanded:(\i),.{0,500}?\}=(\i))(?=,\{id:)/, "$1,ashcordOpen=($2=window.ashcord.folderOpen($2),0)");
hook("folderOpen", open => open && !inColumn(), open => open);
function Folders({ draw }) {
  useSettings();
  const ref = React.useRef();
  const open = useStores(["ExpandedGuildFolderStore", "SortedGuildStore"], () => [...store("ExpandedGuildFolderStore").getExpandedFolders()].map(String));
  const folders = store("SortedGuildStore").getGuildsTree().root.children.filter(n => n.type === "folder" && open.includes(String(n.id)));
  const shown = inColumn() && folders.length > 0, { show_folder_icon, sidebar_anim } = options("better_folders");
  const icons = show_folder_icon === "always" || (show_folder_icon === "more_than_one" && folders.length > 1);
  React.useLayoutEffect(() => {
    const nav = ref.current?.closest("nav");
    if (!nav) return;
    const width = nav.offsetWidth;
    if (sidebar_anim && !matchMedia("(prefers-reduced-motion: reduce)").matches) ref.current.animate([{ transform: `translateX(-${width}px)`, opacity: 0 }, {}], { duration: 200, easing: "ease-out" });
    Object.assign(nav.style, { boxSizing: "border-box", width: `${2 * width}px`, paddingInlineEnd: `${width}px` });
    ref.current.style.width = `${width}px`;
    return () => Object.assign(nav.style, { boxSizing: "", width: "", paddingInlineEnd: "" });
  }, [shown]);
  return shown && h("div", { ref, className: "ashcord-folders", role: "group", "aria-label": "Servers in open folders" }, folders.map(f => h("div", { key: f.id },
    icons && h("button", { type: "button", className: "ashcord-button ashcord-folder", title: `Close ${f.name || "folder"}`, "aria-label": `Close ${f.name || "folder"}`, style: { color: f.color ? `#${f.color.toString(16).padStart(6, "0")}` : "#5865f2" }, onClick: () => toggleFolder(f.id) }, icon(FOLDER, 24)),
    f.children.map((n, i) => draw(n, i, f.children.length)))));
}
document.head.append(el("style", {}, `
  .ashcord-folders { position: absolute; inset-block: 0; inset-inline-end: 0; overflow: hidden auto; scrollbar-width: none; z-index: 1; }
  .ashcord-folders > div { display: flex; flex-direction: column; gap: 8px; padding-bottom: 8px; }
  .ashcord-folder { align-self: center; width: 40px; height: 40px; }
  .ashcord-folders > div + div { padding-top: 8px; border-top: 1px solid var(--border-subtle, #8884); }`));
const FOLDER = "M4 4h5.500l2 2.500H20a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6c0-1.100.900-2 2-2Z";
const toggleFolder = folderId => flux().dispatch({ type: "TOGGLE_GUILD_FOLDER_EXPAND", folderId });
let lastServer;
onStart(() => flux().subscribe("CHANNEL_SELECT", ({ guildId }) => {
  if (!on("better_folders") || guildId === lastServer) return;
  lastServer = guildId;
  const o = options("better_folders");
  setTimeout(() => {
    const open = store("ExpandedGuildFolderStore").getExpandedFolders();
    const folder = guildId && store("SortedGuildStore").getGuildFolders().find(f => f.folderId && f.guildIds.includes(guildId))?.folderId;
    if (folder) {
      if (open.has(folder) ? o.close_server_folder : o.force_open) toggleFolder(folder);
    } else if (guildId ? o.close_all_folders : o.close_all_home_button) [...open].forEach(toggleFolder);
  });
}));
onStart(() => flux().subscribe("TOGGLE_GUILD_FOLDER_EXPAND", ({ folderId }) => {
  if (!on("better_folders") || !options("better_folders").close_others) return;
  setTimeout(() => {
    const open = store("ExpandedGuildFolderStore").getExpandedFolders();
    // Closing one comes back here, with nothing open that isn't being closed already.
    if (open.has(folderId)) for (const id of [...open]) if (id !== folderId) toggleFolder(id);
  });
}));

patch("plain_folder_icon", '"guild-folder-media-badge"', /(\{\[\i\.\i\]:(\i),\[\i\.\i\]:!\2)(?=\}\),children:\[!\2&&)/, '$1,"ashcord-plain-folder":window.ashcord.plainFolder()');
hook("plainFolder", () => on("plain_folder_icon"), () => false);

hook("serverCount", () => safe(ServerCount, {}));
function ServerCount() {
  useSettings();
  const [friends, servers] = useStores(["PresenceStore", "RelationshipStore", "GuildStore"], () => [
    store("RelationshipStore").getFriendIDs().filter(id => !["offline", "invisible"].includes(store("PresenceStore").getStatus(id) ?? "offline")).length, store("GuildStore").getGuildCount(),
  ]);
  const { enabled, mode } = options("server_list_indicators");
  return enabled && h("div", { className: "ashcord-server-count" }, mode !== "servers" && h("div", null, `${friends} online`), mode !== "friends" && h("div", null, `${servers} servers`));
}

patch("muted_servers_activity_badge", ".selectedVoiceGuildId", /if\((!\i&&\i)\)(?=return \i;let \i=\i\.\i\.getEmbeddedActivitiesForGuild\()/, "if($1&&!window.ashcord.mutedActivity())");
hook("mutedActivity", () => on("muted_servers_activity_badge"), () => false);

// ---- Badges: no_pending_count, no_system_badge ----

const count = (name, plugin) => hook(name, n => (on("no_pending_count") && options("no_pending_count")[plugin] ? 0 : n), n => n, true);
count("friendRequests", "friend_requests");
count("messageRequests", "message_requests");
count("offers", "nitro_offers");
patch("no_pending_count", "getPendingCount(){return", /getPendingCount\(\)\{return (\i)\}/, "getPendingCount(){return window.ashcord.friendRequests($1)}");
patch("no_pending_count", "getMessageRequestsCount(){return", /getMessageRequestsCount\(\)\{return (\i\.size)\}/, "getMessageRequestsCount(){return window.ashcord.messageRequests($1)}");
// This one decides whether there's a Message Requests page at all.
patch("no_pending_count", ".getSpamChannelsCount();return", /(\i)\.getMessageRequestsCount\(\)>0/, "$1.getMessageRequestChannelIds().size>0");
patch("no_pending_count", "unviewedDiscountCount:", /(\{unviewedTrialCount:(\i),unviewedDiscountCount:(\i)\}=.{0,250}?\?)(\2\+\3)(?=:0)/, "$1window.ashcord.offers($4)");

patch("no_system_badge", '.requireModule("discord_dispatch")', /(setBadge\((\i)\)\{)(.{0,300}?setSystemTrayIcon\(\i\)\{)/, "$1$2=window.ashcord.badge($2);$3if(window.ashcord.plainTray())return;");
hook("badge", n => (on("no_system_badge") ? 0 : n), n => n, true);
hook("plainTray", () => on("no_system_badge"), () => false, true);

// ---- Emoji and reactions ----

patch("favorite_emoji_first", "numEmojiResults:", /(maxCount:)(\i)(\}\);.{0,700}?=)(\i)(?=\.slice\(0,Math\.max\(6,)/s, "$1window.ashcord.emojiMost($2)$3window.ashcord.emojiOrder($4)");
hook("emojiMost", n => (on("favorite_emoji_first") ? 500 : n), n => n);
hook("emojiOrder", list => {
  if (!on("favorite_emoji_first")) return list;
  const known = store("EmojiStore").getDisambiguatedEmojiContext(here()?.guild_id);
  const favorite = e => known.isFavoriteEmojiWithoutFetchingLatest(e);
  return [...list.filter(favorite), ...list.filter(e => !favorite(e))];
}, list => list);
patch("no_server_emojis", ".getDisambiguatedEmoji()", /(\.get\((\i)\)\.nameMatchesChain\(\i\))(?=\.reduce\()/, "$1.filter(e=>window.ashcord.emojiShown(e,$2))");
hook("emojiShown", (emoji, guildId) => !on("no_server_emojis") || emoji.id == null || (options("no_server_emojis").mode === "current" && emoji.guildId === guildId), () => true);
patch("more_quick_reactions", ".EmojiIntention.REACTION,guildId:", /(\i\.length>=)3(\?.{0,60}?\.slice\(0,)3\)/, "$1window.ashcord.quickReactions()$2window.ashcord.quickReactions())");
hook("quickReactions", () => (on("more_quick_reactions") ? Math.min(42, options("more_quick_reactions").count) : 3), () => 3);
patch("super_reaction_tweaks", ",BURST_REACTION_EFFECT_PLAY:", />=5(?=\)return;|&&)/g, ">=window.ashcord.superReactions()");
hook("superReactions", () => (!on("super_reaction_tweaks") ? 5 : options("super_reaction_tweaks").unlimited ? Infinity : options("super_reaction_tweaks").limit), () => 5);
patch("super_reaction_tweaks", "isViewingEmojiPacks:", /(?<=\[\i,\i\]=\i\.useState\()!1(?=\),\i=\i\.useRef\(null\),\i=\i\.default\.getCurrentUser\(\))/g, "window.ashcord.superFirst()");
hook("superFirst", () => on("super_reaction_tweaks") && options("super_reaction_tweaks").by_default, () => false);
patch("show_all_message_buttons", "canConfigureJoin:", /(hasDeveloperMode:\i,canReact:.{0,120}?isExpanded:)(\i(?:&&!\i)+)(?=,)/, "$1window.ashcord.allButtons($2)");
hook("allButtons", own => own || on("show_all_message_buttons"), own => own);

// ---- Fewer steps: always_expand_roles, always_trust, no_unblock_to_jump, no_onboarding_delay, no_f1, keep_current_channel ----

patch("always_expand_roles", "hasDeveloperContextMenu:", /(?<=\.useState\()!1(?=\))/, "window.ashcord.expandRoles()");
patch("always_expand_roles", "hasDeveloperContextMenu:", /(\.useLayoutEffect\(\(\)=>\{if\()(\i)(?=\)return;let \i=\i\(\i\.current\))/, "$1$2&&!window.ashcord.expandRoles()");
hook("expandRoles", () => on("always_expand_roles"), () => false);
patch("always_trust", '"MaskedLinkStore"', /isTrustedDomain\((\i)\)\{return /, "$&window.ashcord.trust('links')||");
patch("always_trust", "archive/refs/", /(\{pathname:\i,hostname:(\i)\}=.{0,60}?if\(null==\2)(?=\))/, "$1||window.ashcord.trust('files')");
hook("trust", what => on("always_trust") && options("always_trust")[what], () => false);
patch("no_unblock_to_jump", ".isIgnoredForMessage(e))return", /if\((\i\.\i\.is(?:Blocked|Ignored)ForMessage\(\i\))\)(?=return \i\.\i\.show\()/g, "if(!window.ashcord.jumpAnyway()&&$1)");
hook("jumpAnyway", () => on("no_unblock_to_jump"), () => false);
patch("no_onboarding_delay", "step:-1,skipped:!", /\},3e3\)(?=\}\))/, "},window.ashcord.welcomeDelay())");
hook("welcomeDelay", () => (on("no_onboarding_delay") ? 0 : 3000), () => 3000);
document.addEventListener("keydown", e => { if (e.key === "F1" && on("no_f1")) { e.preventDefault(); e.stopImmediatePropagation(); } }, true);

patch("keep_current_channel", '"Switching accounts"', /(\{isSwitchingAccount:!0,goHomeAfterSwitching:)(\i)/, "$1window.ashcord.goHome($2)");
hook("goHome", own => own && !on("keep_current_channel"), own => own);
const LAST = "ashcord-last-channel";
/** Where to go back to: set at the start and by a change of account, not when the connection just drops for a moment. */
let returnTo = storage.getItem(LAST);
onStart(() => {
  const back = () => {
    const path = returnTo;
    if (!path || !store("ChannelStore").getChannel(path.split("/").pop())) return;
    returnTo = null;
    if (on("keep_current_channel") && !here()) goTo(path);
  };
  back();
  flux().subscribe("CONNECTION_OPEN", () => setTimeout(() => { back(); returnTo = null; }));
  flux().subscribe("LOGOUT", e => { if (e.isSwitchingAccount) returnTo = storage.getItem(LAST); });
  flux().subscribe("CHANNEL_SELECT", ({ guildId, channelId }) => {
    if (channelId) storage.setItem(LAST, `/channels/${guildId ?? "@me"}/${channelId}`);
    else if (!returnTo) storage.removeItem(LAST);
  });
});

// ---- Voice, sounds and time ----

const clicks = {};
patch("voice_chat_double_click", ".handleClickChat", /onClick:\(\)=>\{this\.handleClick\(\)\}/g, "onClick:()=>{window.ashcord.voiceClick(this.props.channel)&&this.handleClick()}");
hook("voiceClick", ({ id }) => {
  if (!on("voice_chat_double_click") || store("SelectedChannelStore").getVoiceChannelId() === id) return true;
  const second = Date.now() - (clicks[id] ?? 0) < 500;
  clicks[id] = second ? 0 : Date.now();
  return second;
}, () => true);

// Over 200% only on this computer: Discord's servers get 200 at most.
patch("volume_booster", ".isPlatformEmbedded?200:100,onChange:", /maxValue:(\i\.isPlatformEmbedded\?200:100)/g, "maxValue:window.ashcord.loudest($1)");
patch("volume_booster", "{currentVolume:", /maxValue:(\i\.isPlatformEmbedded\?200:100)/, "maxValue:window.ashcord.loudest($1)");
patch("volume_booster", "AudioContextSettingsMigrated:", /\{context:\i,userId:\i,volume:(\i)\}=\i;/, "$&$1=Math.min($1,200);");
patch("volume_booster", '="MediaEngineStore"', /(localVolumes:(\i)\}=\i\(\i\);for\(let\[\i,\i\]of )(Object\.entries\(\i\))/, "$1window.ashcord.syncedVolumes($3,$2)");
hook("loudest", most => (on("volume_booster") && most > 100 ? most * Math.min(5, Math.max(1, options("volume_booster").multiplier)) : most), most => most);
hook("syncedVolumes", (all, mine) => (on("volume_booster") ? all.map(([id, v]) => [id, mine[id] > 200 && v.volume === 200 ? { ...v, volume: mine[id] } : v]) : all), all => all, true);

patch("notification_volume", "ensureAudio(){", /(?=\i\.\i\.getOutputVolume\(\)\/100\*this\._volume)/, "window.ashcord.soundVolume()*");
hook("soundVolume", () => (on("notification_volume") ? Math.min(100, options("notification_volume").volume) / 100 : 1), () => 1);
patch("secret_ring_tone_enabler", '"call_ringing_beat"', /(?=500!==\i\(\)\.random\(1,1e3\))/, "!window.ashcord.secretRing()&&");
hook("secretRing", () => on("secret_ring_tone_enabler"), () => false);
patch("secret_ring_tone_enabler", '"call_ringing_beat"', /\["call_ringing_beat","call_ringing_snow_halation"\]/, "window.ashcord.rings($&)");
hook("rings", all => (on("secret_ring_tone_enabler") && options("secret_ring_tone_enabler").only_snow ? all.slice(1) : all), all => all);

// Discord hangs up when you've been alone in a call for 3 minutes.
patch("disable_call_idle", '"call_idle_disconnect"', /this\.idleTimeout\.start\(18e4/g, "!window.ashcord.staysInCall()&&$&");
hook("staysInCall", () => on("disable_call_idle"), () => false, true);

// ---- custom_idle ----

// These two are called while Discord is still loading, so they're not hooks.
ashcord.idleAfter = () => (on("custom_idle") ? options("custom_idle").minutes * 60e3 || Infinity : 6e5);
patch("custom_idle", '"IdleStore"', />6e5(?=\|\|\i\(\)\?)/, ">window.ashcord.idleAfter()");
patch("custom_idle", '"IdleStore"', /(\i)(?=&&\i\.\i\.dispatch\(\{type:"IDLE",idle:!1\}\))/, "$1&&window.ashcord.comeBack()");
let away;
ashcord.comeBack = () => {
  if (!on("custom_idle") || !options("custom_idle").remain_in_idle) return true;
  if (away) return false;
  const leave = () => { away.remove(); away = null; };
  away = el("div", { className: "ashcord-away", role: "status" }, "Welcome back! You still show as idle.",
    el("button", { type: "button", onclick: () => { leave(); flux().dispatch({ type: "IDLE", idle: false }); } }, "Go online"));
  document.body.append(away);
  return false;
};
document.head.append(el("style", {}, `
  .ashcord-away { position: fixed; z-index: 9999; top: 40px; left: 50%; transform: translateX(-50%); display: flex; align-items: center; gap: 12px; padding: 10px 16px; border-radius: 8px; background: #5865f2; color: #fff; font: 14px var(--font-primary, sans-serif); }
  .ashcord-away button { padding: 6px 12px; border-radius: 6px; background: #0003; color: inherit; font: inherit; cursor: pointer; }`));

onStart(() => {
  const moment = member({ m: find("relativeTimeRounding=function"), ...find("relativeTimeRounding=function") }, v => typeof v.relativeTimeRounding === "function");
  const set = () => moment.relativeTimeRounding(on("dont_round_my_timestamps") ? Math.floor : Math.round);
  subscribe(set);
  set();
});
onStart(() => {
  const mine = key => on("streamer_mode_on_stream") && key.endsWith(`:${currentUser()?.id}`);
  const streamer = value => flux().dispatch({ type: "STREAMER_MODE_UPDATE", key: "enabled", value });
  // After Discord is done with this event: it doesn't take one inside another.
  flux().subscribe("STREAM_CREATE", ({ streamKey }) => { if (mine(streamKey)) setTimeout(streamer, 0, true); });
  flux().subscribe("STREAM_DELETE", ({ streamKey }) => { if (mine(streamKey)) setTimeout(streamer, 0, false); });
});

// ---- color_sighted ----

patch("color_sighted", "Masks.STATUS_IDLE", /(\i\.\i\.Masks)\.STATUS_(IDLE|DND|STREAMING|OFFLINE)\b/g, '$1[window.ashcord.statusShape("STATUS_$2")]');
hook("statusShape", own => (on("color_sighted") ? "STATUS_ONLINE" : own), own => own, true);

// ---- platform_indicators: the phone shape next to the picture, in every status ----

patch("platform_indicators", "Masks.STATUS_IDLE", /\{isMobile:(\i),isTyping:\i,isVR:(\i)\}=\i;if\(\i\)return (\i\.\i\.Masks)\.STATUS_TYPING;/, "$&if($1&&!$2&&window.ashcord.phone())return $3.STATUS_ONLINE_MOBILE;");
patch("platform_indicators", "Masks.STATUS_IDLE", /(\i===\i\.\i\.ONLINE)(?=&&\i(?:&&!\i\?|,\i=\i===))/g, "($1||window.ashcord.phone())");
patch("platform_indicators", ".AVATAR_STATUS_MOBILE_16", /(\i===\i\.\i\.ONLINE)(?=&&\i&&!\i\)switch|,\i=\(0,\i\.\i\)\(\i\);return\{\.\.\.function)/g, "($1||window.ashcord.phone())");
patch("platform_indicators", "isMobileOnline(", /(isMobileOnline\(\i\)\{let (\i)=.{0,60}?)(\2\[\i\.\i\.MOBILE\])(===\i\.\i\.ONLINE)/, "$1($3$4||null!=$3&&window.ashcord.phone())");
hook("phone", () => on("platform_indicators") && options("platform_indicators").color_mobile, () => false, true);

// ---- no_blocked_messages: the ones in older messages ----

patch("no_blocked_messages", ".hasUnread&&(!", /(?<=hasUnread\?\i\.content\.length-1:\i\.content\.length;return)(?=\(0,\i\.jsxs\)\()/, " window.ashcord.hideGroup(arguments[0])?null:");
hook("hideGroup", ({ messages }) => {
  const by = on("no_blocked_messages") && messages.content.find(m => m.content?.author)?.content.author.id;
  const relations = store("RelationshipStore");
  return !!by && (relations.isBlocked(by) || (options("no_blocked_messages").ignored_users && relations.isIgnored(by)));
}, () => false);

// ---- better_role_dot ----

patch("better_role_dot", "M0 4C0 1.79086 1.79086 0 4 0H16", /(let\{color:(\i),.{0,600}?),viewBox:"0 0 20 20"/, '$1,...window.ashcord.roleDot($2),viewBox:"0 0 20 20"');
ashcord.roleDot = color => (color && on("better_role_dot")
  ? { style: { cursor: "pointer" }, onClick: e => { e.stopPropagation(); copy(color); } } : {});
patch("better_role_dot", '"dot"===', /(?<=children:\[)(?="dot"===\i\?)/g, "window.ashcord.profileDots()||");
ashcord.profileDots = () => on("better_role_dot") && options("better_role_dot").profile;
patch("better_role_dot", '"dot"===', /"(?:username|dot)"===\i(?![\w$.])/g, "(window.ashcord.bothDots()||$&)");
ashcord.bothDots = () => on("better_role_dot") && options("better_role_dot").both_styles;

// ---- better_role_context ----

menu("better_role_context", ["dev-context"], t => {
  const guildId = here()?.guild_id, role = guildId && store("GuildRoleStore").getRole(guildId, t.id);
  if (!role) return null;
  const settings = member(find("GuildSettingsActionCreators"), v => v.selectRole && v.open);
  const allowed = store("PermissionStore").getGuildPermissionProps(store("GuildStore").getGuild(guildId)).canManageRoles;
  return [
    allowed && item("edit-role", "Edit Role", () => settings.open(guildId, "ROLES").then(() => settings.selectRole(role.id))),
    role.colorString && item("role-color", "Copy Role Color", () => copy(role.colorString)),
    role.icon && item("role-icon", "View Role Icon", () => viewPicture(role.name, `https://cdn.discordapp.com/role-icons/${role.id}/${role.icon}.${options("better_role_context").format}`)),
  ];
});

// ---- replace_google_search ----

const ENGINES = {
  Google: "https://www.google.com/search?q=", DuckDuckGo: "https://duckduckgo.com/?q=", Brave: "https://search.brave.com/search?q=",
  Bing: "https://www.bing.com/search?q=", Yahoo: "https://search.yahoo.com/search?p=", Yandex: "https://yandex.com/search/?text=",
  GitHub: "https://github.com/search?q=", Reddit: "https://www.reddit.com/search?q=", Wikipedia: "https://wikipedia.org/w/index.php?search=",
  Startpage: "https://www.startpage.com/sp/search?query=", Kagi: "https://kagi.com/search?q=",
};
patch("replace_google_search", "MESSAGE_MENU_GOOGLE_SEARCHED", /return(?= \i\.isPlatformEmbedded&&null!=\i&&)/, "return !window.ashcord.ownSearch()&&");
ashcord.ownSearch = () => on("replace_google_search");
menu("replace_google_search", ["message"], () => {
  const text = document.getSelection()?.toString().trim();
  if (!text) return null;
  const { engine, custom_name, custom_url } = options("replace_google_search");
  const all = /^https?:\/\//.test(custom_url) ? { ...ENGINES, [custom_name || "Custom"]: custom_url } : ENGINES;
  const name = engine === "custom" ? custom_name || "Custom" : engine;
  const go = name => () => window.open(all[name] + encodeURIComponent(text), "_blank");
  if (all[name]) return item("search", `Search with ${name}`, go(name));
  return item("search", "Search Text", undefined, { children: Object.keys(all).map(n => item(`search-${n}`, n, go(n))) });
});

// ---- fix_codeblock_gap ----

patch("fix_codeblock_gap", "```(?:([a-z0-9_+", /match:(\i)=>(\/\^```\(\?:.{0,80}?```\/i\.exec\(\1\))/, "match:$1=>window.ashcord.codeBlock($2,$1)");
ashcord.codeBlock = (found, text) => {
  // The line break after the block belongs to it.
  if (found && on("fix_codeblock_gap") && text[found[0].length] === "\n") found[0] += "\n";
  return found;
};

// ---- sticker_paste ----

patch("sticker_paste", '.STICKER_PICKER:return""!==', /(?<=\.STICKER_PICKER:return)(?=""!==)/, " window.ashcord.stickerWaits()||");
ashcord.stickerWaits = () => on("sticker_paste");

// ---- fix_images_quality ----

patch("fix_images_quality", "handleImageLoad", /(getSrc\(\i\)\{)(?=let \i=arguments\.length>1)/, "$1let own=window.ashcord.imageSrc(this.props,arguments[1]);if(own)return own;");
ashcord.imageSrc = ({ src, width, height, contentType, trigger }, still) => {
  if (!on("fix_images_quality") || !contentType?.startsWith("image/") || !src?.includes("/attachments/")) return null;
  try {
    const url = new URL(src);
    if (still && (url.pathname.endsWith(".gif") || contentType === "image/gif")) return null;
    if (trigger || options("fix_images_quality").original_in_chat) {
      url.hostname = "cdn.discordapp.com";
      return url.href;
    }
    // Every pixel, up to about 2.4 million: more only costs memory at the size of a chat.
    const scale = Math.min(1, Math.sqrt(2.4e6 / (width * height)));
    if (scale < 1) {
      url.searchParams.set("width", Math.round(width * scale));
      url.searchParams.set("height", Math.round(height * scale));
    }
    return url.href;
  } catch { return null; }
};

// ---- account_panel_server_profile ----

let otherProfile = false;
patch("account_panel_server_profile", '{type:"account_popout"', /(return)(\(0,\i\.jsx\)\(\i,)(\{currentUser:\i,openedAt:\i,.{0,120}?\})(?=\)\},position:"top")/, "$1 window.ashcord.panelProfile($3)||$2$3");
patch("account_panel_server_profile", '{type:"account_popout"', /(?<=\("div",\{ref:\i,style:\i,)(?=onMouseEnter:\i,onMouseDown:\i,onClick:)/, "...window.ashcord.panelMouse(),");
hook("panelMouse", () => (on("account_panel_server_profile") ? {
  onClickCapture: e => { if (e.isTrusted) otherProfile = false; },
  onContextMenu: e => {
    if (!here()?.guild_id) return;
    e.preventDefault();
    otherProfile = true;
    e.currentTarget.click();
  },
} : {}), () => ({}));
hook("panelProfile", ({ currentUser, onClose, setPopoutRef }) => {
  const channel = here();
  if (!on("account_panel_server_profile") || !channel?.guild_id || otherProfile === options("account_panel_server_profile").server_first) return null;
  const Profile = member(find(".isNonUserBot()?", ",onClickContainer:"), v => typeof v === "function" || v.$$typeof);
  return h(Profile, { user: currentUser, currentUser, guildId: channel.guild_id, channelId: channel.id, setPopoutRef, closePopout: onClose });
});

// ---- show_hidden_things ----

ashcord.hidden = what => on("show_hidden_things") && options("show_hidden_things")[what];
patch("show_hidden_things", "showCommunicationDisabledStyles", /\i\.\i\.canManageUser\(\i\.\i\.MODERATE_MEMBERS,\i\.author,\i\)/, "(window.ashcord.hidden('timeouts')||$&)");
patch("show_hidden_things", ".INVITES_DISABLED)||", /(function\(\i\)\{let (\i)=\i\(\i\),(\i)=\i\(\i\);return )\2&&\3/, "$1($2||window.ashcord.hidden('invites_paused'))&&$3");

// ---- better_gif_picker ----

patch("better_gif_picker", "state={resultType:null,", /state=\{resultType:null/, "state={resultType:window.ashcord.gifStart()");
ashcord.gifStart = () => (on("better_gif_picker") ? "Favorites" : null);

// ---- open_in_app ----

document.addEventListener("click", e => {
  const link = e.button === 0 && on("open_in_app") && e.target.closest?.('a[href^="https://"]');
  // Ashcord opens it, and knows which addresses belong to an app (open_in_app.rs).
  if (!link || !/^https:\/\/(open\.spotify|steamcommunity|store\.steampowered|help\.steampowered|store\.epicgames|(listen\.)?tidal|(geo\.)?music\.apple)\.com\//.test(link.href)) return;
  e.preventDefault();
  e.stopPropagation();
  send("POST", "open", link.href).catch(() => window.open(link.href, "_blank"));
}, true);

// ---- loading_quotes ----

const QUOTES = [
  "Teaching the hamsters to run faster…", "Looking for the any key…", "Counting to infinity, almost there…", "Have you had some water today?",
  "Untangling the cables…", "Your friends missed you. Probably.", "Convincing the server you're not a robot…", "Nothing to see here. Yet.",
  "Dusting off the emoji…", "Blaming the router…", "This text took longer to write than to read.", "Warming up the memes…",
];
patch("loading_quotes", "_eventLoadingText=(function", /,(\i)(?=\[\i\(\)\.random\(\1\.length-1\)\]\}\)\(\);_eventLoadingText=)/, ",($1=window.ashcord.quotes($1))");
patch("loading_quotes", "_eventLoadingText=(function", /_eventLoadingText=(?=\(function)/, "_eventLoadingText=window.ashcord.ownQuotes()?null:");
ashcord.ownQuotes = () => on("loading_quotes") && options("loading_quotes").replace_events;
ashcord.quotes = theirs => {
  if (!on("loading_quotes")) return theirs;
  const { own, ashcord: ours, discord } = options("loading_quotes");
  const all = [...own.filter(q => q.trim()), ...(ours ? QUOTES : []), ...(discord ? theirs : [])];
  return all.length ? all : theirs;
};

// ---- no_middle_click_paste ----

window.addEventListener("mouseup", e => { if (e.button === 1 && on("no_middle_click_paste")) e.preventDefault(); });

// ---- client_theme ----

const tint = el("style");
document.head.append(tint);
const paint = () => {
  const { enabled, color, strength } = options("client_theme");
  if (!enabled || !/^#[0-9a-f]{6}$/i.test(color)) { tint.textContent = ""; return; }
  // Discord makes all its greys from these. White and black stay, so text stays readable.
  const grey = n => `--neutral-${n}: oklch(from hsl(var(--neutral-${n}-hsl)) l calc(min(l, 1 - l) * ${Math.min(strength, 100) / 250} * var(--ashcord-tinted)) var(--ashcord-hue));`;
  tint.textContent = `html:root { ${Array.from({ length: 100 }, (_, i) => grey(i + 1)).join("")} }`;
  const probe = el("i", { style: { color: `oklch(from ${color} l c h)` } });
  document.head.append(probe);
  const [, chroma, hue] = getComputedStyle(probe).color.match(/[\d.]+(?:e-?\d+)?/g).map(Number);
  probe.remove();
  document.documentElement.style.setProperty("--ashcord-hue", hue || 0);
  document.documentElement.style.setProperty("--ashcord-tinted", chroma < 0.02 ? 0 : 1);
};
paint();
subscribe(paint);

// ---- oneko ----

const cat = el("div", { ariaHidden: "true", textContent: "🐈", hidden: true, style: { position: "fixed", left: "0", top: "0", zIndex: "9999", fontSize: "28px", lineHeight: "1", pointerEvents: "none" } });
const paws = { x: 40, y: 40, toX: 40, toY: 40, frame: 0 };
const walk = () => {
  const dx = paws.toX - paws.x, dy = paws.toY - paws.y, far = Math.hypot(dx, dy);
  // It sits down next to the mouse, and nothing runs until the mouse moves again.
  if (far < 36 || cat.hidden) { cat.textContent = "🐈"; paws.frame = 0; return; }
  const step = Math.min(5, far);
  paws.x += dx / far * step;
  paws.y += dy / far * step;
  const hop = Math.abs(Math.sin(performance.now() / 70)) * 4;
  cat.style.transform = `translate(${paws.x - 14}px, ${paws.y - 14 - hop}px) scaleX(${dx > 0 ? -1 : 1})`;
  paws.frame = requestAnimationFrame(walk);
};
const follow = e => {
  paws.toX = e.clientX;
  paws.toY = e.clientY;
  paws.frame ||= requestAnimationFrame(walk);
};
const wake = () => {
  const go = on("oneko") && !matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (go === !cat.hidden) return;
  cat.hidden = !go;
  if (go) { document.body.append(cat); window.addEventListener("mousemove", follow, { passive: true }); }
  else window.removeEventListener("mousemove", follow);
};
onStart(() => { wake(); subscribe(wake); });
