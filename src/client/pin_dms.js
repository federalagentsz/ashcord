
// ---- pin_dms: sections in the DM list ----

const DEFAULT_COLOR = "#99aab5";
const SWATCHES = [
  "#1abc9c", "#2ecc71", "#3498db", "#9b59b6", "#e91e63", "#f1c40f", "#e67e22", "#e74c3c", "#95a5a6", "#607d8b",
  "#11806a", "#1f8b4c", "#206694", "#71368a", "#ad1457", "#c27c0e", "#a84300", "#992d22", "#979c9f", "#546e7a",
];

const pins = () => options("pin_dms");

function account() {
  try {
    return JSON.parse(storage.getItem("user_id_cache"));
  } catch {
    return null;
  }
}

function categories() {
  const user = account();
  if (!user) return [];
  // DMs pinned with an older Ashcord's /pin command.
  if (!pins().categories[user] && pins().channels?.length) {
    pins().categories[user] = [newCategory("Pinned", DEFAULT_COLOR, pins().channels)];
  }
  return pins().categories[user] ?? [];
}

const newCategory = (name, color, channels) =>
  ({ id: crypto.randomUUID(), name, color, collapsed: false, channels });

function save(next) {
  const user = account();
  if (user) set("pin_dms", { categories: { ...pins().categories, [user]: next }, channels: [] });
}

const edit = (id, change) => save(categories().map(c => (c.id === id ? { ...c, ...change } : c)));
const holding = channel => categories().find(c => c.channels.includes(channel));

/** `list` with `item` one place up (-1) or down (1), or null if it's already at the end. */
function moved(list, item, by) {
  const from = list.indexOf(item), to = from + by;
  if (from < 0 || to < 0 || to >= list.length) return null;
  const out = [...list];
  [out[from], out[to]] = [out[to], out[from]];
  return out;
}

/** The DM list as shown: each category's rows in turn, then the rest. `all` is Discord's own order. */
function layout(all, selected) {
  const cats = on("pin_dms") ? categories() : [];
  const pinned = new Set(cats.flatMap(c => c.channels));
  const ids = [], starts = [], counts = [];
  for (const c of cats) {
    let rows = pins().order === "custom"
      ? c.channels.filter(id => all.includes(id))
      : all.filter(id => c.channels.includes(id));
    // The open DM stays visible in a collapsed category.
    if (c.collapsed) rows = rows.filter(id => id === selected);
    starts.push(ids.length);
    counts.push(rows.length);
    ids.push(...rows);
  }
  starts.push(ids.length);
  const rest = all.filter(id => !pinned.has(id));
  counts.push(rest.length);
  ids.push(...rest);
  return { cats, ids, starts, counts };
}

/** Discord's DM list with a section for each category between the buttons on top and the DMs. */
function list(Base, parts) {
  class PinnedList extends Base {
    constructor(props) {
      super(props);
      const { renderRow, renderDM, renderSection, getRowHeight, getSectionHeight } = this;
      // Discord's sections are 0 (buttons) and 1 (DMs); here the DMs come after the categories.
      const at = (section, row) => {
        const { starts, counts } = this.props.pins;
        return row < counts[section - 1] ? starts[section - 1] + row : -1;
      };
      const none = () => this.props.privateChannelIds.length === 0;
      const gap = section => (section > 1 ? 16 : 0);
      const last = section => section > this.props.pins.cats.length;
      this.renderRow = e => {
        if (e.section === 0 || (last(e.section) && none())) return renderRow({ ...e, section: Math.min(e.section, 1) });
        const i = at(e.section, e.row);
        return i < 0 ? null : renderDM(1, i);
      };
      this.renderSection = e => {
        if (e.section === 0) return renderSection(e);
        const category = this.props.pins.cats[e.section - 1];
        const inner = category ? header(category, parts) : renderSection({ ...e, section: 1 });
        return h("div", { key: category?.id ?? "dms", style: { paddingTop: gap(e.section) } }, inner);
      };
      this.getRowHeight = (section, row) => {
        if (section === 0 || (last(section) && none())) return getRowHeight(Math.min(section, 1), row);
        const i = at(section, row);
        return i < 0 ? 0 : getRowHeight(1, i);
      };
      this.getSectionHeight = section => getSectionHeight(Math.min(section, 1)) + gap(section);
    }
    // A section without rows would lose its header, so an empty one gets a row of no height.
    pinSections(top) {
      return [top, ...this.props.pins.counts.map(n => Math.max(n, 1))];
    }
    scrollToChannel(id) {
      const { ids, starts, counts } = this.props.pins;
      const i = ids.indexOf(id);
      if (i < 0) return super.scrollToChannel(id);
      const s = starts.findIndex((start, n) => i >= start && i < start + counts[n]);
      this._list?.scrollToIndex({ section: s + 1, row: i - starts[s], padding: 8 });
    }
  }

  return function PinnedDms(props) {
    const { privateChannelIds: all, selectedChannelId: selected } = props;
    const now = useSettings();
    const user = account();
    const shown = React.useMemo(() => layout(all, selected), [all, selected, now, user]);
    return h(PinnedList, { ...props, privateChannelIds: shown.ids, pins: shown });
  };
}

function header(category, { Header, container, text }) {
  const { id, name, color, collapsed } = category;
  const toggle = () => edit(id, { collapsed: !collapsed });
  return h("div", {
    className: "ashcord-pins-header",
    role: "button",
    tabIndex: 0,
    "aria-expanded": !collapsed,
    style: { color },
    onClick: toggle,
    onKeyDown: e => {
      if (e.key !== "Enter" && e.key !== " ") return;
      e.preventDefault();
      toggle();
    },
    onContextMenu: e => ashcord.openMenu?.(e, () => categoryMenu(id)),
  }, h(Header, { className: container },
    h("span", { className: text, style: { color } }, name),
    h("svg", { width: 16, height: 16, viewBox: "0 0 24 24", "aria-hidden": true },
      h("path", { fill: "currentColor", d: "M9.3 5.3a1 1 0 0 0 0 1.4l5.29 5.3-5.3 5.3a1 1 0 1 0 1.42 1.4l6-6a1 1 0 0 0 0-1.4l-6-6a1 1 0 0 0-1.42 0Z" }))));
}

function moveItems(all, one, apply) {
  return [["up", "Move Up", -1], ["down", "Move Down", 1]].map(([id, label, by]) => {
    const next = moved(all, one, by);
    return next && item(id, label, () => apply(next));
  });
}

function categoryMenu(id) {
  const cats = categories();
  const category = cats.find(c => c.id === id);
  const { Menu, Group } = ui;
  return h(Menu, {
    navId: "ashcord-pins-category",
    "aria-label": "Pinned DMs category",
    onClose: closeMenu,
  },
    h(Group, null,
      item("edit", "Edit Category", () => categoryDialog(category)),
      ...moveItems(cats, category, save)),
    h(Group, null,
      item("delete", "Delete Category", () => save(categories().filter(c => c.id !== id)), { color: "danger" })));
}

function pinItem(channel) {
  const category = holding(channel);
  if (category) {
    const { id, channels } = category;
    return item("menu", "Pin DMs", undefined, {
      children: [
        item("unpin", "Unpin DM", () => edit(id, { channels: channels.filter(c => c !== channel) }), { color: "danger" }),
        ...(pins().order === "custom" ? moveItems(channels, channel, next => edit(id, { channels: next })) : []),
      ],
    });
  }
  const cats = categories();
  return item("menu", "Pin DMs", undefined, {
    children: [
      item("add", "Add Category", () => categoryDialog(null, channel), { color: "brand" }),
      cats.length > 0 && h(ui.Separator, { key: "line" }),
      ...cats.map(c => item(`to-${c.id}`, c.name, () => edit(c.id, { channels: [...c.channels, channel] }))),
    ],
  });
}

/** Create a category holding `channel`, or edit `category`. */
function categoryDialog(category, channel) {
  const name = el("input", { type: "text", id: "ashcord-pins-name", maxLength: 100, required: true, autocomplete: "off",
    value: category?.name ?? `Pin Category ${categories().length + 1}` });
  const color = el("input", { type: "color", id: "ashcord-pins-color", value: category?.color ?? DEFAULT_COLOR });
  const done = () => {
    const change = { name: name.value.trim() || "Pinned", color: color.value };
    if (category) edit(category.id, change);
    else save([...categories(), newCategory(change.name, change.color, [channel])]);
  };
  dialog(category ? "Edit Category" : "New Category", [
    el("label", { htmlFor: "ashcord-pins-name" }, "Name"), name,
    el("label", { htmlFor: "ashcord-pins-color" }, "Color"),
    el("div", { className: "ashcord-pins-colors" }, color,
      el("div", {}, SWATCHES.map(c => el("button", { type: "button", ariaLabel: c, style: { background: c }, onclick: () => { color.value = c; } })))),
  ], [["Cancel"], [category ? "Save" : "Create", done, "brand"]]);
  name.select();
}

document.head.append(el("style", {}, `
  .ashcord-pins-header { cursor: pointer; }
  .ashcord-pins-header svg { flex: none; transform: rotate(90deg); transition: transform .2s; }
  .ashcord-pins-header[aria-expanded=false] svg { transform: none; }
  .ashcord-pins-colors { display: flex; gap: 12px; }
  .ashcord-pins-colors > input { width: 64px; height: 52px; padding: 0; border: 0; background: none; cursor: pointer; }
  .ashcord-pins-colors > div { display: grid; grid-template-columns: repeat(10, 1fr); gap: 8px; flex: 1; }
  .ashcord-pins-colors button { height: 22px; border-radius: 4px; cursor: pointer; }`));

menu("pin_dms", ["user-context", "gdm-context"], () => ashcord.channel && pinItem(ashcord.channel));
menus.at(-1).before = ["close-dm", "leave-channel"];

// The DM list: swap its class for ours, and let that decide the sections.
patch("pin_dms", '"dm-quick-launcher"', /(class (\i) extends (\i)\.Component\{static getDerivedStateFromProps\(\w\)\{let\{children:\w,privateChannelIds:\w\}=\w;.*?jsxs\)\((\i\.\i),\{className:(\i\.\i),children:\[\(0,\i\.jsx\)\("span",\{className:(\i\.\i),.*?sections:)(\[(\i),Math\.max\(\i\.length,1\)\])(.*?\}\})(let \i=function\(\w\)\{let\{density:)/s,
  "$1this.pinSections?.($8)??$7$9$2=window.ashcord.list($2,{React:$3,Header:$4,container:$5,text:$6});$10");
hook("list", list, Base => Base, true);

// The menu of a DM in that list: remember which DM it's for.
patch("pin_dms", "PrivateChannel.renderAvatar", /,(\i)(\.isMultiUserDM\(\)\?\(0,\i\.\i\)\(\i,async)/, ",window.ashcord.next=$1.id,$1$2");
patch("pin_dms", 'type:"CONTEXT_MENU_OPEN"', /function \i\(\i,\i,\i,\i\)\{(?=if\(\i\.stopPropagation)/, "$&window.ashcord.opening();");
hook("opening", () => {
  ashcord.channel = ashcord.next;
  ashcord.next = null;
});

// Alt+Up/Down and Alt+Shift+Up/Down go through DMs in the order shown.
patch("pin_dms", "__OVERLAY__?s:[", /(\i=)(\i\.\i\.getPrivateChannelIds\(\))(,\i=__OVERLAY__\?)/, "$1window.ashcord.order($2)$3");
patch("pin_dms", ".P.GUILD_EVENT}", /\?(\i\.\i\.getPrivateChannelIds\(\))(:\(0,\i\.\i\)\(\i,\{withVoiceChannels:)/, "?window.ashcord.order($1)$2");
hook("order", all => layout(all, null).ids, all => all);
