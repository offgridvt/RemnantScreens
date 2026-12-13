// The Bible tab: look up a passage in the built-in KJV by reference. The
// passage is split into slides between verses (never below 30 pt), and the
// reference is on every slide.

import { ctx } from "./context";
import { h } from "./dom";
import { slideList } from "./slide-list";

let typed = "";

async function lookUp() {
  const reference = typed.trim();
  if (!reference) return;
  await ctx.select({ kind: "passage", reference });
  if (ctx.selection) ctx.say("");
}

const input = h("input", {
  class: "search",
  type: "search",
  placeholder: "e.g. John 3:16-18, Ps 23, 1 Cor 13:4-7",
  oninput: (e: Event) => (typed = (e.target as HTMLInputElement).value),
  onkeydown: (e: KeyboardEvent) => {
    if (e.key === "Enter") {
      e.preventDefault();
      void lookUp();
    }
  },
});
const body = h("div", { class: "detail-host" });
const view = h(
  "div",
  { class: "column fill" },
  h("div", { class: "row" }, input, h("button", { class: "btn", onclick: () => void lookUp() }, "Look up")),
  body,
);

export function bibleTab(): HTMLElement {
  body.replaceChildren(
    ctx.selection?.item.kind === "passage"
      ? slideList("")
      : h(
          "div",
          { class: "detail empty" },
          "The King James Version is built in. Type a reference and press Enter. Long passages are split between verses onto several slides.",
        ),
  );
  return view;
}

/** Puts a reference in the box (when a schedule entry is picked). */
export function showReference(reference: string) {
  typed = reference;
  input.value = reference;
}

export function focusBibleSearch() {
  input.focus();
  input.select();
}
