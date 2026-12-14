// The Bible tab: look up a passage in the built-in KJV by reference, or
// browse to it: the books in Bible order, then a book's chapters, then a
// chapter's verses. The passage is split into slides between verses (never
// below 30 pt), and the reference is on every slide. A chapter or verse
// button can be dragged into the order of service: a chapter adds the whole
// chapter, a marked verse the marked passage, any other verse that verse.

import { api, type BibleSpan, type BookOutline } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { draggable } from "./drag";
import { emptyState } from "./icons";
import { slideList } from "./slide-list";

/** Genesis to Malachi; the New Testament starts at Matthew. */
const OLD_TESTAMENT_BOOKS = 39;

let typed = "";
let outline: BookOutline[] | null = null;
// What the browser shows: a book (0 is Genesis) and one of its chapters.
let book: number | null = null;
let chapter: number | null = null;
// The verse clicked last, for Shift-click to pick a run of verses.
let anchorVerse: number | null = null;
// The verse clicked last and the passage that click picked: a Go live
// button shows right after that verse while the passage is still picked.
let clickedVerse: { book: number; chapter: number; verse: number; reference: string } | null = null;
// The book and chapter the number grids were drawn for, so picking a verse
// keeps the grids where they were scrolled to.
let drawnFor: string | null = null;
// Where the selected passage lies, found once per reference.
let locatedReference: string | null = null;
let span: BibleSpan | null = null;

async function lookUp() {
  const reference = typed.trim();
  if (!reference) return;
  await ctx.select({ kind: "passage", reference });
  if (ctx.selection) ctx.say("");
}

function pick(reference: string) {
  typed = reference;
  input.value = reference;
  void lookUp();
}

function chapterReference(info: BookOutline, c: number): string {
  return info.verses.length === 1 ? info.name : `${info.name} ${c}`;
}

function openBook(b: number) {
  const info = outline?.[b];
  if (!info) return;
  book = b;
  anchorVerse = null;
  if (info.verses.length === 1) {
    // Obadiah, Philemon, 2 and 3 John and Jude have one chapter: open it.
    chapter = 1;
    pick(chapterReference(info, 1));
  } else {
    chapter = null;
    ctx.changed();
  }
}

function openChapter(c: number) {
  const info = book === null ? undefined : outline?.[book];
  if (!info) return;
  chapter = c;
  anchorVerse = null;
  pick(chapterReference(info, c));
}

function pickVerse(v: number, extend: boolean) {
  const name = book === null ? undefined : outline?.[book]?.name;
  if (name === undefined || chapter === null) return;
  let reference: string;
  if (extend && anchorVerse !== null && anchorVerse !== v) {
    const [a, b] = anchorVerse < v ? [anchorVerse, v] : [v, anchorVerse];
    reference = `${name} ${chapter}:${a}-${b}`;
  } else {
    anchorVerse = v;
    reference = `${name} ${chapter}:${v}`;
  }
  clickedVerse = { book: book!, chapter, verse: v, reference };
  pick(reference);
}

/** Opens the browser where the selected passage is (once per reference). */
function followSelection() {
  const s = ctx.selection;
  const reference = s?.item.kind === "passage" ? s.item.reference : null;
  if (reference === locatedReference) return;
  locatedReference = reference;
  span = null;
  if (reference === null) return;
  api
    .locateBible(reference)
    .then((found) => {
      if (locatedReference !== reference) return;
      span = found;
      const moved = book !== found.book || chapter !== found.startChapter;
      book = found.book;
      chapter = found.startChapter;
      if (moved) anchorVerse = found.startVerse;
      ctx.changed();
      requestAnimationFrame(() => bookItems[found.book]?.scrollIntoView({ block: "nearest" }));
    })
    .catch(() => {
      // A reference the search can't read already shows its own message.
    });
}

/** Whether a verse of the shown chapter is in the selected passage. Nothing is
 * marked when the passage is the whole chapter. */
function marked(c: number, v: number, lastVerse: number): boolean {
  if (!span || span.book !== book) return false;
  const after = (ac: number, av: number, bc: number, bv: number) => ac > bc || (ac === bc && av >= bv);
  const wholeChapter = after(c, 1, span.startChapter, span.startVerse) && after(span.endChapter, span.endVerse, c, lastVerse);
  if (wholeChapter) return false;
  return after(c, v, span.startChapter, span.startVerse) && after(span.endChapter, span.endVerse, c, v);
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

// The books list is made once, when the outline arrives, so its scroll
// position stays put; only the highlight changes.
const books = h("ul", { class: "list bible-books" });
let bookItems: HTMLElement[] = [];
const chapters = h("div", { class: "number-grid" });
const verses = h("div", { class: "number-grid" });
const chapterCaption = h("p", { class: "grid-caption" });
const verseCaption = h("p", { class: "grid-caption" });
const body = h("div", { class: "detail-host" });
const browser = h(
  "div",
  { class: "bible-browser" },
  books,
  h("div", { class: "bible-pick" }, chapterCaption, chapters, verseCaption, verses, body),
);
const view = h(
  "div",
  { class: "column fill" },
  h("div", { class: "row" }, input, h("button", { class: "btn", onclick: () => void lookUp() }, "Look up")),
  browser,
);

let outlineAsked = false;

function loadOutline() {
  if (outlineAsked) return;
  outlineAsked = true;
  api
    .bibleOutline()
    .then((found) => {
      outline = found;
      const testament = (label: string) => h("li", { class: "testament" }, label);
      bookItems = found.map((b, i) => h("li", { onclick: () => openBook(i) }, b.name));
      books.replaceChildren(
        testament("Old Testament"),
        ...bookItems.slice(0, OLD_TESTAMENT_BOOKS),
        testament("New Testament"),
        ...bookItems.slice(OLD_TESTAMENT_BOOKS),
      );
      ctx.changed();
    })
    .catch((e) => {
      outlineAsked = false;
      ctx.fail(e);
    });
}

/** A chapter or verse button that adds `reference()` when dragged into the
 * order of service. */
function numberButton(n: number, classes: string, onclick: (e: MouseEvent) => void, reference: () => string): HTMLElement {
  const button = h("button", { class: classes, onclick, title: "Click to see it, drag into the order of service to add it" }, String(n));
  return draggable(button, () => {
    const r = reference();
    return { kind: "item", item: { kind: "passage", reference: r }, label: r };
  });
}

/** The Go live button that shows right after the verse clicked last, so the
 * marked verses can be checked and sent in one spot. */
function verseGoLive(): HTMLElement {
  return h(
    "button",
    {
      class: "btn primary verse-go-live",
      title: "Send the marked verses to the sanctuary screen (Enter)",
      onclick: () => void ctx.goLiveWithSelection(),
    },
    "Go live",
  );
}

/** The passage a dragged verse adds: the marked passage when the verse is
 * in it, or else the verse alone. */
function verseReference(name: string, c: number, v: number, lastVerse: number): string {
  const s = ctx.selection;
  if (s?.item.kind === "passage" && marked(c, v, lastVerse)) return s.item.reference;
  return `${name} ${c}:${v}`;
}

export function bibleTab(): HTMLElement {
  loadOutline();
  followSelection();
  bookItems.forEach((li, i) => li.classList.toggle("selected", i === book));

  const info = (book !== null && outline?.[book]) || null;
  const showChapters = info !== null && info.verses.length > 1;
  chapterCaption.hidden = !showChapters;
  chapters.hidden = !showChapters;
  if (info && showChapters) {
    chapterCaption.textContent = `${info.name}: chapters`;
    chapters.replaceChildren(
      ...info.verses.map((_, i) =>
        numberButton(
          i + 1,
          i + 1 === chapter ? "selected" : "",
          () => openChapter(i + 1),
          () => chapterReference(info, i + 1),
        ),
      ),
    );
  }

  // Rebuilding a grid empties it for a moment, which scrolls it back to the
  // top; keep where it was unless another book or chapter is showing.
  const place = `${book}:${chapter}`;
  const keep = drawnFor === place ? { chapters: chapters.scrollTop, verses: verses.scrollTop } : null;
  const keepChapters = drawnFor !== null && drawnFor.split(":")[0] === String(book) ? chapters.scrollTop : 0;
  drawnFor = place;

  const verseCount = info && chapter !== null ? (info.verses[chapter - 1] ?? 0) : 0;
  verseCaption.hidden = verseCount === 0;
  verses.hidden = verseCount === 0;
  if (info && chapter !== null && verseCount > 0) {
    const c = chapter;
    verseCaption.textContent = showChapters ? `${info.name} ${c}: verses (Shift-click for several)` : `${info.name}: verses (Shift-click for several)`;
    const picked = ctx.selection?.item.kind === "passage" ? ctx.selection.item.reference : null;
    const goLiveAfter =
      clickedVerse && clickedVerse.book === book && clickedVerse.chapter === c && clickedVerse.reference === picked
        ? clickedVerse.verse
        : null;
    verses.replaceChildren(
      ...Array.from({ length: verseCount }, (_, i) => {
        const button = numberButton(
          i + 1,
          marked(c, i + 1, verseCount) ? "marked" : "",
          (e) => pickVerse(i + 1, e.shiftKey),
          () => verseReference(info.name, c, i + 1, verseCount),
        );
        return i + 1 === goLiveAfter ? [button, verseGoLive()] : [button];
      }).flat(),
    );
  }
  chapters.scrollTop = keep?.chapters ?? keepChapters;
  verses.scrollTop = keep?.verses ?? 0;
  // A newly opened chapter shows its marked verses (from a typed reference
  // or a part of the schedule) if they are further down.
  if (!keep) {
    const first = verses.querySelector<HTMLElement>("button.marked");
    if (first) {
      requestAnimationFrame(() => {
        const top = first.getBoundingClientRect().top - verses.getBoundingClientRect().top + verses.scrollTop;
        verses.scrollTop = Math.max(0, top - 4);
      });
    }
  }

  body.replaceChildren(
    ctx.selection?.item.kind === "passage"
      ? slideList("")
      : emptyState(
          "bible",
          "The King James Version is built in. Pick a book and a chapter, or type a reference above and press Enter. Long passages are split between verses onto several slides.",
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
