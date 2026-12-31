// Editing the church's hymnal in Settings → Library → Hymnal (not in the
// Hymns tab, the maintainer's choice): find a hymn by number or title,
// change its title or words (its number stays), add a hymn under a number
// not in use, or delete one. Only the library's copy changes; importing
// the hymnal folder again puts the folder's versions back.
//
// Settings is drawn again only when the overview changes (so typing in its
// boxes is never lost), so ctx.changed() doesn't reach this part: like
// the service log's part, it keeps its own element and redraws it itself.

import { ask } from "@tauri-apps/plugin-dialog";
import { api, type HymnSummary } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { searchHymns } from "./hymns";

const NEW_HYMN = `Title of the hymn
Author:
Music:
Copyright:

Verse 1
First line of the verse
Second line of the verse

Refrain
First line of the refrain
`;

/** How many matches the search shows. */
const SHOWN = 8;

let query = "";
let searches = 0;
let found: HymnSummary[] = [];
/** The hymn being edited (its number) or added (`isNew`); null when not editing. */
let editing: { number: number | null; isNew: boolean } | null = null;

async function find(q: string) {
  query = q;
  const asked = ++searches;
  if (!q.trim()) {
    found = [];
    draw();
    return;
  }
  try {
    const hits = await api.searchHymns(q);
    if (asked !== searches) return;
    found = hits.slice(0, SHOWN);
  } catch (e) {
    if (asked !== searches) return;
    ctx.fail(e);
  }
  draw();
}

// Made once and kept, so redraws never lose what is being typed.
const search = h("input", {
  class: "search",
  type: "search",
  placeholder: "Hymn number or title",
  oninput: (e: Event) => void find((e.target as HTMLInputElement).value),
});
const results = h("ul", { class: "list" });
const numberBox = h("input", { type: "number", min: "1", step: "1", class: "hymn-number", placeholder: "Number" });
const text = h("textarea", { class: "song-text", rows: 18, spellcheck: true });
const editorTitle = h("h4", {});
const editor = h(
  "div",
  { class: "hymn-editor" },
  h(
    "div",
    { class: "card-head" },
    editorTitle,
    h(
      "div",
      { class: "row" },
      h("button", { class: "btn", onclick: () => ((editing = null), draw()) }, "Cancel"),
      h("button", { class: "btn primary", onclick: () => void save() }, "Save"),
    ),
  ),
  h("label", {}, "Hymn number", numberBox),
  h(
    "p",
    { class: "hint" },
    "The title on the first line, then any of the Author:, Music:, Copyright: and CCLI: lines (empty ones are fine), then a heading such as Verse 1, Chorus or Refrain before each part. Each part becomes a slide.",
  ),
  text,
);

async function startEditing(number: number | null) {
  try {
    text.value = number === null ? NEW_HYMN : await api.getHymnText(number);
  } catch (e) {
    ctx.fail(e);
    return;
  }
  editing = { number, isNew: number === null };
  numberBox.value = number === null ? "" : String(number);
  numberBox.disabled = number !== null;
  editorTitle.textContent = number === null ? "Add a hymn" : `Edit hymn ${number}`;
  draw();
  (number === null ? numberBox : text).focus();
}

async function save() {
  if (!editing) return;
  const number = editing.isNew ? Number(numberBox.value) : editing.number;
  if (number === null || !Number.isInteger(number) || number < 1) {
    ctx.say("Type the hymn's number, 1 or more.", "error");
    numberBox.focus();
    return;
  }
  try {
    const file = await api.saveHymn(number, text.value, editing.isNew);
    const added = editing.isNew;
    editing = null;
    ctx.say(`${added ? "Added" : "Saved"} hymn ${number} in the library's hymnal as ${file}.`);
    await afterChange(number);
  } catch (e) {
    ctx.fail(e);
  }
}

async function remove(hymn: HymnSummary) {
  let uses: string[] = [];
  try {
    uses = await api.itemUses({ kind: "hymn", number: hymn.number });
  } catch (e) {
    ctx.fail(e);
    return;
  }
  const where = uses.map((u) => `"${u}"`).join(", ");
  const inUse =
    uses.length > 0
      ? `\n\nIt is in ${where}. The part stays there and says the hymn isn't in the hymnal, until a hymn ${hymn.number} is added or the hymnal folder is imported again.`
      : "";
  const sure = await ask(
    `Delete hymn ${hymn.number}, "${hymn.title}", from the library's hymnal? Importing the hymnal folder again brings it back if the folder has it.${inUse}`,
    {
      title: uses.length > 0 ? "This hymn is in use" : "Delete a hymn",
      kind: "warning",
      okLabel: "Delete",
      cancelLabel: "Keep it",
    },
  );
  if (!sure) return;
  try {
    await api.deleteHymn(hymn.number);
    if (editing?.number === hymn.number) editing = null;
    const sel = ctx.selection?.item;
    if (sel?.kind === "hymn" && sel.number === hymn.number) ctx.selection = null;
    ctx.say(`Deleted hymn ${hymn.number}, ${hymn.title}.`);
    await afterChange(null);
  } catch (e) {
    ctx.fail(e);
  }
}

/** Shows a change everywhere: this search, the Hymns tab, the hymn count,
 * the order of service and, if it is picked, the hymn's slides. */
async function afterChange(number: number | null) {
  await find(query);
  await searchHymns();
  const sel = ctx.selection?.item;
  if (number !== null && sel?.kind === "hymn" && sel.number === number) await ctx.select(sel);
  await ctx.reloadSchedule();
  await ctx.refresh();
}

/** The Edit hymns part: kept, and drawn again by `draw` after each change. */
const part = h("div", { class: "hymn-edit" });
const addButton = h("button", { class: "btn", onclick: () => void startEditing(null) }, "Add a hymn");
const intro = [
  h("h4", {}, "Edit hymns"),
  h(
    "p",
    { class: "hint" },
    "Find a hymn by number or title to change its title or words; its number stays the same. Changes are saved in the library only, never in your hymnal folder. Importing the hymnal folder again puts the folder's versions back.",
  ),
];

function draw() {
  if (editing) {
    if (part.firstChild !== editor) part.replaceChildren(editor);
    return;
  }
  results.replaceChildren(
    ...found.map((hm) =>
      h(
        "li",
        { class: "row" },
        h("span", { class: "num" }, String(hm.number)),
        h("span", { class: "grow" }, hm.title),
        h("button", { class: "btn small", onclick: () => void startEditing(hm.number) }, "Edit"),
        h("button", { class: "btn small", onclick: () => void remove(hm) }, "Delete"),
      ),
    ),
  );
  if (query.trim() && found.length === 0) results.append(h("li", { class: "muted" }, "No hymns match."));
  // Keep the search box in place while typing, so it keeps the focus.
  if (part.firstChild !== intro[0]) part.replaceChildren(...intro, search, results, addButton);
}

/** The Edit hymns part of the Hymnal section. */
export function hymnEditPart(): HTMLElement {
  draw();
  return part;
}
