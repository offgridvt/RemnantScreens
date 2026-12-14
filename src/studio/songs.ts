// The Songs tab: songs the church adds that are not in the hymnal, such as
// special music. They live in the library's songs/ folder in the same text
// format as hymn files, so they can be typed here or brought in as files.

import { open } from "@tauri-apps/plugin-dialog";
import { api, type SongSummary } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { emptyState } from "./icons";
import { draggable } from "./drag";
import { slideList } from "./slide-list";

const NEW_SONG = `Title of the song
Words:
Music:
Copyright:
CCLI:

Verse 1
First line of the verse
Second line of the verse

Chorus
First line of the chorus
`;

let query = "";
let searches = 0;
let results: SongSummary[] = [];
/** The song being edited: its file, or "" for a new song; null when not editing. */
let editing: string | null = null;

/** Searches the added songs. `reload` reads the songs folder again first,
 * for songs added on the other computer; typing searches what is loaded. */
export async function searchSongs(q = query, reload = false) {
  query = q;
  // A slower answer to an earlier search must not replace a newer one.
  const asked = ++searches;
  try {
    const found = await api.searchSongs(q, reload);
    if (asked !== searches) return;
    results = found;
  } catch (e) {
    if (asked !== searches) return;
    ctx.fail(e);
  }
  ctx.changed();
}

const search = h("input", {
  class: "search",
  type: "search",
  placeholder: "Song title or first line",
  oninput: (e: Event) => void searchSongs((e.target as HTMLInputElement).value),
  onkeydown: (e: KeyboardEvent) => {
    if (e.key === "Enter" && results[0]) {
      e.preventDefault();
      void ctx.select({ kind: "song", file: results[0].file });
    }
  },
});
const list = h("ul", { class: "list" });
const detail = h("div", { class: "detail-host" });
const buttons = h(
  "div",
  { class: "row" },
  h("button", { class: "btn small", onclick: () => void startEditing("") }, "New song"),
  h("button", { class: "btn small", onclick: () => void addFiles() }, "Add song files…"),
);
const view = h("div", { class: "split" }, h("div", { class: "pane" }, search, buttons, list), detail);

// The editor is made once and kept while editing, so redraws never lose
// what is being typed.
const editorText = h("textarea", { class: "song-text", rows: 18, spellcheck: true });
const editorTitle = h("h3", {});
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
      h("button", { class: "btn primary", onclick: () => void saveSong() }, "Save"),
    ),
  ),
  h(
    "p",
    { class: "hint" },
    "The title on the first line, then any of the Words:, Music:, Copyright: and CCLI: lines (empty ones are fine), then a heading such as Verse 1, Chorus, Refrain or Bridge before each part. Each part becomes a slide.",
  ),
  editorText,
);

async function startEditing(file: string) {
  try {
    editorText.value = file ? await api.getSongText(file) : NEW_SONG;
  } catch (e) {
    ctx.fail(e);
    return;
  }
  editing = file;
  editorTitle.textContent = file ? `Edit ${file.replace(/\.txt$/i, "")}` : "New song";
  ctx.changed();
  editorText.focus();
}

async function saveSong() {
  try {
    const file = await api.saveSong(editing || null, editorText.value);
    editing = null;
    ctx.say(`Saved the song in the library's songs folder as ${file}.`);
    await searchSongs();
    await ctx.select({ kind: "song", file });
    await ctx.reloadSchedule();
  } catch (e) {
    ctx.fail(e);
  }
}

async function addFiles() {
  const picked = await open({
    multiple: true,
    title: "Choose song files to add to the library",
    filters: [{ name: "Song text files", extensions: ["txt"] }],
  });
  const paths = Array.isArray(picked) ? picked : typeof picked === "string" ? [picked] : [];
  if (paths.length === 0) return;
  try {
    const r = await api.addSongFiles(paths);
    const failed = r.failed.map((f) => `${f.file} (${f.problem})`).join("; ");
    ctx.say(
      `Added ${r.added.length} song${r.added.length === 1 ? "" : "s"}.` + (failed ? ` Not added: ${failed}.` : ""),
      failed ? "error" : "ok",
    );
    await searchSongs();
  } catch (e) {
    ctx.fail(e);
  }
}

export function songsTab(): HTMLElement {
  const lib = ctx.overview?.library;
  if (!lib) return emptyState("songs", "Choose a library folder in Settings to begin.");
  const selected = ctx.selection?.item.kind === "song" ? ctx.selection.item.file : null;
  list.replaceChildren(
    ...results.map((s) =>
      draggable(
        h(
          "li",
          {
            class: selected === s.file ? "selected" : "",
            onclick: () => {
              editing = null;
              void ctx.select({ kind: "song", file: s.file });
            },
            ondblclick: () => void ctx.goLive({ kind: "song", file: s.file }, 0),
          },
          s.title,
        ),
        () => ({ kind: "item", item: { kind: "song", file: s.file }, label: s.title }),
      ),
    ),
  );
  if (results.length === 0) {
    list.append(
      h(
        "li",
        { class: "muted" },
        query ? "No songs match." : "No added songs yet. Press New song to type one, or add song files.",
      ),
    );
  }
  if (editing !== null) {
    if (detail.firstChild !== editor) detail.replaceChildren(editor);
  } else if (selected) {
    detail.replaceChildren(
      slideList("", h("button", { class: "btn", onclick: () => void startEditing(selected) }, "Edit")),
    );
  } else {
    detail.replaceChildren(emptyState("songs", "Pick a song to see its slides."));
  }
  return view;
}

export function focusSongSearch() {
  search.focus();
  search.select();
}
