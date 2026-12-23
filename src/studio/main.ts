// The studio (operator) window. A normal, resizable window: it is never made
// full screen, and the operator can keep working here (or in other apps)
// while something is on the sanctuary screen. Nothing on the sanctuary
// screen changes until the operator sends something (Go live, Next,
// Previous, a shortcut).
//
// Layout (plan, "Studio window layout"):
//
//   toolbar: Rehearsal (when on in Settings) | display status | output on/off | Default slide | Background only | Clear text
//   +------------------+---------------------------+-----------------+
//   | Order of service | Library (tabs, search,    | Live            |
//   |                  |  slides of the selection) +-----------------+
//   |                  |                           | Next            |
//   +------------------+---------------------------+-----------------+
//   message bar

import { listen } from "@tauri-apps/api/event";
import { api, type LiveView, type OutputContent } from "../shared/api";
import { plainText, Stage } from "../shared/render";
import { announcementsTab, leaveAnnouncementsTab, reloadAnnouncements } from "./announcements";
import { bibleTab, focusBibleSearch, showReference } from "./bible";
import { ctx } from "./context";
import { h } from "./dom";
import { focusHymnSearch, hymnsTab, searchHymns } from "./hymns";
import { settingsTab, showSettingsPage } from "./settings";
import { initSchedulePanel, loadSchedules, render as renderSchedule } from "./schedule";
import { searchSongs, songsTab } from "./songs";
import { installShortcuts } from "./shortcuts";
import { freeformTab, leaveSermonTemplate, reloadFreeform } from "./freeform";
import { mediaTab, reloadMedia } from "./media";
import { videoControls } from "./video-controls";
import { reloadWritings, writingsTab } from "./writings";
import { checkSoon, updateAsk } from "./updates";
import { remoteBadge, startRemoteBadge } from "./remote-settings";
import { loadAutoFill } from "./auto-fill-settings";
import { drawNote, drawRehearsal, noteArea, openNote, rehearsalBanner, rehearsalButton } from "./service-tools";
import { drawBar, loadSpeaker, speakerBar } from "./speaker-settings";
import { forgetLookUndo } from "./look";
import { icon, type IconName } from "./icons";
import "./studio.css";

type Tab = "hymns" | "songs" | "bible" | "writings" | "announcements" | "media" | "freeform" | "settings";
let tab: Tab = "hymns";

// ---------- layout ----------

const app = document.getElementById("app")!;
const statusDot = h("span", { class: "dot" });
const statusText = h("span", { class: "status-text" });
const outputButton = h("button", { class: "btn", onclick: () => void toggleOutput() });
// Background only: the default slide's background with no words or logo (B).
// There is no black screen button.
const backgroundButton = h(
  "button",
  {
    class: "btn",
    title: "Show the default slide's background with no words or logo (B)",
    onclick: () => void ctx.control({ kind: "defaultBackground" }),
  },
  "Background only",
);
const clearButton = h(
  "button",
  {
    class: "btn toggle",
    title: "Take the words off the screen but keep the background (C)",
    onclick: () => void ctx.control({ kind: "clear", on: !ctx.live?.clear }),
  },
  "Clear text",
);
const defaultButton = h(
  "button",
  { class: "btn", title: "Send the default slide (Esc or D)", onclick: () => void ctx.goDefaultSlide() },
  "Default slide",
);
const tabBar = h("nav", { class: "tabs" });
const tabBody = h("div", { class: "tab-body" });
const schedulePanel = h(
  "section",
  { class: "panel schedule" },
  h("h2", {}, "Order of service"),
  initSchedulePanel((item) => {
    if (item.kind === "hymn") setTab("hymns");
    else if (item.kind === "song") setTab("songs");
    else if (item.kind === "announcements") setTab("announcements");
    else if (item.kind === "media" || item.kind === "deck") setTab("media");
    else if (item.kind === "freeform") setTab("freeform");
    else if (item.kind === "writing") setTab("writings");
    else if (item.kind === "passage") {
      showReference(item.reference);
      setTab("bible");
    }
  }),
);
const livePreviewHost = h("div", { class: "preview live-preview" });
const liveCaption = h("p", { class: "caption" });
const nextPreviewHost = h("div", { class: "preview next-preview" });
const nextCaption = h("p", { class: "caption" });
const prevButton = h("button", { class: "btn", title: "Previous slide (Left arrow)", onclick: () => void ctx.step(false) }, "◀ Previous");
const nextButton = h("button", { class: "btn primary", title: "Next slide (Right arrow or Space)", onclick: () => void ctx.step(true) }, "Next ▶");
const message = h("div", { class: "message" });
const crashAsk = h("div", { class: "crash-ask", hidden: true });
// The Live preview plays a live video (muted) so the operator can see it;
// the Next preview only shows its first picture.
const livePreview = new Stage(livePreviewHost, true, true);
const nextPreview = new Stage(nextPreviewHost, true);
const videoBar = videoControls(livePreview);
ctx.setMessageElement(message);

app.append(
  rehearsalBanner,
  h(
    "header",
    { class: "toolbar" },
    // At the far left, well away from Default slide (0.10.0).
    rehearsalButton,
    h("div", { class: "status" }, statusDot, statusText),
    outputButton,
    h("span", { class: "spacer" }),
    defaultButton,
    backgroundButton,
    clearButton,
  ),
  h(
    "main",
    { class: "grid" },
    schedulePanel,
    h("section", { class: "panel library" }, tabBar, tabBody),
    h(
      "aside",
      { class: "panel live-column" },
      h("h2", {}, "Live"),
      livePreviewHost,
      liveCaption,
      videoBar.element,
      h("div", { class: "row nav" }, prevButton, nextButton),
      h("h2", {}, "Next"),
      nextPreviewHost,
      nextCaption,
      // Kept at the bottom, out of the way of Next and Previous (0.10.0).
      h("div", { class: "live-extras" }, speakerBar, noteArea),
    ),
  ),
  h("footer", { class: "status-bar" }, message, remoteBadge),
  h("div", { class: "asks" }, crashAsk, updateAsk),
);

// ---------- first start: crash reports ----------

/** Asks once per computer whether to send crash reports (plan: opt-in). */
function renderCrashAsk() {
  const c = ctx.overview?.crashReports;
  const ask = !!c && c.available && c.enabled === null;
  crashAsk.hidden = !ask;
  if (!ask || crashAsk.childElementCount > 0) return;
  const answer = async (enabled: boolean) => {
    try {
      await api.setCrashReports(enabled);
      ctx.say(enabled ? "Crash reports are on. You can turn them off in Settings." : "Crash reports are off. You can turn them on in Settings.");
    } catch (e) {
      ctx.fail(e);
    }
    await ctx.refresh();
  };
  crashAsk.append(
    h("strong", {}, "Send crash reports?"),
    h(
      "p",
      {},
      "If RemnantScreens crashes, it can send a report to its developers through Sentry: the app's version, your computer's system and where in the app it happened. No songs, schedules, announcements or names are sent.",
    ),
    h(
      "div",
      { class: "row" },
      h("button", { class: "btn primary", onclick: () => void answer(true) }, "Send crash reports"),
      h("button", { class: "btn", onclick: () => void answer(false) }, "Don't send"),
    ),
  );
}


// ---------- toolbar ----------

function renderStatus() {
  const s = ctx.overview?.sanctuary;
  let text = "Sanctuary display: not chosen yet (see Settings)";
  let state = "off";
  if (s?.chosen && !s.connected) {
    text = "Sanctuary display not connected";
    state = s.wanted ? "warn" : "off";
  } else if (s?.chosen && s.connected) {
    text = `Sanctuary: ${s.label ?? "connected"}${s.showing ? "" : " (output off)"}`;
    state = s.showing ? "on" : "off";
  }
  if (s?.wanted && !s.showing && s.chosen) {
    text = s.connected
      ? "Sanctuary output is waiting (is the studio window on the sanctuary display?)"
      : "Sanctuary display disconnected. Output will come back when it is plugged in.";
    state = "warn";
  }
  statusText.textContent = text;
  statusDot.className = `dot ${state}`;
  outputButton.textContent = s?.wanted ? "Turn output off" : "Turn output on";
  outputButton.disabled = !s?.chosen;
}

async function toggleOutput() {
  try {
    if (ctx.overview?.sanctuary.wanted) {
      await api.closeOutput();
      ctx.say("Sanctuary output turned off.");
    } else {
      await api.openOutput();
      ctx.say("Sanctuary output is on.");
    }
  } catch (e) {
    ctx.fail(e);
  }
  await ctx.refresh();
}

// ---------- Live and Next ----------

function describe(content: OutputContent): string {
  switch (content.kind) {
    case "black":
      return "Black screen";
    case "testPattern":
      return "Test picture";
    case "defaultSlide":
      return content.heading || (content.logo ? "Default slide" : "Default slide's background only");
    case "text":
      return content.lines.length === 0 ? "Words cleared" : plainText(content.lines[0]?.text ?? "");
    case "media":
      return content.video ? "Video" : "Picture";
    case "freeform":
      return "Freeform slide";
  }
}

/** The live view the two previews show now, so they are drawn again only
 * when it changes (not on every letter typed in a search box). */
let drawnLive: LiveView | null | undefined;

function renderLive(view: LiveView | null) {
  if (drawnLive !== undefined && view === drawnLive) return;
  drawnLive = view;
  const content = view?.content ?? { kind: "black" };
  livePreview.setShape(view?.shape);
  nextPreview.setShape(view?.shape);
  livePreview.show(content);
  let caption: string;
  if (view?.black) caption = "Black screen";
  else if (view?.clear) caption = `Words cleared (press C to bring them back) · ${view.title ?? ""}`;
  else if (view?.title && view.slideCount === 1) caption = view.title;
  else if (view?.title && view.slideLabel)
    caption = `${view.title} · ${view.slideLabel} (${view.slide + 1} of ${view.slideCount})`;
  else caption = describe(content);
  liveCaption.textContent = caption;
  videoBar.update(view?.black ? null : view);
  clearButton.classList.toggle("on", !!view?.clear);

  const next = view?.next;
  nextPreview.show(next?.content ?? { kind: "black" });
  nextCaption.textContent = next ? next.label : "Nothing after this";
  nextButton.disabled = !next;
  prevButton.disabled = !view?.item;
}

// ---------- tabs ----------

// Each tab has an icon beside its name; Settings is a gear alone, at the end.
const tabs: [Tab, string, IconName][] = [
  ["hymns", "Hymns", "hymns"],
  ["songs", "Songs", "songs"],
  ["bible", "Bible", "bible"],
  ["writings", "Readings", "readings"],
  ["announcements", "Announcements", "announcements"],
  ["media", "Media", "media"],
  ["freeform", "Freeform", "freeform"],
  ["settings", "Settings", "settings"],
];

function setTab(id: Tab) {
  if (id === "announcements" && tab !== id) reloadAnnouncements();
  if (tab === "announcements" && id !== tab) leaveAnnouncementsTab();
  if (tab === "settings" && id !== tab) {
    void leaveSermonTemplate();
    forgetLookUndo();
  }
  if (id === "songs" && tab !== id) void searchSongs(undefined, true);
  if (id === "media" && tab !== id) void reloadMedia();
  if (id === "freeform" && tab !== id) void reloadFreeform();
  if (id === "writings" && tab !== id) void reloadWritings();
  tab = id;
  renderTabs();
  renderTab(true);
}

function renderTabs() {
  tabBar.replaceChildren(
    ...tabs.map(([id, label, name]) => {
      const gear = id === "settings";
      const button = h(
        "button",
        {
          class: `tab ${tab === id ? "active" : ""} ${gear ? "end icon-only" : ""}`,
          title: gear ? label : undefined,
          "aria-label": gear ? label : undefined,
          "aria-current": tab === id ? "page" : undefined,
          onclick: () => setTab(id),
        },
        gear ? null : h("span", {}, label),
      );
      button.prepend(icon(name, gear ? 18 : 15));
      return button;
    }),
  );
}

let settingsDrawnFor: unknown = null;

function renderTab(force = false) {
  let view: HTMLElement;
  if (tab === "settings") {
    // Settings has text boxes; only redraw it when its data changes, so
    // typing is never lost.
    if (!force && settingsDrawnFor === ctx.overview) return;
    settingsDrawnFor = ctx.overview;
    view = settingsTab();
  } else {
    view = { hymns: hymnsTab, songs: songsTab, bible: bibleTab, writings: writingsTab, announcements: announcementsTab, media: mediaTab, freeform: freeformTab }[tab]();
  }
  // Re-attaching the same view would drop keyboard focus, so only swap when it changes.
  if (tabBody.firstChild !== view || tabBody.childNodes.length !== 1) tabBody.replaceChildren(view);
}

// ---------- start ----------

let scheduleLibrary: unknown = undefined;

ctx.onChange(() => {
  // A different library has different schedules.
  const library = ctx.overview?.library?.path;
  if (ctx.overview && library !== scheduleLibrary) {
    scheduleLibrary = library;
    void loadSchedules();
  }
  renderSchedule();
  renderStatus();
  renderCrashAsk();
  renderLive(ctx.live);
  drawRehearsal();
  drawNote();
  drawBar();
  renderTab();
});

installShortcuts({
  findHymn: () => {
    setTab("hymns");
    focusHymnSearch();
  },
  findPassage: () => {
    setTab("bible");
    focusBibleSearch();
  },
  note: () => openNote(),
});

renderTabs();
renderTab(true);
void ctx.refresh().then(async () => {
  if (ctx.overview?.library) await searchHymns("");
  await pickUpAfterSurpriseClose();
});

/** After the app closed by surprise, the schedule is open again: pick
 * what was on the screen, for the operator to send again with Go live. */
async function pickUpAfterSurpriseClose() {
  try {
    const left = await api.takePickUp();
    if (!left) return;
    if (left.item) await ctx.select(left.item, left.slide, left.entry);
    ctx.say(left.message);
  } catch (e) {
    ctx.fail(e);
  }
}
checkSoon();
startRemoteBadge();
loadSpeaker();
// Auto-compile is kept in the library: read it again when another library opens.
let autoFillLibrary: string | null = null;
ctx.onChange(() => {
  const root = ctx.overview?.library?.path ?? null;
  if (root === autoFillLibrary) return;
  autoFillLibrary = root;
  if (root) void loadAutoFill().then(() => ctx.changed());
});
// The freeform editor's "Change the default slide…" opens Settings → Slide template formats.
window.addEventListener("remnant-open-settings", (e) => {
  showSettingsPage(String((e as CustomEvent).detail ?? "look"));
  setTab("settings");
});
void listen("displays-changed", () => void ctx.refresh());
void listen<LiveView>("live-changed", (e) => ctx.liveChanged(e.payload));
