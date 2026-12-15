// The "Look of the slides" part of Settings: the default slide (season's
// photo, logo, wording, font, transition), then one group for each slide
// style (Hymns and songs, Bible passages, Announcements, Readings, Pictures
// and videos) holding everything for that style in one place: its
// background, text formatting, where the number or reference goes, red
// letters, the credit line and its transition. The church's fonts, used by
// every style, come last. Saved in the library
// (settings/look.json) after every change, so both computers match.
// Changing the look never changes the sanctuary screen by itself; it shows
// from the next slide that is sent.

import { open } from "@tauri-apps/plugin-dialog";
import {
  api,
  type ContentKind,
  type CreditPlacement,
  type FilePurpose,
  type Look,
  type NumberPlace,
  type RedLetters,
  type Spot,
  type ShadowKind,
  type TextShadow,
  type Transition,
  type TransitionKind,
} from "../shared/api";
import { fileUrl, isVideoPath } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";
import { fontSelect, fontsSection } from "./fonts";
import { describeStyle, textStyleEditor } from "./text-style";
import { defaultLayoutEditor, STARTING_LAYOUT } from "./default-layout";

let look: Look | null = null;
let loadedFor: string | null = null;
const host = h("div", { class: "look" });

const FILTERS: Record<FilePurpose, { name: string; extensions: string[] }[]> = {
  background: [
    { name: "Pictures and videos", extensions: ["jpg", "jpeg", "png", "webp", "gif", "mp4", "m4v", "mov", "webm"] },
  ],
  logo: [{ name: "Pictures", extensions: ["png", "jpg", "jpeg", "webp", "gif"] }],
  font: [{ name: "Fonts", extensions: ["ttf", "otf", "woff", "woff2"] }],
  picture: [{ name: "Pictures", extensions: ["png", "jpg", "jpeg", "webp", "gif"] }],
};

export const TRANSITION_NAMES: [TransitionKind, string][] = [
  ["cut", "Cut"],
  ["fade", "Fade"],
  ["fadeThroughBlack", "Fade through black"],
];

/** The library's full path of a library-relative file, for previews. */
export function fullPath(relative: string): string | null {
  const root = ctx.overview?.library?.path;
  if (!root) return null;
  const sep = root.includes("\\") && !root.includes("/") ? "\\" : "/";
  return `${root}${sep}${relative.split("/").join(sep)}`;
}

async function save(change: (l: Look) => void) {
  if (!look) return;
  const next = structuredClone(look);
  change(next);
  try {
    look = await api.saveLook(next);
    ctx.say("Saved. It shows from the next slide you send.");
  } catch (e) {
    ctx.fail(e);
  }
  render();
}

export async function pickFile(purpose: FilePurpose): Promise<string | null> {
  const path = await open({ title: "Choose a file", filters: FILTERS[purpose] });
  if (typeof path !== "string") return null;
  try {
    return await api.bringInFile(path, purpose);
  } catch (e) {
    ctx.fail(e);
    return null;
  }
}

/**
 * Fade the season's photo toward a color behind it, so a bold photo can be
 * made quieter (plan 0.6.0, part 3). Only the photo fades; the logo and
 * words stay as they are. With no photo the color is the whole background.
 */
function fadeSetting(d: Look["defaultSlide"]): HTMLElement {
  const behind = d.behind && /^#[0-9a-fA-F]{6}$/.test(d.behind) ? d.behind.toLowerCase() : "#000000";
  const fade = Math.max(0, Math.min(100, Math.round(d.fade ?? 0)));
  const path = d.background ? fullPath(d.background) : null;
  const sample = h("div", { class: "thumb fade-sample" });
  sample.style.background = behind;
  let photo: HTMLElement | null = null;
  if (path) {
    photo = isVideoPath(path)
      ? h("video", { src: fileUrl(path), muted: true, preload: "metadata" })
      : h("img", { src: fileUrl(path), alt: "" });
    photo.style.opacity = String((100 - fade) / 100);
    sample.append(photo);
  }
  const amount = h("span", { class: "fade-amount" }, `${fade}%`);
  const slider = h("input", {
    type: "range",
    min: "0",
    max: "100",
    step: "5",
    value: String(fade),
    "aria-label": "Fade the photo",
    oninput: (e: Event) => {
      const v = Number((e.target as HTMLInputElement).value);
      amount.textContent = `${v}%`;
      if (photo) photo.style.opacity = String((100 - v) / 100);
    },
    onchange: (e: Event) => {
      const v = Math.max(0, Math.min(100, Math.round(Number((e.target as HTMLInputElement).value) || 0)));
      void save((l) => {
        if (v > 0) l.defaultSlide.fade = v;
        else delete l.defaultSlide.fade;
      });
    },
  });
  const setBehind = (color: string) =>
    void save((l) => {
      if (color.toLowerCase() === "#000000") delete l.defaultSlide.behind;
      else l.defaultSlide.behind = color.toLowerCase();
    });
  return h(
    "div",
    { class: "file-setting fade-setting" },
    sample,
    h(
      "div",
      { class: "column" },
      h("label", { class: "inline" }, "Fade the photo ", slider, " ", amount),
      h(
        "div",
        { class: "row wrap" },
        h(
          "label",
          { class: "inline" },
          "Color behind the photo ",
          h("input", {
            type: "color",
            value: behind,
            oninput: (e: Event) => (sample.style.background = (e.target as HTMLInputElement).value),
            onchange: (e: Event) => setBehind((e.target as HTMLInputElement).value),
          }),
        ),
        h("button", { class: "btn small", onclick: () => setBehind("#000000") }, "Black"),
        h("button", { class: "btn small", onclick: () => setBehind("#ffffff") }, "White"),
      ),
      h(
        "span",
        { class: "hint" },
        path
          ? "0% shows the photo as it is; 100% shows only the color. The logo and words don't fade."
          : "With no photo chosen, this color is the default slide's background.",
      ),
    ),
  );
}

/** A thumbnail with Choose and Remove buttons for one file setting. */
function fileSetting(
  label: string,
  purpose: FilePurpose,
  current: string | undefined,
  set: (l: Look, value: string | undefined) => void,
): HTMLElement {
  const path = current ? fullPath(current) : null;
  let thumb: HTMLElement;
  if (path && purpose !== "font") {
    thumb = isVideoPath(path)
      ? h("video", { class: "thumb", src: fileUrl(path), muted: true, preload: "metadata" })
      : h("img", { class: `thumb ${purpose === "logo" ? "contain" : ""}`, src: fileUrl(path), alt: "" });
  } else {
    thumb = h("div", { class: "thumb empty" }, purpose === "font" ? "Aa" : "Black");
  }
  if (path && purpose === "font") thumb.textContent = "Aa";
  return h(
    "div",
    { class: "file-setting" },
    thumb,
    h(
      "div",
      { class: "column" },
      h("strong", {}, label),
      h("span", { class: "hint" }, current ?? "None"),
      h(
        "div",
        { class: "row" },
        h(
          "button",
          {
            class: "btn small",
            onclick: async () => {
              const rel = await pickFile(purpose);
              if (rel) await save((l) => set(l, rel));
            },
          },
          "Choose…",
        ),
        current && h("button", { class: "btn small", onclick: () => void save((l) => set(l, undefined)) }, "Remove"),
      ),
    ),
  );
}

const NUMBER_NAMES: [NumberPlace, string][] = [
  ["topRight", "Top right"],
  ["topLeft", "Top left"],
  ["bottomLeft", "Bottom left"],
  ["bottomRight", "Bottom right"],
  ["off", "Not shown"],
];

const DEFAULT_SHADOW: TextShadow = { kind: "soft", color: "#000000" };
const SHADOW_NAMES: [ShadowKind, string][] = [
  ["soft", "Soft (below the letters)"],
  ["strong", "Strong"],
  ["outline", "Outline"],
  ["glow", "Glow all round"],
  ["none", "None"],
];

const SPOT_NAMES: [Spot, string][] = [
  ["bottomCenter", "Bottom center"],
  ["bottomLeft", "Bottom left"],
  ["bottomRight", "Bottom right"],
  ["topLeft", "Top left"],
  ["topCenter", "Top center"],
  ["topRight", "Top right"],
];

/** The slide styles, each a group with all of its settings. */
type StyleKind = "songs" | "bible" | "announcements" | "writings" | "media";
const STYLE_GROUPS: [StyleKind, string][] = [
  ["songs", "Hymns and songs"],
  ["bible", "Bible passages"],
  ["announcements", "Announcements"],
  ["writings", "Readings"],
  ["media", "Pictures and videos"],
];

/** Which styles are open, so a save doesn't fold them away. */
const openStyles = new Set<string>();

function placeSelect<T extends string>(label: string, names: [T, string][], current: T, set: (l: Look, v: T) => void): HTMLElement {
  return h(
    "label",
    {},
    label,
    h(
      "select",
      { onchange: (e: Event) => void save((x) => set(x, (e.target as HTMLSelectElement).value as T)) },
      ...names.map(([k, name]) => h("option", { value: k, selected: k === current }, name)),
    ),
  );
}

/** What a closed style shows beside its name. */
function styleSummary(kind: StyleKind): string {
  const l = look!;
  if (kind === "songs" || kind === "bible" || kind === "writings") return describeStyle(l.textStyles[kind]);
  if (kind === "announcements") return "background and transition; each page sets its own words";
  return "transition";
}

/** Everything for one slide style, in the order it is usually set. */
function styleBody(kind: StyleKind): (HTMLElement | false)[] {
  const l = look!;
  const background = (k: "songs" | "bible" | "announcements" | "writings") =>
    fileSetting("Background", "background", l.backgrounds[k], (x, v) => (x.backgrounds[k] = v));
  const text = (k: "songs" | "bible" | "writings") =>
    h(
      "div",
      { class: "style-part" },
      h("h4", {}, "Text formatting"),
      h("p", { class: "hint" }, "The font, color, lining up and size of the words. One part of a schedule can have its own."),
      textStyleEditor(l.textStyles[k], (next) => save((x) => (x.textStyles[k] = next))),
    );
  switch (kind) {
    case "songs":
      return [
        background("songs"),
        text("songs"),
        h(
          "label",
          { class: "check" },
          h("input", {
            type: "checkbox",
            checked: l.songTitle,
            onchange: (e: Event) => void save((x) => (x.songTitle = (e.target as HTMLInputElement).checked)),
          }),
          " Show the hymn or song's name at the top of its first slide",
        ),
        placeSelect("Hymn number on every slide of a hymn", NUMBER_NAMES, l.hymnNumber, (x, v) => (x.hymnNumber = v)),
        placeSelect("Song credit line (words, music, copyright, CCLI numbers) on", CREDIT_NAMES, l.creditPlacement, (x, v) => (x.creditPlacement = v)),
        h("p", { class: "hint" }, "A song in the schedule can hide its credit line."),
        transitionRow("songs"),
      ];
    case "bible":
      return [
        background("bible"),
        text("bible"),
        placeSelect("Passage reference", SPOT_NAMES, l.bibleReference ?? "bottomCenter", (x, v) => (x.bibleReference = v)),
        redLettersRow(l.redLetters ?? { on: false, color: "#ff5c5c" }),
        transitionRow("bible"),
      ];
    case "announcements":
      return [
        background("announcements"),
        h("p", { class: "hint" }, "The words on announcement pages are set on each page, in the Announcements tab."),
        transitionRow("announcements"),
      ];
    case "writings":
      return [
        background("writings"),
        text("writings"),
        placeSelect("Reading reference", SPOT_NAMES, l.writingReference ?? "bottomCenter", (x, v) => (x.writingReference = v)),
        transitionRow("writings"),
      ];
    case "media":
      return [
        h("p", { class: "hint" }, "Pictures and videos from the Media tab fill the screen on black."),
        transitionRow("media"),
      ];
  }
}

function stylesSection(): HTMLElement {
  return h(
    "section",
    {},
    h("h3", {}, "Slide styles"),
    h(
      "p",
      { class: "hint" },
      "Each kind of slide has its background, text formatting and other settings in one place. Click one to open it.",
    ),
    ...STYLE_GROUPS.map(([kind, name]) =>
      h(
        "details",
        {
          class: "slide-style",
          open: openStyles.has(kind),
          ontoggle: (e: Event) => {
            if ((e.target as HTMLDetailsElement).open) openStyles.add(kind);
            else openStyles.delete(kind);
          },
        },
        h("summary", {}, h("strong", {}, name), h("span", { class: "hint" }, ` · ${styleSummary(kind)}`)),
        h("div", { class: "column style-body" }, ...styleBody(kind).filter((x): x is HTMLElement => !!x)),
      ),
    ),
  );
}

/** The red letters option for Bible passages: on or off, and its color. */
function redLettersRow(red: RedLetters): HTMLElement {
  const set = (change: (r: RedLetters) => void) =>
    save((x) => {
      const next = { ...(x.redLetters ?? red) };
      change(next);
      x.redLetters = next;
    });
  return h(
    "div",
    { class: "row wrap" },
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "checkbox",
        checked: red.on,
        onchange: (e: Event) => void set((r) => (r.on = (e.target as HTMLInputElement).checked)),
      }),
      " Show the words of Jesus in red in Bible passages",
    ),
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "color",
        value: red.color,
        disabled: !red.on,
        title: "The color for the words of Jesus",
        onchange: (e: Event) => void set((r) => (r.color = (e.target as HTMLInputElement).value)),
      }),
      " Color",
    ),
  );
}

const CREDIT_NAMES: [CreditPlacement, string][] = [
  ["first", "The first slide of each song"],
  ["last", "The last slide of each song"],
  ["off", "No slide"],
];

/** The transition into a slide of this kind: cut or fade, and how long. */
function transitionRow(kind: ContentKind): HTMLElement {
  const t: Transition = look!.transitions[kind];
  const select = h(
    "select",
    {
      onchange: (e: Event) => {
        const value = (e.target as HTMLSelectElement).value as TransitionKind;
        void save((l) => (l.transitions[kind] = { ...l.transitions[kind], kind: value }));
      },
    },
    ...TRANSITION_NAMES.map(([k, label]) => h("option", { value: k, selected: k === t.kind }, label)),
  );
  const seconds = h("input", {
    type: "number",
    min: "0",
    max: "5",
    step: "0.1",
    value: String(t.millis / 1000),
    disabled: t.kind === "cut",
    class: "seconds",
    onchange: (e: Event) => {
      const value = Math.round(Math.max(0, Math.min(5, Number((e.target as HTMLInputElement).value) || 0)) * 1000);
      void save((l) => (l.transitions[kind] = { ...l.transitions[kind], millis: value }));
    },
  });
  return h("div", { class: "row wrap text-style-row" }, h("label", { class: "inline" }, "Transition ", select), h("label", { class: "inline" }, seconds, " seconds"));
}

function render() {
  if (!look) {
    host.replaceChildren(h("p", { class: "hint" }, "Loading…"));
    return;
  }
  const d = look.defaultSlide;
  const heading = h("input", {
    value: d.heading,
    placeholder: ctx.overview?.library?.church.churchName || "Church name",
    onchange: (e: Event) => void save((l) => (l.defaultSlide.heading = (e.target as HTMLInputElement).value)),
  });
  const wording = h("textarea", {
    rows: 3,
    value: d.wording.join("\n"),
    placeholder: "e.g. Welcome! Sabbath School 9:30 · Divine Service 11:00",
    onchange: (e: Event) =>
      void save(
        (l) =>
          (l.defaultSlide.wording = (e.target as HTMLTextAreaElement).value
            .split("\n")
            .map((x) => x.trim())
            .filter(Boolean)),
      ),
  });
  host.replaceChildren(
    h(
      "section",
      {},
      h("h3", {}, "Default slide"),
      h(
        "p",
        { class: "hint" },
        "Shown before and after the service and between items. Press D, or the Default slide button, to send it at any time.",
      ),
      fileSetting("Season's photo", "background", d.background, (l, v) => (l.defaultSlide.background = v)),
      fadeSetting(d),
      fileSetting("Logo", "logo", d.logo, (l, v) => (l.defaultSlide.logo = v)),
      h("label", {}, "Heading (empty uses the church name)", heading),
      h("label", {}, "Wording, one line per line", wording),
      h(
        "label",
        {},
        "Font",
        fontSelect(d.font ? { kind: "file", path: d.font } : { kind: "standard" }, (f) => void save((l) => (l.defaultSlide.font = f.kind === "file" ? f.path : undefined)), {
          serif: false,
        }),
      ),
      h(
        "div",
        { class: "row wrap text-style-row" },
        h(
          "label",
          { class: "inline" },
          "Color of the words ",
          h("input", {
            type: "color",
            value: d.color && /^#[0-9a-fA-F]{6}$/.test(d.color) ? d.color : "#ffffff",
            onchange: (e: Event) => void save((l) => (l.defaultSlide.color = (e.target as HTMLInputElement).value)),
          }),
        ),
        h(
          "label",
          { class: "inline" },
          "Shadow ",
          h(
            "select",
            {
              onchange: (e: Event) =>
                void save((l) => {
                  l.defaultSlide.shadow = { ...(l.defaultSlide.shadow ?? DEFAULT_SHADOW), kind: (e.target as HTMLSelectElement).value as ShadowKind };
                }),
            },
            ...SHADOW_NAMES.map(([k, label]) => h("option", { value: k, selected: k === (d.shadow ?? DEFAULT_SHADOW).kind }, label)),
          ),
        ),
        (d.shadow ?? DEFAULT_SHADOW).kind !== "none" &&
          h(
            "label",
            { class: "inline" },
            "Shadow color ",
            h("input", {
              type: "color",
              value: (d.shadow ?? DEFAULT_SHADOW).color,
              onchange: (e: Event) =>
                void save((l) => {
                  l.defaultSlide.shadow = { ...(l.defaultSlide.shadow ?? DEFAULT_SHADOW), color: (e.target as HTMLInputElement).value };
                }),
            }),
          ),
        h(
          "label",
          { class: "inline" },
          "Layout ",
          h(
            "select",
            {
              onchange: (e: Event) => {
                const own = (e.target as HTMLSelectElement).value === "own";
                void save((l) => {
                  if (own) l.defaultSlide.layout = l.defaultSlide.layout ?? structuredClone(STARTING_LAYOUT);
                  else delete l.defaultSlide.layout;
                });
              },
            },
            h("option", { value: "standard", selected: !d.layout }, "Standard (everything centered)"),
            h("option", { value: "own", selected: !!d.layout }, "My own (move and size each part)"),
          ),
        ),
      ),
      d.layout && defaultLayoutEditor(look, fullPath, (layout) => void save((l) => (l.defaultSlide.layout = layout))),
      transitionRow("defaultSlide"),
    ),
    stylesSection(),
    fontsSection(),
  );
}

/** The look settings, loaded again when the library changes. */
export function lookSection(): HTMLElement {
  const lib = ctx.overview?.library?.path ?? null;
  if (lib !== loadedFor) {
    loadedFor = lib;
    look = null;
    if (lib) {
      void api
        .getLook()
        .then((l) => {
          look = l;
          render();
        })
        .catch((e) => ctx.fail(e));
    }
  }
  render();
  return host;
}
