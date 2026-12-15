// The Media tab: pictures, videos, a guest's slides and YouTube links, kept
// in the library's media/ folder so both computers have them.
//
// A guest's Keynote or PowerPoint talk comes in as a PDF (the guest uses
// File > Export as PDF). pdf.js draws each page here, in the studio window,
// at the size of the sanctuary screen, and each page is saved as a PNG in a
// folder of its own in media/. Nothing from the PDF runs: no scripts, no
// links, no forms.

import { ask, open } from "@tauri-apps/plugin-dialog";
import { api, type ItemRef, type MediaEntry } from "../shared/api";
import { STAGE_HEIGHT, STAGE_WIDTH } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";
import { emptyState } from "./icons";
import { draggable } from "./drag";
import { slideList } from "./slide-list";

let entries: MediaEntry[] = [];
/** True while a PDF is being imported, so a second one waits. */
let importing = false;

export async function reloadMedia() {
  try {
    entries = await api.listMedia();
  } catch (e) {
    ctx.fail(e);
  }
  ctx.changed();
}

function itemOf(entry: MediaEntry): ItemRef {
  return entry.kind === "deck" ? { kind: "deck", path: entry.path } : { kind: "media", path: entry.path };
}

function kindText(entry: MediaEntry): string {
  switch (entry.kind) {
    case "picture":
      return "Picture";
    case "video":
      return "Video";
    case "deck":
      return `Slides, ${entry.pages ?? 0} page${entry.pages === 1 ? "" : "s"}`;
    case "youtube":
      return "YouTube";
  }
}

/** The form for pasting a YouTube link, shown under the buttons when asked for. */
const youtubeForm = h("form", { class: "youtube-form", hidden: true });
const youtubeUrl = h("input", { type: "url", placeholder: "Paste the YouTube link", class: "freeform-url" }) as HTMLInputElement;
const youtubeName = h("input", { type: "text", placeholder: "Name in the list (optional)" }) as HTMLInputElement;
youtubeForm.append(
  youtubeUrl,
  youtubeName,
  h(
    "div",
    { class: "row" },
    h("button", { class: "btn small primary", type: "submit" }, "Add link"),
    h("button", { class: "btn small", type: "button", onclick: () => (youtubeForm.hidden = true) }, "Cancel"),
  ),
  h("p", { class: "hint" }, "It plays on the sanctuary screen and needs the internet during the service. YouTube may show its own buttons or adverts."),
);
youtubeForm.addEventListener("submit", (e) => {
  e.preventDefault();
  void addYoutube();
});

async function addYoutube() {
  try {
    const path = await api.addYoutubeLink(youtubeName.value, youtubeUrl.value);
    youtubeUrl.value = "";
    youtubeName.value = "";
    youtubeForm.hidden = true;
    ctx.say(`Added the YouTube link as ${path.replace(/^media\//, "").replace(/\.youtube$/, "")}.`, "ok");
    await reloadMedia();
    await ctx.select({ kind: "media", path });
  } catch (e) {
    ctx.fail(e);
  }
}

async function addFiles() {
  const picked = await open({
    multiple: true,
    title: "Choose pictures or videos to add to the library",
    filters: [{ name: "Pictures and videos", extensions: ["png", "jpg", "jpeg", "gif", "webp", "bmp", "mp4", "m4v", "mov", "webm"] }],
  });
  const paths = Array.isArray(picked) ? picked : typeof picked === "string" ? [picked] : [];
  if (paths.length === 0) return;
  try {
    const r = await api.addMediaFiles(paths);
    const failed = r.failed.map((f) => `${f.file} (${f.problem})`).join("; ");
    ctx.say(
      `Added ${r.added.length} file${r.added.length === 1 ? "" : "s"} to the library's media folder.` +
        (failed ? ` Not added: ${failed}.` : ""),
      failed ? "error" : "ok",
    );
    await reloadMedia();
    const first = r.added[0];
    if (first) await ctx.select({ kind: "media", path: first });
  } catch (e) {
    ctx.fail(e);
  }
}

/** Draws one PDF page as a PNG at the size of the sanctuary screen. */
async function pagePng(page: import("pdfjs-dist").PDFPageProxy): Promise<Uint8Array> {
  const base = page.getViewport({ scale: 1 });
  const scale = Math.min(STAGE_WIDTH / base.width, STAGE_HEIGHT / base.height);
  const viewport = page.getViewport({ scale });
  const canvas = document.createElement("canvas");
  canvas.width = Math.round(viewport.width);
  canvas.height = Math.round(viewport.height);
  await page.render({ canvas, viewport, background: "#ffffff" }).promise;
  const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/png"));
  if (!blob) throw new Error("The page could not be drawn.");
  return new Uint8Array(await blob.arrayBuffer());
}

async function importPdf() {
  if (importing) return;
  const picked = await open({
    multiple: false,
    title: "Choose the guest's slides, saved as a PDF",
    filters: [{ name: "PDF", extensions: ["pdf"] }],
  });
  const path = typeof picked === "string" ? picked : null;
  if (!path) return;
  const fileName = path.split(/[\\/]/).pop() ?? "Slides.pdf";
  const name = fileName.replace(/\.pdf$/i, "") || "Slides";

  importing = true;
  let folder: string | null = null;
  try {
    ctx.say(`Opening ${fileName}…`);
    const [pdfjs, worker] = await Promise.all([
      import("pdfjs-dist/legacy/build/pdf.mjs"),
      import("pdfjs-dist/legacy/build/pdf.worker.min.mjs?url"),
    ]);
    pdfjs.GlobalWorkerOptions.workerSrc = worker.default;
    const data = new Uint8Array(await api.readPdf(path));
    const task = pdfjs.getDocument({ data, enableXfa: false });
    const doc = await task.promise;
    folder = await api.startDeck();
    for (let n = 1; n <= doc.numPages; n++) {
      ctx.say(`Bringing in ${fileName}: page ${n} of ${doc.numPages}…`);
      const page = await doc.getPage(n);
      await api.addDeckPage(folder, n, await pagePng(page));
      page.cleanup();
    }
    await task.destroy();
    const deck = await api.finishDeck(folder, name);
    folder = null;
    ctx.say(`Brought in ${doc.numPages} page${doc.numPages === 1 ? "" : "s"} as ${deck.replace(/^media\//, "")}.`, "ok");
    await reloadMedia();
    await ctx.select({ kind: "deck", path: deck });
  } catch (e) {
    ctx.fail(e);
    if (folder) await api.cancelDeck(folder).catch(() => {});
  } finally {
    importing = false;
  }
}

async function deleteEntry(entry: MediaEntry) {
  const item = itemOf(entry);
  let uses: string[] = [];
  // Freeform pages and announcements that use the picture or video itself.
  let pages: string[] = [];
  try {
    uses = await api.itemUses(item);
    if (entry.kind === "picture" || entry.kind === "video") pages = await api.freeformUses(entry.path);
  } catch (e) {
    ctx.fail(e);
    return;
  }
  const where = uses.map((u) => `"${u}"`).join(", ");
  const onPages = pages.map((u) => `"${u}"`).join(", ");
  const what = { picture: "picture", video: "video", deck: "slides", youtube: "YouTube link" }[entry.kind];
  const inUse =
    uses.length > 0
      ? `\n\nIt is in ${where}. Deleting it also takes it out of ${uses.length === 1 ? "that schedule" : "those schedules"}; the part stays, with nothing in it.`
      : "";
  const inPages =
    pages.length > 0
      ? `\n\nIt is also used on freeform pages in ${onPages}. Those pages keep the layer's place, with nothing in it, and a page background that used it turns black.`
      : "";
  const sure = await ask(`Delete the ${what} "${entry.name}" from the library? This can't be undone.${inUse}${inPages}`, {
    title: uses.length > 0 || pages.length > 0 ? "This is in use" : "Delete from the library",
    kind: "warning",
    okLabel: "Delete",
    cancelLabel: "Keep it",
  });
  if (!sure) return;
  try {
    await api.deleteMedia(entry.path);
    const sel = ctx.selection?.item;
    if (sel && (sel.kind === "media" || sel.kind === "deck") && sel.path === entry.path) ctx.selection = null;
    ctx.say(uses.length > 0 ? `Deleted ${entry.name} and took it out of ${where}.` : `Deleted ${entry.name}.`, "ok");
    await reloadMedia();
    if (uses.length > 0) await ctx.reloadSchedule();
  } catch (e) {
    ctx.fail(e);
  }
}

const list = h("ul", { class: "list" });
const detail = h("div", { class: "detail-host" });
const buttons = h(
  "div",
  { class: "row wrap" },
  h("button", { class: "btn small", onclick: () => void addFiles() }, "Add pictures, videos…"),
  h(
    "button",
    { class: "btn small", title: "A guest's Keynote or PowerPoint slides, exported as a PDF", onclick: () => void importPdf() },
    "Add PDF slides…",
  ),
  h(
    "button",
    {
      class: "btn small",
      title: "A video on YouTube, played from its link",
      onclick: () => {
        youtubeForm.hidden = false;
        youtubeUrl.focus();
      },
    },
    "Add YouTube link…",
  ),
);
const view = h(
  "div",
  { class: "split" },
  h(
    "div",
    { class: "pane" },
    buttons,
    youtubeForm,
    h("p", { class: "hint" }, "Videos play best as MP4 (H.264). A guest's talk can come in as a PDF here, shown as pictures."),
    list,
  ),
  detail,
);

export function mediaTab(): HTMLElement {
  const lib = ctx.overview?.library;
  if (!lib) return emptyState("media", "Choose a library folder in Settings to begin.");
  const sel = ctx.selection?.item;
  const selectedPath = sel && (sel.kind === "media" || sel.kind === "deck") ? sel.path : null;
  list.replaceChildren(
    ...entries.map((entry) =>
      draggable(
        h(
          "li",
          {
            class: selectedPath === entry.path ? "selected" : "",
            onclick: () => void ctx.select(itemOf(entry)),
            ondblclick: () => void ctx.goLive(itemOf(entry), 0),
          },
          h("span", { class: "grow" }, entry.name),
          h("span", { class: "muted media-kind" }, kindText(entry)),
          h(
            "button",
            {
              class: "btn small",
              title: "Delete from the library",
              onclick: (e: Event) => {
                e.stopPropagation();
                void deleteEntry(entry);
              },
              ondblclick: (e: Event) => e.stopPropagation(),
            },
            "Delete",
          ),
        ),
        () => ({ kind: "item", item: itemOf(entry), label: entry.name }),
      ),
    ),
  );
  if (entries.length === 0) {
    list.append(h("li", { class: "list-empty" }, emptyState("media", "No pictures, videos, slides or YouTube links yet.")));
  }
  detail.replaceChildren(selectedPath ? slideList("") : emptyState("media", "Pick a picture, video, slides or YouTube link to see them."));
  return view;
}
