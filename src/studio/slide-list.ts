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

/** The slides of the current selection, or a hint when nothing is picked.
 * `tools` go before the Go live button (e.g. an Edit button). */
export function slideList(emptyHint: string, ...tools: HTMLElement[]): HTMLElement {
  const s = ctx.selection;
  if (!s) return h("div", { class: "detail empty" }, emptyHint);
  const live = ctx.live;
  const itemIsLive = isLiveItem(s.item);
  return h(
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
}
