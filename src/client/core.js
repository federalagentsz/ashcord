// Runs in Discord's window, before Discord's own code. `data` (see client.rs) holds the plugins' settings.
//
// Discord's code comes in thousands of small modules. Each one passes through `ashcord.module` the first
// time it's needed, and the patches below add calls to the hooks in these files. Everything a hook does is
// guarded: if one fails, Discord shows what it would have shown without it.

// Discord takes `localStorage` away from its page later. Only the account's ID is read from it.
const storage = window.localStorage;
const ashcord = window.ashcord = {};
const log = (...a) => console.error("[Ashcord]", ...a);

// ---- Patches ----

const patches = [];
/** In modules that contain `find`, replace `match` (`\i` = a minified name) with `change`. */
function patch(plugin, find, match, change) {
  patches.push({ plugin, find, match: new RegExp(match.source.replaceAll("\\i", "[A-Za-z_$][\\w$]*"), match.flags), change });
}

let need; // Discord's function that gives a module's exports.

ashcord.module = (modules, id, load) => {
  need ??= load;
  const original = modules[id];
  if (typeof original !== "function") return original;
  const source = Function.prototype.toString.call(original);
  let code = source;
  const used = patches.filter(p => source.includes(p.find));
  for (const p of used) {
    const next = code.replace(p.match, p.change);
    if (next !== code) p.fits = true;
    else if (!p.match.global) p.missed = true; // Those with `g` are for something in several modules.
    code = next;
  }
  const misfit = used.find(p => p.missed && !p.fits && !p.told && data.plugins[p.plugin]?.enabled);
  if (misfit) {
    misfit.told = true;
    log(`${misfit.plugin} doesn't fit this version of Discord (module ${id})`);
  }
  if (code === source) return original;
  let ours;
  try {
    ours = (0, eval)(`(${/^\d/.test(code) ? `function${code.slice(code.indexOf("("))}` : code})\n//# sourceURL=ashcord/${id}`);
  } catch (e) {
    log("changing module", id, e);
    return original;
  }
  return function (...args) {
    try {
      return ours.apply(this, args);
    } catch (e) {
      log("running module", id, e);
      return original.apply(this, args);
    }
  };
};

/** Whether all changes a plugin makes to Discord's code found their place (as far as that code has run). */
const fits = plugin => !patches.some(p => p.plugin === plugin && p.missed && !p.fits);

// ---- Discord's own parts ----

const once = f => { let v; return () => (v ??= f()); };

/** The exports of the first module whose code has all of `texts`. */
function find(...texts) {
  const id = Object.keys(need.m).find(id => {
    const code = Function.prototype.toString.call(need.m[id]);
    return texts.every(t => code.includes(t));
  });
  if (id === undefined) throw new Error(`nothing in Discord has ${texts.join(" and ")}`);
  return need(id);
}
const member = (exports, test) => Object.values(exports).find(v => { try { return v && test(v); } catch { return false; } });

const Stores = once(() => {
  const flux = find("static getAll(){return", "_mustEmitChanges");
  return [flux, ...Object.values(flux)].map(v => v?.Store ?? v).find(v => typeof v?.getAll === "function");
});
const stores = {};
const store = name => (stores[name] ??= Stores().getAll().find(s => s.getName() === name));
const flux = once(() => store("UserStore")._dispatcher);
const goTo = path => member(find("transitionTo - Transitioning to"), v => String(v).includes("transitionTo - Transitioning to"))(path);
const insertText = text => member(find('"ComponentDispatchUtils"'), v => v.dispatchToLastSubscribed)
  .dispatchToLastSubscribed("INSERT_TEXT", { rawText: text, plainText: text });

let React, h, Safe;
function start() {
  if (React) return;
  React = find("react.transitional.element", ".useSyncExternalStore=");
  h = React.createElement;
  Safe = class extends React.Component {
    state = {};
    static getDerivedStateFromError() { return { failed: true }; }
    componentDidCatch(e) { log(this.props.name, e); }
    render() { return this.state.failed ? this.props.instead ?? null : this.props.children; }
  };
}
let starting = [];
/** Run `f` when Discord first draws something of ours: by then all its stores are there. */
const onStart = f => starting.push(f);

/** A function that Discord's code calls, through a patch. If it fails, `instead` of the same arguments.
 *  `early`: it's called while Discord is still loading. */
function hook(name, f, instead = () => null, early = false) {
  ashcord[name] = (...args) => {
    try {
      start();
      if (!early && starting.length) {
        const all = starting;
        starting = [];
        all.forEach(f => { try { f(); } catch (e) { log(e); } });
      }
      return f(...args);
    } catch (e) {
      log(name, e);
      return instead(...args);
    }
  };
}
/** An element of `type` that shows nothing if it fails. */
const safe = (type, props, instead) => h(Safe, { key: `ashcord-${type.name}`, name: type.name, instead }, h(type, props));

/** What `get` returns, kept up to date with the named stores. */
function useStores(names, get) {
  const [, again] = React.useReducer(n => n + 1, 0);
  const now = get();
  const last = React.useRef();
  last.current = { get, seen: JSON.stringify(now) };
  React.useEffect(() => {
    const check = () => { if (JSON.stringify(last.current.get()) !== last.current.seen) again(); };
    names.forEach(n => store(n).addReactChangeListener(check));
    return () => names.forEach(n => store(n).removeReactChangeListener(check));
  }, []);
  return now;
}

// ---- Settings ----

let version = 0;
const listeners = new Set();
const subscribe = f => (listeners.add(f), () => listeners.delete(f));
function changed() {
  version++;
  listeners.forEach(f => f());
}
const useSettings = () => React.useSyncExternalStore(subscribe, () => version);
const options = id => data.plugins[id];
const on = id => options(id).enabled;

const send = (method, path, body) => fetch(`/ashcord/${path}`, {
  method,
  headers: { "Content-Type": "application/json" },
  body: body && JSON.stringify(body),
}).then(r => { if (!r.ok) throw new Error(`Ashcord answered ${r.status}`); return r; });

let saving = Promise.resolve(), unsaved = 0;
/** Change settings of a plugin, here and in Ashcord's config file. */
function set(id, change) {
  Object.assign(options(id), change);
  changed();
  unsaved++;
  // One after another, so an older change can't land last.
  saving = saving
    .then(() => send("PUT", "plugin", { id, set: change }))
    .catch(e => dialog("Your change couldn't be saved", [el("p", {}, `${e.message}. Is Ashcord still running?`)]))
    .finally(() => unsaved--);
}
// The tray, the command line or an editor may have changed them meanwhile.
window.addEventListener("focus", () => {
  send("GET", "settings").then(r => r.json()).then(plugins => {
    if (unsaved || JSON.stringify(plugins) === JSON.stringify(data.plugins)) return;
    data.plugins = plugins;
    changed();
  }).catch(() => {});
});

// ---- Things to look at ----

/** An HTML element. Text goes in as text, never as HTML. */
function el(tag, props, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(props ?? {})) {
    if (k === "style") Object.assign(node.style, v);
    else if (k.includes("-")) node.setAttribute(k, v);
    else node[k] = v;
  }
  node.append(...children.flat().filter(c => c != null && c !== false));
  return node;
}

/** A dialog. `buttons`: [label, action, kind]; an action that returns false keeps it open. */
function dialog(title, content, buttons = [["Close"]], wide) {
  const heading = el("h1", { id: "ashcord-title" }, title);
  const box = el("dialog", { className: wide ? "ashcord-dialog ashcord-wide" : "ashcord-dialog", "aria-labelledby": "ashcord-title" });
  const press = action => { if (action?.() !== false) box.close(); };
  const main = buttons.at(-1);
  box.append(el("form", { onsubmit: e => { e.preventDefault(); press(main[1]); } },
    heading,
    el("div", { className: "ashcord-body" }, ...content),
    el("footer", {}, buttons.map(b => el("button", {
      type: b === main ? "submit" : "button",
      className: b[2] ?? "",
      onclick: b === main ? null : () => press(b[1]),
    }, b[0])))));
  // Discord would act on the keys and clicks too: move to the chat box, close menus.
  for (const e of ["keydown", "keypress", "keyup", "paste", "mousedown", "contextmenu"]) {
    box.addEventListener(e, ev => ev.stopPropagation());
  }
  box.addEventListener("click", e => { if (e.target === box) box.close(); });
  box.onclose = () => box.remove();
  document.body.append(box);
  box.showModal();
  return box;
}

const copy = text => navigator.clipboard.writeText(text);

/** An icon from one or more SVG paths, 24×24. */
const icon = (d, size = 20) => h("svg", { width: size, height: size, viewBox: "0 0 24 24", fill: "currentColor", "aria-hidden": true },
  [d].flat().map((p, i) => h("path", { key: i, d: p, fillRule: "evenodd" })));

const button = (key, label, d, onClick, className, more) => h("button", {
  key: `ashcord-${key}`, type: "button", className: `ashcord-button ${className}`, "aria-label": label, title: label, onClick, ...more,
}, icon(d));

// ---- Menus ----

let ui;
/** Discord's menu parts, once its menu code has run: they only work in menus as Discord's own types. */
ashcord.menuParts = parts => { ui = parts; };
const item = (id, label, action, more) => h(ui.Item, { key: id, id: `ashcord-${id}`, label, action, ...more });

const menus = [];
/** `make(target)` gives items for the menus named in `ids`; `target` has the props of Discord's menu. */
const menu = (plugin, ids, make) => menus.push({ plugin, ids, make });

/** `node` with `extra` before the item with one of `ids`, or null if it has none of them. */
function insert(node, extra, ids) {
  if (Array.isArray(node)) {
    for (let i = 0; i < node.length; i++) {
      const found = insert(node[i], extra, ids);
      if (found) return [...node.slice(0, i), found, ...node.slice(i + 1)];
    }
    return null;
  }
  if (!React.isValidElement(node)) return null;
  if (ids.includes(node.props.id)) return [extra, node];
  if (node.type !== ui.Group && node.type !== React.Fragment) return null;
  const found = insert(node.props.children, extra, ids);
  return found && React.cloneElement(node, { children: found });
}

// Every menu says what it's for in the arguments of the component around it.
patch(null, 'navId:"', /navId:(?=")/g, "ashcordTarget:arguments[0],navId:");
patch(null, "MESSAGE_MENU_TIME_TO_CLOSE", /navId:(?=\i,onClose:\i,"aria-label")/, "ashcordTarget:arguments[0],navId:");
patch(null, "Menu API only allows Items", // The component that draws them, and the kinds of things in them.
  /function (\i)\((\i)\)\{(let\{navId:\i,variant:.*?\.type===(\i\.\i)\)return \i\.push\(\{type:"separator",navigable:!1\}\),\i;if\(\i\.type===(\i\.\i)\)\{.{0,250}?\i\.type===(\i\.\i)\)return)/s,
  "window.ashcord.menuParts({Menu:$1,Separator:$4,Group:$5,Item:$6});function $1($2){$2=window.ashcord.menu($2);$3");
hook("menu", props => {
  const target = props.ashcordTarget ?? {};
  let { children } = props;
  const added = [];
  for (const m of menus) {
    if (!m.ids.includes(props.navId) || !on(m.plugin)) continue;
    let extra;
    try {
      extra = [m.make(target, props.navId)].flat().filter(Boolean);
    } catch (e) {
      log(m.plugin, e);
      continue;
    }
    if (m.before && extra.length) {
      const found = insert(children, extra, m.before);
      if (found) { children = found; continue; }
    }
    added.push(...extra);
  }
  if (!added.length) return children === props.children ? props : { ...props, children };
  // Above the last group, where Discord has its "Copy ID" items.
  const list = React.Children.toArray(children);
  list.splice(Math.max(list.length - 1, 1), 0, h(ui.Group, { key: "ashcord" }, added));
  return { ...props, children: list };
}, props => props);

// Opening a menu of our own.
patch(null, 'type:"CONTEXT_MENU_OPEN"', /function (\i)\(\i,\i,\i,\i\)\{(?=if\(\i\.stopPropagation)/, "window.ashcord.openMenu=$1;$&");
const closeMenu = () => flux().dispatch({ type: "CONTEXT_MENU_CLOSE" });

// ---- Style ----

document.head.append(el("style", {}, `
  .ashcord-dialog { width: min(480px, 92vw); padding: 0; border: 1px solid var(--border-subtle, #8884); border-radius: 12px;
    background: var(--modal-background, var(--background-surface-high, #242429)); color: var(--text-default, #dfe0e2);
    font: 16px/1.35 var(--font-primary, sans-serif); user-select: text; }
  .ashcord-wide { width: min(760px, 92vw); }
  .ashcord-dialog::backdrop { background: #000a; }
  .ashcord-dialog form { display: flex; flex-direction: column; max-height: 82vh; box-sizing: border-box; padding: 24px; }
  .ashcord-dialog h1 { font-size: 20px; font-weight: 600; margin-bottom: 4px; overflow-wrap: anywhere; }
  .ashcord-body { overflow: auto; min-height: 0; }
  .ashcord-body > p, .ashcord-body li { margin: 8px 0; overflow-wrap: anywhere; }
  .ashcord-body h2, .ashcord-dialog label { display: block; margin: 20px 0 8px; font-size: 15px; font-weight: 600; }
  .ashcord-body pre { margin: 0; padding: 12px; border-radius: 8px; background: var(--background-code, #0003); white-space: pre-wrap;
    overflow-wrap: anywhere; font: 14px/1.4 var(--font-code, monospace); }
  .ashcord-body dl { display: grid; grid-template-columns: max-content 1fr; gap: 6px 16px; margin: 12px 0; }
  .ashcord-body dt { color: var(--text-muted, #949ba4); }
  .ashcord-body a { color: var(--text-link, #00a8fc); }
  .ashcord-body input:not([type=color]):not([type=checkbox]), .ashcord-body select, .ashcord-settings input:not([type=checkbox]), .ashcord-settings select, .ashcord-settings textarea {
    box-sizing: border-box; width: 100%; padding: 10px; border: 1px solid var(--input-border-default, #8886); border-radius: 8px;
    background: var(--input-background-default, #0003); color: inherit; font: inherit; color-scheme: inherit; }
  .ashcord-dialog footer { display: flex; justify-content: flex-end; gap: 8px; margin-top: 24px; }
  .ashcord-dialog footer button, .ashcord-settings .ashcord-action { padding: 9px 18px; border-radius: 8px; background: #8883; color: inherit; font: inherit; font-weight: 500; cursor: pointer; }
  .ashcord-dialog footer .brand { background: #5865f2; color: #fff; }
  .ashcord-dialog :focus-visible, .ashcord-settings :focus-visible, .ashcord-button:focus-visible, .ashcord-profile button:focus-visible { outline: 2px solid #00a8fc; outline-offset: 2px; }
  .theme-dark .ashcord-dialog, .theme-dark .ashcord-settings, .theme-darker .ashcord-dialog, .theme-midnight .ashcord-dialog { color-scheme: dark; }
  .ashcord-button { display: inline-flex; align-items: center; justify-content: center; flex: none; padding: 0; background: none;
    color: var(--interactive-icon-default, var(--interactive-normal, #b5bac1)); cursor: pointer; border-radius: 6px; }
  .ashcord-button:hover { color: var(--interactive-icon-hover, var(--interactive-hover, #fff)); }
  .ashcord-button.ashcord-active { color: var(--status-danger, #f23f42); }`));
