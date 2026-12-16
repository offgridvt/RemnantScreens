// The default slide's own layout (size and place of the logo,
// and size, lining up and place of the heading and the wording). Shown in
// Settings → Slide template formats → Default slide when Layout is "My own".
//
// A preview of the default slide with a dashed box over the logo, the
// heading and the wording. Drag a box to move it; drag its corner to make it
// wider or narrower (and, for the logo, taller or shorter). The numbers under
// the preview say the same in stage pixels (the screen is 1920 × 1080), and
// sizes in points. Nothing changes on the sanctuary screen until the default
// slide is sent again.

import type { Align, DefaultLayout, Look, OutputContent, TextPlace } from "../shared/api";
import { Stage, STAGE_HEIGHT, STAGE_WIDTH } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";
import { ptToPx, pxToPt, smallSizeWarning, MAX_PT, MIN_CHOSEN_PT } from "./text-style";

/** About where the standard layout puts things: the start for "My own". */
export const STARTING_LAYOUT: DefaultLayout = {
  logo: { x: 610, y: 110, width: 700, height: 340 },
  heading: { x: 120, y: 500, width: 1680, size: 100, align: "center" },
  wording: { x: 120, y: 650, width: 1680, size: 56, align: "center" },
};

type Part = "logo" | "heading" | "wording";

const PART_NAMES: Record<Part, string> = { logo: "Logo", heading: "Heading", wording: "Wording" };

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, Math.round(v)));

/** Keeps every part on the stage (the engine checks this again). */
export function keepOnStage(l: DefaultLayout): DefaultLayout {
  const logoW = clamp(l.logo.width, 40, STAGE_WIDTH);
  const logoH = clamp(l.logo.height, 40, STAGE_HEIGHT);
  const text = (t: TextPlace): TextPlace => {
    const width = clamp(t.width, 80, STAGE_WIDTH);
    return {
      x: clamp(t.x, 0, STAGE_WIDTH - width),
      y: clamp(t.y, 0, STAGE_HEIGHT - 16),
      width,
      size: clamp(t.size, ptToPx(MIN_CHOSEN_PT, MIN_CHOSEN_PT), ptToPx(MAX_PT)),
      align: t.align,
    };
  };
  return {
    logo: { x: clamp(l.logo.x, 0, STAGE_WIDTH - logoW), y: clamp(l.logo.y, 0, STAGE_HEIGHT - logoH), width: logoW, height: logoH },
    heading: text(l.heading),
    wording: text(l.wording),
  };
}

/** The default slide as it will show, for the preview. */
function previewContent(look: Look, layout: DefaultLayout, fullPath: (rel: string) => string | null): OutputContent {
  const d = look.defaultSlide;
  return {
    kind: "defaultSlide",
    heading: d.heading.trim() || ctx.overview?.library?.church.churchName || "Church name",
    wording: d.wording.length > 0 ? d.wording : ["Your wording goes here"],
    logo: d.logo ? (fullPath(d.logo) ?? undefined) : undefined,
    font: d.font ? (fullPath(d.font) ?? undefined) : undefined,
    color: d.color,
    layout,
    style: {
      background: d.background ? (fullPath(d.background) ?? undefined) : undefined,
      tone: (d.fade ?? 0) > 0 || (d.behind && d.behind.toLowerCase() !== "#000000") ? { fade: d.fade ?? 0, behind: d.behind || "#000000" } : undefined,
      transition: { kind: "cut", millis: 0 },
    },
  };
}

/** The height a block of text takes, roughly, for its dashed box. */
function textHeight(t: TextPlace, lines: number, lineHeight: number): number {
  return Math.round(t.size * lineHeight * Math.max(1, lines));
}

/** How close (in screen dots) a dragged box comes to the middle before it snaps there. */
export const SNAP = 16;

/** Where a box starting at `start` and `size` long goes so its middle is the middle of `whole`. */
export const centered = (size: number, whole: number) => Math.round((whole - size) / 2);

/** `pos` moved to the middle when the box's middle is within SNAP of it. */
export function snapToMiddle(pos: number, size: number, whole: number): { pos: number; snapped: boolean } {
  const mid = centered(size, whole);
  return Math.abs(pos - mid) <= SNAP ? { pos: mid, snapped: true } : { pos, snapped: false };
}

export function defaultLayoutEditor(
  look: Look,
  fullPath: (rel: string) => string | null,
  save: (layout: DefaultLayout) => void,
): HTMLElement {
  let layout: DefaultLayout = structuredClone(look.defaultSlide.layout ?? STARTING_LAYOUT);
  const wordingLines = Math.max(1, look.defaultSlide.wording.length);

  const host = h("div", { class: "layout-preview" });
  const overlay = h("div", { class: "layout-overlay" });
  const guideX = h("div", { class: "layout-guide across", hidden: true });
  const guideY = h("div", { class: "layout-guide down", hidden: true });
  overlay.append(guideX, guideY);
  host.append(overlay);
  const stage = new Stage(host, true);
  const boxes = new Map<Part, HTMLElement>();

  const scale = () => host.clientWidth / STAGE_WIDTH;

  function placeBoxes() {
    overlay.style.transform = `scale(${scale()})`;
    const put = (part: Part, x: number, y: number, w: number, hgt: number) => {
      const b = boxes.get(part)!;
      Object.assign(b.style, { left: `${x}px`, top: `${y}px`, width: `${w}px`, height: `${hgt}px` });
    };
    put("logo", layout.logo.x, layout.logo.y, layout.logo.width, layout.logo.height);
    put("heading", layout.heading.x, layout.heading.y, layout.heading.width, textHeight(layout.heading, 1, 1.15));
    put("wording", layout.wording.x, layout.wording.y, layout.wording.width, textHeight(layout.wording, wordingLines, 1.25));
  }

  function redraw() {
    if (frame) {
      cancelAnimationFrame(frame);
      frame = 0;
    }
    stage.show(previewContent(look, layout, fullPath));
    placeBoxes();
  }

  /** While dragging, the boxes follow the pointer at once and the slide
   * under them is drawn again at most once a frame. */
  let frame = 0;
  function redrawSoon() {
    placeBoxes();
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      redraw();
    });
  }

  /** The height of a part's box on the stage. */
  const partHeight = (l: DefaultLayout, part: Part) =>
    part === "logo" ? l.logo.height : part === "heading" ? textHeight(l.heading, 1, 1.15) : textHeight(l.wording, wordingLines, 1.25);

  for (const part of ["logo", "heading", "wording"] as Part[]) {
    const handle = h("div", { class: "layout-handle", title: "Drag to change the size" });
    const box = h("div", { class: `layout-box ${part}`, title: `Drag to move the ${PART_NAMES[part].toLowerCase()}` }, h("span", {}, PART_NAMES[part]), handle);
    boxes.set(part, box);
    overlay.append(box);
    const startDrag = (e: PointerEvent, resize: boolean) => {
      e.preventDefault();
      e.stopPropagation();
      const start = structuredClone(layout);
      const sx = e.clientX;
      const sy = e.clientY;
      const s = scale();
      const target = e.currentTarget as HTMLElement;
      target.setPointerCapture(e.pointerId);
      const move = (m: PointerEvent) => {
        const dx = (m.clientX - sx) / s;
        const dy = (m.clientY - sy) / s;
        const next = structuredClone(start);
        if (part === "logo") {
          if (resize) {
            next.logo.width = start.logo.width + dx;
            next.logo.height = start.logo.height + dy;
          } else {
            next.logo.x = start.logo.x + dx;
            next.logo.y = start.logo.y + dy;
          }
        } else if (resize) {
          next[part].width = start[part].width + dx;
        } else {
          next[part].x = start[part].x + dx;
          next[part].y = start[part].y + dy;
        }
        // Moving a box snaps it to the middle of the screen, with a line to show it.
        let across = false;
        let down = false;
        if (!resize) {
          const w = part === "logo" ? next.logo.width : next[part].width;
          const sx2 = snapToMiddle(next[part].x, w, STAGE_WIDTH);
          const sy2 = snapToMiddle(next[part].y, partHeight(next, part), STAGE_HEIGHT);
          next[part].x = sx2.pos;
          next[part].y = sy2.pos;
          across = sx2.snapped;
          down = sy2.snapped;
        }
        guideX.hidden = !across;
        guideY.hidden = !down;
        layout = keepOnStage(next);
        redrawSoon();
      };
      const up = () => {
        guideX.hidden = true;
        guideY.hidden = true;
        target.removeEventListener("pointermove", move);
        target.removeEventListener("pointerup", up);
        target.removeEventListener("pointercancel", up);
        if (JSON.stringify(layout) !== JSON.stringify(start)) save(layout);
      };
      target.addEventListener("pointermove", move);
      target.addEventListener("pointerup", up);
      target.addEventListener("pointercancel", up);
    };
    box.addEventListener("pointerdown", (e) => startDrag(e, false));
    handle.addEventListener("pointerdown", (e) => startDrag(e, true));
  }
  new ResizeObserver(placeBoxes).observe(host);
  queueMicrotask(redraw);

  // The numbers.
  const num = (value: number, set: (l: DefaultLayout, v: number) => void, title: string, unit = "") =>
    h(
      "label",
      { class: "inline" },
      `${title} `,
      h("input", {
        type: "number",
        class: "points",
        value: String(value),
        onchange: (e: Event) => {
          const next = structuredClone(layout);
          set(next, Number((e.target as HTMLInputElement).value) || 0);
          save(keepOnStage(next));
        },
      }),
      unit,
    );
  const alignSelect = (part: "heading" | "wording") =>
    h(
      "select",
      {
        onchange: (e: Event) => {
          const next = structuredClone(layout);
          next[part].align = (e.target as HTMLSelectElement).value as Align;
          save(next);
        },
      },
      ...(
        [
          ["left", "Left"],
          ["center", "Center"],
          ["right", "Right"],
        ] as [Align, string][]
      ).map(([k, label]) => h("option", { value: k, selected: layout[part].align === k }, label)),
    );
  const centerButtons = (part: Part) =>
    h(
      "span",
      { class: "row" },
      h(
        "button",
        {
          class: "btn tiny",
          title: "Put the middle of this part at the middle of the screen, left to right",
          onclick: () => {
            const next = structuredClone(layout);
            next[part].x = centered(part === "logo" ? next.logo.width : next[part].width, STAGE_WIDTH);
            save(keepOnStage(next));
          },
        },
        "Center across",
      ),
      h(
        "button",
        {
          class: "btn tiny",
          title: "Put the middle of this part at the middle of the screen, top to bottom",
          onclick: () => {
            const next = structuredClone(layout);
            next[part].y = centered(partHeight(next, part), STAGE_HEIGHT);
            save(keepOnStage(next));
          },
        },
        "Center up and down",
      ),
    );
  const textRow = (part: "heading" | "wording") =>
    h(
      "div",
      { class: "row wrap layout-row" },
      h("strong", {}, PART_NAMES[part]),
      num(layout[part].x, (l, v) => (l[part].x = v), "Left"),
      num(layout[part].y, (l, v) => (l[part].y = v), "Top"),
      num(layout[part].width, (l, v) => (l[part].width = v), "Width"),
      num(pxToPt(layout[part].size), (l, v) => (l[part].size = ptToPx(v, MIN_CHOSEN_PT)), "Size", " pt"),
      h("label", { class: "inline" }, "Line up ", alignSelect(part)),
      centerButtons(part),
      smallSizeWarning(layout[part].size),
    );

  return h(
    "div",
    { class: "default-layout" },
    host,
    h("p", { class: "hint" }, "Drag a box to move it, or its corner to resize it. A box snaps to the middle of the screen as you drag it near, and the Center buttons put it there exactly. Positions are in screen dots out of 1920 × 1080. Text sizes can go down to 12 pt, with a warning under 30 pt."),
    h(
      "div",
      { class: "row wrap layout-row" },
      h("strong", {}, "Logo"),
      num(layout.logo.x, (l, v) => (l.logo.x = v), "Left"),
      num(layout.logo.y, (l, v) => (l.logo.y = v), "Top"),
      num(layout.logo.width, (l, v) => (l.logo.width = v), "Width"),
      num(layout.logo.height, (l, v) => (l.logo.height = v), "Height"),
      centerButtons("logo"),
    ),
    textRow("heading"),
    textRow("wording"),
  );
}
