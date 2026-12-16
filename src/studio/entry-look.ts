// "Look" for one part of the service: a background, a transition and the
// look of the words (font, color, lining up, size) for that schedule entry
// only, instead of the usual ones from Settings → Slide template formats. Saved
// in the schedule file as the entry's options.

import { api, type EntryOptions, type ItemRef, type Schedule, type ScheduleEntry, type TransitionKind } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { pickFile, TRANSITION_NAMES } from "./look";
import { DEFAULT_TEXT_STYLE, textStyleEditor } from "./text-style";

type Edit = (change: (s: Schedule) => void) => Promise<void>;

/** Pictures, videos and guest slides fill the screen; a background would never show. */
function takesBackground(item: ItemRef | undefined): boolean {
  return !!item && item.kind !== "media" && item.kind !== "deck";
}

/** The kind of words an item has, for its usual style; null for none. */
function wordsKind(item: ItemRef | undefined): "songs" | "bible" | "writings" | null {
  switch (item?.kind) {
    case "hymn":
    case "song":
      return "songs";
    case "passage":
      return "bible";
    case "writing":
      return "writings";
    // Announcement pages carry their own look in each text box.
    default:
      return null;
  }
}

/** True when the entry has its own background, transition or words. */
export function hasOwnLook(entry: ScheduleEntry): boolean {
  return !!entry.options?.background || !!entry.options?.transition || !!entry.options?.textStyle;
}

function setOptions(s: Schedule, index: number, change: (o: EntryOptions) => void) {
  const e = s.entries[index];
  if (!e) return;
  const options: EntryOptions = { ...e.options };
  change(options);
  if (!options.background) delete options.background;
  if (!options.transition) delete options.transition;
  if (!options.textStyle) delete options.textStyle;
  e.options = options;
}

/** The panel under a focused entry. */
export function entryLookPanel(entry: ScheduleEntry, index: number, saveEdit: Edit): HTMLElement {
  const o = entry.options ?? {};
  // After a change, show the slides again with the new look.
  const edit: Edit = async (change) => {
    await saveEdit(change);
    const sel = ctx.selection;
    if (sel && sel.scheduleEntry === entry.id && entry.item) await ctx.select(entry.item, sel.slide, entry.id);
  };
  const background = takesBackground(entry.item)
    ? h(
        "div",
        { class: "row entry-look-row" },
        h("span", { class: "entry-look-label" }, "Background"),
        h("span", { class: "entry-look-value", title: o.background ?? "" }, o.background ? o.background.split("/").pop() : "Usual"),
        h(
          "button",
          {
            class: "btn small",
            title: "A picture or video behind this part only",
            onclick: async () => {
              const rel = await pickFile("background");
              if (rel) await edit((s) => setOptions(s, index, (x) => (x.background = rel)));
            },
          },
          "Choose…",
        ),
        o.background &&
          h(
            "button",
            { class: "btn small", onclick: () => void edit((s) => setOptions(s, index, (x) => delete x.background)) },
            "Use usual",
          ),
      )
    : null;

  const t = o.transition;
  const kind = h(
    "select",
    {
      onchange: (e: Event) => {
        const value = (e.target as HTMLSelectElement).value;
        void edit((s) =>
          setOptions(s, index, (x) => {
            if (value === "usual") delete x.transition;
            else x.transition = { kind: value as TransitionKind, millis: x.transition?.millis ?? 500 };
          }),
        );
      },
    },
    h("option", { value: "usual", selected: !t }, "Usual"),
    ...TRANSITION_NAMES.map(([k, label]) => h("option", { value: k, selected: t?.kind === k }, label)),
  );
  const seconds =
    t && t.kind !== "cut"
      ? h("input", {
          type: "number",
          min: "0",
          max: "5",
          step: "0.1",
          value: String(t.millis / 1000),
          class: "seconds",
          onchange: (e: Event) => {
            const millis = Math.round(Math.max(0, Math.min(5, Number((e.target as HTMLInputElement).value) || 0)) * 1000);
            void edit((s) => setOptions(s, index, (x) => x.transition && (x.transition = { ...x.transition, millis })));
          },
        })
      : null;

  const words = wordsKind(entry.item);
  const wordsRow =
    words &&
    h(
      "div",
      { class: "row entry-look-row" },
      h("span", { class: "entry-look-label" }, "Words"),
      h(
        "select",
        {
          onchange: async (e: Event) => {
            const own = (e.target as HTMLSelectElement).value === "own";
            let start = structuredClone(DEFAULT_TEXT_STYLE);
            if (own) {
              // Start from the usual style for this kind of slide.
              try {
                start = (await api.getLook()).textStyles[words];
              } catch (err) {
                ctx.fail(err);
              }
            }
            await edit((s) =>
              setOptions(s, index, (x) => {
                if (own) x.textStyle = start;
                else delete x.textStyle;
              }),
            );
          },
        },
        h("option", { value: "usual", selected: !o.textStyle }, "Usual (from Settings)"),
        h("option", { value: "own", selected: !!o.textStyle }, "Its own"),
      ),
    );

  return h(
    "div",
    { class: "entry-look", onclick: (e: Event) => e.stopPropagation(), ondblclick: (e: Event) => e.stopPropagation() },
    background,
    h("div", { class: "row entry-look-row" }, h("span", { class: "entry-look-label" }, "Transition"), kind, seconds, seconds && " s"),
    wordsRow,
    o.textStyle &&
      textStyleEditor(o.textStyle, (next) => edit((s) => setOptions(s, index, (x) => (x.textStyle = next)))),
  );
}
