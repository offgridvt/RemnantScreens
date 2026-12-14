// The Readings tab: passages from books, pasted by the operator, kept in
// the library's writings/ folder. Each slide shows where its paragraph is
// from, e.g. "Acts of the Apostles, page 2, paragraph 3".
// Text that ends each paragraph with a reference code such as {AA 9.1}
// is read with those codes. Without them, the paragraphs take the book,
// page and paragraph numbers typed in ("3", "1-5" or "1, 3, 5").

import { ask } from "@tauri-apps/plugin-dialog";
import { api, type WritingSummary } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { emptyState } from "./icons";
import { draggable } from "./drag";
import { slideList } from "./slide-list";

let passages: WritingSummary[] = [];
let books: string[] = [];
/** The passage being changed: its file, or "" for a new one; null when not editing. */
let editing: string | null = null;

export async function reloadWritings() {
  try {
    passages = await api.listWritings();
    if (books.length === 0) books = await api.writingBooks();
  } catch (e) {
    ctx.fail(e);
  }
  bookList.replaceChildren(...books.map((b) => h("option", { value: b })));
  ctx.changed();
}

const list = h("ul", { class: "list" });
const detail = h("div", { class: "detail-host" });
const view = h(
  "div",
  { class: "split" },
  h(
    "div",
    { class: "pane" },
    h(
      "div",
      { class: "row" },
      h("button", { class: "btn small", onclick: () => void startEditing("") }, "Paste a passage"),
      h(
        "button",
        {
          class: "btn small",
          title: "Open the look-up page set in Settings, to find a passage to copy",
          onclick: () => void lookUp(),
        },
        "Look up",
      ),
    ),
    list,
  ),
  detail,
);

// The editor is made once and kept while editing, so redraws never lose
// what is being typed.
const bookList = h("datalist", { id: "egw-books" });
const bookInput = h("input", { type: "text", placeholder: "e.g. Steps to Christ" });
// `list` is read-only on an input, so it is set as an attribute.
bookInput.setAttribute("list", "egw-books");
const pageInput = h("input", { type: "number", min: 0, step: 1, class: "narrow" });
const paragraphInput = h("input", { type: "text", placeholder: "e.g. 1-5 or 1, 3, 5", class: "narrow-text" });
const textInput = h("textarea", { class: "song-text", rows: 16, spellcheck: true });
const editorTitle = h("h3", {});
const placeRow = h(
  "div",
  { class: "row wrap" },
  h("label", {}, "Book", bookInput),
  h("label", {}, "Page", pageInput),
  h("label", {}, "Paragraphs", paragraphInput),
  bookList,
);
const editorHint = h("p", { class: "hint" });
const editor = h(
  "div",
  { class: "detail" },
  h(
    "div",
    { class: "card-head" },
    editorTitle,
    h(
      "div",
      { class: "row" },
      h("button", { class: "btn", onclick: () => ((editing = null), ctx.changed()) }, "Cancel"),
      h("button", { class: "btn primary", onclick: () => void savePassage() }, "Save"),
    ),
  ),
  editorHint,
  placeRow,
  textInput,
);

const NEW_HINT =
  "Paste one or more paragraphs, with a blank line between paragraphs. If each paragraph ends with a reference code such as {AA 9.1}, the app reads the book, page and paragraph from it. Otherwise, type the book, the page and the paragraph numbers: one number, a range like 1-5, or a list like 1, 3, 5. The pasted paragraphs take those numbers in turn; if you paste them as one block, it shows them all. Each paragraph goes on its own slide or slides.";
const CHANGE_HINT =
  "Each paragraph ends with where it is from, in curly brackets: the book, then the page and paragraph with a dot between them, e.g. {Steps to Christ 12.3}. Several paragraphs in one block are written with commas, e.g. {Steps to Christ 12.3,4,5}. Change those to change the reference on its slides. A paragraph without one is numbered on from the paragraph before it.";

async function lookUp() {
  try {
    await api.openReadingsLookup();
  } catch (e) {
    ctx.fail(e);
  }
}

async function startEditing(file: string) {
  try {
    textInput.value = file ? await api.getWritingText(file) : "";
  } catch (e) {
    ctx.fail(e);
    return;
  }
  if (books.length === 0) await reloadWritings();
  editing = file;
  const p = passages.find((x) => x.file === file);
  editorTitle.textContent = file ? `Change ${p?.title ?? "passage"}` : "Paste a passage";
  editorHint.textContent = file ? CHANGE_HINT : NEW_HINT;
  // The row is a flex box, which the hidden attribute alone doesn't hide.
  placeRow.style.display = file ? "none" : "";
  if (!file) {
    bookInput.value = "";
    pageInput.value = "";
    paragraphInput.value = "";
  }
  ctx.changed();
  textInput.focus();
}

function numberOf(input: HTMLInputElement): number {
  const n = Math.floor(Number(input.value));
  return Number.isFinite(n) && n > 0 ? n : 0;
}

async function savePassage() {
  try {
    const saved = await api.saveWriting(
      editing || null,
      textInput.value,
      bookInput.value,
      numberOf(pageInput),
      paragraphInput.value,
    );
    const wasNew = !editing;
    editing = null;
    ctx.say(wasNew ? `Saved ${saved.title}.` : `Saved the changes to ${saved.title}.`, "ok");
    await reloadWritings();
    await ctx.select({ kind: "writing", file: saved.file });
    if (!wasNew) await ctx.reloadSchedule();
  } catch (e) {
    ctx.fail(e);
  }
}

async function deletePassage(file: string) {
  const name = passages.find((x) => x.file === file)?.title ?? file;
  let uses: string[] = [];
  try {
    uses = await api.itemUses({ kind: "writing", file });
  } catch (e) {
    ctx.fail(e);
    return;
  }
  const where = uses.map((u) => `"${u}"`).join(", ");
  const inUse =
    uses.length > 0
      ? `\n\nIt is in ${where}. Deleting it also takes it out of ${uses.length === 1 ? "that schedule" : "those schedules"}; the part stays, with nothing in it.`
      : "";
  const sure = await ask(`Delete the passage ${name}? This can't be undone.${inUse}`, {
    title: uses.length > 0 ? "This passage is in a schedule" : "Delete passage",
    kind: "warning",
    okLabel: "Delete",
    cancelLabel: "Keep it",
  });
  if (!sure) return;
  try {
    await api.deleteWriting(file);
    const sel = ctx.selection?.item;
    if (sel?.kind === "writing" && sel.file === file) ctx.selection = null;
    ctx.say(uses.length > 0 ? `Deleted ${name} and took it out of ${where}.` : `Deleted ${name}.`, "ok");
    await reloadWritings();
    if (uses.length > 0) await ctx.reloadSchedule();
  } catch (e) {
    ctx.fail(e);
  }
}

export function writingsTab(): HTMLElement {
  const lib = ctx.overview?.library;
  if (!lib) return emptyState("readings", "Choose a library folder in Settings to begin.");
  const selected = ctx.selection?.item.kind === "writing" ? ctx.selection.item.file : null;
  list.replaceChildren(
    ...passages.map((p) =>
      draggable(
        h(
          "li",
          {
            class: selected === p.file ? "selected" : "",
            title: p.start ? `${p.start}…` : "",
            onclick: () => {
              editing = null;
              void ctx.select({ kind: "writing", file: p.file });
            },
            ondblclick: () => void ctx.goLive({ kind: "writing", file: p.file }, 0),
          },
          p.title,
        ),
        () => ({ kind: "item", item: { kind: "writing", file: p.file }, label: p.title }),
      ),
    ),
  );
  if (passages.length === 0) {
    list.append(h("li", { class: "list-empty" }, emptyState("readings", "No passages yet. Press Paste a passage to add one.")));
  }
  if (editing !== null) {
    if (detail.firstChild !== editor) detail.replaceChildren(editor);
  } else if (selected) {
    detail.replaceChildren(
      slideList(
        "",
        h("button", { class: "btn", onclick: () => void startEditing(selected) }, "Change"),
        h("button", { class: "btn", onclick: () => void deletePassage(selected) }, "Delete"),
      ),
    );
  } else {
    detail.replaceChildren(
      emptyState("readings", "Pick a passage to see its slides, or press Paste a passage to add one."),
    );
  }
  return view;
}
