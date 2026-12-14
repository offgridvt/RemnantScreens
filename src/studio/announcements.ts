// The Announcements tab: each announcement is one small freeform page, made
// in the same editor as freeform slides, with bold and italic words, bullet
// points, pictures and shapes. Pages are saved in the library as you go.
// Editing never changes what is live; show the page again to see the change.

import { ctx } from "./context";
import { h } from "./dom";
import { emptyState } from "./icons";
import { announcementsEditor, leaveAnnouncements, openAnnouncements } from "./freeform";

let loadedFor: string | null = null;

const hint = h(
  "p",
  { class: "hint" },
  "Each page is one announcement. Make words bold, italic or underlined, start a bulleted list, or add a picture beside the words. The pages show in this order, on the announcements background unless a page has its own.",
);
const host = h("div", { class: "detail-host announcements-host" });
const view = h("div", { class: "split editing" }, h("div", { class: "pane" }), host);

/** Reads the announcements again the next time the tab is drawn (they may
 * have been changed on the other computer, or the background in Settings). */
export function reloadAnnouncements() {
  loadedFor = null;
}

/** Saves the pages when the operator goes to another tab. */
export function leaveAnnouncementsTab() {
  void leaveAnnouncements();
}

export function announcementsTab(): HTMLElement {
  const lib = ctx.overview?.library?.path ?? null;
  if (!lib) return emptyState("announcements", "Choose a library folder in Settings to begin.");
  if (lib !== loadedFor) {
    loadedFor = lib;
    void openAnnouncements();
  }
  const editor = announcementsEditor();
  if (editor) {
    if (host.lastChild !== editor) host.replaceChildren(hint, editor);
  } else {
    host.replaceChildren(emptyState("announcements", "Loading the announcements…"));
  }
  return view;
}
