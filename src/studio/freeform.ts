// The Freeform tab: people make their own slides with their own layout
// and layers.
//
// A freeform set is kept in the library's freeform/ folder and has pages.
// Each page has a background (a colour, or a picture or video) and layers:
// text boxes, pictures, shapes and YouTube videos, each a box on the
// 1920 × 1080 screen that can be dragged, resized, made see-through and
// moved forward or back. A set goes in the order of service like a hymn
// (Put here), and each page is one slide.
//
// The editor saves a moment after each change. Previews never play a
// YouTube video; only the sanctuary screen does, and it needs the internet.

import { ask, open } from "@tauri-apps/plugin-dialog";
import {
  api,
  type Align,
  type FreeformPage,
  type FreeformSet,
  type FreeformSummary,
  type Layer,
  type OutputContent,
  type PageBackground,
  type ShapeKind,
  type Vertical,
} from "../shared/api";
import { fileUrl, Stage, STAGE_HEIGHT, STAGE_WIDTH } from "../shared/render";
import { plainRich } from "../shared/rich";
import { ctx } from "./context";
import { h } from "./dom";
import { centred, snapToMiddle } from "./default-layout";
import { draggable } from "./drag";
import { fontSelect } from "./fonts";
import { richEditor } from "./rich-editor";
import { fullPath, pickFile } from "./look";
import { slideList } from "./slide-list";
import { MAX_PT, MIN_CHOSEN_PT, ptToPx, pxToPt, smallSizeWarning } from "./text-style";

let sets: FreeformSummary[] = [];
/** The file of the set open in the editor, or null. */
let editingFile: string | null = null;
let set: FreeformSet | null = null;
let pageIndex = 0;
let selectedLayer: string | null = null;
let saveTimer: number | undefined;
/** True while the editor holds the announcement pages (Announcements tab). */
let editingAnnouncements = false;
/** The announcements background from Settings, for pages that use it. */
let usualBackground: string | null = null;

export async function reloadFreeform() {
  try {
    sets = await api.listFreeform();
  } catch (e) {
    ctx.fail(e);
  }
  ctx.changed();
}

/** "a", "a and b", "a, b and c". */
function listOf(names: string[]): string {
  return names.length <= 1 ? (names[0] ?? "") : `${names.slice(0, -1).join(", ")} and ${names[names.length - 1]}`;
}

function newId(): string {
  const bytes = new Uint8Array(8);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

/** The 11-character video id in a YouTube link, for the preview's label
 * (the app checks the link again before it goes on the screen). */
export function youtubeId(url: string): string | null {
  const m = url
    .trim()
    .match(/^(?:https?:\/\/)?(?:www\.|m\.)?(?:youtube(?:-nocookie)?\.com\/(?:watch\?(?:.*&)?v=|embed\/|shorts\/|live\/)|youtu\.be\/)([A-Za-z0-9_-]{11})(?:[?&#/]|$)/);
  return m?.[1] ?? null;
}

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, Math.round(v)));

function page(): FreeformPage | null {
  return set?.pages[pageIndex] ?? null;
}

function layer(): Layer | null {
  return page()?.layers.find((l) => l.id === selectedLayer) ?? null;
}

function scheduleSave() {
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => void saveNow(), 400);
}

async function saveNow() {
  window.clearTimeout(saveTimer);
  saveTimer = undefined;
  if (!set) return;
  try {
    if (editingAnnouncements) await api.saveAnnouncements(set);
    else if (editingFile) await api.saveFreeform(editingFile, set);
  } catch (e) {
    ctx.fail(e);
  }
}

// ---------- the list ----------

async function createSet() {
  try {
    const made = await api.createFreeform("New slides");
    await reloadFreeform();
    await openEditor(made.file);
  } catch (e) {
    ctx.fail(e);
  }
}

let importing = false;

/** Brings in a PowerPoint file as freeform slides that can be changed. */
async function importPptx() {
  if (importing) return;
  const picked = await open({
    multiple: false,
    title: "Choose a PowerPoint file",
    filters: [{ name: "PowerPoint", extensions: ["pptx", "ppsx", "potx"] }],
  });
  const path = typeof picked === "string" ? picked : null;
  if (!path) return;
  importing = true;
  try {
    ctx.say(`Bringing in ${path.split(/[\\/]/).pop() ?? "the slides"}…`);
    const made = await api.importPptx(path);
    await reloadFreeform();
    await ctx.select({ kind: "freeform", file: made.file });
    const pages = `${made.pages} slide${made.pages === 1 ? "" : "s"}`;
    ctx.say(
      made.leftOut
        ? `Brought in "${made.title}": ${pages}. Left out: ${made.leftOut}. Press Edit to check them.`
        : `Brought in "${made.title}": ${pages}. Press Edit to check them and change anything.`,
    );
  } catch (e) {
    ctx.fail(e);
  } finally {
    importing = false;
  }
}

async function copySet(file: string) {
  const s = sets.find((x) => x.file === file);
  try {
    const copy = await api.duplicateFreeform(file, `${s?.title ?? "Slides"} copy`);
    await reloadFreeform();
    await ctx.select({ kind: "freeform", file: copy.file });
    ctx.say(`Made "${copy.title}". Press Edit to change it or its name.`);
  } catch (e) {
    ctx.fail(e);
  }
}

async function deleteSet(file: string) {
  const s = sets.find((x) => x.file === file);
  const name = s?.title ?? file;
  let uses: string[] = [];
  try {
    uses = await api.itemUses({ kind: "freeform", file });
  } catch (e) {
    ctx.fail(e);
    return;
  }
  const inUse = uses.length > 0 ? `\n\nThey are in ${listOf(uses)}. Deleting them also takes them out of ${uses.length === 1 ? "it" : "those"}; the part stays, with nothing in it.` : "";
  const sure = await ask(`Delete the freeform slides "${name}"? Pictures they used stay in the library. This can't be undone.${inUse}`, {
    title: uses.length > 0 ? "These slides are in a schedule" : "Delete freeform slides",
    kind: "warning",
    okLabel: "Delete",
    cancelLabel: "Keep them",
  });
  if (!sure) return;
  try {
    await api.deleteFreeform(file);
    const sel = ctx.selection?.item;
    if (sel?.kind === "freeform" && sel.file === file) ctx.selection = null;
    ctx.say(uses.length > 0 ? `Deleted "${name}" and took it out of ${listOf(uses)}.` : `Deleted "${name}".`, "ok");
    await reloadFreeform();
    if (uses.length > 0) await ctx.reloadSchedule();
  } catch (e) {
    ctx.fail(e);
  }
}

async function openEditor(file: string) {
  await leaveAnnouncements();
  try {
    set = await api.getFreeform(file);
    editingFile = file;
    pageIndex = 0;
    selectedLayer = null;
    await ctx.select({ kind: "freeform", file });
    buildEditor();
    ctx.changed();
  } catch (e) {
    ctx.fail(e);
  }
}

async function closeEditor() {
  await saveNow();
  const file = editingFile;
  editingFile = null;
  set = null;
  await reloadFreeform();
  if (file) await ctx.select({ kind: "freeform", file });
}

// ---------- the editor ----------

const editor = h("div", { class: "detail freeform-editor" });
const titleInput = h("input", { type: "text", class: "freeform-title", "aria-label": "Name" }) as HTMLInputElement;
const pagesHost = h("div", { class: "row wrap freeform-pages" });
const canvasHost = h("div", { class: "layout-preview freeform-canvas" });
const overlay = h("div", { class: "layout-overlay" });
const guideX = h("div", { class: "layout-guide across", hidden: true });
const guideY = h("div", { class: "layout-guide down", hidden: true });
const layersHost = h("div", { class: "freeform-layers" });
const propsHost = h("div", { class: "freeform-props" });
let stage: Stage | null = null;

titleInput.addEventListener("change", async () => {
  if (!editingFile || !set) return;
  const title = titleInput.value.trim();
  if (!title) {
    titleInput.value = set.title;
    return;
  }
  try {
    await saveNow();
    const renamed = await api.renameFreeform(editingFile, title);
    set.title = renamed.title;
    await reloadFreeform();
  } catch (e) {
    ctx.fail(e);
  }
});

function buildEditor() {
  if (!set) return;
  titleInput.value = set.title;
  if (!stage) {
    canvasHost.append(overlay);
    stage = new Stage(canvasHost, true);
    new ResizeObserver(placeBoxes).observe(canvasHost);
    overlay.addEventListener("pointerdown", (e) => {
      if (e.target === overlay) {
        selectedLayer = null;
        drawAll();
      }
    });
  }
  const add = (label: string, title: string, f: () => void | Promise<void>) =>
    h("button", { class: "btn small", title, onclick: () => void f() }, label);
  const head = editingAnnouncements
    ? h(
        "div",
        { class: "card-head" },
        h("strong", {}, "Announcements"),
        h(
          "button",
          {
            class: "btn primary",
            title: "Show this page on the screen now",
            onclick: async () => {
              await saveNow();
              await ctx.goLive({ kind: "announcements" }, pageIndex);
            },
          },
          "Show this page",
        ),
      )
    : h(
        "div",
        { class: "card-head" },
        h("label", { class: "inline" }, "Name ", titleInput),
        h("button", { class: "btn primary", onclick: () => void closeEditor() }, "Done"),
      );
  editor.replaceChildren(
    head,
    pagesHost,
    h(
      "div",
      { class: "row wrap" },
      add("+ Text", "Add a text box", addText),
      add("+ Picture…", "Add a picture from this computer", addPicture),
      add("+ Shape", "Add a rectangle (change its shape on the right)", addShape),
      add("+ YouTube", "Add a YouTube video from a link", addYoutube),
    ),
    h("div", { class: "freeform-work" }, canvasHost, h("div", { class: "freeform-side" }, layersHost, propsHost)),
    h(
      "p",
      { class: "hint" },
      "Drag a box to move it, or its corner to resize it. Click the background to set the page's background. Changes are saved as you go.",
    ),
  );
  drawAll();
}

function drawAll() {
  drawPages();
  drawCanvas();
  drawLayers();
  drawProps();
}

function changed(redrawLayers = false) {
  drawCanvas();
  if (redrawLayers) drawLayers();
  scheduleSave();
}

// Pages

function drawPages() {
  if (!set) return;
  const s = set;
  pagesHost.replaceChildren(
    h("strong", {}, "Pages"),
    ...s.pages.map((_, i) =>
      h(
        "button",
        {
          class: `btn small ${i === pageIndex ? "primary" : ""}`,
          onclick: () => {
            pageIndex = i;
            selectedLayer = null;
            drawAll();
          },
        },
        String(i + 1),
      ),
    ),
    h(
      "button",
      {
        class: "btn small",
        title: "Add an empty page after this one",
        onclick: () => {
          s.pages.splice(pageIndex + 1, 0, editingAnnouncements ? newAnnouncementPage() : { id: newId(), background: { kind: "color", color: "#000000" }, layers: [] });
          pageIndex += 1;
          selectedLayer = null;
          drawAll();
          scheduleSave();
        },
      },
      "+ Page",
    ),
    h(
      "button",
      {
        class: "btn small",
        title: "Copy this page, with its layers, after it",
        onclick: () => {
          const current = s.pages[pageIndex];
          if (!current) return;
          const copy = structuredClone(current);
          copy.id = newId();
          for (const l of copy.layers) l.id = newId();
          s.pages.splice(pageIndex + 1, 0, copy);
          pageIndex += 1;
          selectedLayer = null;
          drawAll();
          scheduleSave();
        },
      },
      "Copy page",
    ),
    h(
      "button",
      {
        class: "btn small",
        title: "Move this page earlier",
        disabled: pageIndex === 0,
        onclick: () => movePage(-1),
      },
      "◀",
    ),
    h(
      "button",
      {
        class: "btn small",
        title: "Move this page later",
        disabled: pageIndex >= s.pages.length - 1,
        onclick: () => movePage(1),
      },
      "▶",
    ),
    h(
      "button",
      {
        class: "btn small danger",
        title: "Delete this page",
        disabled: s.pages.length <= 1,
        onclick: () => void deletePage(),
      },
      "Delete page",
    ),
  );
}

function movePage(by: number) {
  if (!set) return;
  const to = pageIndex + by;
  if (to < 0 || to >= set.pages.length) return;
  const moved = set.pages.splice(pageIndex, 1);
  set.pages.splice(to, 0, ...moved);
  pageIndex = to;
  drawAll();
  scheduleSave();
}

async function deletePage() {
  if (!set || set.pages.length <= 1) return;
  const sure = await ask(`Delete page ${pageIndex + 1} and everything on it?`, {
    title: "Delete page",
    kind: "warning",
    okLabel: "Delete",
    cancelLabel: "Keep it",
  });
  if (!sure || !set) return;
  set.pages.splice(pageIndex, 1);
  pageIndex = Math.min(pageIndex, set.pages.length - 1);
  selectedLayer = null;
  drawAll();
  scheduleSave();
}

// Canvas

/** The page as the preview shows it: full paths, and YouTube checked. */
function previewContent(p: FreeformPage): OutputContent {
  const resolved = structuredClone(p);
  if (resolved.background.kind === "usual") {
    const full = usualBackground ? fullPath(usualBackground) : null;
    resolved.background = full ? { kind: "file", path: full } : { kind: "color", color: "#000000" };
  } else if (resolved.background.kind === "file") {
    const full = fullPath(resolved.background.path);
    resolved.background = full ? { kind: "file", path: full } : { kind: "color", color: "#000000" };
  }
  for (const l of resolved.layers) {
    if (l.kind === "picture") l.path = fullPath(l.path) ?? "";
    if (l.kind === "text" && l.font.kind === "file") {
      const full = fullPath(l.font.path);
      l.font = full ? { kind: "file", path: full } : { kind: "standard" };
    }
    if (l.kind === "youtube") l.videoId = youtubeId(l.url) ?? undefined;
  }
  return { kind: "freeform", page: resolved, style: { transition: { kind: "cut", millis: 0 } } };
}

function drawCanvas() {
  const p = page();
  if (!p || !stage) return;
  stage.show(previewContent(p));
  overlay.replaceChildren(...p.layers.map((l) => layerBox(l)), guideX, guideY);
  placeBoxes();
}

function scale(): number {
  return canvasHost.clientWidth / STAGE_WIDTH;
}

function placeBoxes() {
  overlay.style.transform = `scale(${scale()})`;
}

function layerName(l: Layer): string {
  switch (l.kind) {
    case "text":
      return `Text: ${(plainRich(l.text).split("\n")[0] ?? "").slice(0, 24) || "(empty)"}`;
    case "picture":
      return `Picture: ${l.path.split("/").pop() ?? ""}`;
    case "shape":
      return { rectangle: "Rectangle", rounded: "Rounded box", ellipse: "Circle or oval", line: "Line" }[l.shape];
    case "youtube":
      return "YouTube video";
  }
}

/** A layer's box may be up to four screens each way (the engine checks this again). */
const MAX_WIDTH = STAGE_WIDTH * 4;
const MAX_HEIGHT = STAGE_HEIGHT * 4;

function keepOnStage(l: Layer) {
  l.width = clamp(l.width, 8, MAX_WIDTH);
  l.height = clamp(l.height, 8, MAX_HEIGHT);
  l.x = clamp(l.x, -l.width + 8, STAGE_WIDTH - 8);
  l.y = clamp(l.y, -l.height + 8, STAGE_HEIGHT - 8);
}

function layerBox(l: Layer): HTMLElement {
  const handle = h("div", { class: "layout-handle", title: "Drag to change the size" });
  const box = h(
    "div",
    { class: `layout-box free-box ${l.id === selectedLayer ? "selected" : ""}`, title: layerName(l) },
    handle,
  );
  Object.assign(box.style, { left: `${l.x}px`, top: `${l.y}px`, width: `${l.width}px`, height: `${l.height}px` });
  const startDrag = (e: PointerEvent, resize: boolean) => {
    e.preventDefault();
    e.stopPropagation();
    if (selectedLayer !== l.id) {
      selectedLayer = l.id;
      drawLayers();
      drawProps();
      for (const b of overlay.querySelectorAll(".free-box")) b.classList.remove("selected");
      box.classList.add("selected");
    }
    const start = { x: l.x, y: l.y, width: l.width, height: l.height };
    const sx = e.clientX;
    const sy = e.clientY;
    const s = scale();
    const target = e.currentTarget as HTMLElement;
    target.setPointerCapture(e.pointerId);
    let moved = false;
    const move = (m: PointerEvent) => {
      const dx = (m.clientX - sx) / s;
      const dy = (m.clientY - sy) / s;
      moved = true;
      if (resize) {
        l.width = start.width + dx;
        l.height = start.height + dy;
      } else {
        // Moving a box snaps it to the middle of the screen, with a line to show it.
        const across = snapToMiddle(start.x + dx, l.width, STAGE_WIDTH);
        const down = snapToMiddle(start.y + dy, l.height, STAGE_HEIGHT);
        l.x = across.pos;
        l.y = down.pos;
        guideX.hidden = !across.snapped;
        guideY.hidden = !down.snapped;
      }
      keepOnStage(l);
      Object.assign(box.style, { left: `${l.x}px`, top: `${l.y}px`, width: `${l.width}px`, height: `${l.height}px` });
    };
    const up = () => {
      guideX.hidden = true;
      guideY.hidden = true;
      target.removeEventListener("pointermove", move);
      target.removeEventListener("pointerup", up);
      target.removeEventListener("pointercancel", up);
      if (moved) {
        changed();
        drawProps();
      }
    };
    target.addEventListener("pointermove", move);
    target.addEventListener("pointerup", up);
    target.addEventListener("pointercancel", up);
  };
  box.addEventListener("pointerdown", (e) => startDrag(e, false));
  handle.addEventListener("pointerdown", (e) => startDrag(e, true));
  return box;
}

// Adding layers

function addLayer(l: Layer) {
  const p = page();
  if (!p) return;
  p.layers.push(l);
  selectedLayer = l.id;
  drawAll();
  scheduleSave();
}

function addText() {
  addLayer({
    id: newId(),
    x: 160,
    y: 400,
    width: 1600,
    height: 280,
    opacity: 100,
    kind: "text",
    text: "Type your words here",
    font: { kind: "standard" },
    color: "#ffffff",
    bold: true,
    italic: false,
    align: "center",
    vertical: "middle",
    shadow: true,
    size: ptToPx(60),
  });
}

async function addPicture() {
  const path = await pickFile("picture");
  if (!path) return;
  addLayer({ id: newId(), x: 560, y: 240, width: 800, height: 600, opacity: 100, kind: "picture", path });
}

function addShape() {
  addLayer({ id: newId(), x: 0, y: 760, width: 1920, height: 320, opacity: 80, kind: "shape", shape: "rectangle", color: "#1e40af" });
}

function addYoutube() {
  addLayer({ id: newId(), x: 160, y: 90, width: 1600, height: 900, opacity: 100, kind: "youtube", url: "" });
}

// Layers list

function drawLayers() {
  const p = page();
  if (!p) return;
  const order = p.layers.map((l, i) => ({ l, i })).reverse();
  const moveLayer = (i: number, by: number) => {
    const to = i + by;
    if (to < 0 || to >= p.layers.length) return;
    const moved = p.layers.splice(i, 1);
    p.layers.splice(to, 0, ...moved);
    changed(true);
  };
  layersHost.replaceChildren(
    h("h4", {}, "Layers (front at the top)"),
    p.layers.length === 0 ? h("p", { class: "muted" }, "No layers yet. Add text, a picture, a shape or a YouTube video.") : "",
    h(
      "ul",
      { class: "list freeform-layer-list" },
      ...order.map(({ l, i }) =>
        h(
          "li",
          {
            class: l.id === selectedLayer ? "selected" : "",
            onclick: () => {
              selectedLayer = l.id;
              drawAll();
            },
          },
          h("span", { class: "grow" }, layerName(l)),
          h(
            "button",
            { class: "btn tiny", title: "Bring forward", disabled: i === p.layers.length - 1, onclick: (e: Event) => (e.stopPropagation(), moveLayer(i, 1)) },
            "▲",
          ),
          h(
            "button",
            { class: "btn tiny", title: "Send back", disabled: i === 0, onclick: (e: Event) => (e.stopPropagation(), moveLayer(i, -1)) },
            "▼",
          ),
          h(
            "button",
            {
              class: "btn tiny",
              title: "Copy this layer",
              onclick: (e: Event) => {
                e.stopPropagation();
                const copy = structuredClone(l);
                copy.id = newId();
                copy.x += 40;
                copy.y += 40;
                keepOnStage(copy);
                p.layers.splice(i + 1, 0, copy);
                selectedLayer = copy.id;
                drawAll();
                scheduleSave();
              },
            },
            "Copy",
          ),
          h(
            "button",
            {
              class: "btn tiny danger",
              title: "Delete this layer",
              onclick: (e: Event) => {
                e.stopPropagation();
                p.layers.splice(i, 1);
                if (selectedLayer === l.id) selectedLayer = null;
                drawAll();
                scheduleSave();
              },
            },
            "✕",
          ),
        ),
      ),
    ),
  );
}

// Properties

function numberField(title: string, value: number, set: (v: number) => void, unit = "", min?: number, max?: number) {
  return h(
    "label",
    { class: "inline" },
    `${title} `,
    h("input", {
      type: "number",
      class: "points",
      value: String(value),
      min: min === undefined ? undefined : String(min),
      max: max === undefined ? undefined : String(max),
      onchange: (e: Event) => {
        set(Number((e.target as HTMLInputElement).value) || 0);
        changed(true);
        drawProps();
      },
    }),
    unit,
  );
}

function colorField(title: string, value: string, set: (v: string) => void) {
  return h(
    "label",
    { class: "inline" },
    `${title} `,
    h("input", {
      type: "color",
      value,
      oninput: (e: Event) => {
        set((e.target as HTMLInputElement).value);
        changed();
      },
    }),
  );
}

function selectField<T extends string>(title: string, options: [T, string][], value: T, set: (v: T) => void) {
  return h(
    "label",
    { class: "inline" },
    `${title} `,
    h(
      "select",
      {
        onchange: (e: Event) => {
          set((e.target as HTMLSelectElement).value as T);
          changed(true);
          drawProps();
        },
      },
      ...options.map(([k, label]) => h("option", { value: k, selected: k === value }, label)),
    ),
  );
}

function checkField(title: string, value: boolean, set: (v: boolean) => void) {
  return h(
    "label",
    { class: "inline" },
    h("input", {
      type: "checkbox",
      checked: value,
      onchange: (e: Event) => {
        set((e.target as HTMLInputElement).checked);
        changed();
      },
    }),
    ` ${title}`,
  );
}

function drawProps() {
  const p = page();
  if (!p) return;
  const l = layer();
  if (!l) {
    propsHost.replaceChildren(h("h4", {}, `Page ${pageIndex + 1} background`), ...backgroundFields(p));
    return;
  }
  const place = h(
    "div",
    { class: "row wrap" },
    numberField("Left", l.x, (v) => ((l.x = v), keepOnStage(l))),
    numberField("Top", l.y, (v) => ((l.y = v), keepOnStage(l))),
    numberField("Width", l.width, (v) => ((l.width = v), keepOnStage(l))),
    numberField("Height", l.height, (v) => ((l.height = v), keepOnStage(l))),
    numberField("See-through", 100 - l.opacity, (v) => (l.opacity = 100 - clamp(v, 0, 100)), " %", 0, 100),
    placeButton("Centre across", "Put the middle of this layer at the middle of the screen, left to right", () => (l.x = centred(l.width, STAGE_WIDTH))),
    placeButton("Centre up and down", "Put the middle of this layer at the middle of the screen, top to bottom", () => (l.y = centred(l.height, STAGE_HEIGHT))),
  );
  const fields = kindFields(l).filter((x): x is HTMLElement => x !== null);
  propsHost.replaceChildren(h("h4", {}, layerName(l)), ...fields, place);
}

/** A small button that changes where a layer is, then redraws. */
function placeButton(label: string, title: string, change: () => void): HTMLElement {
  return h(
    "button",
    {
      class: "btn tiny",
      title,
      onclick: () => {
        change();
        const l = layer();
        if (l) keepOnStage(l);
        changed(true);
        drawProps();
      },
    },
    label,
  );
}

/** A picture's own width and height in pixels, or null when it can't be read. */
function pictureSize(path: string): Promise<{ width: number; height: number } | null> {
  const full = fullPath(path);
  if (!full) return Promise.resolve(null);
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve(img.naturalWidth > 0 && img.naturalHeight > 0 ? { width: img.naturalWidth, height: img.naturalHeight } : null);
    img.onerror = () => resolve(null);
    img.src = fileUrl(full);
  });
}

/**
 * Sizes a picture's box to the picture's own shape. "fill" covers the whole
 * screen (the parts that hang over the edges don't show), "fit" shows the
 * whole picture as large as the screen allows, and "shape" keeps the width
 * and fixes the height. Fill and fit also centre it.
 */
async function sizePicture(l: Extract<Layer, { kind: "picture" }>, how: "fill" | "fit" | "shape") {
  const size = await pictureSize(l.path);
  if (!size) {
    ctx.say("I couldn't read that picture's size.");
    return;
  }
  const ratio = size.width / size.height;
  const stageRatio = STAGE_WIDTH / STAGE_HEIGHT;
  if (how === "shape") {
    l.height = Math.round(l.width / ratio);
  } else {
    const wide = ratio > stageRatio;
    // Fill: the picture's short side matches the screen. Fit: its long side does.
    if (wide === (how === "fill")) {
      l.height = STAGE_HEIGHT;
      l.width = Math.round(STAGE_HEIGHT * ratio);
    } else {
      l.width = STAGE_WIDTH;
      l.height = Math.round(STAGE_WIDTH / ratio);
    }
    l.x = centred(l.width, STAGE_WIDTH);
    l.y = centred(l.height, STAGE_HEIGHT);
  }
  keepOnStage(l);
  changed(true);
  drawProps();
}

function backgroundFields(p: FreeformPage): HTMLElement[] {
  const bg = p.background;
  const fields: HTMLElement[] = [
    selectField<PageBackground["kind"]>(
      "Background",
      [
        ...(editingAnnouncements || bg.kind === "usual" ? ([["usual", "The announcements background"]] as [PageBackground["kind"], string][]) : []),
        ["color", "One colour"],
        ["file", "Picture or video"],
      ],
      bg.kind,
      (v) => {
        if (v === "usual") p.background = { kind: "usual" };
        else if (v === "color") p.background = { kind: "color", color: "#000000" };
        else void chooseBackground(p);
      },
    ),
  ];
  if (bg.kind === "usual") {
    fields.push(h("p", { class: "hint" }, "The background chosen for announcements in Settings → Look of the slides, or the schedule part's own."));
  } else if (bg.kind === "color") {
    fields.push(colorField("Colour", bg.color, (v) => (p.background = { kind: "color", color: v })));
  } else {
    fields.push(
      h(
        "div",
        { class: "row wrap" },
        h("span", { class: "muted" }, bg.path.split("/").pop() ?? ""),
        h("button", { class: "btn small", onclick: () => void chooseBackground(p) }, "Choose another…"),
      ),
      h("p", { class: "hint" }, "A video background plays without sound, over and over."),
    );
  }
  return fields;
}

async function chooseBackground(p: FreeformPage) {
  const path = await pickFile("background");
  if (path) p.background = { kind: "file", path };
  changed();
  drawProps();
}

function kindFields(l: Layer): (HTMLElement | null)[] {
  switch (l.kind) {
    case "text": {
      const text = richEditor(
        l.text,
        (t) => {
          l.text = t;
          changed();
        },
        () => drawLayers(),
      );
      return [
        text,
        h(
          "div",
          { class: "row wrap" },
          h(
            "label",
            { class: "inline" },
            "Font ",
            fontSelect(l.font, (f) => {
              l.font = f;
              changed(true);
              drawProps();
            }),
          ),
          numberField("Size", pxToPt(l.size), (v) => (l.size = ptToPx(v, MIN_CHOSEN_PT)), " pt", MIN_CHOSEN_PT, MAX_PT),
        ),
        smallSizeWarning(l.size),
        h(
          "div",
          { class: "row wrap" },
          colorField("Colour", l.color, (v) => (l.color = v)),
          checkField("Bold", l.bold, (v) => (l.bold = v)),
          checkField("Italic", l.italic, (v) => (l.italic = v)),
          checkField("Shadow", l.shadow, (v) => (l.shadow = v)),
        ),
        h(
          "div",
          { class: "row wrap" },
          selectField<Align>("Line up", [["left", "Left"], ["center", "Centre"], ["right", "Right"]], l.align, (v) => (l.align = v)),
          selectField<Vertical>("Up and down", [["top", "Top"], ["middle", "Middle"], ["bottom", "Bottom"]], l.vertical, (v) => (l.vertical = v)),
        ),
        h("p", { class: "hint" }, "Words that don't fit in the box are cut off: make the box bigger or the size smaller."),
      ];
    }
    case "picture":
      return [
        h(
          "button",
          {
            class: "btn small",
            onclick: async () => {
              const path = await pickFile("picture");
              if (!path) return;
              l.path = path;
              changed(true);
              drawProps();
            },
          },
          "Choose another picture…",
        ),
        h(
          "div",
          { class: "row wrap" },
          h("button", { class: "btn small", title: "Make the picture cover the whole screen; what hangs over the edges doesn't show", onclick: () => void sizePicture(l, "fill") }, "Fill the screen"),
          h("button", { class: "btn small", title: "Make the whole picture as large as the screen allows", onclick: () => void sizePicture(l, "fit") }, "Fit on the screen"),
          h("button", { class: "btn small", title: "Change the height so the box has the picture's own shape", onclick: () => void sizePicture(l, "shape") }, "Picture's own shape"),
        ),
        h("p", { class: "hint" }, "The whole picture shows inside its box. The box can be up to four screens wide and tall, and only the part on the screen shows, so you can make a picture bigger than the screen and move it until the part you want is showing."),
      ];
    case "shape":
      return [
        h(
          "div",
          { class: "row wrap" },
          selectField<ShapeKind>(
            "Shape",
            [
              ["rectangle", "Rectangle"],
              ["rounded", "Rounded box"],
              ["ellipse", "Circle or oval"],
              ["line", "Line"],
            ],
            l.shape,
            (v) => {
              l.shape = v;
              if (v === "line" && l.height > 40) l.height = 12;
            },
          ),
          colorField("Colour", l.color, (v) => (l.color = v)),
        ),
      ];
    case "youtube": {
      const ok = youtubeId(l.url) !== null;
      const input = h("input", {
        type: "url",
        class: "freeform-url",
        placeholder: "https://www.youtube.com/watch?v=…",
        onchange: (e: Event) => {
          l.url = (e.target as HTMLInputElement).value.trim();
          changed();
          drawProps();
        },
      }) as HTMLInputElement;
      input.value = l.url;
      return [
        h("label", {}, "YouTube link ", input),
        l.url && !ok ? h("p", { class: "size-warning" }, "That doesn't look like a link to a YouTube video.") : null,
        h(
          "p",
          { class: "hint" },
          "The video plays on the sanctuary screen only (the previews show a box). It needs the internet during the service, and YouTube may show its own buttons or an advert. A link with a time (…&t=90) starts there.",
        ),
      ];
    }
  }
}

// ---------- announcements ----------
// The Announcements tab uses this same editor: each page is one
// announcement, with its own words, pictures and look. Pages that use the
// usual background take the announcements background from Settings.

/** A new announcement page: the usual background and one text box. */
function newAnnouncementPage(): FreeformPage {
  return {
    id: newId(),
    background: { kind: "usual" },
    layers: [
      {
        id: newId(),
        x: 120,
        y: 90,
        width: 1680,
        height: 840,
        opacity: 100,
        kind: "text",
        text: "Type the announcement here",
        font: { kind: "standard" },
        color: "#ffffff",
        bold: false,
        italic: false,
        align: "left",
        vertical: "top",
        shadow: true,
        size: ptToPx(48),
      },
    ],
  };
}

/** Opens the announcement pages in the editor (read again each time, since
 * the other computer may have changed them). */
export async function openAnnouncements() {
  if (editingFile) await closeEditor();
  try {
    const [pages, look] = await Promise.all([api.getAnnouncements(), api.getLook()]);
    usualBackground = look.backgrounds.announcements ?? null;
    // An empty first page is not saved until something on it changes.
    if (pages.pages.length === 0) pages.pages.push(newAnnouncementPage());
    set = pages;
    editingAnnouncements = true;
    pageIndex = Math.min(pageIndex, pages.pages.length - 1);
    selectedLayer = null;
    buildEditor();
  } catch (e) {
    ctx.fail(e);
  }
  ctx.changed();
}

/** Saves the announcement pages and lets the editor go, when leaving the tab. */
export async function leaveAnnouncements() {
  if (!editingAnnouncements) return;
  await saveNow();
  editingAnnouncements = false;
  set = null;
  pageIndex = 0;
  selectedLayer = null;
  await ctx.reloadSchedule();
}

/** The editor, while it holds the announcement pages; null before then. */
export function announcementsEditor(): HTMLElement | null {
  return editingAnnouncements && set ? editor : null;
}

// ---------- the tab ----------

const list = h("ul", { class: "list" });
const detail = h("div", { class: "detail-host" });
const view = h(
  "div",
  { class: "split" },
  h(
    "div",
    { class: "pane" },
    h(
      "div",
      { class: "row wrap" },
      h("button", { class: "btn small", onclick: () => void createSet() }, "New freeform slides"),
      h(
        "button",
        { class: "btn small", title: "Bring in a PowerPoint file (.pptx) as slides you can change", onclick: () => void importPptx() },
        "Bring in PowerPoint…",
      ),
    ),
    h(
      "p",
      { class: "hint" },
      "Make your own slides: text, pictures, shapes and YouTube videos, placed wherever you like. A PowerPoint file comes in as slides you can change; fonts become the standard font, and tables, charts and videos are left out.",
    ),
    list,
  ),
  detail,
);

export function freeformTab(): HTMLElement {
  const lib = ctx.overview?.library;
  if (!lib) return h("div", { class: "empty" }, "Choose a library folder in Settings to begin.");
  const sel = ctx.selection?.item;
  const selected = sel?.kind === "freeform" ? sel.file : null;
  list.replaceChildren(
    ...sets.map((s) =>
      draggable(
        h(
          "li",
          {
            class: selected === s.file ? "selected" : "",
            onclick: async () => {
              if (editingFile && editingFile !== s.file) await closeEditor();
              void ctx.select({ kind: "freeform", file: s.file });
            },
            ondblclick: () => void ctx.goLive({ kind: "freeform", file: s.file }, 0),
          },
          h("span", {}, s.title),
          h("span", { class: "muted media-kind" }, `${s.pages} page${s.pages === 1 ? "" : "s"}`),
        ),
        () => ({ kind: "item", item: { kind: "freeform", file: s.file }, label: s.title }),
      ),
    ),
  );
  if (sets.length === 0) list.append(h("li", { class: "muted" }, "No freeform slides yet."));
  // The editor gets the whole width; the list comes back with Done.
  view.classList.toggle("editing", editingFile !== null && set !== null);
  if (editingFile && set) {
    if (detail.firstChild !== editor) {
      detail.replaceChildren(editor);
      drawAll();
    }
  } else if (selected) {
    detail.replaceChildren(
      slideList(
        "",
        h("button", { class: "btn", onclick: () => void openEditor(selected) }, "Edit"),
        h("button", { class: "btn", onclick: () => void copySet(selected) }, "Copy"),
        h("button", { class: "btn danger", onclick: () => void deleteSet(selected) }, "Delete"),
      ),
    );
  } else {
    detail.replaceChildren(h("div", { class: "detail empty" }, "Pick freeform slides to see them, or press New freeform slides."));
  }
  return view;
}
