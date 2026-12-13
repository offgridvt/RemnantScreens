// An editor for how slide words look (font, colour, alignment
// and so on). Used three ways: in Settings for each kind of slide (hymns and
// songs, Bible passages, announcements), on one schedule entry in its Look
// panel, and on one announcement slide.
//
// Sizes are shown in points, as the plan's 30 pt rule is. The stage is
// 1920 × 1080, where 30 pt is 40 px (1 pt = 4/3 px). Automatic sizing never
// goes below 30 pt. A size the operator fixes may go down to 12 pt (the maintainer's
// choice), and a warning shows while it is under 30 pt.

import type { Align, TextStyle, Vertical } from "../shared/api";
import { h } from "./dom";
import { fontName, fontSelect } from "./fonts";

export const MIN_PT = 30;
/** The smallest size the operator can fix on purpose (12 pt, 16 px). */
export const MIN_CHOSEN_PT = 12;
export const MAX_PT = 150;

export const DEFAULT_TEXT_STYLE: TextStyle = {
  font: { kind: "standard" },
  color: "#ffffff",
  bold: true,
  italic: false,
  align: "center",
  vertical: "middle",
  shadow: true,
  maxSize: 96,
};

export function pxToPt(px: number): number {
  return Math.round((px * 3) / 4);
}

/** Points to stage pixels, kept between `min` (30 pt unless the operator is
 * fixing a size) and the largest size. */
export function ptToPx(pt: number, min = MIN_PT): number {
  const clamped = Math.max(min, Math.min(MAX_PT, Math.round(pt) || min));
  return Math.round((clamped * 4) / 3);
}

/** A warning for a chosen size under 30 pt, or nothing. */
export function smallSizeWarning(px: number | undefined): HTMLElement | null {
  if (px === undefined || pxToPt(px) >= MIN_PT) return null;
  return h(
    "p",
    { class: "size-warning" },
    `${pxToPt(px)} pt is under 30 pt and may be hard to read from the back of the church.`,
  );
}

const ALIGN_NAMES: [Align, string][] = [
  ["left", "Left"],
  ["center", "Centre"],
  ["right", "Right"],
];

const VERTICAL_NAMES: [Vertical, string][] = [
  ["top", "Top"],
  ["middle", "Middle"],
  ["bottom", "Bottom"],
];

/** A short description, such as "Serif, yellow, left, 60 pt". */
export function describeStyle(s: TextStyle): string {
  const font = s.font.kind === "standard" ? "Standard font" : s.font.kind === "serif" ? "Serif" : fontName(s.font.path);
  const size = s.size ? `${pxToPt(s.size)} pt${pxToPt(s.size) < MIN_PT ? " (under 30 pt)" : ""}` : `up to ${pxToPt(s.maxSize)} pt`;
  return `${font}, ${s.align === "center" ? "centred" : s.align}, ${size}`;
}

/**
 * The editor. `change` gets a copy of the style with one thing changed and
 * saves it; the caller redraws.
 */
export function textStyleEditor(style: TextStyle, change: (s: TextStyle) => void | Promise<void>): HTMLElement {
  const set = (edit: (s: TextStyle) => void) => {
    const next = structuredClone(style);
    edit(next);
    void change(next);
  };

  const font = fontSelect(style.font, (f) => set((s) => (s.font = f)));

  const color = h("input", {
    type: "color",
    value: /^#[0-9a-fA-F]{6}$/.test(style.color) ? style.color : "#ffffff",
    title: "Colour of the words",
    onchange: (e: Event) => set((s) => (s.color = (e.target as HTMLInputElement).value)),
  });

  const check = (label: string, value: boolean, edit: (s: TextStyle, v: boolean) => void) =>
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "checkbox",
        checked: value,
        onchange: (e: Event) => set((s) => edit(s, (e.target as HTMLInputElement).checked)),
      }),
      ` ${label}`,
    );

  const choice = <T extends string>(names: [T, string][], value: T, edit: (s: TextStyle, v: T) => void) =>
    h(
      "select",
      { onchange: (e: Event) => set((s) => edit(s, (e.target as HTMLSelectElement).value as T)) },
      ...names.map(([k, label]) => h("option", { value: k, selected: k === value }, label)),
    );

  const fixed = style.size !== undefined;
  const sizeMode = h(
    "select",
    {
      onchange: (e: Event) => {
        const v = (e.target as HTMLSelectElement).value;
        set((s) => {
          if (v === "auto") delete s.size;
          else s.size = s.size ?? Math.min(s.maxSize, ptToPx(48));
        });
      },
    },
    h("option", { value: "auto", selected: !fixed }, "Fit the screen, up to"),
    h("option", { value: "fixed", selected: fixed }, "Always"),
  );
  const sizeInput = h("input", {
    type: "number",
    class: "points",
    min: String(fixed ? MIN_CHOSEN_PT : MIN_PT),
    max: String(MAX_PT),
    step: "1",
    value: String(pxToPt(fixed ? style.size! : style.maxSize)),
    onchange: (e: Event) => {
      const px = ptToPx(Number((e.target as HTMLInputElement).value), fixed ? MIN_CHOSEN_PT : MIN_PT);
      set((s) => {
        if (s.size !== undefined) s.size = px;
        else s.maxSize = px;
      });
    },
  });

  return h(
    "div",
    { class: "text-style" },
    h("label", {}, "Font", font),
    h(
      "div",
      { class: "row wrap text-style-row" },
      h("label", { class: "inline" }, "Colour ", color),
      check("Bold", style.bold, (s, v) => (s.bold = v)),
      check("Italic", style.italic, (s, v) => (s.italic = v)),
      check("Shadow", style.shadow, (s, v) => (s.shadow = v)),
    ),
    h(
      "div",
      { class: "row wrap text-style-row" },
      h("label", { class: "inline" }, "Line up ", choice(ALIGN_NAMES, style.align, (s, v) => (s.align = v))),
      h("label", { class: "inline" }, "Up and down ", choice(VERTICAL_NAMES, style.vertical, (s, v) => (s.vertical = v))),
    ),
    h("div", { class: "row wrap text-style-row" }, h("label", { class: "inline" }, "Size ", sizeMode, " ", sizeInput, " pt")),
    smallSizeWarning(style.size),
    h(
      "p",
      { class: "hint" },
      fixed
        ? "Words that don't fit at this size go onto more slides. You can choose under 30 pt, down to 12 pt."
        : "Short words grow up to this size; long ones shrink to fit, never below 30 pt.",
    ),
  );
}
