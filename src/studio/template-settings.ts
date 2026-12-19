// The announcement and sermon templates in Settings → Slide template
// formats (0.7.0).
//
// Announcements: how typed announcements are laid out (the area they fill,
// the font, colors, sizes, the width of a picture or QR code beside the
// words and the space between announcements), with a preview of the first
// announcement slide and a dashed box to drag for the area.
//
// Sermon: the slide with the sermon title and the speaker. Standard
// builds it on the default slide (its season's photo and logo) with a
// dashed box for the title and one for the speaker, and its own font,
// colors, bold and italic. Freeform opens the freeform editor on one page
// built on the default slide, where [Sermon title] and [Speaker] mark where
// each sermon's words go.
//
// Offering and Special music (0.8.0): laid out like the standard sermon
// template, with their fixed heading in the title's place and the line typed
// on the part (or filled by Auto fill) in the speaker's.

import type { Align, AnnouncementLook, BoxPlace, Look, SermonLook, TextPlace, Vertical } from "../shared/api";
import { api } from "../shared/api";
import { Stage, STAGE_HEIGHT, STAGE_WIDTH } from "../shared/render";
import { h } from "./dom";
import { fontSelect } from "./fonts";
import { centered, snapToMiddle } from "./default-layout";
import { MAX_PT, MIN_CHOSEN_PT, ptToPx, pxToPt, smallSizeWarning } from "./text-style";

type Save = (change: (l: Look) => void) => Promise<void> | void;

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, Math.round(v)));

const ALIGN_NAMES: [Align, string][] = [
  ["left", "Left"],
  ["center", "Center"],
  ["right", "Right"],
];
const VERTICAL_NAMES: [Vertical, string][] = [
  ["top", "Top"],
  ["middle", "Middle"],
  ["bottom", "Bottom"],
];

const isColor = (c: string | undefined): c is string => !!c && /^#[0-9a-fA-F]{6}$/.test(c);

function select<T extends string>(names: [T, string][], current: T, pick: (v: T) => void): HTMLSelectElement {
  return h(
    "select",
    { onchange: (e: Event) => pick((e.target as HTMLSelectElement).value as T) },
    ...names.map(([k, label]) => h("option", { value: k, selected: k === current }, label)),
  );
}

function numberInput(value: number, pick: (v: number) => void, cls = "points"): HTMLInputElement {
  return h("input", {
    type: "number",
    class: cls,
    value: String(value),
    onchange: (e: Event) => pick(Number((e.target as HTMLInputElement).value) || 0),
  });
}

function check(label: string, checked: boolean, pick: (on: boolean) => void): HTMLElement {
  return h(
    "label",
    { class: "check" },
    h("input", { type: "checkbox", checked, onchange: (e: Event) => pick((e.target as HTMLInputElement).checked) }),
    ` ${label}`,
  );
}

function colorInput(value: string, pick: (c: string) => void): HTMLInputElement {
  return h("input", { type: "color", value, onchange: (e: Event) => pick((e.target as HTMLInputElement).value) });
}

/** One dashed box on a preview, moved by dragging it and sized by its corner. */
interface DragBox {
  name: string;
  /** Where the box is now, in stage pixels. */
  place: () => BoxPlace;
  /** The box after a drag: `resize` is false for a move. */
  moved: (start: BoxPlace, dx: number, dy: number, resize: boolean) => void;
  /** Called when the drag ends with the box in a new place. */
  done: () => void;
}

/**
 * A preview of a slide with dashed boxes over it. `draw` gives what the
 * slide looks like now; it is called again (at most once a frame) while a
 * box is dragged.
 */
function boxPreview(boxes: DragBox[], draw: (stage: Stage) => void): { host: HTMLElement; redraw: () => void } {
  const host = h("div", { class: "layout-preview" });
  const overlay = h("div", { class: "layout-overlay" });
  const guideX = h("div", { class: "layout-guide across", hidden: true });
  const guideY = h("div", { class: "layout-guide down", hidden: true });
  overlay.append(guideX, guideY);
  host.append(overlay);
  const stage = new Stage(host, true);
  const scale = () => host.clientWidth / STAGE_WIDTH;
  const elements = boxes.map((b) => {
    const handle = h("div", { class: "layout-handle", title: "Drag to change the size" });
    const el = h("div", { class: "layout-box", title: `Drag to move the ${b.name.toLowerCase()}` }, h("span", {}, b.name), handle);
    overlay.append(el);
    const startDrag = (e: PointerEvent, resize: boolean) => {
      e.preventDefault();
      e.stopPropagation();
      const start = b.place();
      const sx = e.clientX;
      const sy = e.clientY;
      const s = scale();
      const target = e.currentTarget as HTMLElement;
      target.setPointerCapture(e.pointerId);
      const move = (m: PointerEvent) => {
        b.moved(start, (m.clientX - sx) / s, (m.clientY - sy) / s, resize);
        if (!resize) {
          // A moved box snaps to the middle of the screen, with a line to show it.
          const now = b.place();
          const across = snapToMiddle(now.x, now.width, STAGE_WIDTH);
          const down = snapToMiddle(now.y, now.height, STAGE_HEIGHT);
          b.moved(start, across.pos - start.x, down.pos - start.y, false);
          guideX.hidden = !across.snapped;
          guideY.hidden = !down.snapped;
        }
        redrawSoon();
      };
      const up = () => {
        guideX.hidden = true;
        guideY.hidden = true;
        target.removeEventListener("pointermove", move);
        target.removeEventListener("pointerup", up);
        target.removeEventListener("pointercancel", up);
        if (JSON.stringify(b.place()) !== JSON.stringify(start)) b.done();
      };
      target.addEventListener("pointermove", move);
      target.addEventListener("pointerup", up);
      target.addEventListener("pointercancel", up);
    };
    el.addEventListener("pointerdown", (e) => startDrag(e, false));
    handle.addEventListener("pointerdown", (e) => startDrag(e, true));
    return el;
  });
  const placeBoxes = () => {
    overlay.style.transform = `scale(${scale()})`;
    boxes.forEach((b, i) => {
      const p = b.place();
      const el = elements[i];
      if (el) Object.assign(el.style, { left: `${p.x}px`, top: `${p.y}px`, width: `${p.width}px`, height: `${p.height}px` });
    });
  };
  let frame = 0;
  const redraw = () => {
    if (frame) {
      cancelAnimationFrame(frame);
      frame = 0;
    }
    draw(stage);
    placeBoxes();
  };
  const redrawSoon = () => {
    placeBoxes();
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      redraw();
    });
  };
  new ResizeObserver(placeBoxes).observe(host);
  queueMicrotask(redraw);
  return { host, redraw };
}

/** Draws what the engine returns into `stage`; a newer answer wins over a late one. */
function latest<T>(ask: (arg: T) => Promise<import("../shared/api").OutputContent>) {
  let asked = 0;
  return (stage: Stage, arg: T) => {
    const mine = ++asked;
    ask(arg)
      .then((content) => {
        if (mine === asked) stage.show(content);
      })
      .catch(() => {
        // The preview stays as it was; saving shows any real problem.
      });
  };
}

// ---------- announcements ----------

const previewAnnouncements = latest((l: Look) => api.announcementPreview(l));

/** Keeps the announcement area on the stage and big enough to use. */
function keepArea(a: BoxPlace): BoxPlace {
  const width = clamp(a.width, 400, STAGE_WIDTH);
  const height = clamp(a.height, 200, STAGE_HEIGHT);
  return { x: clamp(a.x, 0, STAGE_WIDTH - width), y: clamp(a.y, 0, STAGE_HEIGHT - height), width, height };
}

/** Settings for typed announcements, under Slide styles → Announcements. */
export function announcementTemplate(look: Look, save: Save): HTMLElement {
  const a = look.announcementLook;
  let area: BoxPlace = { ...a.area };
  const set = (change: (x: AnnouncementLook) => void) => void save((l) => change(l.announcementLook));
  const preview = boxPreview(
    [
      {
        name: "Announcements",
        place: () => area,
        moved: (start, dx, dy, resize) => {
          area = keepArea(
            resize
              ? { ...start, width: start.width + dx, height: start.height + dy }
              : { ...start, x: start.x + dx, y: start.y + dy },
          );
        },
        done: () => set((x) => (x.area = area)),
      },
    ],
    (stage) => previewAnnouncements(stage, { ...look, announcementLook: { ...a, area } }),
  );
  const sizeRow = (label: string, px: number, pick: (px: number) => void) =>
    h(
      "span",
      { class: "inline-group" },
      h("label", { class: "inline" }, `${label} `, numberInput(pxToPt(px), (pt) => pick(ptToPx(pt, MIN_CHOSEN_PT))), " pt"),
      smallSizeWarning(px),
    );
  const areaNumber = (label: string, value: number, pick: (b: BoxPlace, v: number) => void) =>
    h(
      "label",
      { class: "inline" },
      `${label} `,
      numberInput(value, (v) =>
        set((x) => {
          const next = { ...x.area };
          pick(next, v);
          x.area = keepArea(next);
        }),
      ),
    );
  return h(
    "div",
    { class: "style-part announcement-template" },
    h("h4", {}, "Announcement template"),
    h(
      "p",
      { class: "hint" },
      "Each announcement keeps its own bold, italic and underline, and as many announcements as fit go on each slide. A picture or QR code takes half the area's width beside the words; pictures grow to fill their space without being cropped or changing shape, and one with no words fills its own slide on the announcements background. The preview shows your first slide, or two made-up announcements while there are none.",
    ),
    preview.host,
    h("p", { class: "hint" }, "Drag the dashed box to move the area the announcements fill, or its corner to resize it. Positions are in screen dots out of 1920 × 1080."),
    h(
      "div",
      { class: "row wrap layout-row" },
      h("strong", {}, "Area"),
      areaNumber("Left", a.area.x, (b, v) => (b.x = v)),
      areaNumber("Top", a.area.y, (b, v) => (b.y = v)),
      areaNumber("Width", a.area.width, (b, v) => (b.width = v)),
      areaNumber("Height", a.area.height, (b, v) => (b.height = v)),
      h(
        "button",
        {
          class: "btn tiny",
          title: "Put the middle of the area at the middle of the screen",
          onclick: () =>
            set((x) => {
              x.area = keepArea({ ...x.area, x: centered(x.area.width, STAGE_WIDTH), y: centered(x.area.height, STAGE_HEIGHT) });
            }),
        },
        "Center",
      ),
    ),
    h("label", {}, "Font", fontSelect(a.font, (f) => set((x) => (x.font = f)))),
    h(
      "div",
      { class: "row wrap text-style-row" },
      h("label", { class: "inline" }, "Color ", colorInput(isColor(a.color) ? a.color : "#ffffff", (c) => set((x) => (x.color = c)))),
      h("label", { class: "inline" }, "Line up ", select(ALIGN_NAMES, a.align, (v) => set((x) => (x.align = v)))),
      h("label", { class: "inline" }, "Up and down ", select(VERTICAL_NAMES, a.vertical, (v) => set((x) => (x.vertical = v)))),
      check("Shadow behind the words", a.shadow, (on) => set((x) => (x.shadow = on))),
    ),
    h(
      "div",
      { class: "row wrap text-style-row" },
      sizeRow("Size", a.textSize, (px) => set((x) => (x.textSize = px))),
      h("label", { class: "inline" }, "Space between announcements ", numberInput(a.gap, (v) => set((x) => (x.gap = clamp(v, 0, 400)))), " dots"),
    ),
  );
}

// ---------- sermon ----------

const previewSermon = latest((arg: { look: Look; title: string; speaker: string }) => api.sermonPreview(arg.look, arg.title, arg.speaker));
const previewOffering = latest((arg: { look: Look; line: string }) => api.titledPreview(arg.look, { kind: "offering", designation: arg.line }));
const previewSpecialMusic = latest((arg: { look: Look; line: string }) =>
  api.titledPreview(arg.look, { kind: "specialMusic", performer: arg.line }),
);

/** The slides laid out like the sermon: its title and speaker, or (0.8.0)
 * the offering's or special music's fixed heading and its line. */
type TitledKind = "sermon" | "offering" | "specialMusic";
const TITLED: Record<
  TitledKind,
  { key: "sermonLook" | "offeringLook" | "specialMusicLook"; title: string; line: string; lineColor: string; hint: string }
> = {
  sermon: {
    key: "sermonLook",
    title: "Sermon title",
    line: "Speaker",
    lineColor: "Speaker color",
    hint: "Drag a box to move the title or the speaker, or its corner to make it wider. A long title gets smaller to fit on three lines. Each sermon's own title and speaker are typed on its part in the order of service.",
  },
  offering: {
    key: "offeringLook",
    title: "Offering",
    line: "What it's for",
    lineColor: "Line color",
    hint: "Drag a box to move the Offering heading or what the offering is for, or its corner to make it wider. What it's for is typed on the Offering part, or filled by Auto fill from the bulletin sheet.",
  },
  specialMusic: {
    key: "specialMusicLook",
    title: "Special Music",
    line: "Performer",
    lineColor: "Line color",
    hint: "Drag a box to move the Special Music heading or the performer's name, or its corner to make it wider. The name is typed on the Special music part, or filled by Auto fill from the bulletin sheet.",
  },
};

/** Words for the preview only, kept while the app runs. */
let sampleTitle = "The Sermon's Title";
const sampleLines: Record<TitledKind, string> = {
  sermon: "Pastor's Name",
  offering: "Local Church Budget",
  specialMusic: "The Example Trio",
};

/** How tall a block of text is, roughly, for its dashed box. */
const textHeight = (t: TextPlace, lines: number) => Math.round(t.size * 1.2 * lines);

function keepText(t: TextPlace): TextPlace {
  const width = clamp(t.width, 80, STAGE_WIDTH);
  return {
    x: clamp(t.x, 0, STAGE_WIDTH - width),
    y: clamp(t.y, 0, STAGE_HEIGHT - 16),
    width,
    size: clamp(t.size, ptToPx(MIN_CHOSEN_PT, MIN_CHOSEN_PT), ptToPx(MAX_PT)),
    align: t.align,
  };
}

/** The standard sermon template: dashed boxes for the title and speaker,
 * and how their words look. */
export function sermonTemplate(look: Look, save: Save): HTMLElement {
  return titledTemplate(look, save, "sermon");
}

/** The offering slide's format (0.8.0), laid out like the sermon's. */
export function offeringTemplate(look: Look, save: Save): HTMLElement {
  return titledTemplate(look, save, "offering");
}

/** The special music slide's format (0.8.0). */
export function specialMusicTemplate(look: Look, save: Save): HTMLElement {
  return titledTemplate(look, save, "specialMusic");
}

function titledTemplate(look: Look, save: Save, kind: TitledKind): HTMLElement {
  const names = TITLED[kind];
  const s = look[names.key];
  const places = { title: { ...s.title }, speaker: { ...s.speaker } };
  const set = (change: (x: SermonLook) => void) => void save((l) => change(l[names.key]));
  const box = (part: "title" | "speaker", name: string): DragBox => ({
    name,
    place: () => ({ x: places[part].x, y: places[part].y, width: places[part].width, height: textHeight(places[part], 1) }),
    moved: (start, dx, dy, resize) => {
      places[part] = keepText(
        resize ? { ...places[part], width: start.width + dx } : { ...places[part], x: start.x + dx, y: start.y + dy },
      );
    },
    done: () => set((x) => (x[part] = places[part])),
  });
  const preview = boxPreview([box("title", names.title), box("speaker", names.line)], (stage) => {
    const moved = { ...look, [names.key]: { ...s, title: places.title, speaker: places.speaker } };
    if (kind === "sermon") previewSermon(stage, { look: moved, title: sampleTitle, speaker: sampleLines.sermon });
    else if (kind === "offering") previewOffering(stage, { look: moved, line: sampleLines.offering });
    else previewSpecialMusic(stage, { look: moved, line: sampleLines.specialMusic });
  });
  const sample = (value: string, pick: (v: string) => void, label: string) =>
    h(
      "label",
      { class: "inline" },
      `${label} `,
      h("input", {
        value,
        oninput: (e: Event) => {
          pick((e.target as HTMLInputElement).value);
          preview.redraw();
        },
      }),
    );
  const textRow = (part: "title" | "speaker", name: string) => {
    const t = s[part];
    const change = (edit: (t: TextPlace) => void) =>
      set((x) => {
        const next = { ...x[part] };
        edit(next);
        x[part] = keepText(next);
      });
    const bold = part === "title" ? s.titleBold : s.speakerBold;
    const italic = part === "title" ? s.titleItalic : s.speakerItalic;
    return h(
      "div",
      { class: "row wrap layout-row" },
      h("strong", {}, name),
      h("label", { class: "inline" }, "Left ", numberInput(t.x, (v) => change((p) => (p.x = v)))),
      h("label", { class: "inline" }, "Top ", numberInput(t.y, (v) => change((p) => (p.y = v)))),
      h("label", { class: "inline" }, "Width ", numberInput(t.width, (v) => change((p) => (p.width = v)))),
      h("label", { class: "inline" }, "Size ", numberInput(pxToPt(t.size), (v) => change((p) => (p.size = ptToPx(v, MIN_CHOSEN_PT)))), " pt"),
      h("label", { class: "inline" }, "Line up ", select(ALIGN_NAMES, t.align, (v) => change((p) => (p.align = v)))),
      check("Bold", bold, (on) => set((x) => (part === "title" ? (x.titleBold = on) : (x.speakerBold = on)))),
      check("Italic", italic, (on) => set((x) => (part === "title" ? (x.titleItalic = on) : (x.speakerItalic = on)))),
      h(
        "button",
        { class: "btn tiny", title: "Put the middle of this part at the middle of the screen, left to right", onclick: () => change((p) => (p.x = centered(p.width, STAGE_WIDTH))) },
        "Center across",
      ),
      smallSizeWarning(t.size),
    );
  };
  const defaultColor = isColor(look.defaultSlide.color) ? look.defaultSlide.color : "#ffffff";
  const shadowNow = s.shadow === undefined ? "follow" : s.shadow ? "on" : "off";
  return h(
    "div",
    { class: "style-part sermon-template" },
    preview.host,
    h(
      "div",
      { class: "row wrap" },
      h("span", { class: "hint" }, "Preview with "),
      kind === "sermon" && sample(sampleTitle, (v) => (sampleTitle = v), "Title"),
      sample(sampleLines[kind], (v) => (sampleLines[kind] = v), names.line),
    ),
    h("p", { class: "hint" }, names.hint),
    textRow("title", names.title),
    textRow("speaker", names.line),
    h(
      "label",
      {},
      "Font",
      fontSelect(s.font ?? { kind: "standard" }, (f) => set((x) => (f.kind === "standard" ? delete x.font : (x.font = f))), {
        standardLabel: "Same as the default slide",
      }),
    ),
    h(
      "div",
      { class: "row wrap text-style-row" },
      h(
        "label",
        { class: "inline" },
        kind === "sermon" ? "Title color " : "Heading color ",
        colorInput(isColor(s.color) ? s.color : defaultColor, (c) => set((x) => (x.color = c))),
      ),
      h(
        "label",
        { class: "inline" },
        `${names.lineColor} `,
        colorInput(isColor(s.speakerColor) ? s.speakerColor : isColor(s.color) ? s.color : defaultColor, (c) => set((x) => (x.speakerColor = c))),
      ),
      h(
        "button",
        {
          class: "btn tiny",
          title: "Use the default slide's color for both",
          onclick: () =>
            set((x) => {
              delete x.color;
              delete x.speakerColor;
            }),
        },
        "Default slide's color",
      ),
      h(
        "label",
        { class: "inline" },
        "Shadow ",
        select(
          [
            ["follow", "Like the default slide"],
            ["on", "On"],
            ["off", "Off"],
          ] as ["follow" | "on" | "off", string][],
          shadowNow,
          (v) =>
            set((x) => {
              if (v === "follow") delete x.shadow;
              else x.shadow = v === "on";
            }),
        ),
      ),
    ),
    h(
      "div",
      { class: "row wrap text-style-row" },
      h("strong", {}, "From the default slide"),
      check("Logo", s.showLogo, (on) => set((x) => (x.showLogo = on))),
      check("Heading", s.showHeading ?? false, (on) => set((x) => (x.showHeading = on))),
      check("Wording", s.showWording ?? false, (on) => set((x) => (x.showWording = on))),
    ),
    h(
      "p",
      { class: "hint" },
      kind === "sermon"
        ? "Ticked parts show where the default slide puts them, and change when it changes. Move the title and speaker so they don't sit on top of them."
        : "Ticked parts show where the default slide puts them, and change when it changes. Move the heading and its line so they don't sit on top of them.",
    ),
  );
}

/** Standard or Freeform, for the sermon template. */
export function sermonStyleSelect(look: Look, save: Save): HTMLElement {
  return h(
    "label",
    { class: "inline" },
    "Template ",
    select(
      [
        ["standard", "Standard (on the default slide)"],
        ["freeform", "Freeform (my own page)"],
      ] as ["standard" | "freeform", string][],
      look.sermonLook.style,
      (v) => void save((l) => (l.sermonLook.style = v)),
    ),
  );
}
