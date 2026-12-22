
// ---- The "Ashcord" page in Discord's settings ----

patch(null, ".buildLayout().map(", /(\i)\.buildLayout\(\)(?=\.map\()/, "window.ashcord.settings($1)");
hook("settings", node => {
  const layout = node.buildLayout();
  if (node.key !== "$Root" || layout.some(s => s.key === "ashcord_section")) return layout;
  // Discord's kinds of nodes: 1 section, 2 sidebar item, 3 panel, 5 category, 19 custom.
  const page = [{ key: "ashcord_page", type: 19, Component: () => safe(Plugins, {}, "Ashcord's settings couldn't be shown."), useSearchTerms: () => ["Ashcord", "Plugins", ...data.list.map(p => p.name)] }];
  const section = {
    key: "ashcord_section", type: 1, useTitle: () => "Ashcord", buildLayout: () => [{
      key: "ashcord_plugins", type: 2, useTitle: () => "Plugins", icon: () => icon(PLUG), buildLayout: () => [{
        key: "ashcord_panel", type: 3, useTitle: () => "Ashcord Plugins", buildLayout: () => [{ key: "ashcord_category", type: 5, buildLayout: () => page }],
      }],
    }],
  };
  return [...layout.slice(0, 1), section, ...layout.slice(1)];
}, node => node.buildLayout(), true);

const PLUG = "M8 2h2v5h4V2h2v5h2v5a6 6 0 0 1-5 5.900V22h-2v-4.100A6 6 0 0 1 6 12V7h2V2Z";
const COG = "M10 2h4l.600 2.700 1.700.700 2.300-1.400 2.800 2.800-1.400 2.300.700 1.700L23 11.400v1.200l-2.300.600-.700 1.700 1.400 2.300-2.800 2.800-2.300-1.400-1.700.700L14 22h-4l-.600-2.700-1.700-.700L5.400 20l-2.800-2.800L4 14.900l-.700-1.700L1 12.600v-1.200l2.300-.600L4 9.100 2.600 6.800 5.400 4l2.300 1.400 1.700-.700L10 2Zm2 6a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z";

// What isn't clear from the setting's name and value alone.
const CHOICES = {
  "pin_dms.order": { last_message: "Latest message first", custom: "My own order" },
  "show_me_your_name.mode": { "user-nick": "Username, then nickname", "nick-user": "Nickname, then username", user: "Username only" },
  "auto_dnd_while_playing.status": { dnd: "Do Not Disturb", idle: "Idle", invisible: "Invisible" },
  "override_forum_defaults.layout": { list: "List", gallery: "Gallery" },
  "override_forum_defaults.sort_order": { activity: "Latest activity", created: "Creation date" },
  "message_logger.delete_style": { text: "Red text", overlay: "Red text and background" },
  "server_list_indicators.mode": { friends: "Online friends", servers: "Number of servers", both: "Both" },
  "no_server_emojis.mode": { unicode: "Only standard emoji", current: "Standard emoji and those of the server you're in" },
  "custom_rpc.kind": ["Playing", "Streaming", "Listening to", "Watching", "Competing in"],
};
const ROWS = { "text_replace.rules": { find: "", replace: "", regex: false }, "custom_rpc.buttons": { label: "", url: "" } };
const LABELS = {
  active: "On right now", auto_disable: "Turn off after one message", hide: "Always hide (names or application IDs, one per line)",
  always_show: "Never hide (names or application IDs, one per line)", names: "User ID and the name you want to see", tags: "Command name (without /) and its text",
  "music_rich_presence.username": "Your ListenBrainz user name", cache_size: "Messages to remember", write_log: "Also keep a log file (ashcord log shows it)",
  seconds: "Mark messages that took at least this many seconds", kind: "Kind", emoji_size: "Emoji size (pixels)",
  current_channel: "Also for the channel you have open", muted_channels: "Also for muted channels", messages: "Tint the text of messages too",
  member_list: "Also in the member list", keep_role_colors: "Only people without a role colour", zoom: "How many times bigger", close_others: "Opening a folder closes the others",
  count: "How many", limit: "How many play at once", multiplier: "Loudest volume (2 = 400%)", "image_zoom.size": "Size of the magnifying glass (pixels)", volume: "Volume (0 to 100)",
  replace_times: "Turn times you type, like `12:30`, into timestamps",
};
const label = (id, key) => LABELS[`${id}.${key}`] ?? LABELS[key] ?? key[0].toUpperCase() + key.slice(1).replaceAll("_", " ");
const HIDDEN = new Set(["enabled", "categories", "channels"]);

function Switch({ on, onChange, label }) {
  return h("button", { type: "button", role: "switch", "aria-checked": on, "aria-label": label, className: "ashcord-switch", onClick: () => onChange(!on) }, h("span"));
}
/** A text field that saves when you leave it. */
function Text({ value, onChange, many, ...props }) {
  const [text, setText] = React.useState(String(value));
  React.useEffect(() => setText(String(value)), [value]);
  return h(many ? "textarea" : "input", {
    ...props, value: text, onChange: e => setText(e.target.value), onBlur: () => { if (text !== String(value)) onChange(text); },
    onKeyDown: e => { if (e.key === "Enter" && !many) e.currentTarget.blur(); },
  });
}
/** A list of rows with a field for each key of `empty`. A new row is saved once something is in it. */
function Rows({ rows, empty, onChange, name }) {
  const [adding, setAdding] = React.useState(false);
  const all = adding ? [...rows, { ...empty }] : rows;
  const change = (i, key, value) => { setAdding(false); onChange(all.map((r, n) => (n === i ? { ...r, [key]: value } : r))); };
  return h("div", { className: "ashcord-rows" },
    all.map((row, i) => h("div", { key: i },
      Object.keys(empty).map(k => typeof empty[k] === "boolean"
        ? h("label", { key: k }, h("input", { type: "checkbox", checked: !!row[k], onChange: e => change(i, k, e.target.checked) }), label("", k))
        : h(Text, { key: k, type: "text", value: row[k] ?? "", placeholder: label("", k), "aria-label": `${name}, row ${i + 1}: ${label("", k)}`, onChange: v => change(i, k, v) })),
      h("button", { type: "button", className: "ashcord-action", onClick: () => { setAdding(false); onChange(rows.filter((_, n) => n !== i)); } }, "Remove"))),
    !adding && h("button", { type: "button", className: "ashcord-action", onClick: () => setAdding(true) }, "Add"));
}

function Option({ id, name }) {
  const value = options(id)[name], path = `${id}.${name}`, text = label(id, name);
  const save = v => set(id, { [name]: v });
  const field = control => h("label", { className: "ashcord-option" }, h("span", null, text), control);
  if (CHOICES[path]) {
    const numbers = Array.isArray(CHOICES[path]);
    return field(h("select", { value, onChange: e => save(numbers ? Number(e.target.value) : e.target.value) },
      Object.entries(CHOICES[path]).map(([v, t]) => h("option", { key: v, value: v }, t))));
  }
  if (typeof value === "boolean") return h("div", { className: "ashcord-option ashcord-line" }, h("span", null, text), h(Switch, { on: value, onChange: save, label: text }));
  if (typeof value === "number") return field(h(Text, { type: "number", min: 0, value, onChange: v => { if (/^\d+$/.test(v)) save(Number(v)); } }));
  if (typeof value === "string") return field(h(Text, { type: "text", value, onChange: save }));
  if (ROWS[path]) return h("div", { className: "ashcord-option" }, h("span", null, text), h(Rows, { rows: value, empty: ROWS[path], onChange: save, name: text }));
  if (Array.isArray(value)) return field(h(Text, { many: true, rows: 3, value: value.join("\n"), onChange: v => save(v.split("\n").map(l => l.trim()).filter(Boolean)) }));
  return h("div", { className: "ashcord-option" }, h("span", null, text), h(Rows, {
    rows: Object.entries(value).map(([name, text]) => ({ name, text })), empty: { name: "", text: "" }, name: text,
    onChange: rows => save(Object.fromEntries(rows.map(r => [r.name.trim(), r.text]))),
  }));
}

function Plugins() {
  useSettings();
  const [search, setSearch] = React.useState("");
  const [open, setOpen] = React.useState(null);
  const [reload, setReload] = React.useState(false);
  const words = search.toLowerCase().trim();
  const list = data.list.filter(p => `${p.name} ${p.about}`.toLowerCase().includes(words)).sort((a, b) => a.name.localeCompare(b.name));
  return h("div", { className: "ashcord-settings" },
    reload && h("div", { className: "ashcord-note", role: "status" }, "Some of your changes start working after a reload.",
      h("button", { type: "button", className: "ashcord-action", onClick: () => saving.then(() => location.reload()) }, "Reload Discord")),
    h("input", { type: "search", value: search, placeholder: "Search plugins", "aria-label": "Search plugins", onChange: e => setSearch(e.target.value) }),
    list.length === 0 && h("p", null, "No plugin matches that."),
    list.map(p => {
      const keys = Object.keys(options(p.id)).filter(k => !HIDDEN.has(k));
      return h("section", { key: p.id },
        h("div", { className: "ashcord-line" },
          h("div", null, h("h3", null, p.name), h("p", null, p.about),
            on(p.id) && !fits(p.id) && h("p", { className: "ashcord-broken" }, "Doesn't fit this version of Discord. It needs an Ashcord update.")),
          keys.length > 0 && button("options", `${p.name} settings`, COG, () => setOpen(open === p.id ? null : p.id), "ashcord-in-toolbar", { "aria-expanded": open === p.id }),
          h(Switch, { on: on(p.id), label: p.name, onChange: enabled => { set(p.id, { enabled }); if (p.reload) setReload(true); } })),
        open === p.id && keys.map(k => h(Option, { key: k, id: p.id, name: k })));
    }));
}

document.head.append(el("style", {}, `
  .ashcord-settings { display: flex; flex-direction: column; gap: 8px; color: var(--text-default, inherit); font-size: 14px; }
  .ashcord-settings section { padding: 14px 16px; border: 1px solid var(--border-subtle, #8884); border-radius: 8px; background: var(--card-background-default, #8881); }
  .ashcord-settings h3 { font-size: 16px; font-weight: 600; color: var(--text-strong, inherit); }
  .ashcord-settings p { margin-top: 2px; color: var(--text-muted, #949ba4); }
  .ashcord-settings p.ashcord-broken { color: var(--text-feedback-critical, #f23f42); }
  .ashcord-line { display: flex; align-items: center; gap: 12px; }
  .ashcord-line > :first-child { flex: 1; min-width: 0; }
  .ashcord-option { display: block; margin-top: 14px; }
  .ashcord-option.ashcord-line { display: flex; }
  .ashcord-option:not(.ashcord-line) > span { display: block; margin-bottom: 6px; }
  .ashcord-note { position: sticky; top: 0; z-index: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 16px; border-radius: 8px; background: #5865f2; color: #fff; }
  .ashcord-rows, .ashcord-rows > div { display: flex; gap: 8px; }
  .ashcord-rows { flex-direction: column; align-items: flex-start; }
  .ashcord-rows > div { align-self: stretch; align-items: center; }
  .ashcord-rows label { display: flex; align-items: center; gap: 4px; }
  .ashcord-switch { position: relative; flex: none; width: 40px; height: 24px; padding: 0; border-radius: 12px; background: #80848e; cursor: pointer; transition: background .15s; }
  .ashcord-switch > span { position: absolute; top: 3px; left: 3px; width: 18px; height: 18px; border-radius: 50%; background: #fff; transition: left .15s; }
  .ashcord-switch[aria-checked=true] { background: #5865f2; }
  .ashcord-switch[aria-checked=true] > span { left: 19px; }`));
