// The list of slides of the selected item, shown under the library and
// schedule. Click picks a slide, double-click (or the Go live button, or
// Enter) sends it to the sanctuary screen.

import type { OutputContent } from "../shared/api";
import { appendWords, fileUrl } from "../shared/render";
import { plainRich } from "../shared/rich";
import { ctx, isLiveItem } from "./context";
import { h } from "./dom";
import { draggable } from "./drag";

function slideText(content: OutputContent): Node {
  if (content.kind === "defaultSlide") {
    return h("div", { class: "card-text" }, [content.heading, ...content.wording].filter(Boolean).join("\n"));
  }
  if (content.kind === "media") {
    if (content.video) return h("div", { class: "card-text" }, "Video (plays with sound on the sanctuary screen)");
    return h("img", { class: "card-picture", src: fileUrl(content.path), alt: "", loading: "lazy" });
  }
  if (content.kind === "freeform") {
    const parts = content.page.layers.map((l) =>
      l.kind === "text" ? plainRich(l.text) : l.kind === "picture" ? "(picture)" : l.kind === "shape" ? "" : "(YouTube video)",
    );
    const text = parts.filter(Boolean).join("\n");
    return h("div", { class: "card-text" }, text || "(background only)");
  }
  if (content.kind !== "text") return document.createTextNode(content.kind === "black" ? "Black" : "");
  const wrap = h("div", { class: "card-text" });
  content.lines.forEach((line, i) => {
    if (i > 0) wrap.append("\n");
    if (line.verse !== undefined) wrap.append(h("sup", {}, line.verse), " ");
    appendWords(wrap, line.text, content.textLook?.redColor);
  });
  return wrap;
}

// The list drawn last: which item it showed, the slide picked then, and the
// element, so the next drawing of the same item can keep its scroll.
let drawn: { key: string; slide: number; list: HTMLElement } | null = null;

/** The list is drawn afresh on every change (a click on a slide, a slide going
 * live), and a fresh element starts at the top. Keep where it was scrolled
 * while the same item shows; for another item (another passage, hymn or part
 * of the schedule), or when the picked slide moves (Next, the arrow keys),
 * show the picked slide if it is out of sight. */
function keepScroll(list: HTMLElement, key: string, slide: number) {
  const before = drawn;
  drawn = { key, slide, list };
  const same = before !== null && before.key === key && before.list.isConnected;
  const top = same ? before.list.scrollTop : 0;
  const reveal = !same || before.slide !== slide;
  // The caller puts the list on the page right after this returns.
  queueMicrotask(() => {
    if (!list.isConnected) return;
    list.scrollTop = top;
    if (!reveal) return;
    const card = list.querySelector<HTMLElement>(".card.selected");
    if (!card) return;
    const box = list.getBoundingClientRect();
    const at = card.getBoundingClientRect();
    if (at.top < box.top) list.scrollTop += at.top - box.top;
    else if (at.bottom > box.bottom) list.scrollTop += Math.min(at.bottom - box.bottom, at.top - box.top);
  });
}

/** The slides of the current selection, or a hint when nothing is picked.
 * `tools` go before the Go live button (e.g. an Edit button). */
export function slideList(emptyHint: string, ...tools: HTMLElement[]): HTMLElement {
  const s = ctx.selection;
  if (!s) {
    drawn = null;
    return h("div", { class: "detail empty" }, emptyHint);
  }
  const live = ctx.live;
  const itemIsLive = isLiveItem(s.item);
  const list = h(
    "div",
    { class: "detail" },
    h(
      "div",
      { class: "card-head" },
      draggable(h("h3", { title: "Drag into the order of service to add it" }, s.presentation.title), () => ({
        kind: "item",
        item: s.item,
        label: s.presentation.title,
      })),
      ...tools,
      h(
        "button",
        {
          class: "btn primary",
          title: "Send the picked slide to the sanctuary screen (Enter)",
          onclick: () => void ctx.goLiveWithSelection(),
        },
        "Go live",
      ),
    ),
    ...s.presentation.slides.map((slide, i) => {
      const isLive = itemIsLive && live?.slide === i;
      return h(
        "div",
        {
          class: `card ${i === s.slide ? "selected" : ""} ${isLive ? "is-live" : ""}`,
          onclick: () => ctx.selectSlide(i),
          ondblclick: () => void ctx.goLive(s.item, i, s.scheduleEntry),
        },
        h("div", { class: "card-head" }, h("strong", {}, slide.label), isLive && h("span", { class: "badge live" }, "Live")),
        slideText(slide.content),
      );
    }),
  );
  keepScroll(list, `${JSON.stringify(s.item)} ${s.scheduleEntry ?? ""}`, s.slide);
  return list;
}
