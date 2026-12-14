// The Hymns tab: search the church's hymnal by number or title and pick a
// hymn to see its slides.

import { api, type HymnSummary } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { emptyState } from "./icons";
import { draggable } from "./drag";
import { slideList } from "./slide-list";

let query = "";
let searches = 0;
let results: HymnSummary[] = [];

export async function searchHymns(q = query) {
  query = q;
  // A slower answer to an earlier search must not replace a newer one.
  const asked = ++searches;
  try {
    const found = await api.searchHymns(q);
    if (asked !== searches) return;
    results = found;
  } catch (e) {
    if (asked !== searches) return;
    ctx.fail(e);
  }
  ctx.changed();
}

// The search box and panes are made once and kept, so typing never loses
// focus when the results update.
const search = h("input", {
  class: "search",
  type: "search",
  placeholder: "Hymn number or title",
  oninput: (e: Event) => void searchHymns((e.target as HTMLInputElement).value),
  onkeydown: (e: KeyboardEvent) => {
    if (e.key === "Enter" && results[0]) {
      e.preventDefault();
      void ctx.select({ kind: "hymn", number: results[0].number });
    }
  },
});
const list = h("ul", { class: "list" });
const detail = h("div", { class: "detail-host" });
const view = h("div", { class: "split" }, h("div", { class: "pane" }, search, list), detail);

export function hymnsTab(): HTMLElement {
  const lib = ctx.overview?.library;
  if (!lib) return emptyState("hymns", "Choose a library folder in Settings to begin.");
  if (lib.hymnCount === 0) return emptyState("hymns", "No hymns yet. Import your hymnal folder in Settings.");
  const selected = ctx.selection?.item.kind === "hymn" ? ctx.selection.item.number : null;
  list.replaceChildren(
    ...results.map((hm) =>
      draggable(
        h(
          "li",
          {
            class: selected === hm.number ? "selected" : "",
            onclick: () => void ctx.select({ kind: "hymn", number: hm.number }),
            ondblclick: () => void ctx.goLive({ kind: "hymn", number: hm.number }, 0),
          },
          h("span", { class: "num" }, String(hm.number)),
          hm.title,
        ),
        () => ({ kind: "item", item: { kind: "hymn", number: hm.number }, label: `${hm.number} ${hm.title}` }),
      ),
    ),
  );
  detail.replaceChildren(
    ctx.selection?.item.kind === "hymn" ? slideList("") : emptyState("hymns", "Pick a hymn to see its verses."),
  );
  return view;
}

export function focusHymnSearch() {
  search.focus();
  search.select();
}
