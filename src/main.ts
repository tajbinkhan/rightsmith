import { backend, type Action, type AppInfo, type Config, type MenuItem, type Place, type Snapshot } from "./backend";
import { glyph, h, render } from "./dom";

type Tab = "suggested" | "all" | "actions";

const PLACES: { id: Place; label: string }[] = [
  { id: "background", label: "Empty space" },
  { id: "folders", label: "Folders" },
  { id: "files", label: "Files" },
];
const ACTIONS: { action: Exclude<Action, "openApp">; name: string; about: string }[] = [
  { action: "newFile", name: "New File", about: "Creates an empty file in the folder" },
  { action: "copyPath", name: "Copy Path", about: "Copies the full path as text" },
  { action: "copyName", name: "Copy Name", about: "Copies just the name" },
];
/** Finder's own entries, to show where yours will sit. */
const FINDER_ITEMS: Record<Place, string[]> = {
  background: ["New Folder", "Get Info", "-", "View", "Sort By", "Show View Options"],
  folders: ["Open", "-", "Move to Trash", "-", "Get Info", "Rename", "Duplicate"],
  files: ["Open", "Open With", "-", "Move to Trash", "-", "Get Info", "Rename", "Duplicate"],
};
const SAMPLES = ["png", "pdf", "txt", "html", "js", "zip", "mp4"];

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const search = $<HTMLInputElement>("search");
const sample = $<HTMLSelectElement>("sample");

let state: Snapshot = {
  apps: [],
  config: { enabled: true, grouped: false, showIcons: true, items: [] },
  extension: "on",
};
let loaded = false;
let tab: Tab = "suggested";
let place: Place = "background";
let dragged: string | null = null;

// ---- Talking to Rust

let queue: Promise<unknown> = Promise.resolve();

/** Runs changes one after another, so quick clicks can't overwrite each other. */
function change(work: () => Promise<Config>) {
  queue = queue.then(async () => {
    try {
      state.config = await work();
    } catch (error) {
      toast(String(error));
    }
    draw();
  });
}

const edit = (apply: (config: Config) => void) =>
  change(() => {
    const next = structuredClone(state.config);
    apply(next);
    return backend.saveConfig(next);
  });

const editItem = (id: string, apply: (item: MenuItem) => void) =>
  edit((config) => {
    const item = config.items.find((item) => item.id === id);
    if (item) apply(item);
  });

function move(id: string, to: number) {
  edit(({ items }) => {
    const from = items.findIndex((item) => item.id === id);
    if (from < 0 || to < 0 || to >= items.length) return;
    items.splice(to, 0, ...items.splice(from, 1));
  });
}

let toastTimer = 0;
function toast(message: string) {
  $("toast").textContent = message;
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => ($("toast").textContent = ""), 5000);
}

const icons = new Map<string, Promise<string | null>>();
function appIcon(id: string): HTMLImageElement {
  const image = h("img", { alt: "", class: "icon" });
  if (!icons.has(id)) icons.set(id, backend.appIcon(id).catch(() => null));
  icons.get(id)!.then((url) => (url ? (image.src = url) : image.classList.add("blank")));
  return image;
}

const itemIcon = (item: MenuItem) =>
  item.action === "openApp" ? appIcon(item.id.slice("app:".length)) : glyph(item.action);

// ---- Library

function segment(label: string, pressed: boolean, key: string, onclick: () => void) {
  return h("button", { type: "button", "aria-pressed": String(pressed), "data-key": key, onclick }, label);
}

function libraryRow(id: string, icon: Node, name: string, about: string, add: () => void) {
  const added = state.config.items.some((item) => item.id === id);
  return h(
    "li",
    { class: "app" },
    icon,
    h("div", { class: "text" }, h("strong", {}, name), h("span", {}, about)),
    h(
      "button",
      {
        type: "button",
        class: added ? "add added" : "add",
        "data-key": `add:${id}`,
        "aria-label": added ? `Remove ${name} from the menu` : `Add ${name} to the menu`,
        onclick: () => (added ? edit((c) => (c.items = c.items.filter((item) => item.id !== id))) : add()),
      },
      added ? "Added" : "Add",
    ),
  );
}

const appRow = (app: AppInfo) =>
  libraryRow(`app:${app.id}`, appIcon(app.id), app.name, app.suggestion?.reason ?? app.path, () =>
    change(() => backend.addApp(app.id)),
  );

function drawLibrary() {
  const query = search.value.trim().toLowerCase();
  const suggested = state.apps
    .filter((app) => app.suggestion)
    .sort((a, b) => b.suggestion!.score - a.suggestion!.score || a.name.localeCompare(b.name));

  render(
    $("tabs"),
    segment(`Suggested ${suggested.length}`, !query && tab === "suggested", "tab:s", () => show("suggested")),
    segment(`All apps ${state.apps.length}`, !!query || tab === "all", "tab:a", () => show("all")),
    segment("Actions", !query && tab === "actions", "tab:x", () => show("actions")),
  );

  let rows: Node[];
  if (!query && tab === "actions") {
    rows = ACTIONS.map(({ action, name, about }) =>
      libraryRow(`action:${action}`, glyph(action), name, about, () => change(() => backend.addAction(action))),
    );
  } else {
    const list = query ? state.apps.filter((app) => app.name.toLowerCase().includes(query)) : tab === "all" ? state.apps : suggested;
    rows = list.map(appRow);
  }
  if (!rows.length) {
    const message = !loaded ? "Looking for your apps…" : query ? `No app matches “${search.value.trim()}”.` : "No suggestions yet. Pick any app from All apps.";
    rows = [h("li", { class: "empty" }, message)];
  }
  render($("library"), ...rows);
}

function show(next: Tab) {
  tab = next;
  search.value = "";
  $("library").scrollTop = 0;
  drawLibrary();
}

// ---- Preview

let previewRun = 0;
async function drawStage() {
  const run = ++previewRun;
  const { config } = state;
  let items = config.items.filter((item) => item.contexts[place]);
  let hidden = 0;
  if (place === "files") {
    const matching = new Set(await backend.itemsForFile(sample.value).catch(() => []));
    if (run !== previewRun) return; // a newer preview is already on its way
    hidden = items.filter((item) => !matching.has(item.id)).length;
    items = items.filter((item) => matching.has(item.id));
  }

  const mine = items.map((item) =>
    h("li", { class: "mine" }, config.showIcons && itemIcon(item), h("span", {}, item.label)),
  );
  const finder = FINDER_ITEMS[place].map((name) =>
    name === "-" ? h("li", { class: "line" }) : h("li", {}, h("span", {}, name)),
  );
  const target = { background: "Projects", folders: "Projects", files: `example.${sample.value}` }[place];
  const note = !config.enabled
    ? "Your items are hidden while the menu is off."
    : hidden
      ? `${hidden} hidden: ${hidden === 1 ? "it doesn’t" : "they don’t"} open .${sample.value} files.`
      : !mine.length && "Nothing of yours shows here yet.";

  render(
    $("stage"),
    h("div", { class: "target" }, h("div", { class: `shape ${place}` }), place !== "background" && h("span", {}, target)),
    h(
      "div",
      { class: "menus" },
      h(
        "ul",
        { class: "menu" },
        ...finder,
        config.enabled && !!mine.length && h("li", { class: "line" }),
        ...(!config.enabled || !mine.length
          ? []
          : config.grouped
            ? [h("li", { class: "mine open" }, h("span", {}, "My Actions"), h("i", {}, "›"))]
            : mine),
      ),
      config.enabled && config.grouped && !!mine.length && h("ul", { class: "menu sub" }, ...mine),
    ),
    !!note && h("p", { class: "note" }, note),
  );
}

// ---- Your items

function toggle(label: string, on: boolean, key: string, onchange: (on: boolean) => void, disabled = false) {
  return h(
    "label",
    { class: "chip" },
    h("input", {
      type: "checkbox",
      checked: on,
      disabled,
      "data-key": key,
      onchange: (event: Event) => onchange((event.target as HTMLInputElement).checked),
    }),
    h("span", {}, label),
  );
}

function textField(value: string, label: string, key: string, className: string, save: (value: string) => void) {
  return h("input", {
    type: "text",
    class: className,
    value,
    "aria-label": label,
    "data-key": key,
    spellcheck: "false",
    onchange: (event: Event) => save((event.target as HTMLInputElement).value),
    onkeydown: (event: KeyboardEvent) => event.key === "Enter" && (event.target as HTMLInputElement).blur(),
  });
}

function itemRow(item: MenuItem, index: number) {
  const installed = item.action !== "openApp" || state.apps.some((app) => `app:${app.id}` === item.id);
  const knowsTypes = item.types.length + item.extensions.length > 0;
  const row = h(
    "li",
    {
      class: "item",
      ondragover: (event: DragEvent) => {
        if (!dragged || dragged === item.id) return;
        event.preventDefault();
        row.classList.add("over");
      },
      ondragleave: () => row.classList.remove("over"),
      ondrop: (event: DragEvent) => {
        event.preventDefault();
        if (dragged) move(dragged, index);
      },
    },
    // Not a <button>: WebKit doesn't focus those on click, and the arrow keys need focus.
    h(
      "span",
      {
        role: "button",
        tabindex: "0",
        class: "grip",
        draggable: "true",
        "data-key": `grip:${item.id}`,
        "aria-label": `Move ${item.label}. Use the up and down arrow keys.`,
        ondragstart: (event: DragEvent) => {
          dragged = item.id;
          event.dataTransfer!.effectAllowed = "move";
          event.dataTransfer!.setData("text/plain", item.label);
          event.dataTransfer!.setDragImage(row, 12, 20);
        },
        ondragend: () => {
          dragged = null;
          row.classList.remove("over");
        },
        onkeydown: (event: KeyboardEvent) => {
          const step = { ArrowUp: -1, ArrowDown: 1 }[event.key];
          if (!step) return;
          event.preventDefault();
          move(item.id, index + step);
        },
      },
      glyph("grip"),
    ),
    itemIcon(item),
    h(
      "div",
      { class: "body" },
      textField(item.label, "Name in the menu", `label:${item.id}`, "label", (value) =>
        editItem(item.id, (next) => (next.label = value)),
      ),
      h(
        "div",
        { class: "chips" },
        !installed && h("span", { class: "missing" }, "Not installed"),
        ...PLACES.filter(({ id }) => !(item.terminal && id === "files") && !(item.action === "newFile" && id === "files")).map(
          ({ id, label }) =>
            toggle(label, item.contexts[id], `place:${id}:${item.id}`, (on) =>
              editItem(item.id, (next) => (next.contexts[id] = on)),
            ),
        ),
        item.contexts.files && knowsTypes && toggle("Only files it can open", item.onlyMatching, `match:${item.id}`, (on) =>
            editItem(item.id, (next) => (next.onlyMatching = on)),
          ),
        item.action === "newFile" &&
          textField(item.fileName ?? "", "Name for new files", `file:${item.id}`, "file-name", (value) =>
            editItem(item.id, (next) => (next.fileName = value)),
          ),
      ),
    ),
    h(
      "button",
      {
        type: "button",
        class: "remove",
        "aria-label": `Remove ${item.label}`,
        onclick: () => edit((config) => (config.items = config.items.filter((other) => other.id !== item.id))),
      },
      glyph("remove"),
    ),
  );
  return row;
}

function drawEditor() {
  const { config, extension } = state;
  render(
    $("contexts"),
    ...PLACES.map(({ id, label }) =>
      segment(label, place === id, `ctx:${id}`, () => {
        place = id;
        drawEditor();
      }),
    ),
  );
  sample.hidden = place !== "files";

  render(
    $("notice"),
    extension !== "on" &&
      h(
        "div",
        { class: "notice" },
        h("p", {}, "Finder isn’t showing your menu yet. Turn on the extension to use it."),
        h("button", { type: "button", class: "quiet", onclick: () => backend.openExtensionSettings().catch((e) => toast(String(e))) }, "Open Settings"),
        h("button", { type: "button", class: "primary", onclick: turnOn }, "Turn on"),
      ),
  );
  render(
    $("options"),
    h("h2", {}, "Your items"),
    toggle("Show in Finder", config.enabled, "opt:enabled", (on) => edit((c) => (c.enabled = on))),
    toggle("Icons", config.showIcons, "opt:icons", (on) => edit((c) => (c.showIcons = on))),
    toggle("One submenu", config.grouped, "opt:grouped", (on) => edit((c) => (c.grouped = on))),
  );
  render(
    $("items"),
    ...(config.items.length
      ? config.items.map(itemRow)
      : [h("li", { class: "empty" }, "Add an app from the left and it appears in the menu above.")]),
  );
  void drawStage();
}

async function turnOn() {
  try {
    state.extension = await backend.enableExtension();
    if (state.extension !== "on") toast("macOS didn’t turn it on. Use Open Settings and switch it on under Finder.");
  } catch (error) {
    toast(`Couldn’t turn it on: ${error}`);
  }
  drawEditor();
}

// ---- Start

function draw() {
  drawLibrary();
  drawEditor();
}

/** Also runs whenever the window comes forward, to notice newly installed apps. */
function refresh() {
  queue = queue.then(async () => {
    try {
      const next = await backend.scan();
      const changed = !loaded || JSON.stringify(next) !== JSON.stringify(state);
      state = next;
      loaded = true;
      if (changed) draw();
    } catch (error) {
      toast(`Couldn’t scan your apps: ${error}`);
    }
  });
}

sample.append(...SAMPLES.map((ext) => h("option", { value: ext }, `.${ext}`)));
sample.addEventListener("change", () => void drawStage());
search.addEventListener("input", drawLibrary);
window.addEventListener("focus", refresh);
window.addEventListener("keydown", (event) => {
  if (event.metaKey && event.key === "f") {
    event.preventDefault();
    search.select();
  }
});

draw();
refresh();
