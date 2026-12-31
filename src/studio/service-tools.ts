// The features of 0.10.0 that are off until turned on in Settings, except
// the Bible versions and the speaker view:
//   - Sabbath morning check: a button above the order of service that looks
//     the service over and lists what needs attention; each line opens it.
//   - Rehearsal mode: a toolbar button; while on, Go live, Next and Previous
//     show only in the studio window, never on the sanctuary screen.
//   - Service log: each Go live is noted with the time, and the Note button
//     at the bottom of the Live column (or N) adds a note to the live slide.
//     Kept in the library; read and saved in Settings → Service log.
//   - Words on phones: the live words on a page anyone on the church's
//     Wi-Fi can open, with no PIN (this computer only).

import { save } from "@tauri-apps/plugin-dialog";
import { api, type CheckReport, type DayLog, type Features, type WordsInfo } from "../shared/api";
import { fileUrl } from "../shared/render";
import { ctx } from "./context";
import { h, showDate } from "./dom";

// ---------- the switches ----------

function features(): Features {
  return ctx.overview?.features ?? { sabbathCheck: false, serviceLog: false, rehearsal: false };
}

async function saveFeature(change: (f: Features) => void) {
  const next = { ...features() };
  change(next);
  try {
    await api.saveFeatures(next);
  } catch (e) {
    ctx.fail(e);
  }
  await ctx.refresh();
}

function featureSwitch(label: string, on: boolean, change: (f: Features, on: boolean) => void): HTMLElement {
  return h(
    "label",
    { class: "check" },
    h("input", {
      type: "checkbox",
      checked: on,
      onchange: (e: Event) => void saveFeature((f) => change(f, (e.target as HTMLInputElement).checked)),
    }),
    ` ${label}`,
  );
}

// ---------- Sabbath morning check ----------

let checking = false;
let report: CheckReport | null = null;
let videoProblems: { entry: string; part: string; problem: string }[] = [];
const checkPanel = h("div", { class: "check-panel", hidden: true });

/** Tries to load a video's first picture, as the sanctuary screen would. */
function videoLoads(path: string): Promise<boolean> {
  return new Promise((resolve) => {
    const video = document.createElement("video");
    let done = false;
    const finish = (ok: boolean) => {
      if (done) return;
      done = true;
      video.removeAttribute("src");
      video.load();
      resolve(ok);
    };
    video.muted = true;
    video.preload = "metadata";
    video.addEventListener("loadedmetadata", () => finish(true));
    video.addEventListener("error", () => finish(false));
    window.setTimeout(() => finish(false), 8000);
    video.src = fileUrl(path);
  });
}

async function runCheck() {
  if (checking) return;
  checking = true;
  report = null;
  videoProblems = [];
  drawCheck();
  try {
    report = await api.sabbathCheck();
    for (const v of report.videos) {
      if (!(await videoLoads(v.path))) {
        videoProblems.push({ entry: v.entry, part: v.part, problem: "This video won't load on this computer. Its format may not play here; MP4 (H.264) plays on Mac and Windows." });
      }
    }
  } catch (e) {
    ctx.fail(e);
  }
  checking = false;
  drawCheck();
}

function openPart(entry: string | null) {
  if (!entry) return;
  window.dispatchEvent(new CustomEvent("remnant-open-entry", { detail: entry }));
}

function drawCheck() {
  checkPanel.hidden = !checking && !report;
  if (checking) {
    checkPanel.replaceChildren(h("p", { class: "hint" }, "Checking the service…"));
    return;
  }
  if (!report) {
    checkPanel.replaceChildren();
    return;
  }
  const all = [...report.findings, ...videoProblems];
  const close = h("button", { class: "btn tiny", title: "Close the check", onclick: () => ((report = null), drawCheck()) }, "Close");
  if (all.length === 0) {
    checkPanel.replaceChildren(h("div", { class: "row check-head" }, h("strong", {}, "Everything looks ready."), close));
    return;
  }
  checkPanel.replaceChildren(
    h("div", { class: "row check-head" }, h("strong", {}, `${all.length} thing${all.length === 1 ? "" : "s"} to look at`), close),
    h(
      "ul",
      { class: "check-list" },
      ...all.map((f) =>
        h(
          "li",
          {},
          h(
            "button",
            { class: "check-item", disabled: !f.entry, title: f.entry ? "Open this part" : undefined, onclick: () => openPart(f.entry) },
            h("strong", {}, f.part || "The service"),
            ": ",
            f.problem,
          ),
        ),
      ),
    ),
  );
}

/** The Sabbath morning check's button and results, above the order of
 * service; nothing while it is off in Settings. */
export function sabbathCheckArea(): HTMLElement | null {
  if (!features().sabbathCheck || !ctx.schedule) return null;
  return h(
    "div",
    { class: "sabbath-check" },
    h(
      "button",
      {
        class: "btn small",
        disabled: checking,
        title: "Look the service over: empty parts, missing pictures or videos, Bible text not saved, YouTube with no internet",
        onclick: () => void runCheck(),
      },
      checking ? "Checking…" : "Sabbath morning check",
    ),
    checkPanel,
  );
}

// ---------- rehearsal mode ----------

/** The toolbar's Rehearsal button: shown when the switch is on in Settings,
 * or while rehearsal mode is on. */
export const rehearsalButton = h(
  "button",
  {
    class: "btn toggle",
    title: "Practice the service: Go live, Next and Previous show only here, never on the sanctuary screen",
    onclick: () => void setRehearsal(!ctx.live?.rehearsal),
  },
  "Rehearsal",
);

/** A bar across the window while rehearsal mode is on. */
export const rehearsalBanner = h(
  "div",
  { class: "rehearsal-banner", hidden: true },
  h("strong", {}, "Rehearsal mode"),
  " Nothing goes to the sanctuary screen. ",
  h("button", { class: "btn small", onclick: () => void setRehearsal(false) }, "Stop rehearsal"),
);

async function setRehearsal(on: boolean) {
  try {
    const view = await api.setRehearsal(on);
    ctx.liveChanged(view);
    ctx.say(on ? "Rehearsal mode is on. The sanctuary screen keeps what it shows." : "Rehearsal mode is off. The default slide is on the sanctuary screen.");
  } catch (e) {
    ctx.fail(e);
  }
}

export function drawRehearsal() {
  const on = !!ctx.live?.rehearsal;
  rehearsalButton.hidden = !on && !features().rehearsal;
  rehearsalButton.classList.toggle("on", on);
  rehearsalBanner.hidden = !on;
  document.body.classList.toggle("rehearsing", on);
}

// ---------- the service log's Note button ----------

const noteInput = h("textarea", {
  class: "note-input",
  rows: 2,
  maxlength: 2000,
  placeholder: "What happened on this slide?",
  onkeydown: (e: KeyboardEvent) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      void saveNote();
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      closeNote();
    }
  },
}) as HTMLTextAreaElement;
const notePop = h(
  "div",
  { class: "note-pop", hidden: true, role: "dialog", "aria-label": "Note for the service log" },
  h("p", { class: "hint note-for" }),
  noteInput,
  h(
    "div",
    { class: "row" },
    h("button", { class: "btn small primary", onclick: () => void saveNote() }, "Save note"),
    h("button", { class: "btn small", onclick: () => closeNote() }, "Cancel"),
  ),
);

export function openNote() {
  if (!features().serviceLog) return;
  const what = ctx.live?.title ? `${ctx.live.title}${ctx.live.slideLabel ? ` · ${ctx.live.slideLabel}` : ""}` : "nothing live";
  notePop.querySelector(".note-for")!.textContent = `Note on ${what}`;
  notePop.hidden = false;
  noteInput.focus();
}

function closeNote() {
  notePop.hidden = true;
  noteInput.value = "";
}

async function saveNote() {
  const note = noteInput.value.trim();
  if (!note) {
    closeNote();
    return;
  }
  try {
    await api.addLogNote(note);
    ctx.say("Note saved in the service log.", "ok");
    closeNote();
  } catch (e) {
    ctx.fail(e);
  }
}

/** The Add service log note button (the full width of the Live column, the
 * maintainer's choice) and its little box, at the bottom of that column. */
export const noteArea = h(
  "div",
  { class: "note-area", hidden: true },
  notePop,
  h("button", { class: "btn note-button", title: "Add a note to the service log about the slide that is live (N)", onclick: () => (notePop.hidden ? openNote() : closeNote()) }, "Add service log note"),
);

export function drawNote() {
  noteArea.hidden = !features().serviceLog;
  if (noteArea.hidden) closeNote();
}

// ---------- Settings → During the service ----------

let words: WordsInfo | null = null;
let wordsQr: string | null = null;
const wordsSection = h("section", {});

async function loadWords() {
  try {
    words = await api.getWordsOnPhones();
  } catch (e) {
    ctx.fail(e);
  }
  drawWords();
}

function drawWords() {
  const w = words;
  wordsSection.replaceChildren(
    ...[
    h("h3", {}, "Words on phones"),
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "checkbox",
        checked: !!w?.on,
        onchange: async (e: Event) => {
          const on = (e.target as HTMLInputElement).checked;
          wordsQr = null;
          try {
            await api.setWordsOnPhones(on);
          } catch (err) {
            ctx.fail(err);
          }
          await loadWords();
        },
      }),
      " Show the words on the screen on phones on the church's Wi-Fi",
    ),
    h(
      "p",
      { class: "hint" },
      "Anyone on the church's Wi-Fi can open the page, with no PIN, and read the words of the slide on the sanctuary screen in large print. It shows only words, never the order of service, and can't change anything. It uses the remote control's port. Kept on this computer only.",
    ),
    w?.on && w.address
      ? h(
          "div",
          {},
          h("p", {}, h("code", {}, w.address)),
          h(
            "button",
            {
              class: "btn",
              onclick: async () => {
                try {
                  wordsQr = wordsQr ? null : await api.wordsQr();
                } catch (e) {
                  ctx.fail(e);
                }
                drawWords();
              },
            },
            wordsQr ? "Hide QR code" : "Show QR code",
          ),
          h(
            "button",
            {
              class: "btn",
              onclick: async () => {
                const path = await save({
                  title: "Save the QR code",
                  defaultPath: "RemnantScreens words QR code.png",
                  filters: [{ name: "PNG picture", extensions: ["png"] }],
                });
                if (!path) return;
                try {
                  await api.saveWordsQr(path);
                  ctx.say("QR code saved. It holds no PIN, so it can go on a slide, in the bulletin or on the pews.", "ok");
                } catch (e) {
                  ctx.fail(e);
                }
              },
            },
            "Save QR code picture…",
          ),
          h("p", { class: "hint" }, FIXED_ADDRESS_NOTE),
          wordsQr ? h("img", { class: "qr", src: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(wordsQr)}`, alt: "QR code for the words page" }) : null,
        )
      : w?.on
        ? h("p", { class: "hint warn-note" }, w.error ?? "The words page isn't running yet.")
        : null,
    ].filter((x): x is NonNullable<typeof x> => !!x),
  );
}

/** The switches on Settings → During the service. */
export function serviceSwitches(): HTMLElement[] {
  const f = features();
  if (!words) void loadWords();
  else drawWords();
  return [
    h(
      "section",
      {},
      h("h3", {}, "Sabbath morning check"),
      featureSwitch("Show the Sabbath morning check button above the order of service", f.sabbathCheck, (x, on) => (x.sabbathCheck = on)),
      h(
        "p",
        { class: "hint" },
        "The check looks the open schedule over before the service: parts with nothing in them, pictures and videos missing or still in the cloud, videos that won't play, Bible text not saved yet, and YouTube videos with no internet. Click a line to open that part. Saved in the library.",
      ),
    ),
    h(
      "section",
      {},
      h("h3", {}, "Rehearsal mode"),
      featureSwitch("Show the Rehearsal button in the toolbar", f.rehearsal, (x, on) => (x.rehearsal = on)),
      h(
        "p",
        { class: "hint" },
        "While rehearsal mode is on, Go live, Next and Previous show only in the studio window; the sanctuary screen keeps what it shows, and nothing goes in the service log. Stopping it puts the default slide on the sanctuary screen. The app always opens with it off. Saved in the library.",
      ),
    ),
    wordsSection,
  ];
}

/** Settings' note on keeping the computer's address the same (0.10.0). */
export const FIXED_ADDRESS_NOTE =
  "A printed QR code or saved bookmark keeps working only while this computer's address stays the same. Most routers hand out addresses that can change now and then without notice, so in the router's settings (often called DHCP reservation, or a fixed or static IP address) give this computer a fixed address on the church's Wi-Fi.";

// ---------- Settings → Service log ----------

let days: string[] | null = null;
let day: string | null = null;
let log: DayLog | null = null;
const logSection = h("section", {});

async function loadDays() {
  try {
    days = await api.serviceLogDays();
    if (!day || !days.includes(day)) day = days[0] ?? null;
    log = day ? await api.getServiceLog(day) : null;
  } catch (e) {
    ctx.fail(e);
  }
  drawLog();
}

function clock(time: string): string {
  const [hh, mm, ss] = time.split(":");
  const hour = Number(hh);
  if (!Number.isFinite(hour)) return time;
  const half = hour < 12 ? "AM" : "PM";
  const twelve = hour % 12 === 0 ? 12 : hour % 12;
  return `${twelve}:${mm}${ss ? `:${ss}` : ""} ${half}`;
}

function drawLog() {
  const on = features().serviceLog;
  const parts: (HTMLElement | null)[] = [
    featureSwitch("Keep a service log", on, (x, v) => (x.serviceLog = v)),
    h(
      "p",
      { class: "hint" },
      "Each time something goes live (except the default slide) the log notes the time and what it was. The Note button at the bottom of Live and Next (or the N key) adds a note to the slide that is live, such as \"Verse 3 words came up late\". The log is kept in the library, one day each, so it can be read on another computer later in the week.",
    ),
  ];
  if (days && days.length > 0) {
    const picker = h(
      "select",
      {
        onchange: async (e: Event) => {
          day = (e.target as HTMLSelectElement).value;
          try {
            log = await api.getServiceLog(day);
          } catch (err) {
            ctx.fail(err);
          }
          drawLog();
        },
      },
      ...days.map((d) => h("option", { value: d, selected: d === day }, showDate(d))),
    );
    parts.push(
      h(
        "div",
        { class: "row" },
        h("label", {}, "Day ", picker),
        h("button", { class: "btn", onclick: () => void loadDays() }, "Refresh"),
        h(
          "button",
          {
            class: "btn",
            disabled: !day,
            onclick: async () => {
              if (!day) return;
              const path = await save({
                title: "Save the service log",
                defaultPath: `Service log ${day}.txt`,
                filters: [{ name: "Text", extensions: ["txt"] }],
              });
              if (!path) return;
              try {
                await api.saveServiceLog(day, path);
                ctx.say("Service log saved.", "ok");
              } catch (e) {
                ctx.fail(e);
              }
            },
          },
          "Save as text…",
        ),
      ),
      log && log.entries.length > 0
        ? h(
            "table",
            { class: "service-log" },
            h("thead", {}, h("tr", {}, h("th", {}, "Time"), h("th", {}, "What"), h("th", {}, "Note"))),
            h(
              "tbody",
              {},
              ...log.entries.map((e) =>
                h(
                  "tr",
                  { class: e.kind === "note" ? "log-note" : "" },
                  h("td", {}, clock(e.time)),
                  h("td", {}, [e.part, e.what].filter((x, i, a) => x && a.indexOf(x) === i).join(" · ") + (e.slide ? ` (${e.slide})` : "")),
                  h("td", {}, e.note ?? ""),
                ),
              ),
            ),
          )
        : h("p", { class: "hint" }, "Nothing was noted this day."),
    );
  } else if (days) {
    parts.push(h("p", { class: "hint" }, "No days are in the log yet."));
  }
  logSection.replaceChildren(...parts.filter((x): x is HTMLElement => !!x));
}

/** Settings → Service log. */
export function serviceLogSection(): HTMLElement {
  void loadDays();
  drawLog();
  return logSection;
}
