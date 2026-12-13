// The Settings tab: the library folder, church details, the sanctuary
// display and the hymnal import.

import { open, save } from "@tauri-apps/plugin-dialog";
import { api, type DisplayView, type ImportReport } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { searchHymns } from "./hymns";
import { ccliSection } from "./ccli";
import { lookSection } from "./look";
import { remoteSection } from "./remote-settings";
import { checkForUpdates } from "./updates";

let lastImport: ImportReport | null = null;


async function saveProblemReport() {
  const path = await save({
    title: "Save a problem report",
    defaultPath: "RemnantScreens problem report.txt",
    filters: [{ name: "Text", extensions: ["txt"] }],
  });
  if (!path) return;
  try {
    await api.saveProblemReport(path);
    ctx.say("Problem report saved. Attach it on the report page.");
  } catch (e) {
    ctx.fail(e);
  }
}

async function saveSampleHymn() {
  const path = await save({
    title: "Save a sample hymn file",
    defaultPath: "462 - Blessed Assurance.txt",
    filters: [{ name: "Text", extensions: ["txt"] }],
  });
  if (!path) return;
  try {
    await api.saveSampleHymn(path);
    ctx.say("Sample hymn file saved. Open it in a text editor to see the layout.", "ok");
  } catch (e) {
    ctx.fail(e);
  }
}

async function chooseLibrary() {
  const path = await open({ directory: true, title: "Choose or create the RemnantScreens library folder" });
  if (typeof path !== "string") return;
  try {
    const result = await api.chooseLibrary(path);
    const what = {
      opened: "Opened the library",
      createdHere: "Made a new library in",
      createdInside: "That folder has other files in it, so a new library folder was made inside it:",
    }[result.outcome];
    ctx.say(`${what} ${result.path}`);
    await searchHymns("");
  } catch (e) {
    ctx.fail(e);
  }
  await ctx.refresh();
}

async function importHymnal() {
  const path = await open({ directory: true, title: "Choose the folder of hymn text files" });
  if (typeof path !== "string") return;
  try {
    lastImport = await api.importHymnal(path);
    const r = lastImport;
    ctx.say(
      `Hymnal import: ${r.added} added, ${r.updated} updated, ${r.unchanged} unchanged` +
        (r.failed.length ? `, ${r.failed.length} could not be imported (see Settings).` : "."),
      r.failed.length ? "error" : "ok",
    );
    await searchHymns();
  } catch (e) {
    ctx.fail(e);
  }
  await ctx.refresh();
}

function displayRow(d: DisplayView): HTMLElement {
  return h(
    "li",
    { class: d.isSanctuary ? "selected" : "" },
    h("span", { class: "grow" }, d.label, d.isSuggested ? "  (suggested)" : ""),
    d.isSanctuary
      ? h("strong", {}, "Sanctuary")
      : h(
          "button",
          {
            class: "btn small",
            onclick: async () => {
              try {
                await api.setSanctuaryDisplay(d.display);
                ctx.say(`Sanctuary display set to ${d.label}.`);
              } catch (e) {
                ctx.fail(e);
              }
              await ctx.refresh();
            },
          },
          "Use for sanctuary",
        ),
  );
}

export function settingsTab(): HTMLElement {
  const lib = ctx.overview?.library;
  const churchName = h("input", { value: lib?.church.churchName ?? "", placeholder: "Church name" });
  const ccli = h("input", { value: lib?.church.ccliLicenseNumber ?? "", placeholder: "e.g. 1234567" });
  const lookup = h("input", { type: "url", value: lib?.church.readingsLookupUrl ?? "", placeholder: "https://" });
  const saveChurch = async (what = "Church settings") => {
    try {
      await api.saveChurchSettings({
        churchName: churchName.value.trim(),
        ccliLicenseNumber: ccli.value.trim(),
        readingsLookupUrl: lookup.value.trim(),
      });
      ctx.say(`${what} saved in the library.`);
    } catch (e) {
      ctx.fail(e);
    }
    await ctx.refresh();
  };
  const problems = [...(lastImport?.failed ?? []), ...(lastImport?.warnings ?? []), ...(lib?.hymnalProblems ?? [])];

  return h(
    "div",
    { class: "setup" },
    h(
      "section",
      {},
      h("h3", {}, "Library folder"),
      h(
        "p",
        { class: "hint" },
        "Everything your church adds (hymnal, songs, schedules, settings) lives in this folder. It can be in iCloud Drive or another cloud folder so the home and church computers share it.",
      ),
      h("p", {}, lib ? h("code", {}, lib.path) : "No library folder chosen yet."),
      h("button", { class: "btn primary", onclick: () => void chooseLibrary() }, lib ? "Choose a different folder…" : "Choose library folder…"),
    ),
    lib &&
      h(
        "section",
        {},
        h("h3", {}, "Church"),
        h("label", {}, "Church name", churchName),
        h("label", {}, "CCLI license number", ccli),
        h("p", { class: "hint" }, "Shown in song credit lines. Saved in the library, so both computers use it."),
        h("button", { class: "btn", onclick: () => void saveChurch() }, "Save"),
      ),
    lib &&
      h(
        "section",
        {},
        h("h3", {}, "Readings"),
        h("label", {}, "Look-up page", lookup),
        h(
          "p",
          { class: "hint" },
          "The Look up button in the Readings tab opens this web page in your browser, so you can find a passage there, copy it and paste it into the app. Type the address of the site you read the books on, starting with https://. Until one is set, the button says to set it here. Saved in the library, so both computers use it.",
        ),
        h("button", { class: "btn", onclick: () => void saveChurch("The look-up page") }, "Save"),
      ),
    lib && h("h2", { class: "settings-group" }, "Look of the slides"),
    lib && lookSection(),
    lib && ccliSection(),
    h(
      "section",
      {},
      h("h3", {}, "Sanctuary display"),
      h("p", { class: "hint" }, "Pick the display that goes to the sanctuary. This is remembered on this computer only."),
      h("ul", { class: "list" }, ...(ctx.overview?.displays ?? []).map(displayRow)),
      h(
        "p",
        { class: "hint" },
        "The test picture shows colour bars, a circle and the screen's edges, to check that the display shows the whole slide in the right shape. Press D or Default slide to take it off.",
      ),
      h(
        "button",
        {
          class: "btn",
          title: "Show a test picture on the sanctuary screen to check the display",
          onclick: () => void ctx.control({ kind: "testPattern" }),
        },
        "Show test picture",
      ),
    ),
    lib &&
      h(
        "section",
        {},
        h("h3", {}, "Hymnal"),
        h(
          "p",
          { class: "hint" },
          `${lib.hymnCount} hymns in the library. Import a folder of hymn files named like "024 - Title.txt". Importing the same folder again updates changed hymns.`,
        ),
        h(
          "p",
          { class: "hint" },
          "To see how a hymn file is laid out, save the sample: a public-domain hymn with its title, credit lines, then each verse and refrain under its own heading. Open it in a text editor and use it as a pattern for your own files.",
        ),
        h(
          "div",
          { class: "row" },
          h("button", { class: "btn primary", onclick: () => void importHymnal() }, "Import hymnal folder…"),
          h("button", { class: "btn", onclick: () => void saveSampleHymn() }, "Save sample hymn file…"),
        ),
        problems.length > 0 &&
          h(
            "div",
            { class: "problems" },
            h("h4", {}, "Files to check"),
            h("ul", {}, ...problems.map((p) => h("li", {}, h("code", {}, p.file), ": ", p.problem))),
          ),
      ),
    remoteSection(),
    ctx.overview?.crashReports.available &&
      h(
        "section",
        {},
        h("h3", {}, "Crash reports"),
        h(
          "label",
          { class: "check" },
          h("input", {
            type: "checkbox",
            checked: ctx.overview.crashReports.enabled === true,
            onchange: async (e: Event) => {
              const on = (e.target as HTMLInputElement).checked;
              try {
                await api.setCrashReports(on);
                ctx.say(on ? "Crash reports are on." : "Crash reports are off.");
              } catch (err) {
                ctx.fail(err);
              }
              await ctx.refresh();
            },
          }),
          " Send crash reports from this computer",
        ),
        h(
          "p",
          { class: "hint" },
          "When the app crashes, a report goes to the RemnantScreens developers through Sentry: the app's version, the system (such as macOS 27 on Apple silicon) and where in the app's code it happened. A crash message that names a file is left out, and no songs, schedules, announcements or names are sent.",
        ),
      ),
    h(
      "section",
      {},
      h("h3", {}, "Report a problem"),
      h(
        "p",
        { class: "hint" },
        "Save a problem report, then describe what happened on the RemnantScreens page on GitHub and attach the report. The report holds the app's version, your computer's system and the app's own messages. It holds no songs, schedules or names, and nothing is sent until you attach it yourself.",
      ),
      h(
        "div",
        { class: "row" },
        h("button", { class: "btn", onclick: () => void saveProblemReport() }, "Save problem report…"),
        h(
          "button",
          {
            class: "btn",
            onclick: async () => {
              try {
                await api.openProblemPage();
              } catch (e) {
                ctx.fail(e);
              }
            },
          },
          "Open the report page",
        ),
      ),
    ),
    h(
      "section",
      {},
      h("h3", {}, "Updates"),
      h(
        "p",
        { class: "hint" },
        "A little after the app opens, it asks GitHub whether a newer version is out, and if so offers it with Update now and Later. It never updates by itself.",
      ),
      h("button", { class: "btn", onclick: () => void checkForUpdates(true) }, "Check for updates"),
    ),
    h("p", { class: "hint version" }, `RemnantScreens ${ctx.overview?.appVersion ?? ""}`),
  );
}

