// The order of service (left column). With no schedule open it lists the
// library's schedules and templates and makes a new week's schedule from a
// template. With one open it lists the entries in order:
//
// - click an entry to look at its slides (nothing goes live);
// - double-click it, or press Enter, to send it to the sanctuary screen;
// - the entry that is live is marked, and Next at the end of an item moves
//   to the next entry (Shift+Right and Shift+Left jump between entries).
//
// Every edit (add, move, remove, rename, fill) is saved at once.

import {
  api,
  itemKey,
  type OutputContent,
  type ItemRef,
  type Schedule,
  type ScheduleEntry,
  type ScheduleList,
  type ScheduleSummary,
  type ScheduleView,
} from "../shared/api";
import { ask } from "@tauri-apps/plugin-dialog";
import { ctx } from "./context";
import { h, showDate } from "./dom";
import { entryLookPanel, hasOwnLook } from "./entry-look";
import { draggable, dropTarget, type DragPayload, type DropHalf } from "./drag";
import { Stage } from "../shared/render";
import { emptyState, icon } from "./icons";
import { closePack, initPacks, openPack, packSchedule, savePack, savePackAs } from "./pack";
import { autoFillOn } from "./auto-fill-settings";
import { sabbathCheckArea } from "./service-tools";

const DEFAULT_SLIDE: ItemRef = { kind: "defaultSlide" };

/** Shows an item's slides in the matching library tab. Set by main.ts. */
let showItem: (item: ItemRef) => void = () => {};

let list: ScheduleList | null = null;
let renamingId: string | null = null;
/** The entry clicked last; its edit buttons show. */
let focusedId: string | null = null;
/** Which entry's tools showed last, and when. The tools appear under the
 * entry after its first click, so the second click of a double-click can
 * land on one of them; for a moment after they show, a click there is
 * ignored and a double-click there goes live, as on the rest of the entry. */
let toolsShown: { id: string; at: number } | null = null;
const TOOLS_SETTLE_MS = 700;

function toolsJustShown(id: string): boolean {
  return toolsShown?.id === id && performance.now() - toolsShown.at < TOOLS_SETTLE_MS;
}

/** Stops a click on the tools, before any button sees it, while they have
 * only just appeared. */
function settleTools(id: string, tools: HTMLElement): HTMLElement {
  tools.addEventListener(
    "click",
    (e) => {
      if (!toolsJustShown(id)) return;
      e.stopPropagation();
      e.preventDefault();
    },
    { capture: true },
  );
  return tools;
}
/** The entry whose Look panel is open. */
let lookOpenId: string | null = null;
/** The schedule file whose "open on another computer" warning was dismissed. */
let alsoOpenDismissed: string | null = null;
/** The template (file name) being renamed in the list. */
let renamingTemplate: string | null = null;
/** The saved schedule (file name) being renamed in the list. */
let renamingSchedule: string | null = null;
let newDate = nextSabbath();
let newTemplate: string | null = null;

const host = h("div", { class: "schedule-body" });

/** The coming Saturday (today, if today is Saturday) as YYYY-MM-DD. */
export function nextSabbath(today = new Date()): string {
  const d = new Date(today.getFullYear(), today.getMonth(), today.getDate());
  d.setDate(d.getDate() + ((6 - d.getDay() + 7) % 7));
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

export function initSchedulePanel(show: (item: ItemRef) => void): HTMLElement {
  showItem = show;
  initPacks(loadSchedules);
  // A line of the Sabbath morning check opens its part.
  window.addEventListener("remnant-open-entry", (e) => {
    const id = String((e as CustomEvent).detail ?? "");
    const entry = ctx.schedule?.schedule.entries.find((x) => x.id === id);
    if (entry) void pick(entry);
  });
  return host;
}

/** Reads the library's schedules again (after the library changes). */
export async function loadSchedules() {
  if (!ctx.overview?.library) {
    list = null;
    // A pack can be open without a library.
    try {
      ctx.setSchedule(await api.getSchedule());
    } catch (e) {
      ctx.fail(e);
    }
    return;
  }
  try {
    list = await api.listSchedules();
    if (!newTemplate || !list.templates.some((t) => t.file === newTemplate)) {
      newTemplate = list.templates[0]?.file ?? null;
    }
    ctx.setSchedule(list.open);
  } catch (e) {
    ctx.fail(e);
  }
}

function copy(): Schedule {
  return structuredClone(ctx.schedule!.schedule);
}

async function edit(change: (s: Schedule) => void) {
  if (!ctx.schedule) return;
  const s = copy();
  change(s);
  await ctx.saveSchedule(s);
}

function selectedItem(): ItemRef | null {
  return ctx.selection?.item ?? null;
}

async function pick(entry: ScheduleEntry) {
  focusedId = entry.id;
  if (!entry.item) {
    ctx.say(`"${entry.label}" has nothing in it yet. Pick a hymn, song, passage or the announcements, then press Put here.`);
    render();
    return;
  }
  await ctx.select(entry.item, 0, entry.id);
  showItem(entry.item);
}

async function goLive(entry: ScheduleEntry) {
  if (!entry.item) return;
  await ctx.goLive(entry.item, 0, entry.id);
  await pick(entry);
}

// ---------- no schedule open ----------

const openPackButton = () =>
  h(
    "button",
    {
      class: "btn",
      title: "Run a service from a pack file, such as one on a USB stick. Your library is not changed.",
      onclick: () => void openPack(),
    },
    "Open a pack…",
  );

function chooser(): HTMLElement {
  if (!ctx.overview?.library) {
    return h(
      "div",
      { class: "column" },
      emptyState("calendar", "Choose a library folder in Settings to make schedules, or open a pack."),
      h("div", { class: "row" }, openPackButton()),
    );
  }
  if (!list) return h("p", { class: "hint" }, "Loading…");
  const templateSelect = h(
    "select",
    { onchange: (e: Event) => (newTemplate = (e.target as HTMLSelectElement).value || null) },
    ...list.templates.map((t) => h("option", { value: t.file, selected: t.file === newTemplate }, t.title)),
    h("option", { value: "", selected: newTemplate === null }, "Empty schedule"),
  );
  const dateInput = h("input", {
    type: "date",
    value: newDate,
    onchange: (e: Event) => (newDate = (e.target as HTMLInputElement).value),
  });
  // The templates stay at the bottom of the panel; the schedules, newest
  // date first, scroll above them.
  return h(
    "div",
    { class: "column chooser" },
    h(
      "div",
      { class: "new-schedule" },
      h("label", {}, "New schedule for", dateInput),
      h("label", {}, "From template", templateSelect),
      h(
        "button",
        {
          class: "btn primary",
          onclick: async () => {
            try {
              ctx.setSchedule(await api.newSchedule(newTemplate, newDate));
              await loadSchedules();
            } catch (e) {
              ctx.fail(e);
            }
          },
        },
        "Make schedule",
      ),
      openPackButton(),
    ),
    list.schedules.length > 0
      ? h("h3", {}, "Schedules")
      : emptyState("calendar", "No schedules yet. Pick a date and a template, then press Make schedule."),
    h(
      "div",
      { class: "schedule-scroll" },
      ...list.schedules.map(scheduleRow),
    ),
    h("div", { class: "template-pin" }, h("h3", {}, "Templates"), ...list.templates.map(templateRow)),
  );
}

/** A name box in the list: Enter keeps the new name, Escape leaves it. */
function renameBox(label: string, title: string, done: (value: string | null) => void): HTMLElement {
  const input = h("input", {
    class: "rename",
    value: title,
    "aria-label": label,
    onkeydown: (e: KeyboardEvent) => {
      if (e.key === "Enter") {
        e.preventDefault();
        (e.target as HTMLInputElement).blur();
      } else if (e.key === "Escape") {
        done(null);
      }
    },
    onblur: (e: FocusEvent) => {
      const value = (e.target as HTMLInputElement).value.trim();
      done(value && value !== title ? value : null);
    },
  }) as HTMLInputElement;
  queueMicrotask(() => {
    input.focus();
    input.select();
  });
  return input;
}

/** One saved schedule in the list, with Rename and Delete. */
function scheduleRow(s: ScheduleSummary): HTMLElement {
  if (renamingSchedule === s.file) {
    let finished = false;
    const box = renameBox("Schedule name", s.title, (value) => {
      // Escape redraws the list, which blurs the box; act only once.
      if (finished) return;
      finished = true;
      renamingSchedule = null;
      if (value) void renameSchedule(s, value);
      else render();
    });
    return h("div", { class: "template-row" }, h("strong", { class: "rename-date" }, s.date ? showDate(s.date) : "No date"), box);
  }
  return h(
    "div",
    { class: "template-row" },
    h(
      "button",
      { class: "list-item grow", onclick: () => void open(s.file, false) },
      h("strong", {}, s.date ? showDate(s.date) : "No date"),
      " ",
      s.title,
    ),
    h(
      "button",
      { class: "btn small", title: "Give this schedule a new name", onclick: () => ((renamingSchedule = s.file), render()) },
      "Rename",
    ),
    h("button", { class: "btn small", title: "Delete this schedule", onclick: () => void deleteSchedule(s) }, "Delete"),
  );
}

async function renameSchedule(s: ScheduleSummary, title: string) {
  try {
    const renamed = await api.renameSchedule(s.file, title);
    ctx.say(`Renamed "${s.title}" to "${renamed.title}".`);
  } catch (e) {
    ctx.fail(e);
  }
  await loadSchedules();
}

/** One template in the list, with Copy, Rename and Delete. */
function templateRow(t: ScheduleSummary): HTMLElement {
  if (renamingTemplate === t.file) {
    const input = h("input", {
      class: "rename",
      value: t.title,
      "aria-label": "Template name",
      onkeydown: (e: KeyboardEvent) => {
        if (e.key === "Enter") {
          e.preventDefault();
          (e.target as HTMLInputElement).blur();
        } else if (e.key === "Escape") {
          renamingTemplate = null;
          render();
        }
      },
      onblur: (e: FocusEvent) => {
        const value = (e.target as HTMLInputElement).value.trim();
        renamingTemplate = null;
        if (value && value !== t.title) void renameTemplate(t, value);
        else render();
      },
    });
    queueMicrotask(() => {
      input.focus();
      input.select();
    });
    return h("div", { class: "template-row" }, input);
  }
  return h(
    "div",
    { class: "template-row" },
    h("button", { class: "list-item grow", title: "Change this template", onclick: () => void open(t.file, true) }, t.title),
    h(
      "button",
      { class: "btn small", title: "Make a copy of this template", onclick: () => void duplicateTemplate(t) },
      "Copy",
    ),
    h(
      "button",
      { class: "btn small", title: "Give this template a new name", onclick: () => ((renamingTemplate = t.file), render()) },
      "Rename",
    ),
    h("button", { class: "btn small", title: "Delete this template", onclick: () => void deleteTemplate(t) }, "Delete"),
  );
}

async function duplicateTemplate(t: ScheduleSummary) {
  try {
    const copy = await api.duplicateTemplate(t.file, `${t.title} copy`);
    await loadSchedules();
    // Start naming the copy straight away.
    renamingTemplate = copy.file;
    ctx.say(`Made a copy of "${t.title}". Type a name for it.`);
    render();
  } catch (e) {
    ctx.fail(e);
  }
}

async function renameTemplate(t: ScheduleSummary, title: string) {
  try {
    const renamed = await api.renameTemplate(t.file, title);
    if (newTemplate === t.file) newTemplate = renamed.file;
    ctx.say(`Renamed "${t.title}" to "${renamed.title}".`);
  } catch (e) {
    ctx.fail(e);
  }
  await loadSchedules();
}

async function deleteTemplate(t: ScheduleSummary) {
  const sure = await ask(
    `Delete the template "${t.title}"? Schedules already made from it are kept. This can't be undone.`,
    { title: "Delete template", kind: "warning", okLabel: "Delete", cancelLabel: "Keep it" },
  );
  if (!sure) return;
  try {
    await api.deleteTemplate(t.file);
    ctx.say(`Deleted the template "${t.title}".`);
  } catch (e) {
    ctx.fail(e);
  }
  await loadSchedules();
}

async function deleteSchedule(s: ScheduleSummary) {
  const name = `${s.date ? showDate(s.date) + " " : ""}${s.title}`;
  const sure = await ask(`Delete the schedule "${name}"? This can't be undone.`, {
    title: "Delete schedule",
    kind: "warning",
    okLabel: "Delete",
    cancelLabel: "Keep it",
  });
  if (!sure) return;
  try {
    await api.deleteSchedule(s.file);
    ctx.say(`Deleted the schedule "${name}".`);
  } catch (e) {
    ctx.fail(e);
  }
  await loadSchedules();
}

async function removeEntry(entry: ScheduleEntry, index: number) {
  const sure = await ask(`Remove "${entry.label}" from this schedule?`, {
    title: "Remove from the schedule",
    kind: "warning",
    okLabel: "Remove",
    cancelLabel: "Keep it",
  });
  if (!sure) return;
  if (focusedId === entry.id) focusedId = null;
  await edit((s) => s.entries.splice(index, 1));
}

/** Puts a dragged item or entry where it was dropped on entry `index`. */
async function dropOnEntry(payload: DragPayload, half: DropHalf, index: number) {
  const entries = ctx.schedule?.schedule.entries ?? [];
  const target = entries[index];
  if (payload.kind === "entry") {
    const at = half === "top" ? index : index + 1;
    if (at === payload.index || at === payload.index + 1) return;
    await edit((s) => {
      const [moved] = s.entries.splice(payload.index, 1);
      if (moved) s.entries.splice(at > payload.index ? at - 1 : at, 0, moved);
    });
    return;
  }
  if (target && !target.item) {
    // An empty part (such as "Opening hymn") is filled by what is dropped on it.
    await edit((s) => setEntry(s, index, { item: payload.item }));
    ctx.say(`Put ${payload.label} in "${target.label}".`);
    return;
  }
  const at = half === "top" ? index : index + 1;
  await edit((s) => s.entries.splice(at, 0, { id: "", label: payload.label, item: payload.item }));
}

async function open(file: string, template: boolean) {
  try {
    ctx.setSchedule(await api.openSchedule(file, template));
  } catch (e) {
    ctx.fail(e);
  }
}

// ---------- a schedule is open ----------

/** The small slide pictures beside the entries, kept between redraws. */
const thumbs = new Map<string, { key: string; host: HTMLElement; stage: Stage | null }>();

/** A small picture of an entry's first slide (or an empty box). */
function thumbnail(id: string, content: OutputContent | null | undefined): HTMLElement {
  const shape = ctx.live?.shape ?? "16:9";
  const key = content ? `${shape}|${JSON.stringify(content)}` : "";
  const kept = thumbs.get(id);
  if (kept && kept.key === key) return kept.host;
  kept?.stage?.dispose();
  const host = h("div", { class: `entry-thumb ${content ? "" : "none"}`, "aria-hidden": "true" });
  let stage: Stage | null = null;
  if (content) {
    stage = new Stage(host, true, false);
    stage.setShape(shape);
    stage.show(content);
  } else host.append(icon("slides", 16));
  thumbs.set(id, { key, host, stage });
  return host;
}

/** Lets go of the pictures of entries that are no longer in the order of
 * service (deleted, or from a schedule that was closed). */
function forgetThumbnails(entries: ScheduleEntry[]) {
  const ids = new Set(entries.map((e) => e.id));
  for (const [id, kept] of thumbs) {
    if (ids.has(id)) continue;
    kept.stage?.dispose();
    thumbs.delete(id);
  }
}

function entryRow(entry: ScheduleEntry, index: number): HTMLElement {
  const view = ctx.schedule!.entries[index];
  const live = ctx.live?.scheduleEntry === entry.id;
  const selected = ctx.selection?.scheduleEntry === entry.id || focusedId === entry.id;
  const count = ctx.schedule!.schedule.entries.length;
  const sel = selectedItem();

  let label: HTMLElement;
  if (renamingId === entry.id) {
    const input = h("input", {
      class: "rename",
      value: entry.label,
      onkeydown: (e: KeyboardEvent) => {
        if (e.key === "Enter") {
          e.preventDefault();
          (e.target as HTMLInputElement).blur();
        } else if (e.key === "Escape") {
          renamingId = null;
          render();
        }
      },
      onblur: (e: FocusEvent) => {
        const value = (e.target as HTMLInputElement).value.trim();
        renamingId = null;
        if (value && value !== entry.label) void edit((s) => setEntry(s, index, { label: value }));
        else render();
      },
    });
    queueMicrotask(() => {
      input.focus();
      input.select();
    });
    label = input;
  } else {
    label = h("strong", { class: "entry-label" }, entry.label);
  }

  const detail = view?.problem
    ? h("span", { class: "entry-problem" }, view.problem)
    : view?.description && view.description !== entry.label
      ? h("span", { class: "entry-detail" }, view.description)
      : !entry.item
        ? h("span", { class: "entry-detail muted" }, "Nothing in it yet")
        : null;

  const row = h(
    "div",
    {
      class: `entry ${live ? "is-live" : ""} ${selected ? "selected" : ""} ${entry.item ? "" : "empty"}`,
      onclick: () => void pick(entry),
      ondblclick: () => void goLive(entry),
      title: entry.item ? "Click to see the slides, Go live or double-click to show it now, drag to move" : "Drag to move",
    },
    h(
      "div",
      { class: "entry-main" },
      thumbnail(entry.id, view?.thumbnail),
      h(
        "div",
        { class: "entry-text" },
        h(
          "div",
          { class: "entry-head" },
          label,
          hasOwnLook(entry) && h("span", { class: "badge", title: "Has its own background or transition" }, "Own look"),
          live && h("span", { class: "badge live" }, "Live"),
        ),
        detail,
      ),
      // A part that is already live shows Live instead: pressing Go live
      // again would start it over at its first slide.
      entry.item &&
        !live &&
        h(
          "button",
          {
            class: "btn small primary entry-go-live",
            title: "Show this part on the sanctuary screen now",
            onclick: (e: Event) => {
              e.stopPropagation();
              void goLive(entry);
            },
            ondblclick: (e: Event) => e.stopPropagation(),
          },
          "Go live",
        ),
    ),
    focusedId === entry.id &&
    settleTools(entry.id, h(
      "div",
      {
        class: "entry-tools",
        onclick: (e: Event) => e.stopPropagation(),
        ondblclick: (e: Event) => {
          e.stopPropagation();
          if (toolsJustShown(entry.id)) void goLive(entry);
        },
      },
      sel &&
        (!entry.item || itemKey(entry.item) !== itemKey(sel)) &&
        h(
          "button",
          {
            class: "btn small",
            title: "Put the item you picked into this part of the service",
            onclick: () => void edit((s) => setEntry(s, index, { item: sel })),
          },
          "Put here",
        ),
      h("button", { class: "btn small", title: "Rename", onclick: () => ((renamingId = entry.id), render()) }, "Rename"),
      h(
        "button",
        { class: "btn small", title: "Move up", disabled: index === 0, onclick: () => void edit((s) => move(s, index, -1)) },
        "↑",
      ),
      h(
        "button",
        { class: "btn small", title: "Move down", disabled: index === count - 1, onclick: () => void edit((s) => move(s, index, 1)) },
        "↓",
      ),
      (entry.item?.kind === "hymn" || entry.item?.kind === "song" || (entry.item?.kind === "passage" && !!entry.item.bible)) &&
        h(
          "button",
          {
            class: "btn small",
            title: entry.item?.kind === "passage" ? "Show or leave off the version's copyright line on this passage's slides" : "Show or leave off the small credit line on this song's slides",
            onclick: () =>
              void edit((s) => {
                const e = s.entries[index];
                if (!e) return;
                const options = { ...e.options };
                if (options.hideCredit) delete options.hideCredit;
                else options.hideCredit = true;
                e.options = options;
              }),
          },
          entry.options?.hideCredit ? "Show credit" : "Hide credit",
        ),
      entry.item &&
        h(
          "button",
          {
            class: `btn small ${lookOpenId === entry.id ? "on" : ""}`,
            title: "A background or transition for this part only",
            onclick: () => ((lookOpenId = lookOpenId === entry.id ? null : entry.id), render()),
          },
          "Look",
        ),
      entry.item &&
        h(
          "button",
          { class: "btn small", title: "Empty this part (keeps its name)", onclick: () => void edit((s) => setEntry(s, index, { item: undefined })) },
          "Empty",
        ),
      entry.item?.kind !== "defaultSlide" &&
        h(
          "button",
          {
            class: "btn small",
            title: "Put the default slide into this part of the service",
            onclick: () => void edit((s) => setEntry(s, index, { item: DEFAULT_SLIDE })),
          },
          "Default slide",
        ),
      h(
        "button",
        { class: "btn small", title: "Remove from the schedule", onclick: () => void removeEntry(entry, index) },
        "✕",
      ),
    )),
    focusedId === entry.id && entry.item?.kind === "sermon" && sermonFields(entry, index),
    focusedId === entry.id && (entry.item?.kind === "offering" || entry.item?.kind === "specialMusic") && lineField(entry, index),
    focusedId === entry.id && lookOpenId === entry.id && entry.item && entryLookPanel(entry, index, edit),
  );
  if (focusedId === entry.id && toolsShown?.id !== entry.id) toolsShown = { id: entry.id, at: performance.now() };
  if (renamingId !== entry.id) draggable(row, () => ({ kind: "entry", index, label: entry.label }));
  return dropTarget(row, (payload, half) => void dropOnEntry(payload, half, index));
}

/** A sermon part's title and speaker boxes, kept between redraws while
 * its words are unchanged, so typing in them is never lost. */
const sermonBoxes = new Map<string, { key: string; host: HTMLElement }>();

/** The title and speaker of a sermon part, typed on the part itself; the
 * slide is made from Settings → Slide template formats → Sermon. */
function sermonFields(entry: ScheduleEntry, index: number): HTMLElement {
  const item = entry.item as Extract<ItemRef, { kind: "sermon" }>;
  const key = `${index}\n${item.title}\n${item.speaker}`;
  const kept = sermonBoxes.get(entry.id);
  if (kept && kept.key === key) return kept.host;
  const field = (label: string, value: string, placeholder: string, which: "title" | "speaker") =>
    h(
      "label",
      { class: "inline sermon-field" },
      `${label} `,
      h("input", {
        value,
        placeholder,
        onkeydown: (e: KeyboardEvent) => {
          if (e.key === "Enter") (e.target as HTMLInputElement).blur();
        },
        onchange: (e: Event) => {
          const v = (e.target as HTMLInputElement).value.trim();
          void edit((s) => {
            const part = s.entries[index];
            if (part?.item?.kind === "sermon") part.item = { ...part.item, [which]: v };
          });
        },
      }),
    );
  const host = h(
    "div",
    {
      class: "sermon-fields",
      onclick: (e: Event) => e.stopPropagation(),
      ondblclick: (e: Event) => e.stopPropagation(),
    },
    field("Title", item.title, "The sermon title", "title"),
    field("Speaker", item.speaker, "Who is speaking", "speaker"),
    h("p", { class: "hint" }, "Its look is set in Settings → Slide template formats → Sermon."),
  );
  sermonBoxes.set(entry.id, { key, host });
  return host;
}

/** The one line typed on an offering or special music part, kept between
 * redraws like the sermon's boxes. */
const lineBoxes = new Map<string, { key: string; host: HTMLElement }>();

/** What the offering is for, or who sings or plays the special music, typed
 * on the part itself; the slide is the default slide with these words. */
function lineField(entry: ScheduleEntry, index: number): HTMLElement {
  const item = entry.item as Extract<ItemRef, { kind: "offering" | "specialMusic" }>;
  const offering = item.kind === "offering";
  const value = offering ? item.designation : item.performer;
  const key = `${index}\n${item.kind}\n${value}`;
  const kept = lineBoxes.get(entry.id);
  if (kept && kept.key === key) return kept.host;
  const host = h(
    "div",
    {
      class: "sermon-fields",
      onclick: (e: Event) => e.stopPropagation(),
      ondblclick: (e: Event) => e.stopPropagation(),
    },
    h(
      "label",
      { class: "inline sermon-field" },
      offering ? "For " : "Performer ",
      h("input", {
        value,
        placeholder: offering ? "What it is for, such as Local Church Budget" : "Who is singing or playing",
        onkeydown: (e: KeyboardEvent) => {
          if (e.key === "Enter") (e.target as HTMLInputElement).blur();
        },
        onchange: (e: Event) => {
          const v = (e.target as HTMLInputElement).value.trim();
          void edit((s) => {
            const part = s.entries[index];
            if (part?.item?.kind === "offering") part.item = { kind: "offering", designation: v };
            else if (part?.item?.kind === "specialMusic") part.item = { kind: "specialMusic", performer: v };
          });
        },
      }),
    ),
    h(
      "p",
      { class: "hint" },
      `Left empty, the slide shows "${offering ? "Offering" : "Special Music"}" alone. Its look is set in Settings → Slide template formats → ${offering ? "Offering" : "Special music"}.`,
    ),
  );
  lineBoxes.set(entry.id, { key, host });
  return host;
}

/** Adds an offering or special music part at the end and opens its box. */
async function addLinePart(label: string, item: ItemRef) {
  await edit((x) => x.entries.push({ id: "", label, item }));
  const entries = ctx.schedule?.schedule.entries ?? [];
  const last = entries[entries.length - 1];
  if (last) {
    focusedId = last.id;
    render();
    queueMicrotask(() => lineBoxes.get(last.id)?.host.querySelector("input")?.focus());
  }
}

function move(s: Schedule, index: number, by: number) {
  const [entry] = s.entries.splice(index, 1);
  if (entry) s.entries.splice(index + by, 0, entry);
}

function setEntry(s: Schedule, index: number, change: Partial<ScheduleEntry>) {
  const entry = s.entries[index];
  if (!entry) return;
  Object.assign(entry, change);
  if (!entry.item) delete entry.item;
}

/** How an item reads in Auto fill's questions. */
function describeItem(item: ItemRef | undefined, entryId?: string): string {
  if (!item) return "nothing";
  switch (item.kind) {
    case "hymn":
      return `hymn ${item.number}`;
    case "passage":
      return item.reference;
    case "sermon":
      return [item.title && `"${item.title}"`, item.speaker && `by ${item.speaker}`].filter(Boolean).join(" ") || "an empty sermon";
    case "offering":
      return item.designation ? `the offering for ${item.designation}` : "the offering with nothing under its heading";
    case "specialMusic":
      return item.performer ? `special music by ${item.performer}` : "special music with no name under its heading";
    default:
      return ctx.schedule?.entries.find((e) => e.id === entryId)?.description ?? "something else";
  }
}

let autoFilling = false;

/**
 * Fills the open schedule from the bulletin sheet's column for its date
 * (Settings → Auto-compile). A part that already holds something is
 * replaced only if the operator says so, each time.
 */
async function autoFill(button: HTMLButtonElement) {
  const view = ctx.schedule;
  if (!view || autoFilling) return;
  autoFilling = true;
  button.disabled = true;
  button.textContent = "Reading the sheet…";
  try {
    const plan = await api.autoFillPlan(view.schedule);
    const take: typeof plan.parts = [];
    for (const change of plan.parts) {
      const c = change.current;
      const empty =
        !c ||
        (c.kind === "sermon" && !c.title && !c.speaker) ||
        (c.kind === "offering" && !c.designation) ||
        (c.kind === "specialMusic" && !c.performer);
      if (
        empty ||
        (await ask(
          `${change.label} has ${describeItem(change.current, change.entry)}. Replace it with ${describeItem(change.item)} from the sheet?`,
          { title: "Auto fill", kind: "warning", okLabel: "Replace it", cancelLabel: "Keep it" },
        ))
      ) {
        take.push(change);
      }
    }
    let announcements = 0;
    if (plan.announcements) {
      const list = await api.getAnnouncementList();
      const now = list.announcements.length;
      const sheet = plan.announcements.length;
      if (
        now === 0 ||
        (await ask(
          `There ${now === 1 ? "is 1 announcement" : `are ${now} announcements`} already. Replace ${now === 1 ? "it" : "them"} with the ${sheet === 1 ? "1 announcement" : `${sheet} announcements`} from the sheet?`,
          { title: "Auto fill", kind: "warning", okLabel: "Replace them", cancelLabel: "Keep them" },
        ))
      ) {
        await api.saveAnnouncementList({ ...list, announcements: plan.announcements });
        announcements = sheet;
      }
    }
    const filled = take.filter((c) => c.insertAt === undefined);
    // Parts the schedule didn't have (an offering or special music), added
    // in order so each lands at its place.
    const added = take.filter((c) => c.insertAt !== undefined).sort((a, b) => (a.insertAt ?? 0) - (b.insertAt ?? 0));
    if (take.length > 0 && ctx.schedule) {
      await edit((s) => {
        for (const change of filled) {
          const entry = s.entries.find((e) => e.id === change.entry);
          if (entry) entry.item = change.item;
        }
        for (const change of added) {
          const at = Math.min(change.insertAt ?? s.entries.length, s.entries.length);
          s.entries.splice(at, 0, { id: "", label: change.label, ...(change.item ? { item: change.item } : {}) });
        }
      });
    }
    const done = [
      filled.length > 0 && `${filled.length} ${filled.length === 1 ? "part" : "parts"}`,
      announcements > 0 && `${announcements} ${announcements === 1 ? "announcement" : "announcements"}`,
    ].filter(Boolean);
    const said =
      done.length > 0
        ? `Auto fill filled ${done.join(" and ")} from the sheet.`
        : added.length > 0
          ? ""
          : "Auto fill changed nothing.";
    // "It added a part called Special music, filled from the sheet."
    const addedSaid =
      added.length > 0 &&
      `${said ? "It" : "Auto fill"} added ${added.map((c) => `a part called ${c.label}`).join(" and ")}, filled from the sheet.`;
    ctx.say([said, addedSaid, ...plan.notes].filter(Boolean).join(" "), plan.notes.length > 0 ? "error" : "ok");
    if (announcements > 0) await ctx.refresh();
  } catch (e) {
    ctx.fail(e);
  } finally {
    autoFilling = false;
    button.disabled = false;
    button.textContent = "Auto fill";
  }
}

function openSchedule(): HTMLElement {
  const view = ctx.schedule!;
  const s = view.schedule;
  forgetThumbnails(s.entries);
  const sel = selectedItem();
  const heading = view.template ? `Template: ${s.title}` : `${s.date ? showDate(s.date) + " · " : ""}${s.title}`;
  const pack = view.pack;
  return h(
    "div",
    { class: "column" },
    h(
      "div",
      { class: "schedule-head" },
      h("strong", {}, heading),
      !pack &&
        !view.template &&
        h(
          "button",
          {
            class: "btn small",
            title: "Save this service and every file it uses as one file, for a USB stick or another computer",
            onclick: () => void packSchedule(),
          },
          "Pack…",
        ),
      !pack &&
        !view.template &&
        autoFillOn() &&
        h(
          "button",
          {
            class: "btn small",
            title: s.date
              ? `Fill this schedule from the bulletin sheet's column for ${showDate(s.date)}`
              : "This schedule has no date, so Auto fill can't tell which week to use",
            onclick: (e: Event) => void autoFill(e.currentTarget as HTMLButtonElement),
          },
          "Auto fill",
        ),
      pack
        ? h("button", { class: "btn small", title: "Back to your library's schedules", onclick: () => void closePack() }, "Close pack")
        : h(
            "button",
            {
              class: "btn small",
              title: "Back to the list of schedules",
              onclick: async () => {
                await api.closeSchedule();
                ctx.setSchedule(null);
                await loadSchedules();
              },
            },
            "Close",
          ),
    ),
    pack &&
      h(
        "div",
        { class: "pack-bar", title: pack.file },
        h(
          "p",
          {},
          h("strong", {}, `Pack: ${pack.name}`),
          pack.dirty && h("span", { class: "badge" }, "Not saved"),
        ),
        h(
          "p",
          { class: "hint" },
          "The service runs from the pack. Parts you add come from your library, and changes stay in the pack until you save it.",
        ),
        h(
          "div",
          { class: "row" },
          h(
            "button",
            { class: "btn small primary", disabled: !pack.dirty, title: "Save the changes into the pack file", onclick: () => void savePack() },
            "Save",
          ),
          h("button", { class: "btn small", title: "Save a copy as a new pack", onclick: () => void savePackAs() }, "Save as…"),
        ),
      ),
    view.template && h("p", { class: "hint" }, "Changes here apply to new schedules made from this template."),
    !view.template && sabbathCheckArea(),
    syncWarnings(view),
    ...s.entries.map((e, i) => entryRow(e, i)),
    dropTarget(
      h(
        "div",
        { class: `schedule-end ${s.entries.length === 0 ? "is-empty" : ""}` },
        s.entries.length === 0
          ? emptyState("calendar", "Nothing here yet. Drag a hymn, song, passage or other item here, or pick one and press Add picked item.")
          : "Drag items here to add them at the end",
      ),
      (payload) =>
        void edit((x) => {
          if (payload.kind === "item") x.entries.push({ id: "", label: payload.label, item: payload.item });
          else {
            const [moved] = x.entries.splice(payload.index, 1);
            if (moved) x.entries.push(moved);
          }
        }),
    ),
    h(
      "div",
      { class: "row wrap" },
      h(
        "button",
        {
          class: "btn",
          disabled: !sel,
          title: "Add the item you picked to the end",
          onclick: () =>
            void edit((x) => x.entries.push({ id: "", label: ctx.selection!.presentation.title, item: sel! })),
        },
        "Add picked item",
      ),
      h(
        "button",
        {
          class: "btn",
          title: "Add the default slide to the end",
          onclick: () => void edit((x) => x.entries.push({ id: "", label: "Default slide", item: DEFAULT_SLIDE })),
        },
        "Add default slide",
      ),
      h(
        "button",
        {
          class: "btn",
          title: "Add a slide with the sermon title and the speaker, then type them on it",
          onclick: async () => {
            await edit((x) => x.entries.push({ id: "", label: "Sermon", item: { kind: "sermon", title: "", speaker: "" } }));
            const entries = ctx.schedule?.schedule.entries ?? [];
            const last = entries[entries.length - 1];
            if (last) {
              focusedId = last.id;
              render();
              queueMicrotask(() => sermonBoxes.get(last.id)?.host.querySelector("input")?.focus());
            }
          },
        },
        "Add sermon",
      ),
      h(
        "button",
        {
          class: "btn",
          title: "Add the offering slide: the default slide with Offering and what the offering is for",
          onclick: () => void addLinePart("Offering", { kind: "offering", designation: "" }),
        },
        "Add offering",
      ),
      h(
        "button",
        {
          class: "btn",
          title: "Add the special music slide: the default slide with Special Music and who is singing or playing",
          onclick: () => void addLinePart("Special music", { kind: "specialMusic", performer: "" }),
        },
        "Add special music",
      ),
      h(
        "button",
        {
          class: "btn",
          title: "Add a part to fill in later, such as Prayer",
          onclick: async () => {
            await edit((x) => x.entries.push({ id: "", label: "New part" }));
            const entries = ctx.schedule?.schedule.entries ?? [];
            const last = entries[entries.length - 1];
            if (last) {
              renamingId = last.id;
              focusedId = last.id;
              render();
            }
          },
        },
        "Add part",
      ),
      !view.template &&
        !pack &&
        h(
          "button",
          {
            class: "btn",
            title: "Save this order as a template for later weeks",
            onclick: async () => {
              try {
                const t = await api.saveAsTemplate(s.title);
                ctx.say(`Saved the template "${t.title}".`);
              } catch (e) {
                ctx.fail(e);
              }
            },
          },
          "Save as template",
        ),
    ),
  );
}

/** Checks the open schedule's files again. */
async function checkAgain() {
  try {
    ctx.setSchedule(await api.getSchedule());
  } catch (e) {
    ctx.fail(e);
  }
}

/**
 * Warnings for a library shared between computers: the schedule is open on
 * another computer, or files it needs are missing or still in the cloud.
 */
function syncWarnings(view: ScheduleView): HTMLElement | false {
  const other = view.sync.alsoOpen;
  const files = view.sync.files;
  const showOther = other && alsoOpenDismissed !== view.file;
  if (!showOther && files.length === 0) return false;
  const waiting = files.filter((f) => f.state === "notDownloaded");
  return h(
    "div",
    { class: "sync-warnings" },
    showOther &&
      h(
        "div",
        { class: "warning" },
        h(
          "p",
          {},
          `This schedule is also open on ${other.computerName} (opened ${other.openedAt}). `,
          "If both computers make changes, the one saved last wins. Make changes on one computer only.",
        ),
        h(
          "button",
          {
            class: "btn small",
            onclick: () => {
              alsoOpenDismissed = view.file;
              drawnFor = [];
              render();
            },
          },
          "OK",
        ),
      ),
    files.length > 0 &&
      h(
        "div",
        { class: "warning" },
        h(
          "p",
          {},
          files.length === 1
            ? "A file this service needs is not ready on this computer:"
            : `${files.length} files this service needs are not ready on this computer:`,
        ),
        h(
          "ul",
          {},
          ...files.map((f) =>
            h(
              "li",
              {},
              h("code", {}, f.path),
              f.state === "notDownloaded" ? " is still in the cloud" : " is missing",
              f.usedBy.length > 0 ? ` (${f.usedBy.join(", ")})` : "",
            ),
          ),
        ),
        waiting.length > 0 &&
          h(
            "p",
            { class: "hint" },
            "Files in the cloud download when asked. Press Download now, then Check again in a minute.",
          ),
        files.length > waiting.length &&
          h(
            "p",
            { class: "hint" },
            "A missing file may have been moved or renamed, or not be in the library on this computer yet.",
          ),
        h(
          "div",
          { class: "row" },
          waiting.length > 0 &&
            h(
              "button",
              {
                class: "btn small",
                onclick: async () => {
                  try {
                    const n = await api.downloadFiles();
                    ctx.say(n === 1 ? "Asked for 1 file to download." : `Asked for ${n} files to download.`);
                    setTimeout(() => void checkAgain(), 5000);
                  } catch (e) {
                    ctx.fail(e);
                  }
                },
              },
              "Download now",
            ),
          h("button", { class: "btn small", onclick: () => void checkAgain() }, "Check again"),
        ),
      ),
  );
}

let drawnFor: unknown[] = [];

/** Redraws the panel when what it shows has changed. */
export function render() {
  // Keep a rename box from being thrown away while typing.
  if ((renamingId || renamingTemplate || renamingSchedule) && host.querySelector("input.rename") === document.activeElement) return;
  const key = [
    ctx.schedule,
    ctx.live?.scheduleEntry,
    ctx.selection,
    list,
    ctx.overview?.library,
    ctx.overview?.features,
    ctx.live?.shape,
    renamingId,
    focusedId,
    lookOpenId,
    renamingTemplate,
    renamingSchedule,
  ];
  if (key.every((k, i) => k === drawnFor[i])) return;
  drawnFor = key;
  host.replaceChildren(ctx.schedule ? openSchedule() : chooser());
}
