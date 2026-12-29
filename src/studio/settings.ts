// The Settings tab, in ten pages with a menu down the left:
//   Library: the library folder, church name and CCLI number, the hymnal
//     (import, and editing hymns in hymn-editor.ts)
//   Sanctuary screen: which display, the screen's shape, and the test picture
//   Slide template formats: the default slide, a group per slide style (its
//     background, text formatting, credits, transition), the announcement
//     and sermon templates, and fonts (look.ts)
//   Bible: the church's API.Bible key and default version (bible-settings.ts)
//   During the service: the Readings look-up page, the CCLI usage report,
//     and the Sabbath morning check, rehearsal mode and words on phones
//     switches (service-tools.ts)
//   Service log: its switch, and each day's log to read or save
//   Auto-compile: Auto fill from the church's bulletin sheet (auto-fill-settings.ts)
//   Remote control: the phone remote, its address, QR code and PIN
//   Speaker view: a third display, a tablet, or both (speaker-settings.ts)
//   Help and updates: the user guides, updates, crash reports and reporting a problem

import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { api, type AutoBackups, type DisplayView, type ImportReport, type ScreenShape } from "../shared/api";
import { ctx } from "./context";
import { h, isoDate } from "./dom";
import { searchHymns } from "./hymns";
import { hymnEditPart } from "./hymn-editor";
import { ccliSection } from "./ccli";
import { forgetLookUndo, lookSection } from "./look";
import { remoteSection } from "./remote-settings";
import { autoFillSection } from "./auto-fill-settings";
import { bibleSection } from "./bible-settings";
import { serviceLogSection, serviceSwitches } from "./service-tools";
import { speakerSection } from "./speaker-settings";
import { checkForUpdates } from "./updates";
import { noteProblem, problemText } from "./problems";

let lastImport: ImportReport | null = null;

/** The automatic backups made before an update, read once per visit. */
let autoBackups: AutoBackups | null = null;
const autoBackupsArea = h("div", { class: "auto-backups" });

async function loadAutoBackups() {
  try {
    autoBackups = await api.getAutoBackups();
  } catch {
    autoBackups = null;
  }
  drawAutoBackups();
}

function drawAutoBackups() {
  const newest = autoBackups?.backups[0];
  autoBackupsArea.replaceChildren(
    h("h4", {}, "Before an update"),
    h(
      "p",
      { class: "hint" },
      "When a new version of RemnantScreens first opens the library on this computer, it saves a backup first, without pictures, videos and fonts (an update never changes those). The last three are kept on this computer. To bring one back, unzip it, copy back the files you need, or choose the folder inside as the library.",
    ),
    newest ? h("p", { class: "hint" }, `Newest: ${newest}`) : h("p", { class: "hint" }, "None yet."),
    h(
      "button",
      {
        class: "btn",
        onclick: async () => {
          try {
            await api.showAutoBackups();
          } catch (e) {
            ctx.fail(e);
          }
        },
      },
      "Show backups folder",
    ),
  );
}

function autoBackupsPart(): HTMLElement {
  void loadAutoBackups();
  return autoBackupsArea;
}

/** The pages of Settings, in the order of the menu on the left. */
type SettingsPage = "library" | "screen" | "look" | "bible" | "service" | "log" | "autofill" | "remote" | "speaker" | "help";
const PAGES: [SettingsPage, string][] = [
  ["library", "Library"],
  ["screen", "Sanctuary screen"],
  ["look", "Slide template formats"],
  ["bible", "Bible"],
  ["service", "During the service"],
  ["log", "Service log"],
  ["autofill", "Auto-compile"],
  ["remote", "Remote control"],
  ["speaker", "Speaker view"],
  ["help", "Help and updates"],
];
/** The page that is open; kept while the app runs, so Settings reopens on it. */
let page: SettingsPage = "library";

/** Opens Settings on one of its pages next time it is drawn (for links
 * such as the freeform editor's "Change the default slide…"). */
export function showSettingsPage(which: string) {
  if (PAGES.some(([id]) => id === which)) page = which as SettingsPage;
}


/** Whether the next problem report gets today's service log (0.10.0). */
let reportWithLog = false;

async function saveProblemReport() {
  const path = await save({
    title: "Save a problem report",
    defaultPath: "RemnantScreens problem report.txt",
    filters: [{ name: "Text", extensions: ["txt"] }],
  });
  if (!path) return;
  try {
    await api.saveProblemReport(path, reportWithLog);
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

let backingUp = false;

/** Saves the whole library as one dated .zip file where the operator chooses. */
async function backupLibrary(button: HTMLButtonElement) {
  if (backingUp) return;
  const path = await save({
    title: "Back up the library",
    defaultPath: `RemnantScreens library backup ${isoDate(new Date())}.zip`,
    filters: [{ name: "Zip file", extensions: ["zip"] }],
  });
  if (!path) return;
  backingUp = true;
  button.disabled = true;
  button.textContent = "Backing up…";
  ctx.say("Backing up the library. A library with videos can take a few minutes.");
  try {
    const r = await api.backupLibrary(path);
    const size = r.bytes >= 1_000_000_000 ? `${(r.bytes / 1_000_000_000).toFixed(1)} GB` : `${Math.max(1, Math.round(r.bytes / 1_000_000))} MB`;
    if (r.skipped.length > 0) {
      ctx.say(`Backed up ${r.files} files (${size}), but ${r.skipped.length} could not be read and were left out: ${r.skipped.slice(0, 5).join(", ")}${r.skipped.length > 5 ? "…" : ""}. If they are still in the cloud, download them and back up again.`, "error");
    } else {
      ctx.say(`Backed up the library: ${r.files} files (${size}) in one zip file.`, "ok");
    }
  } catch (e) {
    ctx.fail(e);
  } finally {
    backingUp = false;
    button.disabled = false;
    button.textContent = "Back up library…";
  }
  // Settings may have been drawn again meanwhile, with its button still busy.
  await ctx.refresh();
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
  // Importing again is how a hymnal changed in the app is set back, so say
  // what it replaces first.
  if ((ctx.overview?.library?.hymnCount ?? 0) > 0) {
    const sure = await ask(
      "Importing the hymnal folder replaces any hymn edited here with the folder's version, and brings back hymns deleted here if the folder has them. Hymns added here that aren't in the folder stay. Your edits can't be brought back.",
      { title: "Import the hymnal folder?", kind: "warning", okLabel: "Choose folder…", cancelLabel: "Cancel" },
    );
    if (!sure) return;
  }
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

  const needLibrary = h("p", { class: "hint" }, "Choose a library folder on the Library page first.");
  const pages: Record<SettingsPage, () => (HTMLElement | false | null | undefined)[]> = {
    library: () => [
      h(
        "section",
        {},
        h("h3", {}, "Library folder"),
        h(
          "p",
          { class: "hint" },
          "Everything your church adds (hymnal, songs, schedules, settings) lives in this folder. It can be a local folder or a cloud folder. In a cloud folder, the home and church computers can share it.",
        ),
        h(
          "p",
          { class: "hint warn-note" },
          "In a cloud folder, set the library folder to keep all of its files on this computer: in Google Drive, right-click it and choose Available offline; in other cloud services, choose to download all files or keep them on this device. Otherwise a song, picture or video may not be there during the service. After copying a library into a cloud folder, check that every folder inside it came across.",
        ),
        h("p", {}, lib ? h("code", {}, lib.path) : "No library folder chosen yet."),
        h("button", { class: "btn primary", onclick: () => void chooseLibrary() }, lib ? "Choose a different folder…" : "Choose library folder…"),
      ),
      lib &&
        h(
          "section",
          {},
          h("h3", {}, "Back up"),
          h(
            "p",
            { class: "hint" },
            "Save the whole library (hymnal, songs, schedules, pictures, videos and settings) as one zip file, named with today's date. Keep it somewhere other than the library folder, such as a USB drive. To bring a backup back, unzip it and choose the folder inside as the library.",
          ),
          h(
            "button",
            {
              class: "btn",
              disabled: backingUp,
              onclick: (e: Event) => void backupLibrary(e.currentTarget as HTMLButtonElement),
            },
            backingUp ? "Backing up…" : "Back up library…",
          ),
          autoBackupsPart(),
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
          hymnEditPart(),
          problems.length > 0 &&
            h(
              "div",
              { class: "problems" },
              h("h4", {}, "Files to check"),
              h("ul", {}, ...problems.map((p) => h("li", {}, h("code", {}, p.file), ": ", p.problem))),
            ),
        ),
    ],
    screen: () => [
      h(
        "section",
        {},
        h("h3", {}, "Sanctuary display"),
        h("p", { class: "hint" }, "Pick the display that goes to the sanctuary. This is remembered on this computer only."),
        h("ul", { class: "list" }, ...(ctx.overview?.displays ?? []).map(displayRow)),
        h(
          "p",
          { class: "hint" },
          "The test picture shows color bars, a circle and the screen's edges, to check that the display shows the whole slide in the right shape. Press D or Default slide to take it off.",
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
      lib && screenShapeSection(),
    ],
    look: () => (lib ? [lookSection()] : [needLibrary]),
    bible: () => (lib ? [bibleSection()] : [needLibrary]),
    log: () => (lib ? [serviceLogSection()] : [needLibrary]),
    speaker: () => [speakerSection()],
    service: () => [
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
      lib && ccliSection(),
      ...(lib ? serviceSwitches() : []),
    ],
    autofill: () => (lib ? [autoFillSection()] : [needLibrary]),
    remote: () => [remoteSection()],
    help: () => [
      h(
        "section",
        {},
        h("h3", {}, "User guides"),
        h(
          "p",
          { class: "hint" },
          "The install and setup guide, the volunteer guide with step-by-step procedures, and the keyboard shortcuts, on the RemnantScreens wiki. They open in your web browser.",
        ),
        h(
          "button",
          {
            class: "btn",
            onclick: async () => {
              try {
                await api.openGuidesPage();
              } catch (e) {
                ctx.fail(e);
              }
            },
          },
          "User guides",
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
      licensesSection(),
      h(
        "section",
        {},
        h("h3", {}, "Report a problem"),
        h(
          "p",
          { class: "hint" },
          "Save a problem report, then describe what happened on the RemnantScreens page on GitHub and attach the report. The report holds the app's version, your computer's system and the app's own messages. It holds no songs, schedules or names, and nothing is sent until you attach it yourself.",
        ),
        ctx.overview?.features.serviceLog
          ? h(
              "label",
              { class: "check" },
              h("input", {
                type: "checkbox",
                checked: reportWithLog,
                onchange: (e: Event) => (reportWithLog = (e.target as HTMLInputElement).checked),
              }),
              " Add today's service log to the report",
            )
          : null,
        ctx.overview?.features.serviceLog
          ? h("p", { class: "hint" }, "Ticked, the report also lists what went live today, with the times and notes, but not the church's name. GitHub issues are public, so read the file before you attach it.")
          : null,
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
    ],
  };
  const content = h("div", { class: "setup settings-page" });
  const menu = h("nav", { class: "settings-menu" });
  const show = (which: SettingsPage) => {
    // Leaving Slide template formats closes it: Undo starts afresh there.
    if (which !== "look") forgetLookUndo();
    page = which;
    menu.replaceChildren(
      ...PAGES.map(([id, label]) =>
        h("button", { class: id === page ? "settings-link selected" : "settings-link", onclick: () => show(id) }, label),
      ),
      h("p", { class: "hint version" }, `RemnantScreens ${ctx.overview?.appVersion ?? ""}`),
    );
    const title = PAGES.find(([id]) => id === page)?.[1] ?? "";
    // A page that can't be drawn says so, and the rest of Settings still
    // opens; the problem goes in the log for problem reports.
    let parts: HTMLElement[];
    try {
      parts = pages[page]().filter((x): x is HTMLElement => !!x);
    } catch (e) {
      noteProblem(`Settings, ${title}`, e);
      parts = [
        h(
          "p",
          { class: "hint warn-note" },
          `This page couldn't be shown (${problemText(e)}). The other pages still work. Save a problem report from Help and updates and attach it on the report page.`,
        ),
      ];
    }
    content.replaceChildren(h("h2", { class: "settings-title" }, title), ...parts);
    content.scrollTop = 0;
  };
  show(page);
  return h("div", { class: "settings" }, menu, content);
}

const SHAPES: [ScreenShape, string][] = [
  ["16:9", "16:9, widescreen (most TVs and projectors)"],
  ["16:10", "16:10 (many projectors)"],
  ["4:3", "4:3 (older projectors and TVs)"],
];

/** The shape of the church's screens (0.10.0), kept with the look in the
 * library so both computers lay slides out the same. */
function screenShapeSection(): HTMLElement {
  const box = h(
    "select",
    {
      onchange: async (e: Event) => {
        const shape = (e.target as HTMLSelectElement).value as ScreenShape;
        try {
          const look = await api.getLook();
          look.screenShape = shape;
          await api.saveLook(look);
          ctx.say(`The screen shape is ${shape} now. Slides are laid out for it.`, "ok");
        } catch (err) {
          ctx.fail(err);
        }
        await ctx.refresh();
      },
    },
    ...SHAPES.map(([value, label]) => h("option", { value, selected: (ctx.live?.shape ?? "16:9") === value }, label)),
  );
  return h(
    "section",
    {},
    h("h3", {}, "Screen shape"),
    h("label", {}, "The sanctuary screen is", box),
    h(
      "p",
      { class: "hint" },
      "Most screens are 16:9. On a 16:10 or 4:3 screen, slides fill the screen with no black bars: words are fitted to the narrower screen, and freeform pages, templates and the default slide's own layout are moved in proportion. They are still laid out on a 16:9 page in the editors, so check them in the Next preview. Show the test picture to see the screen's shape. Saved in the library.",
    ),
  );
}

/**
 * Licenses and credits: RemnantScreens' own license (GPL v3) and the
 * notices of the outside software it is built from. Both files are bundled
 * into the app, and each is loaded only when its part is opened.
 */
function licensesSection(): HTMLElement {
  const part = (title: string, load: () => Promise<{ default: string }>) => {
    const body = h("pre", { class: "license-text" }, "Loading…");
    let loaded = false;
    return h(
      "details",
      {
        class: "license-part",
        ontoggle: async (e: Event) => {
          if (loaded || !(e.target as HTMLDetailsElement).open) return;
          loaded = true;
          try {
            body.textContent = (await load()).default;
          } catch {
            loaded = false;
            body.textContent = "This text couldn't be loaded. Close this part and open it again to retry.";
          }
        },
      },
      h("summary", {}, title),
      body,
    );
  };
  return h(
    "section",
    {},
    h("h3", {}, "Licenses and credits"),
    h(
      "p",
      { class: "hint" },
      "RemnantScreens is free software under the GNU General Public License, version 3. It is built with Tauri, pdf.js and other open-source libraries, and its Bible is the King James Version from the CrossWire Bible Society. Their licenses and notices are below.",
    ),
    part("RemnantScreens license (GNU GPL v3)", () => import("../../LICENSE?raw")),
    part("Third-party notices", () => import("../../THIRD-PARTY-NOTICES.txt?raw")),
  );
}
