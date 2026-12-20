// The Freeform tab: people make their own slides with their own layout
// and layers.
//
// A freeform set is kept in the library's freeform/ folder and has pages.
// Each page has a background (a color, or a picture or video) and layers:
// text boxes, pictures, shapes and YouTube videos, each a box on the
// 1920 × 1080 screen that can be dragged, resized, made see-through and
// moved forward or back. A set goes in the order of service like a hymn
// (Put here), and each page is one slide.
//
// The editor saves a moment after each change. Previews never play a
// YouTube video; only the sanctuary screen does, and it needs the internet.
//
// A page can be built on the default slide (plan 0.6.0): the default
// slide's logo, heading and wording are drawn behind the page's layers and
// follow Settings, unless this page hid or moved them. Pictures, videos and
// YouTube links can come straight from the Media tab, without a copy.

import { ask } from "@tauri-apps/plugin-dialog";
import {
  api,
  type Align,
  type BoxPlace,
  type FreeformPage,
  type FreeformSet,
  type FreeformSummary,
  type Layer,
  type OutputContent,
  type PageBackground,
  type ShapeKind,
  type SlideBase,
  type TextPlace,
  type Vertical,
} from "../shared/api";
import { fileUrl, MIN_CHOSEN_PX, Stage, STAGE_HEIGHT, STAGE_WIDTH } from "../shared/render";
import { plainRich } from "../shared/rich";
import { ctx } from "./context";
import { h } from "./dom";
import { emptyState } from "./icons";
import { centered, followPointer, snapBox } from "./box-drag";
import { draggable } from "./drag";
import { fontSelect } from "./fonts";
import { richEditor } from "./rich-editor";
import { fullPath, pickFile } from "./look";
import { choiceMenu, pickFromMedia } from "./media-picker";
import { slideList } from "./slide-list";
import { MAX_PT, MIN_CHOSEN_PT, ptToPx, pxToPt, smallSizeWarning } from "./text-style";
import { onUndoKey, UNDO_KEYS, UNDO_STEPS, UndoHistory, undoTitle } from "./undo";

let sets: FreeformSummary[] = [];
/** The file of the set open in the editor, or null. */
let editingFile: string | null = null;
let set: FreeformSet | null = null;
let pageIndex = 0;
let selectedLayer: string | null = null;
let saveTimer: number | undefined;
/** True while the editor holds the announcement pages (Announcements tab). */
let editingAnnouncements = false;
/** True while the editor holds the freeform sermon template (Settings). */
let editingSermon = false;
/** Called when Done is pressed on the sermon template. */
let sermonDone: (() => void) | null = null;
/** The announcements background from Settings, for pages that use it. */
let usualBackground: string | null = null;
/** The default slide as a page (full paths), for pages built on it. */
let defaultPage: FreeformPage | null = null;
let defaultKey = "";

export async function reloadFreeform() {
  try {
    sets = await api.listFreeform();
  } catch (e) {
    ctx.fail(e);
  }
  if (set) await refreshDefaultSlide();
  ctx.changed();
}

/** Reads the default slide from Settings again, and redraws the open
 * editor if it changed. */
async function refreshDefaultSlide() {
  try {
    const p = await api.defaultSlidePage();
    const key = JSON.stringify(p);
    if (key === defaultKey) return;
    defaultPage = p;
    defaultKey = key;
  } catch {
    // No library yet: pages built on the default slide show only their layers.
    defaultPage = null;
    defaultKey = "";
  }
  if (set && stage) {
    drawCanvas();
    drawLayers();
  }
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
  // Typing in one text box, then more typing in it, is one change to undo.
  pendingKey = pendingKey === undefined || pendingKey === typingIn ? typingIn : null;
  typingIn = null;
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => void saveNow(), 400);
}

async function saveNow() {
  window.clearTimeout(saveTimer);
  saveTimer = undefined;
  if (!set) return;
  keepUndoStep();
  try {
    if (editingAnnouncements) await api.saveAnnouncements(set);
    else if (editingSermon) await api.saveSermonTemplate(set);
    else if (editingFile) await api.saveFreeform(editingFile, set);
  } catch (e) {
    ctx.fail(e);
  }
}

// ---------- undo ----------
// The editor keeps how the slides were before each of the last few changes
// (UNDO_STEPS), saved as one step when the editor saves, a moment after the
// change, so a whole drag or a burst of typing in one text box is one step.
// Opening or closing the editor empties the list.

interface UndoStep {
  /** The slides before the change. */
  set: FreeformSet;
  /** The page and layer the change was made on, to show them again. */
  pageIndex: number;
  selectedLayer: string | null;
}

const undoSteps = new UndoHistory<UndoStep>();
/** The slides as they were after the last kept step (or when the editor opened). */
let lastKept: FreeformSet | null = null;
/** Set by a text box while its words are typed, just before it reports the change. */
let typingIn: string | null = null;
/** What the changes since the last kept step were: undefined for none yet,
 * the text box's key for typing in one text box only, null for anything else. */
let pendingKey: string | null | undefined;
/** The key of the last kept step, while more typing can join it. */
let lastStepKey: string | null = null;

const undoButton = h("button", { class: "btn small undo", onclick: () => void undoChange() }, "↶ Undo") as HTMLButtonElement;

/** The name doesn't count: renaming a set is not a change to undo here. */
const sameSlides = (a: FreeformSet, b: FreeformSet) => JSON.stringify({ ...a, title: "" }) === JSON.stringify({ ...b, title: "" });

function drawUndo() {
  undoButton.disabled = undoSteps.size === 0;
  undoButton.title = undoTitle(undoSteps.size);
}

/** Starts a fresh undo list for the slides now in the editor (or none). */
function startUndo() {
  undoSteps.clear();
  lastKept = set ? structuredClone(set) : null;
  pendingKey = undefined;
  typingIn = null;
  lastStepKey = null;
  drawUndo();
}

/** Keeps the slides as they were before the changes made since the last step. */
function keepUndoStep() {
  const key = pendingKey ?? null;
  pendingKey = undefined;
  if (!set || !lastKept || sameSlides(set, lastKept)) return;
  // More typing in the text box typed in just before joins that step.
  if (!(key !== null && key === lastStepKey && undoSteps.size > 0)) {
    undoSteps.push({ set: lastKept, pageIndex, selectedLayer });
  }
  lastStepKey = key;
  lastKept = structuredClone(set);
  drawUndo();
}

/** Puts the slides back as they were before the last change, and saves them. */
async function undoChange() {
  if (!set) return;
  // A change still waiting to be saved is the last change.
  if (saveTimer !== undefined) {
    window.clearTimeout(saveTimer);
    saveTimer = undefined;
    keepUndoStep();
  }
  const step = undoSteps.pop();
  if (!step) {
    drawUndo();
    return;
  }
  const restored = structuredClone(step.set);
  restored.title = set.title;
  set = restored;
  pageIndex = Math.max(0, Math.min(step.pageIndex, set.pages.length - 1));
  const p = set.pages[pageIndex];
  const known = step.selectedLayer?.startsWith("base:") ? !!p?.base : !!p?.layers.some((l) => l.id === step.selectedLayer);
  selectedLayer = known ? step.selectedLayer : null;
  choosingBackgroundFor = null;
  lastKept = structuredClone(set);
  lastStepKey = null;
  drawAll();
  drawUndo();
  await saveNow();
  ctx.say(undoSteps.size > 0 ? `Undid the last change. ${undoSteps.size} more can be undone.` : "Undid the last change.");
}

onUndoKey(
  () => !!set && editor.isConnected,
  () => void undoChange(),
);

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
  await leaveSermonTemplate();
  try {
    set = await api.getFreeform(file);
    pictureState.clear();
    await refreshDefaultSlide();
    editingFile = file;
    pageIndex = 0;
    selectedLayer = null;
    startUndo();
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
  startUndo();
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
const guides = { x: guideX, y: guideY };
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
  const head = editingSermon
    ? h(
        "div",
        { class: "card-head" },
        h("strong", {}, "Sermon template"),
        h(
          "button",
          {
            class: "btn primary",
            onclick: async () => {
              const done = sermonDone;
              await leaveSermonTemplate();
              done?.();
            },
          },
          "Done",
        ),
      )
    : editingAnnouncements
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
      h(
        "button",
        {
          class: "btn small",
          title: "Add a picture from the Media tab or from this computer",
          onclick: (e: Event) =>
            choiceMenu(e.currentTarget as HTMLElement, [
              ["From the Media tab…", addPictureFromMedia],
              ["From this computer…", addPicture],
            ]),
        },
        "+ Picture ▾",
      ),
      add("+ Shape", "Add a rectangle (change its shape on the right)", addShape),
      add("+ YouTube", "Add a YouTube video from a link", addYoutube),
      undoButton,
    ),
    h("div", { class: "freeform-work" }, canvasHost, h("div", { class: "freeform-side" }, layersHost, propsHost)),
    h(
      "p",
      { class: "hint" },
      editingSermon
        ? `Type [Sermon title] and [Speaker] in the text boxes where the sermon title and the speaker's name go; each sermon's own words take their place. Drag a box to move it, or its corner to resize it. Changes are saved as you go, and Undo (${UNDO_KEYS}) puts back the last ${UNDO_STEPS}.`
        : `Drag a box to move it, or its corner to resize it. Click the background to set the page's background, or to build the page on the default slide. Changes are saved as you go, and Undo (${UNDO_KEYS}) puts back the last ${UNDO_STEPS}.`,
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
  drawCanvasSoon();
  if (redrawLayers) drawLayers();
  scheduleSave();
}

// Pages

function drawPages() {
  if (!set) return;
  // The sermon template is one page.
  if (editingSermon) {
    pagesHost.replaceChildren();
    return;
  }
  const s = set;
  pagesHost.replaceChildren(
    h("strong", {}, "Pages"),
    ...s.pages.map((_, i) =>
      h(
        "button",
        {
          class: `btn small ${i === pageIndex ? "selected" : ""}`,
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
          const fresh: FreeformPage = editingAnnouncements
            ? newAnnouncementPage()
            : { id: newId(), background: { kind: "color", color: "#000000" }, layers: [] };
          // A new page after one built on the default slide is built on it too.
          if (s.pages[pageIndex]?.base) buildOnDefault(fresh);
          s.pages.splice(pageIndex + 1, 0, fresh);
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
  } else if (resolved.background.kind === "defaultSlide") {
    // The season's photo, faded as Settings says (already full paths).
    resolved.background = defaultPage ? structuredClone(defaultPage.background) : { kind: "color", color: "#000000" };
  }
  if (resolved.base) {
    const shown = defaultPage?.base?.shown;
    if (shown) resolved.base.shown = structuredClone(shown);
    else delete resolved.base.shown;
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

/** The frame a redraw of the canvas waits for, or 0. */
let canvasFrame = 0;

/** Redraws the canvas at the next frame, once however many changes come
 * before it (typing, or a color picker that reports as it moves). */
function drawCanvasSoon() {
  if (canvasFrame) return;
  canvasFrame = requestAnimationFrame(() => {
    canvasFrame = 0;
    drawCanvas();
  });
}

function drawCanvas() {
  if (canvasFrame) {
    cancelAnimationFrame(canvasFrame);
    canvasFrame = 0;
  }
  const p = page();
  if (!p || !stage) return;
  stage.show(previewContent(p));
  overlay.replaceChildren(...baseBoxes(p), ...p.layers.map((l) => layerBox(l)), guideX, guideY);
  placeBoxes();
  placeBaseBoxesWhenDrawn();
}

function scale(): number {
  return canvasHost.clientWidth / STAGE_WIDTH;
}

function placeBoxes() {
  overlay.style.transform = `scale(${scale()})`;
}

// ---------- the default slide's parts on a page built on it ----------

type PartName = "logo" | "heading" | "wording";
/** In the Layers list, front first, as the page's own layers are. */
const PARTS: PartName[] = ["wording", "heading", "logo"];
const PART_NAMES: Record<PartName, string> = { logo: "Logo", heading: "Heading", wording: "Wording" };

function followAll(): SlideBase {
  return { logo: { kind: "follow" }, heading: { kind: "follow" }, wording: { kind: "follow" } };
}

/** Builds a page on the default slide: its parts, on the season's photo. */
function buildOnDefault(p: FreeformPage) {
  p.base = followAll();
  p.background = { kind: "defaultSlide" };
}

/** Why the default slide has nothing for a part, or null when it has. */
function partMissing(part: PartName): string | null {
  const shown = defaultPage?.base?.shown;
  if (!shown) return "The default slide can't be read yet.";
  if (part === "logo" && !shown.logo) return "No logo chosen in Settings";
  if (part === "heading" && !shown.heading) return "No heading or church name in Settings";
  if (part === "wording" && shown.wording.length === 0) return "No wording in Settings";
  return null;
}

interface Drawn {
  x: number;
  y: number;
  width: number;
  height: number;
  size: number;
  align: Align;
}

/** Where the preview drew a part, in stage pixels, or null when it isn't showing. */
function drawnPart(part: PartName): Drawn | null {
  const stageEl = canvasHost.querySelector<HTMLElement>(".stage");
  const nodes = canvasHost.querySelectorAll<HTMLElement>(`.free-base [data-base-part="${part}"]`);
  if (!stageEl || nodes.length === 0) return null;
  const sr = stageEl.getBoundingClientRect();
  const s = sr.width / STAGE_WIDTH;
  if (!s) return null;
  let left = Infinity;
  let top = Infinity;
  let right = -Infinity;
  let bottom = -Infinity;
  for (const n of nodes) {
    const r = n.getBoundingClientRect();
    if (r.width === 0 && r.height === 0) continue;
    left = Math.min(left, r.left);
    top = Math.min(top, r.top);
    right = Math.max(right, r.right);
    bottom = Math.max(bottom, r.bottom);
  }
  if (!Number.isFinite(left)) return null;
  const cs = getComputedStyle(nodes[0]!);
  const align: Align =
    cs.textAlign === "right" || cs.textAlign === "end" ? "right" : cs.textAlign === "left" || cs.textAlign === "start" ? "left" : "center";
  return {
    x: (left - sr.left) / s,
    y: (top - sr.top) / s,
    width: (right - left) / s,
    height: (bottom - top) / s,
    size: parseFloat(cs.fontSize) || 56,
    align,
  };
}

/** A moved logo kept on the screen, as the app keeps it (at least 40 px each way). */
function boxOnStage(b: BoxPlace): BoxPlace {
  const width = clamp(b.width, 40, STAGE_WIDTH);
  const height = clamp(b.height, 40, STAGE_HEIGHT);
  return { x: clamp(b.x, 0, STAGE_WIDTH - width), y: clamp(b.y, 0, STAGE_HEIGHT - height), width, height };
}

/** Moved words kept on the screen, at least 12 pt and at most the largest size. */
function textOnStage(t: TextPlace): TextPlace {
  const width = clamp(t.width, 80, STAGE_WIDTH);
  return {
    x: clamp(t.x, 0, STAGE_WIDTH - width),
    y: clamp(t.y, 0, STAGE_HEIGHT - MIN_CHOSEN_PX),
    width,
    size: clamp(t.size, MIN_CHOSEN_PX, 200),
    align: t.align,
  };
}

/** Where a part is now, as a place it can be moved from. A part in the
 * standard centered column has no place of its own, so it is measured. */
function startPlace(p: FreeformPage, part: PartName): BoxPlace | TextPlace | null {
  const state = p.base?.[part];
  if (!state || state.kind === "hidden") return null;
  if (state.kind === "moved") return structuredClone(state.place);
  const layout = defaultPage?.base?.shown?.layout;
  if (layout) return structuredClone(layout[part]);
  const d = drawnPart(part);
  if (!d) return null;
  if (part === "logo") return boxOnStage({ x: d.x, y: d.y, width: d.width, height: d.height });
  // A little room each side, so the words don't wrap differently once moved.
  return textOnStage({ x: d.x - 4, y: d.y, width: d.width + 8, size: d.size, align: d.align });
}

function setPart(p: FreeformPage, part: PartName, state: SlideBase[PartName]) {
  if (!p.base) return;
  if (part === "logo") p.base.logo = state as SlideBase["logo"];
  else p.base[part] = state as SlideBase["heading"];
}

function baseBoxes(p: FreeformPage): HTMLElement[] {
  if (!p.base) return [];
  return PARTS.filter((part) => p.base?.[part].kind !== "hidden" && !partMissing(part)).map((part) => baseBox(p, part));
}

/** The dashed box over a part of the default slide; drag it to move it on
 * this page, or its corner to resize it. */
function baseBox(p: FreeformPage, part: PartName): HTMLElement {
  const id = `base:${part}`;
  const handle = h("div", { class: "layout-handle", title: "Drag to change the size" });
  const box = h(
    "div",
    {
      class: `layout-box free-box base-box ${selectedLayer === id ? "selected" : ""}`,
      title: `${PART_NAMES[part]} from the default slide`,
      hidden: true,
    },
    handle,
  );
  box.dataset.part = part;
  const startDrag = (e: PointerEvent, resize: boolean) => {
    e.preventDefault();
    e.stopPropagation();
    if (selectedLayer !== id) {
      selectedLayer = id;
      drawLayers();
      drawProps();
      for (const b of overlay.querySelectorAll(".free-box")) b.classList.remove("selected");
      box.classList.add("selected");
    }
    const from = startPlace(p, part);
    if (!from) return;
    const boxHeight = parseFloat(box.style.height) || 100;
    let place: BoxPlace | TextPlace | null = null;
    const move = (dx: number, dy: number) => {
      box.classList.add("dragging");
      let height = boxHeight;
      if (part === "logo") {
        const b = from as BoxPlace;
        if (resize) {
          place = boxOnStage({ ...b, width: b.width + dx, height: b.height + dy });
        } else {
          place = boxOnStage({ ...b, ...snapBox(guides, b.x + dx, b.y + dy, b.width, b.height, STAGE_WIDTH, STAGE_HEIGHT) });
        }
        height = (place as BoxPlace).height;
      } else {
        const t = from as TextPlace;
        if (resize) {
          // Resizing words makes the box and the letters bigger or smaller together.
          const f = Math.max(0.05, (t.width + dx) / t.width);
          place = textOnStage({ ...t, width: t.width * f, size: t.size * f });
          height = boxHeight * ((place as TextPlace).size / t.size);
        } else {
          place = textOnStage({ ...t, ...snapBox(guides, t.x + dx, t.y + dy, t.width, boxHeight, STAGE_WIDTH, STAGE_HEIGHT) });
        }
      }
      Object.assign(box.style, { left: `${place.x}px`, top: `${place.y}px`, width: `${place.width}px`, height: `${height}px` });
    };
    followPointer(e, scale(), guides, move, () => {
      box.classList.remove("dragging");
      if (place) {
        if (part === "logo") setPart(p, part, { kind: "moved", place: place as BoxPlace });
        else setPart(p, part, { kind: "moved", place: place as TextPlace });
        changed(true);
        drawProps();
      }
    });
  };
  box.addEventListener("pointerdown", (e) => startDrag(e, false));
  handle.addEventListener("pointerdown", (e) => startDrag(e, true));
  return box;
}

/** Puts each part's dashed box where the preview drew it. */
function placeBaseBoxes() {
  for (const box of overlay.querySelectorAll<HTMLElement>(".base-box")) {
    if (box.classList.contains("dragging")) continue;
    const d = drawnPart(box.dataset.part as PartName);
    box.hidden = d === null;
    if (d) Object.assign(box.style, { left: `${d.x}px`, top: `${d.y}px`, width: `${d.width}px`, height: `${d.height}px` });
  }
}

function placeBaseBoxesWhenDrawn() {
  if (!overlay.querySelector(".base-box")) return;
  placeBaseBoxes();
  // A logo or the church's font loads a moment later and changes the size.
  for (const img of canvasHost.querySelectorAll<HTMLImageElement>(".free-base img")) {
    if (!img.complete) img.addEventListener("load", placeBaseBoxes, { once: true });
  }
  void document.fonts.ready.then(placeBaseBoxes);
}

/** The Layers list's part for the default slide, under the page's own layers. */
function baseRows(p: FreeformPage): HTMLElement[] {
  const base = p.base;
  if (!base) return [];
  const rows = PARTS.map((part) => {
    const state = base[part];
    const missing = partMissing(part);
    const id = `base:${part}`;
    return h(
      "li",
      {
        class: `base-row ${selectedLayer === id ? "selected" : ""} ${missing ? "dim" : ""}`,
        onclick: () => {
          selectedLayer = id;
          drawAll();
        },
      },
      h("span", { class: "grow" }, PART_NAMES[part], missing ? h("span", { class: "muted" }, ` · ${missing}`) : null),
      state.kind === "moved" ? h("span", { class: "muted" }, "Moved ") : null,
      state.kind === "moved"
        ? h(
            "button",
            {
              class: "btn tiny",
              title: "Put it back where the default slide puts it",
              onclick: (e: Event) => {
                e.stopPropagation();
                setPart(p, part, { kind: "follow" });
                changed(true);
                drawProps();
              },
            },
            "Put back",
          )
        : null,
      h(
        "button",
        {
          class: "btn tiny",
          title: state.kind === "hidden" ? "Show it on this page" : "Hide it on this page",
          onclick: (e: Event) => {
            e.stopPropagation();
            setPart(p, part, { kind: state.kind === "hidden" ? "follow" : "hidden" });
            changed(true);
            drawProps();
          },
        },
        state.kind === "hidden" ? "Show" : "Hide",
      ),
    );
  });
  const changedAny = PARTS.some((part) => base[part].kind !== "follow");
  return [
    h("h4", { class: "base-head" }, "Default slide"),
    h("ul", { class: "list freeform-layer-list" }, ...rows),
    h(
      "div",
      { class: "row wrap" },
      h(
        "button",
        {
          class: "btn tiny",
          title: "Show every part and put each back where the default slide puts it",
          disabled: !changedAny,
          onclick: () => {
            p.base = { ...followAll() };
            changed(true);
            drawProps();
          },
        },
        "Put all back",
      ),
      changeDefaultButton(),
    ),
  ];
}

/** Opens Settings → Slide template formats, where the default slide is set. */
function changeDefaultButton(): HTMLElement {
  return h(
    "button",
    {
      class: "btn tiny",
      title: "Open Settings → Slide template formats, where the default slide is set",
      onclick: async () => {
        await saveNow();
        window.dispatchEvent(new CustomEvent("remnant-open-settings", { detail: "look" }));
      },
    },
    "Change the default slide…",
  );
}

/** The properties panel for a part of the default slide. */
function baseProps(p: FreeformPage, part: PartName): HTMLElement[] {
  const state = p.base?.[part];
  if (!state) return [];
  const words = part !== "logo";
  const fields: (HTMLElement | null)[] = [
    h("h4", {}, `${PART_NAMES[part]} (default slide)`),
    h(
      "p",
      { class: "hint" },
      words
        ? "From the default slide: its words, font, color and shadow follow Settings. To show other words here, hide it and add a text box."
        : "From the default slide: the picture follows Settings.",
    ),
    h(
      "p",
      { class: "muted" },
      state.kind === "hidden"
        ? "Hidden on this page."
        : state.kind === "moved"
          ? "Moved on this page. Drag it, or its corner to resize it."
          : "Where the default slide puts it. Drag it to move it on this page, or its corner to resize it.",
    ),
    state.kind === "moved" && words ? smallSizeWarning((state.place as TextPlace).size) : null,
    h(
      "div",
      { class: "row wrap" },
      state.kind === "moved"
        ? h(
            "button",
            {
              class: "btn small",
              onclick: () => {
                setPart(p, part, { kind: "follow" });
                changed(true);
                drawProps();
              },
            },
            "Put back",
          )
        : null,
      h(
        "button",
        {
          class: "btn small",
          onclick: () => {
            setPart(p, part, { kind: state.kind === "hidden" ? "follow" : "hidden" });
            changed(true);
            drawProps();
          },
        },
        state.kind === "hidden" ? "Show on this page" : "Hide on this page",
      ),
      changeDefaultButton(),
    ),
  ];
  return fields.filter((x): x is HTMLElement => x !== null);
}

// ---------- pictures whose file is missing ----------

/** Library paths of pictures found missing in the editor, and those found. */
const pictureState = new Map<string, "ok" | "missing" | "checking">();

/** Whether a picture layer's file is missing; checks once, then redraws. */
function isMissing(path: string): boolean {
  if (!path) return true;
  const known = pictureState.get(path);
  if (known === "missing") return true;
  if (known) return false;
  const full = fullPath(path);
  if (!full) return false;
  pictureState.set(path, "checking");
  const img = new Image();
  img.onload = () => pictureState.set(path, "ok");
  img.onerror = () => {
    pictureState.set(path, "missing");
    drawCanvasSoon();
    drawLayers();
  };
  img.src = fileUrl(full);
  return false;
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
  const missing = l.kind === "picture" && isMissing(l.path);
  const box = h(
    "div",
    { class: `layout-box free-box ${l.id === selectedLayer ? "selected" : ""} ${missing ? "missing" : ""}`, title: layerName(l) },
    l.kind === "picture" && missing
      ? h(
          "div",
          { class: "free-missing" },
          `The picture ${l.path} is missing.`,
          h(
            "button",
            {
              class: "btn small",
              onpointerdown: (e: Event) => e.stopPropagation(),
              onclick: (e: Event) => {
                e.stopPropagation();
                selectedLayer = l.id;
                drawAll();
                choosePicture(e.currentTarget as HTMLElement, l);
              },
            },
            "Choose another…",
          ),
        )
      : null,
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
    let moved = false;
    const move = (dx: number, dy: number) => {
      moved = true;
      if (resize) {
        l.width = start.width + dx;
        l.height = start.height + dy;
      } else {
        // Moving a box snaps it to the middle of the screen, with a line to show it.
        const at = snapBox(guides, start.x + dx, start.y + dy, l.width, l.height, STAGE_WIDTH, STAGE_HEIGHT);
        l.x = at.x;
        l.y = at.y;
      }
      keepOnStage(l);
      Object.assign(box.style, { left: `${l.x}px`, top: `${l.y}px`, width: `${l.width}px`, height: `${l.height}px` });
    };
    followPointer(e, scale(), guides, move, () => {
      if (moved) {
        changed();
        drawProps();
      }
    });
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

/** Adds a picture that is already in the Media tab, without a copy. */
async function addPictureFromMedia() {
  const picked = await pickFromMedia(["picture"], "Picture from the Media tab");
  if (!picked) return;
  addLayer({ id: newId(), x: 560, y: 240, width: 800, height: 600, opacity: 100, kind: "picture", path: picked.path });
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
  // The default slide's parts are behind every layer of the page.
  layersHost.append(...baseRows(p));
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
  if (selectedLayer?.startsWith("base:")) {
    const part = selectedLayer.slice(5) as PartName;
    if (p.base && PARTS.includes(part)) {
      propsHost.replaceChildren(...baseProps(p, part));
      return;
    }
    selectedLayer = null;
  }
  const l = layer();
  if (!l) {
    propsHost.replaceChildren(h("h4", {}, `Page ${pageIndex + 1}`), baseSwitch(p), ...backgroundFields(p));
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
    placeButton("Center across", "Put the middle of this layer at the middle of the screen, left to right", () => (l.x = centered(l.width, STAGE_WIDTH))),
    placeButton("Center up and down", "Put the middle of this layer at the middle of the screen, top to bottom", () => (l.y = centered(l.height, STAGE_HEIGHT))),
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
 * and fixes the height. Fill and fit also center it.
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
    l.x = centered(l.width, STAGE_WIDTH);
    l.y = centered(l.height, STAGE_HEIGHT);
  }
  keepOnStage(l);
  changed(true);
  drawProps();
}

/** The page's "Build on the default slide" switch. */
function baseSwitch(p: FreeformPage): HTMLElement {
  return h(
    "div",
    {},
    h(
      "label",
      { class: "inline" },
      h("input", {
        type: "checkbox",
        checked: !!p.base,
        onchange: (e: Event) => {
          if ((e.target as HTMLInputElement).checked) buildOnDefault(p);
          else delete p.base;
          changed(true);
          drawProps();
        },
      }),
      " Build on the default slide",
    ),
    h(
      "p",
      { class: "hint" },
      p.base
        ? "The default slide's logo, heading and wording are behind this page's layers and follow Settings. Hide or move them on this page in the Layers list."
        : "Start this page from the default slide; when the default slide changes in Settings, this page changes too.",
    ),
  );
}

/** The page whose background is waiting for a picture or video to be chosen. */
let choosingBackgroundFor: string | null = null;

function backgroundFields(p: FreeformPage): HTMLElement[] {
  const bg = p.background;
  const choosing = choosingBackgroundFor === p.id;
  const fields: HTMLElement[] = [
    selectField<PageBackground["kind"]>(
      "Background",
      [
        ...(editingAnnouncements || bg.kind === "usual" ? ([["usual", "The announcements background"]] as [PageBackground["kind"], string][]) : []),
        ["defaultSlide", "The default slide's background"],
        ["color", "One color"],
        ["file", "Picture or video"],
      ],
      choosing ? "file" : bg.kind,
      (v) => {
        choosingBackgroundFor = null;
        if (v === "usual") p.background = { kind: "usual" };
        else if (v === "defaultSlide") p.background = { kind: "defaultSlide" };
        else if (v === "color") p.background = { kind: "color", color: "#000000" };
        else choosingBackgroundFor = p.id;
      },
    ),
  ];
  const sources = (label: string) =>
    h(
      "div",
      { class: "row wrap" },
      label ? h("span", { class: "muted" }, label) : null,
      h("button", { class: "btn small", onclick: () => void backgroundFromMedia(p) }, "From the Media tab…"),
      h("button", { class: "btn small", onclick: () => void chooseBackground(p) }, "From this computer…"),
    );
  if (choosing) {
    fields.push(sources("Choose a picture or video:"));
  } else if (bg.kind === "usual") {
    fields.push(h("p", { class: "hint" }, "The background chosen for announcements in Settings → Slide template formats, or the schedule part's own."));
  } else if (bg.kind === "defaultSlide") {
    fields.push(
      h("p", { class: "hint" }, "The season's photo from Settings → Slide template formats → Default slide, faded as it is set there. Black when there is none."),
    );
  } else if (bg.kind === "color") {
    fields.push(colorField("Color", bg.color, (v) => (p.background = { kind: "color", color: v })));
  } else {
    fields.push(sources(bg.path.split("/").pop() ?? ""), h("p", { class: "hint" }, "A video background plays without sound, over and over."));
  }
  return fields;
}

async function chooseBackground(p: FreeformPage) {
  const path = await pickFile("background");
  if (path) {
    p.background = { kind: "file", path };
    choosingBackgroundFor = null;
  }
  changed();
  drawProps();
}

/** A picture or video from the Media tab as the page's background; nothing is copied. */
async function backgroundFromMedia(p: FreeformPage) {
  const picked = await pickFromMedia(["picture", "video"], "Background from the Media tab");
  if (!picked) return;
  p.background = { kind: "file", path: picked.path };
  choosingBackgroundFor = null;
  changed();
  drawProps();
}

/** Offers the Media tab or this computer for a picture layer's picture. */
function choosePicture(anchor: HTMLElement, l: Extract<Layer, { kind: "picture" }>) {
  const use = (path: string) => {
    l.path = path;
    pictureState.delete(path);
    changed(true);
    drawProps();
  };
  choiceMenu(anchor, [
    [
      "From the Media tab…",
      async () => {
        const picked = await pickFromMedia(["picture"], "Picture from the Media tab");
        if (picked) use(picked.path);
      },
    ],
    [
      "From this computer…",
      async () => {
        const path = await pickFile("picture");
        if (path) use(path);
      },
    ],
  ]);
}

function kindFields(l: Layer): (HTMLElement | null)[] {
  switch (l.kind) {
    case "text": {
      const text = richEditor(
        l.text,
        (t) => {
          l.text = t;
          typingIn = `text:${l.id}`;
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
          colorField("Color", l.color, (v) => (l.color = v)),
          checkField("Bold", l.bold, (v) => (l.bold = v)),
          checkField("Italic", l.italic, (v) => (l.italic = v)),
          checkField("Shadow", l.shadow, (v) => (l.shadow = v)),
        ),
        h(
          "div",
          { class: "row wrap" },
          selectField<Align>("Line up", [["left", "Left"], ["center", "Center"], ["right", "Right"]], l.align, (v) => (l.align = v)),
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
            onclick: (e: Event) => choosePicture(e.currentTarget as HTMLElement, l),
          },
          "Choose another picture ▾",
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
          colorField("Color", l.color, (v) => (l.color = v)),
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
        h(
          "button",
          {
            class: "btn small",
            title: "Use a YouTube link saved in the Media tab (the link is copied into this page)",
            onclick: async () => {
              const picked = await pickFromMedia(["youtube"], "YouTube link from the Media tab");
              if (!picked) return;
              try {
                l.url = await api.readYoutubeLink(picked.path);
              } catch (e) {
                ctx.fail(e);
                return;
              }
              changed(true);
              drawProps();
            },
          },
          "From the Media tab…",
        ),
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
  await leaveSermonTemplate();
  try {
    const [pages, look] = await Promise.all([api.getAnnouncements(), api.getLook()]);
    usualBackground = look.backgrounds.announcements ?? null;
    pictureState.clear();
    await refreshDefaultSlide();
    // An empty first page is not saved until something on it changes.
    if (pages.pages.length === 0) pages.pages.push(newAnnouncementPage());
    set = pages;
    editingAnnouncements = true;
    pageIndex = Math.min(pageIndex, pages.pages.length - 1);
    selectedLayer = null;
    startUndo();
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
  startUndo();
  await ctx.reloadSchedule();
}

/** The editor, while it holds the announcement pages; null before then. */
export function announcementsEditor(): HTMLElement | null {
  return editingAnnouncements && set ? editor : null;
}

// ---------- the sermon template ----------
// Settings → Slide template formats → Sermon, when the template is a
// freeform page: the same editor, with one page, where [Sermon title] and
// [Speaker] mark where each sermon's own words go.

/** Opens the freeform sermon template in the editor; `done` is called when
 * the operator presses Done. */
export async function openSermonTemplate(done: () => void) {
  if (editingFile) await closeEditor();
  await leaveAnnouncements();
  try {
    const template = await api.getSermonTemplate();
    if (template.pages.length === 0) template.pages.push({ id: newId(), background: { kind: "defaultSlide" }, layers: [] });
    template.pages.length = 1;
    pictureState.clear();
    await refreshDefaultSlide();
    set = template;
    editingSermon = true;
    sermonDone = done;
    pageIndex = 0;
    selectedLayer = null;
    startUndo();
    buildEditor();
    // A template made just now from the standard one is saved straight away.
    await api.saveSermonTemplate(template);
  } catch (e) {
    ctx.fail(e);
  }
  ctx.changed();
}

/** Saves the sermon template and lets the editor go. */
export async function leaveSermonTemplate() {
  if (!editingSermon) return;
  await saveNow();
  editingSermon = false;
  sermonDone = null;
  set = null;
  pageIndex = 0;
  selectedLayer = null;
  startUndo();
}

/** The editor, while it holds the sermon template; null otherwise. */
export function sermonTemplateEditor(): HTMLElement | null {
  return editingSermon && set ? editor : null;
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
    ),
    h(
      "p",
      { class: "hint" },
      "Make your own slides: text, pictures, shapes and YouTube videos, placed wherever you like.",
    ),
    list,
  ),
  detail,
);

export function freeformTab(): HTMLElement {
  const lib = ctx.overview?.library;
  if (!lib) return emptyState("freeform", "Choose a library folder in Settings to begin.");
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
  if (sets.length === 0) list.append(h("li", { class: "list-empty" }, emptyState("freeform", "No freeform slides yet.")));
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
    detail.replaceChildren(emptyState("freeform", "Pick freeform slides to see them, or press New freeform slides."));
  }
  return view;
}
