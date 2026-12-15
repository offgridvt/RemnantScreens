// Settings, Auto-compile: turns on the Auto fill button on each week's
// schedule, and keeps the bulletin sheet's link and what each of its rows
// fills. All of it is kept in the library (settings/auto-fill.json), so
// every computer sharing the library uses the same. The link is the
// church's own: it is never logged.

import { api, type AutoFillSettings, type FillKind, type RowMapping } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";

const FILLS: [FillKind, string][] = [
  ["nothing", "Not used"],
  ["announcement", "An announcement"],
  ["hymn", "A hymn number"],
  ["passage", "A Bible reading"],
  ["sermonTitle", "The sermon title"],
  ["sermonSpeaker", "The sermon speaker"],
];

/** The starter template's parts, offered when typing a part's name. */
const USUAL_PARTS = ["Opening hymn", "Scripture reading", "Sermon", "Hymn", "Closing hymn"];

let settings: AutoFillSettings = { on: false, sheet: "", tab: "", mappings: [] };
/** Whether Auto fill shows on schedules; kept for the schedule's head. */
let on = false;
let reading = false;
let loaded = false;
const section = h("section", {});

/** Whether Auto-compile is on in the open library (for the schedule head). */
export function autoFillOn(): boolean {
  return on;
}

/** Reads Auto-compile from the library; called when the studio starts and
 * when the library changes. */
export async function loadAutoFill() {
  try {
    settings = await api.getAutoFill();
    settings.tab ??= "";
    on = settings.on;
    loaded = true;
  } catch {
    on = false;
  }
}

async function saveSettings(message?: string) {
  try {
    await api.saveAutoFill(settings);
    on = settings.on;
    if (message) ctx.say(message, "ok");
    ctx.changed();
  } catch (e) {
    ctx.fail(e);
    await loadAutoFill();
  }
  draw();
}

async function readSheet() {
  if (reading) return;
  reading = true;
  draw();
  try {
    const found = await api.readAutoFillSheet(settings);
    // Rows no longer in the sheet are kept below the sheet's own if they
    // fill something; the rest are dropped.
    const gone = settings.mappings.filter(
      (m) => m.fill !== "nothing" && !found.rows.some((r) => r.row.trim().toLowerCase() === m.row.trim().toLowerCase()),
    );
    settings.mappings = [...found.rows, ...gone];
    await api.saveAutoFill(settings);
    const weeks = found.dates.length;
    ctx.say(
      `Read the sheet: ${found.rows.length} rows and ${weeks} ${weeks === 1 ? "week" : "weeks"}. Check what each row fills below.`,
      "ok",
    );
  } catch (e) {
    ctx.fail(e);
  } finally {
    reading = false;
  }
  draw();
}

function partInput(m: RowMapping): HTMLElement {
  const input = h("input", {
    value: m.part ?? "",
    list: "auto-fill-parts",
    placeholder: "Part's name",
    "aria-label": `The schedule part "${m.row}" fills`,
    onchange: () => {
      m.part = input.value.trim();
      void saveSettings();
    },
  });
  return input;
}

function mappingRow(m: RowMapping): HTMLElement {
  const fill = h(
    "select",
    {
      "aria-label": `What "${m.row}" fills`,
      onchange: () => {
        m.fill = fill.value as FillKind;
        if (m.fill === "hymn" && !m.part) m.part = /clos/i.test(m.row) ? "Closing hymn" : "Opening hymn";
        if (m.fill === "passage" && !m.part) m.part = "Scripture reading";
        if ((m.fill === "sermonTitle" || m.fill === "sermonSpeaker") && !m.part) m.part = "Sermon";
        if (m.fill === "nothing" || m.fill === "announcement") m.part = "";
        void saveSettings();
      },
    },
    ...FILLS.map(([value, label]) => h("option", { value, selected: value === m.fill }, label)),
  );
  const needsPart = m.fill !== "nothing" && m.fill !== "announcement";
  return h(
    "tr",
    { class: m.fill === "nothing" ? "unused" : "" },
    h("td", {}, m.row),
    h("td", {}, fill),
    h("td", {}, needsPart ? partInput(m) : h("span", { class: "hint" }, m.fill === "announcement" ? "Announcements" : "")),
  );
}

function draw() {
  const sheet = h("input", {
    type: "url",
    value: settings.sheet,
    placeholder: "https://docs.google.com/spreadsheets/d/…",
    class: "wide",
  });
  const tab = h("input", { value: settings.tab ?? "", placeholder: "The first tab" });
  const openParts = ctx.schedule?.schedule.entries.map((e) => e.label) ?? [];
  const parts = [...new Set([...USUAL_PARTS, ...openParts])];
  section.replaceChildren(
    h("h3", {}, "Auto fill from the bulletin sheet"),
    h(
      "p",
      { class: "hint" },
      "Fills a week's schedule from the church's bulletin sheet: the announcements, the hymns, the Bible reading and the sermon title and speaker. The sheet has one row for each item, named in its first column, and one column for each week, with the week's date at the top. Saved in the library, so every computer that shares it uses the same.",
    ),
    h(
      "div",
      { class: "row wrap" },
      h(
        "button",
        {
          class: "btn",
          title: "Downloads the blank bulletin sheet (an Excel file) to open in Google Sheets",
          onclick: async () => {
            try {
              await api.openBulletinTemplate();
            } catch (e) {
              ctx.fail(e);
            }
          },
        },
        "Get the bulletin template",
      ),
      h("span", { class: "hint" }, "A blank sheet laid out the way Auto fill reads it. Step 13 of the install and setup guide (Help and updates → User guides) shows how to set it up."),
    ),
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "checkbox",
        checked: settings.on,
        onchange: (e: Event) => {
          settings.on = (e.target as HTMLInputElement).checked;
          void saveSettings(settings.on ? "Auto fill is on. It shows at the top of each week's schedule." : "Auto fill is off.");
        },
      }),
      " Show Auto fill on each week's schedule",
    ),
    h("label", {}, "Sheet's link", sheet),
    h("label", {}, "Tab", tab),
    h(
      "p",
      { class: "hint" },
      "In Google Sheets, click Share, set General access to \"Anyone with the link\" as Viewer, then Copy link and paste it here. Leave Tab empty to read the first tab. For another tab, open it and copy the address from the browser's address bar instead, or type the tab's name.",
    ),
    h(
      "div",
      { class: "row wrap" },
      h(
        "button",
        {
          class: "btn",
          onclick: () => {
            settings.sheet = sheet.value.trim();
            settings.tab = tab.value.trim();
            void saveSettings("Saved the sheet's link.");
          },
        },
        "Save",
      ),
      h(
        "button",
        {
          class: "btn primary",
          disabled: reading,
          onclick: () => {
            settings.sheet = sheet.value.trim();
            settings.tab = tab.value.trim();
            void readSheet();
          },
        },
        reading ? "Reading…" : "Read the sheet's rows",
      ),
    ),
    h("h3", {}, "What each row fills"),
    settings.mappings.length === 0
      ? h("p", { class: "hint" }, "Click Read the sheet's rows to list them here, each with what it fills.")
      : h(
          "div",
          {},
          h(
            "p",
            { class: "hint" },
            "Each row can fill one part of the schedule, found by its name. A hymn number fills the part with that hymn from the hymnal; a Bible reading such as Matt. 6:25-33 fills it with the passage; the sermon title and speaker fill a Sermon part. Every announcement row adds one announcement, its name before the colon in bold. Rows marked Not used are left out.",
          ),
          h(
            "table",
            { class: "auto-fill-map" },
            h("thead", {}, h("tr", {}, h("th", {}, "Row in the sheet"), h("th", {}, "Fills"), h("th", {}, "Schedule part"))),
            h("tbody", {}, ...settings.mappings.map(mappingRow)),
          ),
        ),
    h("datalist", { id: "auto-fill-parts" }, ...parts.map((p) => h("option", { value: p }))),
  );
}

/** The Auto-compile settings; reads them from the library each time
 * Settings opens. */
export function autoFillSection(): HTMLElement {
  void loadAutoFill().then(draw);
  if (!loaded) section.replaceChildren(h("p", { class: "hint" }, "Loading…"));
  else draw();
  return section;
}
