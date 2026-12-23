// The Bible tab: look up a passage by reference, or browse to it: the books in Bible order, then a book's chapters, then a
// chapter's verses. The passage is split into slides between verses (never
// below 30 pt), and the reference is on every slide. A chapter or verse
// button can be dragged into the order of service: a chapter adds the whole
// chapter, a marked verse the marked passage, any other verse that verse.
//
// Versions (0.10.0): the KJV is built in. With the church's API.Bible key
// in Settings → Bible, the box to the right of the search picks another
// version for this session; the app starts on the default from Settings
// again each time it opens. A passage part of the order of service shows
// its own version there, and picking another fetches that part again in
// the new version.

import { api, type BibleSpan, type BookOutline, type ItemRef } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { draggable } from "./drag";
import { emptyState } from "./icons";
import { slideList } from "./slide-list";

/** Genesis to Malachi; the New Testament starts at Matthew. */
const OLD_TESTAMENT_BOOKS = 39;

let typed = "";
/** The version picked for this session: an API.Bible id, null for the
 * KJV, or undefined for the default from Settings. */
let sessionVersion: string | null | undefined = undefined;

/** The version new lookups use. */
function currentVersion(): string | null {
  const versions = ctx.overview?.bibleVersions ?? [];
  const picked = sessionVersion === undefined ? (ctx.overview?.defaultBible ?? null) : sessionVersion;
  // A version the key no longer allows falls back to the KJV.
  return picked && versions.some((v) => v.id === picked) ? picked : null;
}

/** A passage item in the version that is picked now. */
function passageItem(reference: string): ItemRef {
  const bible = currentVersion();
  return bible ? { kind: "passage", reference, bible } : { kind: "passage", reference };
}

/** The selected passage's part of the order of service, if it came from one. */
function selectedPart() {
  const s = ctx.selection;
  if (!s || s.item.kind !== "passage" || !s.scheduleEntry || !ctx.schedule) return null;
  return ctx.schedule.schedule.entries.find((e) => e.id === s.scheduleEntry) ?? null;
}
let outline: BookOutline[] | null = null;
// What the browser shows: a book (0 is Genesis) and one of its chapters.
let book: number | null = null;
let chapter: number | null = null;
// The verse clicked last, for Shift-click to pick a run of verses.
let anchorVerse: number | null = null;
// The passage picked by clicking verse numbers here, which are already in
// sight, so the verse grid doesn't scroll for it.
let clickedReference: string | null = null;
// The book the chapter numbers were drawn for, and the book and chapter the
// verse numbers were drawn for. The grids are drawn again only when those
// change; picking a verse or chapter only changes which buttons are marked,
// so nothing jumps.
let chaptersFor: number | null = null;
let versesFor: string | null = null;
let chapterButtons: HTMLElement[] = [];
let verseButtons: HTMLElement[] = [];
// The passage the verse marks were last set for.
let markedFor: string | null = null;
// Where the selected passage lies, found once per reference.
let locatedReference: string | null = null;
let span: BibleSpan | null = null;

async function lookUp() {
  const reference = typed.trim();
  if (!reference) return;
  await ctx.select(passageItem(reference));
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
  clickedReference = reference;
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
/** The version box to the right of the search (0.10.0). */
const versionBox = h("select", {
  class: "bible-version",
  title: "The Bible version to look up in. Settings → Bible chooses the one the app starts with.",
  "aria-label": "Bible version",
  onchange: (e: Event) => void pickVersion((e.target as HTMLSelectElement).value),
}) as HTMLSelectElement;

/** Fills the version box; it shows the selected part's version when a
 * passage part of the order of service is picked. */
function drawVersionBox() {
  const versions = ctx.overview?.bibleVersions ?? [];
  const part = selectedPart();
  const shown = part?.item?.kind === "passage" ? (part.item.bible ?? null) : currentVersion();
  const options: [string, string][] = [["", "KJV"], ...versions.map((v): [string, string] => [v.id, v.abbreviation])];
  if (shown && !versions.some((v) => v.id === shown)) options.push([shown, "Other version"]);
  const key = JSON.stringify(options);
  if (versionBox.dataset.options !== key) {
    versionBox.dataset.options = key;
    versionBox.replaceChildren(
      ...options.map(([id, label]) => {
        const name = versions.find((v) => v.id === id)?.name ?? (id ? label : "King James Version (built in)");
        return h("option", { value: id, title: name }, label);
      }),
    );
  }
  versionBox.value = shown ?? "";
  versionBox.hidden = versions.length === 0;
}

/** Another version: for a passage part of the order of service, the part
 * is changed to it and fetched again; otherwise it is used for lookups
 * until the app closes. */
async function pickVersion(id: string) {
  const bible = id || null;
  const part = selectedPart();
  const schedule = ctx.schedule?.schedule;
  if (part && part.item?.kind === "passage" && schedule) {
    const item: ItemRef = bible ? { kind: "passage", reference: part.item.reference, bible } : { kind: "passage", reference: part.item.reference };
    const entries = schedule.entries.map((e) => (e.id === part.id ? { ...e, item } : e));
    await ctx.saveSchedule({ ...schedule, entries });
    await ctx.select(item, 0, part.id);
    return;
  }
  sessionVersion = bible;
  if (typed.trim()) await lookUp();
  else ctx.changed();
}

const view = h(
  "div",
  { class: "column fill" },
  h("div", { class: "row bible-search" }, input, versionBox, h("button", { class: "btn", onclick: () => void lookUp() }, "Look up")),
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
    return { kind: "item", item: passageItem(r), label: r };
  });
}

/** Scrolls a number grid just enough to show `button`, if it is out of sight. */
function reveal(grid: HTMLElement, button: HTMLElement | undefined) {
  if (!button) return;
  requestAnimationFrame(() => {
    const box = grid.getBoundingClientRect();
    const at = button.getBoundingClientRect();
    if (at.top < box.top) grid.scrollTop += at.top - box.top - 4;
    else if (at.bottom > box.bottom) grid.scrollTop += at.bottom - box.bottom + 4;
  });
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
  drawVersionBox();
  bookItems.forEach((li, i) => li.classList.toggle("selected", i === book));

  const info = (book !== null && outline?.[book]) || null;
  const showChapters = info !== null && info.verses.length > 1;
  chapterCaption.hidden = !showChapters;
  chapters.hidden = !showChapters;
  if (info && showChapters) {
    chapterCaption.textContent = `${info.name}: chapters`;
    if (chaptersFor !== book) {
      chaptersFor = book;
      chapterButtons = info.verses.map((_, i) =>
        numberButton(
          i + 1,
          "",
          () => openChapter(i + 1),
          () => chapterReference(info, i + 1),
        ),
      );
      chapters.replaceChildren(...chapterButtons);
      chapters.scrollTop = 0;
    }
    // A chapter opened from elsewhere (a typed reference, the schedule) is
    // brought into sight; a chapter clicked here already is.
    const before = chapterButtons.findIndex((b) => b.classList.contains("selected")) + 1;
    chapterButtons.forEach((b, i) => b.classList.toggle("selected", i + 1 === chapter));
    if (chapter !== null && chapter !== before) reveal(chapters, chapterButtons[chapter - 1]);
  } else {
    chaptersFor = null;
  }

  const verseCount = info && chapter !== null ? (info.verses[chapter - 1] ?? 0) : 0;
  verseCaption.hidden = verseCount === 0;
  verses.hidden = verseCount === 0;
  if (info && chapter !== null && verseCount > 0) {
    const c = chapter;
    verseCaption.textContent = showChapters ? `${info.name} ${c}: verses (Shift-click for several)` : `${info.name}: verses (Shift-click for several)`;
    const place = `${book}:${c}`;
    const fresh = versesFor !== place;
    if (fresh) {
      versesFor = place;
      markedFor = null;
      verseButtons = Array.from({ length: verseCount }, (_, i) =>
        numberButton(
          i + 1,
          "",
          (e) => pickVerse(i + 1, e.shiftKey),
          () => verseReference(info.name, c, i + 1, verseCount),
        ),
      );
      verses.replaceChildren(...verseButtons);
      verses.scrollTop = 0;
    }
    verseButtons.forEach((b, i) => b.classList.toggle("marked", marked(c, i + 1, verseCount)));
    const picked = ctx.selection?.item.kind === "passage" ? ctx.selection.item.reference : null;
    // When the marks come from somewhere else (a typed reference or a part of
    // the schedule), show the first marked verse if it is out of sight. A
    // verse clicked here is already in sight, so the grid stays put.
    const marksFor = span ? `${picked}` : null;
    if (marksFor !== null && marksFor !== markedFor) {
      markedFor = marksFor;
      if (picked !== clickedReference) reveal(verses, verses.querySelector<HTMLElement>("button.marked") ?? undefined);
    }
  } else {
    versesFor = null;
  }

  body.replaceChildren(
    ctx.selection?.item.kind === "passage"
      ? slideList("")
      : emptyState(
          "bible",
          "The King James Version is built in; other versions can be added in Settings → Bible. Pick a book and a chapter, or type a reference above and press Enter. Long passages are split between verses onto several slides.",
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
