// Small line icons for the tabs, the order of service and empty lists.
// Drawn for RemnantScreens on a 24 × 24 grid, in the text color, so they
// follow light and dark mode.

import { h } from "./dom";

export type IconName =
  | "hymns"
  | "songs"
  | "bible"
  | "readings"
  | "announcements"
  | "media"
  | "freeform"
  | "settings"
  | "calendar"
  | "pack"
  | "search"
  | "slides";

const SVG = "http://www.w3.org/2000/svg";

/** A gear: eight rounded teeth around a ring, worked out once. */
function gearPath(): string {
  const teeth = 8;
  const outer = 10;
  const inner = 7.6;
  const points: string[] = [];
  for (let i = 0; i < teeth; i++) {
    const a = (i / teeth) * Math.PI * 2;
    const step = (Math.PI * 2) / teeth;
    const corners = [
      [inner, a - step * 0.5],
      [inner, a - step * 0.27],
      [outer, a - step * 0.17],
      [outer, a + step * 0.17],
      [inner, a + step * 0.27],
    ] as const;
    for (const [r, t] of corners) {
      points.push(`${(12 + r * Math.cos(t)).toFixed(2)} ${(12 + r * Math.sin(t)).toFixed(2)}`);
    }
  }
  return `M${points.join(" L")} Z`;
}

/** Each icon as path data and circles: [d...], [cx, cy, r][]. */
const SHAPES: Record<IconName, { paths: string[]; circles?: [number, number, number][]; rects?: [number, number, number, number, number][] }> = {
  // A closed book with a note on its cover.
  hymns: {
    paths: ["M5 4.5A1.5 1.5 0 0 1 6.5 3H19v15H6.5A1.5 1.5 0 0 0 5 19.5z", "M5 19.5A1.5 1.5 0 0 0 6.5 21H19v-3", "M13.5 7v5.5", "M13.5 7l2.5 1"],
    circles: [[12, 12.5, 1.6]],
  },
  // Two notes joined by a beam.
  songs: {
    paths: ["M9 17.5V6l11-2.5v11.5", "M9 9.5l11-2.5"],
    circles: [
      [6.5, 17.5, 2.5],
      [17.5, 15, 2.5],
    ],
  },
  // An open book.
  bible: {
    paths: ["M12 6.5C10.5 5 8 4.5 3 4.5v14c5 0 7.5.5 9 2", "M12 6.5c1.5-1.5 4-2 9-2v14c-5 0-7.5.5-9 2", "M12 6.5v14"],
  },
  // A page with lines of writing.
  readings: {
    paths: ["M6 3h8.5L19 7.5V21H6z", "M14 3v5h5", "M9 12h7", "M9 15.5h7", "M9 19h4"],
  },
  // A megaphone.
  announcements: {
    paths: ["M4 9.5h3l8-4.5v14l-8-4.5H4z", "M7 14.5l1.5 5h2.5l-1-4.2", "M18 9.5a3.5 3.5 0 0 1 0 5"],
  },
  // A picture of hills under the sun.
  media: {
    paths: ["M3 17l5-5 4 4 3-3 6 6"],
    rects: [[3, 4.5, 18, 15, 2]],
    circles: [[15.5, 9, 1.8]],
  },
  // A square, a circle and a triangle.
  freeform: {
    paths: ["M16.5 3.5l4.5 7.5h-9z"],
    rects: [[3, 3.5, 8, 8, 1.2]],
    circles: [[16.5, 17, 4]],
  },
  settings: {
    paths: [gearPath()],
    circles: [[12, 12, 3]],
  },
  calendar: {
    paths: ["M3 9.5h18", "M8 3v4", "M16 3v4"],
    rects: [[3, 5, 18, 16, 2]],
  },
  // A box, for a pack.
  pack: {
    paths: ["M3.5 7.5L12 3.5l8.5 4v9L12 20.5l-8.5-4z", "M3.5 7.5L12 11.5l8.5-4", "M12 11.5v9", "M7.8 5.5l8.4 4"],
  },
  search: {
    paths: ["M20 20l-4.5-4.5"],
    circles: [[10.5, 10.5, 6.5]],
  },
  // Two slides, one behind the other.
  slides: {
    paths: ["M7 4h13v9"],
    rects: [[3, 7.5, 14, 10, 1.5]],
  },
};

/** An icon as an inline SVG element, `size` pixels square. */
export function icon(name: IconName, size = 16): SVGSVGElement {
  const svg = document.createElementNS(SVG, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("width", String(size));
  svg.setAttribute("height", String(size));
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.7");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("focusable", "false");
  svg.classList.add("icon");
  const shape = SHAPES[name];
  for (const d of shape.paths) {
    const p = document.createElementNS(SVG, "path");
    p.setAttribute("d", d);
    svg.append(p);
  }
  for (const [x, y, w, hgt, r] of shape.rects ?? []) {
    const rect = document.createElementNS(SVG, "rect");
    rect.setAttribute("x", String(x));
    rect.setAttribute("y", String(y));
    rect.setAttribute("width", String(w));
    rect.setAttribute("height", String(hgt));
    rect.setAttribute("rx", String(r));
    svg.append(rect);
  }
  for (const [cx, cy, r] of shape.circles ?? []) {
    const c = document.createElementNS(SVG, "circle");
    c.setAttribute("cx", String(cx));
    c.setAttribute("cy", String(cy));
    c.setAttribute("r", String(r));
    svg.append(c);
  }
  return svg;
}

/** An empty list or panel: a large faint icon and a one-line hint. */
export function emptyState(name: IconName, hint: string, ...more: (Node | false | null | undefined)[]): HTMLElement {
  const box = h("div", { class: "detail empty empty-state" }, h("span", { class: "empty-icon" }), h("p", {}, hint));
  box.firstElementChild!.append(icon(name, 40));
  for (const m of more) if (m) box.append(m);
  return box;
}
