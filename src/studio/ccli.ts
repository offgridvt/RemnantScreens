// The CCLI usage report in Settings: the songs with a CCLI song number that
// were shown, and on how many days, over a range of dates. The church copies
// these into CCLI's own reporting site; the app sends nothing anywhere.

import { save } from "@tauri-apps/plugin-dialog";
import { api, type CcliReportRow } from "../shared/api";
import { ctx } from "./context";
import { h, showDate } from "./dom";

const host = h("section", {});
let rows: CcliReportRow[] | null = null;

/** A local date as YYYY-MM-DD. */
function isoDate(d: Date): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}

// CCLI reports usually cover the last six months.
const today = new Date();
let to = isoDate(today);
let from = isoDate(new Date(today.getFullYear(), today.getMonth() - 6, today.getDate()));

async function show() {
  try {
    rows = await api.ccliReport(from, to);
  } catch (e) {
    ctx.fail(e);
  }
  render();
}

async function saveCsv() {
  const path = await save({
    title: "Save the CCLI usage report",
    defaultPath: `ccli-usage-${from}-to-${to}.csv`,
    filters: [{ name: "CSV spreadsheet", extensions: ["csv"] }],
  });
  if (typeof path !== "string") return;
  const file = /\.csv$/i.test(path) ? path : `${path}.csv`;
  try {
    await api.saveCcliReport(from, to, file);
    ctx.say(`Saved the CCLI report to ${file}`);
  } catch (e) {
    ctx.fail(e);
  }
}

function table(list: CcliReportRow[]): HTMLElement {
  if (list.length === 0) {
    return h("p", { class: "hint" }, "No songs with a CCLI song number were shown in these dates.");
  }
  return h(
    "table",
    { class: "report" },
    h("tr", {}, h("th", {}, "Song"), h("th", {}, "CCLI song #"), h("th", {}, "Times used")),
    ...list.map((r) =>
      h(
        "tr",
        { title: r.dates.map(showDate).join(", ") },
        h("td", {}, r.hymnNumber ? `${r.hymnNumber} ${r.title}` : r.title),
        h("td", {}, r.ccliSongNumber),
        h("td", {}, String(r.timesUsed)),
      ),
    ),
  );
}

function render() {
  const date = (value: string, set: (v: string) => void) =>
    h("input", {
      type: "date",
      value,
      onchange: (e: Event) => {
        set((e.target as HTMLInputElement).value);
        void show();
      },
    });
  host.replaceChildren(
    h("h3", {}, "CCLI usage report"),
    h(
      "p",
      { class: "hint" },
      "Songs with a CCLI song number are noted when they go on the screen, once a day. Public-domain hymns are not counted. Copy these into CCLI's reporting site, or save them as a spreadsheet.",
    ),
    h(
      "div",
      { class: "row" },
      h("label", {}, "From", date(from, (v) => (from = v))),
      h("label", {}, "To", date(to, (v) => (to = v))),
    ),
    rows ? table(rows) : h("p", { class: "hint" }, "Loading…"),
    h("button", { class: "btn", onclick: () => void saveCsv() }, "Save as spreadsheet (CSV)…"),
  );
}

/** The report section, read again each time Settings is shown. */
export function ccliSection(): HTMLElement {
  void show();
  render();
  return host;
}
