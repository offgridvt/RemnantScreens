// The Announcements tab. Two ways to make announcements, chosen in
// Settings → Slide template formats → Announcements:
//
// - Typed (the usual way, 0.7.0): each announcement is a title and one rich
//   text box (bold, italic, underline, bullet points), with a picture or QR
//   code beside it if wanted. The app lays them out on the announcements
//   template, as many on each slide as fit; a picture with no words gets a
//   slide of its own, filling the screen without being stretched.
// - Freeform pages: each page is one announcement, made in the same editor
//   as freeform slides.
//
// Both are saved in the library as you go. Editing never changes what is
// live; show the slide again to see the change.

import { api, type Announcement, type AnnouncementList } from "../shared/api";
import { fileUrl } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";
import { announcementsEditor, leaveAnnouncements, openAnnouncements } from "./freeform";
import { emptyState } from "./icons";
import { fullPath, pickFile } from "./look";
import { choiceMenu, pickFromMedia } from "./media-picker";
import { richEditor } from "./rich-editor";
import { slideList } from "./slide-list";

let loadedFor: string | null = null;
/** "list" for typed announcements, "pages" for freeform pages; null while loading. */
let style: "list" | "pages" | null = null;
let list: AnnouncementList | null = null;
let saveTimer: number | undefined;

const pagesHint = h(
  "p",
  { class: "hint" },
  "Each page is one announcement. Make words bold, italic or underlined, start a bulleted list, or add a picture beside the words. The pages show in this order, on the announcements background unless a page has its own. To type announcements and let the app lay them out instead, choose that in Settings → Slide template formats → Announcements.",
);
const host = h("div", { class: "detail-host announcements-host" });
const editorPane = h("div", { class: "pane announcement-list" });
const view = h("div", { class: "split" }, editorPane, host);

/** Reads the announcements again the next time the tab is drawn (they may
 * have been changed on the other computer, or the template in Settings). */
export function reloadAnnouncements() {
  loadedFor = null;
}

/** Saves the announcements when the operator goes to another tab. */
export function leaveAnnouncementsTab() {
  if (style === "list") void saveNow();
  else void leaveAnnouncements();
}

function newId(): string {
  const bytes = new Uint8Array(8);
  crypto.getRandomValues(bytes);
  return Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
}

async function load() {
  try {
    const look = await api.getLook();
    style = look.announcementLook?.style === "pages" ? "pages" : "list";
    if (style === "pages") {
      list = null;
      await openAnnouncements();
    } else {
      list = await api.getAnnouncementList();
      drawEditor();
      await showSlides();
    }
  } catch (e) {
    ctx.fail(e);
  }
  ctx.changed();
}

function scheduleSave() {
  window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(() => void saveNow(), 500);
}

async function saveNow() {
  window.clearTimeout(saveTimer);
  if (saveTimer === undefined || !list) return;
  saveTimer = undefined;
  try {
    await api.saveAnnouncementList(list);
    await showSlides();
  } catch (e) {
    ctx.fail(e);
  }
}

/** Shows the laid-out slides on the right, keeping the picked slide. */
async function showSlides() {
  const sel = ctx.selection;
  const slide = sel?.item.kind === "announcements" && !sel.scheduleEntry ? sel.slide : 0;
  await ctx.select({ kind: "announcements" }, slide);
}

function changed() {
  scheduleSave();
}

/** Something about the list's shape changed: draw it again and save now. */
function reshaped() {
  drawEditor();
  scheduleSave();
}

function pictureRow(a: Announcement): HTMLElement {
  const choose = async (anchor: HTMLElement) =>
    choiceMenu(anchor, [
      [
        "From the Media tab…",
        async () => {
          const picked = await pickFromMedia(["picture"], "Choose a picture or QR code");
          if (picked) {
            a.picture = picked.path;
            reshaped();
          }
        },
      ],
      [
        "From this computer…",
        async () => {
          const rel = await pickFile("picture");
          if (rel) {
            a.picture = rel;
            reshaped();
          }
        },
      ],
    ]);
  if (!a.picture) {
    return h(
      "div",
      { class: "row" },
      h(
        "button",
        {
          class: "btn small",
          title: "Add a picture or QR code beside the words. With no title or words, the picture fills a slide of its own.",
          onclick: (e: Event) => void choose(e.currentTarget as HTMLElement),
        },
        "+ Picture or QR code ▾",
      ),
    );
  }
  const full = fullPath(a.picture);
  return h(
    "div",
    { class: "row announcement-picture" },
    full ? h("img", { class: "thumb", src: fileUrl(full), alt: "" }) : null,
    h("span", { class: "muted", title: a.picture }, a.picture.split("/").pop() ?? a.picture),
    h("button", { class: "btn small", onclick: (e: Event) => void choose(e.currentTarget as HTMLElement) }, "Change ▾"),
    h(
      "button",
      {
        class: "btn small",
        onclick: () => {
          delete a.picture;
          reshaped();
        },
      },
      "Remove picture",
    ),
  );
}

function card(a: Announcement, i: number, all: Announcement[]): HTMLElement {
  const move = (by: number) => {
    const to = i + by;
    if (to < 0 || to >= all.length) return;
    const [moved] = all.splice(i, 1);
    all.splice(to, 0, moved!);
    reshaped();
  };
  const title = h("input", {
    type: "text",
    class: "announcement-title",
    placeholder: "Title (shown bold), e.g. Potluck",
    value: a.title,
    oninput: (e: Event) => {
      a.title = (e.target as HTMLInputElement).value;
      changed();
    },
  });
  return h(
    "div",
    { class: "card announcement" },
    h(
      "div",
      { class: "card-head" },
      h("strong", {}, `${i + 1}`),
      title,
      h("button", { class: "btn small", title: "Move earlier", disabled: i === 0, onclick: () => move(-1) }, "↑"),
      h("button", { class: "btn small", title: "Move later", disabled: i === all.length - 1, onclick: () => move(1) }, "↓"),
      h(
        "button",
        {
          class: "btn small danger",
          title: "Delete this announcement",
          onclick: () => {
            all.splice(i, 1);
            reshaped();
          },
        },
        "✕",
      ),
    ),
    richEditor(
      a.text,
      (text) => {
        a.text = text;
        changed();
      },
      () => void saveNow(),
    ),
    pictureRow(a),
  );
}

function drawEditor() {
  if (!list) return;
  const all = list.announcements;
  editorPane.replaceChildren(
    h(
      "div",
      { class: "row wrap" },
      h(
        "button",
        {
          class: "btn small primary",
          onclick: () => {
            all.push({ id: newId(), title: "", text: "" });
            reshaped();
            const titles = editorPane.querySelectorAll<HTMLInputElement>(".announcement-title");
            titles[titles.length - 1]?.focus();
          },
        },
        "+ Add announcement",
      ),
    ),
    h(
      "p",
      { class: "hint" },
      "Type each announcement: a title and its words. Add a picture or QR code to sit beside it; a picture with no words fills a slide of its own. The app fits as many as it can on each slide, in this order. Change the template in Settings → Slide template formats → Announcements.",
    ),
    ...all.map((a, i) => card(a, i, all)),
    ...(all.length === 0 ? [h("p", { class: "muted" }, "No announcements yet.")] : []),
  );
}

export function announcementsTab(): HTMLElement {
  const lib = ctx.overview?.library?.path ?? null;
  if (!lib) return emptyState("announcements", "Choose a library folder in Settings to begin.");
  if (lib !== loadedFor) {
    loadedFor = lib;
    style = null;
    void load();
  }
  if (style === "pages") {
    view.classList.add("editing");
    const editor = announcementsEditor();
    if (editor) {
      if (host.lastChild !== editor) host.replaceChildren(pagesHint, editor);
    } else {
      host.replaceChildren(emptyState("announcements", "Loading the announcements…"));
    }
  } else if (style === "list") {
    view.classList.remove("editing");
    const sel = ctx.selection;
    host.replaceChildren(
      sel?.item.kind === "announcements" && !sel.scheduleEntry
        ? slideList("")
        : emptyState("announcements", "The slides show here as you type."),
    );
  } else {
    host.replaceChildren(emptyState("announcements", "Loading the announcements…"));
  }
  return view;
}
