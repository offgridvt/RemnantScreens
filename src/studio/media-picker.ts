// Picking a picture, video or YouTube link that is already in the Media
// tab, for a freeform page (plan 0.6.0, part 2). Nothing is copied: the page
// uses the Media tab's own file (media/…), so the library keeps one copy.
//
// The picker opens over the studio window, never on the sanctuary screen.

import { api, type MediaEntry, type MediaKind } from "../shared/api";
import { fileUrl } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";
import { fullPath } from "./look";

/** The Media tab's entries a picker offers, in the Media tab's order. */
export function mediaChoices(entries: MediaEntry[], kinds: MediaKind[], search = ""): MediaEntry[] {
  const words = search.trim().toLowerCase();
  return entries.filter((e) => kinds.includes(e.kind) && (!words || e.name.toLowerCase().includes(words)));
}

/** A small preview of one entry: the picture, the video's first moment, or a label. */
function thumbnail(e: MediaEntry): HTMLElement {
  const full = fullPath(e.path);
  if (full && e.kind === "picture") {
    const img = h("img", { class: "media-pick-thumb", alt: "", loading: "lazy" }) as HTMLImageElement;
    img.src = fileUrl(full);
    return img;
  }
  if (full && e.kind === "video") {
    const video = h("video", { class: "media-pick-thumb" }) as HTMLVideoElement;
    video.muted = true;
    video.preload = "metadata";
    video.src = `${fileUrl(full)}#t=0.5`;
    return video;
  }
  return h("div", { class: "media-pick-thumb media-pick-label" }, e.kind === "youtube" ? "YouTube" : "");
}

/**
 * Shows the Media tab's entries of the given kinds in a grid with a search
 * box. Resolves with the one clicked, or null when closed.
 */
/** What to say when the Media tab has nothing of these kinds, naming the
 * Media tab's own Add button for them. */
function emptyHint(kinds: MediaKind[]): string {
  const buttons: string[] = [];
  if (kinds.includes("picture") || kinds.includes("video")) buttons.push("Add pictures, videos…");
  if (kinds.includes("deck")) buttons.push("Add PDF slides…");
  if (kinds.includes("youtube")) buttons.push("Add YouTube link…");
  const named = buttons.length === 0 ? "its Add buttons" : buttons.join(" or ");
  const fromComputer = kinds.some((k) => k !== "youtube") ? ", or choose a file from this computer" : "";
  return `Nothing of this kind in the Media tab yet. Add it there with ${named}${fromComputer}.`;
}

export async function pickFromMedia(kinds: MediaKind[], title: string): Promise<MediaEntry | null> {
  let entries: MediaEntry[];
  try {
    entries = await api.listMedia();
  } catch (e) {
    ctx.fail(e);
    return null;
  }
  return new Promise((resolve) => {
    const grid = h("div", { class: "media-pick-grid" });
    const search = h("input", { type: "search", placeholder: "Search by name", "aria-label": "Search by name" }) as HTMLInputElement;
    const done = (picked: MediaEntry | null) => {
      document.removeEventListener("keydown", onKey, true);
      backdrop.remove();
      resolve(picked);
    };
    const onKey = (e: KeyboardEvent) => {
      // Keep the service shortcuts from acting while the picker is up.
      e.stopPropagation();
      if (e.key === "Escape") {
        e.preventDefault();
        done(null);
      }
    };
    const draw = () => {
      const shown = mediaChoices(entries, kinds, search.value);
      grid.replaceChildren(
        ...shown.map((e) =>
          h(
            "button",
            { class: "media-pick-item", title: e.path, onclick: () => done(e) },
            thumbnail(e),
            h("span", { class: "media-pick-name" }, e.name),
          ),
        ),
      );
      if (shown.length === 0) {
        const none = mediaChoices(entries, kinds).length === 0;
        grid.append(
          h(
            "p",
            { class: "muted" },
            none ? emptyHint(kinds) : "Nothing matches that name.",
          ),
        );
      }
    };
    search.addEventListener("input", draw);
    const backdrop = h(
      "div",
      { class: "modal-backdrop", onclick: (e: Event) => e.target === backdrop && done(null) },
      h(
        "div",
        { class: "modal media-pick", role: "dialog", "aria-modal": "true", "aria-labelledby": "media-pick-title" },
        h("h2", { id: "media-pick-title" }, title),
        search,
        grid,
        h("div", { class: "row modal-buttons" }, h("span", { class: "spacer" }), h("button", { class: "btn", onclick: () => done(null) }, "Cancel")),
      ),
    );
    draw();
    document.addEventListener("keydown", onKey, true);
    document.body.append(backdrop);
    queueMicrotask(() => search.focus());
  });
}

/**
 * A small menu under `anchor` with a few choices; closes when one is picked,
 * on a click elsewhere or on Escape.
 */
export function choiceMenu(anchor: HTMLElement, choices: [string, () => void | Promise<void>][]) {
  const menu = h("div", { class: "choice-menu", role: "menu" });
  const close = () => {
    menu.remove();
    document.removeEventListener("pointerdown", outside, true);
    document.removeEventListener("keydown", onKey, true);
  };
  const outside = (e: Event) => {
    if (!menu.contains(e.target as Node)) close();
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.stopPropagation();
      close();
    }
  };
  for (const [label, act] of choices) {
    menu.append(
      h(
        "button",
        {
          class: "btn small",
          role: "menuitem",
          onclick: () => {
            close();
            void act();
          },
        },
        label,
      ),
    );
  }
  const r = anchor.getBoundingClientRect();
  Object.assign(menu.style, { left: `${r.left}px`, top: `${r.bottom + 4}px` });
  document.body.append(menu);
  document.addEventListener("pointerdown", outside, true);
  document.addEventListener("keydown", onKey, true);
  (menu.firstElementChild as HTMLElement | null)?.focus();
}
