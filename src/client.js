// Runs in Discord's window, before Discord's own code: pinned DM sections (Vencord: PinDMs).
// Ashcord adds this script to Discord's page, and calls to it into Discord's code (see client.rs).
(() => {
  "use strict";
  const data = /*DATA*/null;
  // Discord takes `localStorage` away from its page later. Only the account's ID is read from it.
  const storage = window.localStorage;
  const DEFAULT_COLOR = "#99aab5";
  const SWATCHES = [
    "#1abc9c", "#2ecc71", "#3498db", "#9b59b6", "#e91e63", "#f1c40f", "#e67e22", "#e74c3c", "#95a5a6", "#607d8b",
    "#11806a", "#1f8b4c", "#206694", "#71368a", "#ad1457", "#c27c0e", "#a84300", "#992d22", "#979c9f", "#546e7a",
  ];

  let React, h;
  let version = 0;
  const listeners = new Set();
  const subscribe = f => (listeners.add(f), () => listeners.delete(f));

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
    if (!data.categories[user] && data.channels?.length) {
      data.categories[user] = [newCategory("Pinned", DEFAULT_COLOR, data.channels)];
    }
    return data.categories[user] ?? [];
  }

  const newCategory = (name, color, channels) =>
    ({ id: crypto.randomUUID(), name, color, collapsed: false, channels });

  let saving = Promise.resolve();
  function save(next) {
    const user = account();
    if (!user) return;
    data.categories[user] = next;
    data.channels = [];
    version++;
    listeners.forEach(f => f());
    // One after another, so an older save can't land last.
    saving = saving
      .then(() => fetch("/ashcord/pin-dms", {
        method: "PUT",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ user, categories: next }),
      }))
      .then(r => { if (!r.ok) throw new Error(`Ashcord answered ${r.status}`); })
      .catch(e => alert(`Your pinned DMs couldn't be saved. (${e.message})`));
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
    const cats = categories();
    const pinned = new Set(cats.flatMap(c => c.channels));
    const ids = [], starts = [], counts = [];
    for (const c of cats) {
      let rows = data.order === "custom"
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
    React = parts.React;
    h = React.createElement;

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
      const now = React.useSyncExternalStore(subscribe, () => version);
      const user = account();
      const pins = React.useMemo(() => layout(all, selected), [all, selected, now, user]);
      return h(PinnedList, { ...props, privateChannelIds: pins.ids, pins });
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

  const item = (id, label, action, more) =>
    h(ashcord.ui.Item, { key: id, id: `ashcord-pins-${id}`, label, action, ...more });

  function moveItems(all, one, apply) {
    return [["up", "Move Up", -1], ["down", "Move Down", 1]].map(([id, label, by]) => {
      const next = moved(all, one, by);
      return next && item(id, label, () => apply(next));
    });
  }

  function categoryMenu(id) {
    const cats = categories();
    const category = cats.find(c => c.id === id);
    const { Menu, Group } = ashcord.ui;
    return h(Menu, {
      navId: "ashcord-pins-category",
      "aria-label": "Pinned DMs category",
      onClose: () => ashcord.flux.dispatch({ type: "CONTEXT_MENU_CLOSE" }),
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
          ...(data.order === "custom" ? moveItems(channels, channel, next => edit(id, { channels: next })) : []),
        ],
      });
    }
    const cats = categories();
    return item("menu", "Pin DMs", undefined, {
      children: [
        item("add", "Add Category", () => categoryDialog(null, channel), { color: "brand" }),
        cats.length > 0 && h(ashcord.ui.Separator, { key: "line" }),
        ...cats.map(c => item(`to-${c.id}`, c.name, () => edit(c.id, { channels: [...c.channels, channel] }))),
      ],
    });
  }

  /** `node` with `extra` before the "Close DM" or "Leave Group" item, or null if it has neither. */
  function insert(node, extra) {
    if (Array.isArray(node)) {
      for (let i = 0; i < node.length; i++) {
        const found = insert(node[i], extra);
        if (found) return [...node.slice(0, i), found, ...node.slice(i + 1)];
      }
      return null;
    }
    if (!React.isValidElement(node)) return null;
    if (node.props.id === "close-dm" || node.props.id === "leave-channel") return [extra, node];
    if (node.type !== ashcord.ui.Group && node.type !== React.Fragment) return null;
    const found = insert(node.props.children, extra);
    return found && React.cloneElement(node, { children: found });
  }

  /** Create a category holding `channel`, or edit `category`. */
  function categoryDialog(category, channel) {
    const dialog = document.createElement("dialog");
    dialog.className = "ashcord-pins-dialog";
    dialog.setAttribute("aria-labelledby", "ashcord-pins-title");
    dialog.innerHTML = `
      <form method="dialog">
        <h1 id="ashcord-pins-title"></h1>
        <label for="ashcord-pins-name">Name</label>
        <input id="ashcord-pins-name" type="text" maxlength="100" required autocomplete="off">
        <label for="ashcord-pins-color">Color</label>
        <div class="ashcord-pins-colors">
          <input id="ashcord-pins-color" type="color">
          <div></div>
        </div>
        <footer>
          <button type="button">Cancel</button>
          <button type="submit" value="save"></button>
        </footer>
      </form>`;
    const $ = s => dialog.querySelector(s);
    const name = $("#ashcord-pins-name"), color = $("#ashcord-pins-color");
    $("h1").textContent = category ? "Edit Category" : "New Category";
    $("[type=submit]").textContent = category ? "Save" : "Create";
    name.value = category?.name ?? `Pin Category ${categories().length + 1}`;
    color.value = category?.color ?? DEFAULT_COLOR;
    for (const c of SWATCHES) {
      const b = document.createElement("button");
      b.type = "button";
      b.style.background = c;
      b.ariaLabel = c;
      b.onclick = () => { color.value = c; };
      $(".ashcord-pins-colors div").append(b);
    }
    $("footer [type=button]").onclick = () => dialog.close();
    // Discord would act on the keys and clicks too: move to the chat box, close menus.
    for (const e of ["keydown", "keypress", "keyup", "paste", "mousedown"]) {
      dialog.addEventListener(e, ev => ev.stopPropagation());
    }
    dialog.onclose = () => {
      dialog.remove();
      if (dialog.returnValue !== "save") return;
      const change = { name: name.value.trim() || "Pinned", color: color.value };
      if (category) edit(category.id, change);
      else save([...categories(), newCategory(change.name, change.color, [channel])]);
    };
    document.body.append(dialog);
    dialog.showModal();
    name.select();
  }

  const style = document.createElement("style");
  style.textContent = `
    .ashcord-pins-header { cursor: pointer; }
    .ashcord-pins-header svg { flex: none; transform: rotate(90deg); transition: transform .2s; }
    .ashcord-pins-header[aria-expanded=false] svg { transform: none; }
    .ashcord-pins-dialog { width: 440px; padding: 24px; border: 1px solid var(--border-subtle, #8884); border-radius: 12px;
      background: var(--modal-background, var(--background-surface-high, #242429)); color: var(--text-default, #dfe0e2);
      font: 16px/1.3 var(--font-primary, sans-serif); }
    .ashcord-pins-dialog::backdrop { background: #000a; }
    .ashcord-pins-dialog h1 { font-size: 20px; font-weight: 600; }
    .ashcord-pins-dialog label { display: block; margin: 20px 0 8px; font-weight: 500; }
    .ashcord-pins-dialog [type=text] { box-sizing: border-box; width: 100%; padding: 10px; border: 1px solid var(--input-border-default, #8886);
      border-radius: 8px; background: var(--input-background-default, #0003); color: inherit; font: inherit; }
    .ashcord-pins-colors { display: flex; gap: 12px; }
    .ashcord-pins-colors > input { width: 64px; height: 52px; padding: 0; border: 0; background: none; cursor: pointer; }
    .ashcord-pins-colors > div { display: grid; grid-template-columns: repeat(10, 1fr); gap: 8px; flex: 1; }
    .ashcord-pins-colors button { height: 22px; border-radius: 4px; cursor: pointer; }
    .ashcord-pins-dialog footer { display: flex; justify-content: flex-end; gap: 8px; margin-top: 28px; }
    .ashcord-pins-dialog footer button { padding: 9px 18px; border-radius: 8px; background: #8883; color: inherit; font: inherit; font-weight: 500; cursor: pointer; }
    .ashcord-pins-dialog footer [type=submit] { background: #5865f2; color: #fff; }
    .ashcord-pins-dialog :focus-visible { outline: 2px solid #00a8fc; outline-offset: 2px; }`;
  document.head.append(style);

  // Set by the calls in Discord's code: `ui`, `flux`, `openMenu`, and `next` (the DM whose menu opens next).
  const ashcord = window.ashcord = {
    list,
    order: ids => layout(ids).ids,
    opening() {
      ashcord.channel = ashcord.next;
      ashcord.next = null;
    },
    menu(props) {
      if (!ashcord.channel || !React || !["user-context", "gdm-context"].includes(props.navId)) return props;
      const extra = pinItem(ashcord.channel);
      const children = insert(props.children, extra) ?? [props.children, h(ashcord.ui.Group, { key: "ashcord" }, extra)];
      return { ...props, children };
    },
  };
})();
