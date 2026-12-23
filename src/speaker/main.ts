// The speaker view (0.10.0): what the person speaking sees. The slide on
// the sanctuary screen now, the next slide, a plain clock, and a message
// from the operator that only the speaker sees. No countdown.
//
// The same page runs in two places:
//   - in the app's speaker window on a third display, where what is live
//     arrives as events from the app;
//   - on a tablet on the church's Wi-Fi, served by the app's small web
//     server (see src-tauri/src/remote.rs), which it asks about once a
//     second, with the key from the address the QR code in Settings opens.

import type { LiveView, ScreenShape, SpeakerView } from "../shared/api";
import { plainText, Stage, useRemoteFiles } from "../shared/render";
import { h } from "../studio/dom";
import "./speaker.css";

const inApp = "__TAURI_INTERNALS__" in window;

const app = document.getElementById("app")!;
const clock = h("div", { class: "clock" });
const nowHost = h("div", { class: "stage-box now" });
const nowCaption = h("p", { class: "caption" });
const nextHost = h("div", { class: "stage-box next" });
const nextCaption = h("p", { class: "caption" });
const nextColumn = h("section", { class: "next-column" }, h("h2", {}, "Next"), nextHost, nextCaption);
const message = h("div", { class: "message", hidden: true });
const status = h("p", { class: "status", hidden: true });
app.append(
  h(
    "div",
    { class: "speaker-view" },
    h("header", { class: "top" }, h("h2", {}, "On the screen"), clock),
    h("main", { class: "slides" }, h("section", { class: "now-column" }, nowHost, nowCaption), nextColumn),
    message,
    status,
  ),
);

const nowStage = new Stage(nowHost, true, false);
const nextStage = new Stage(nextHost, true, false);
let clock24h = false;

// ---------- the clock ----------

function tick() {
  const d = new Date();
  const m = String(d.getMinutes()).padStart(2, "0");
  if (clock24h) clock.textContent = `${String(d.getHours()).padStart(2, "0")}:${m}`;
  else clock.textContent = `${d.getHours() % 12 === 0 ? 12 : d.getHours() % 12}:${m} ${d.getHours() < 12 ? "AM" : "PM"}`;
}
tick();
window.setInterval(tick, 1000);

// ---------- drawing ----------

function caption(live: LiveView): string {
  if (live.black) return "Black screen";
  if (live.clear) return `Words cleared · ${live.title ?? ""}`;
  if (live.title && live.slideCount > 1 && live.slideLabel) return `${live.title} · ${live.slideLabel} (${live.slide + 1} of ${live.slideCount})`;
  return live.title ?? "";
}

function drawLive(live: LiveView, shape: ScreenShape | undefined) {
  nowStage.setShape(shape ?? live.shape);
  nextStage.setShape(shape ?? live.shape);
  nowStage.show(live.content);
  nowCaption.textContent = caption(live);
  nextStage.show(live.next?.content ?? { kind: "black" });
  nextCaption.textContent = live.next ? plainText(live.next.label) : "Nothing after this";
}

function drawMessage(text: string) {
  message.hidden = !text;
  message.textContent = text;
}

function drawView(view: SpeakerView) {
  clock24h = view.clock24h;
  tick();
  nextColumn.hidden = !view.showNext;
  document.body.classList.toggle("no-next", !view.showNext);
  drawLive(view.live, view.shape);
  drawMessage(view.message);
}

// ---------- in the app's speaker window ----------

async function runInApp() {
  const { api } = await import("../shared/api");
  const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
  for (const type of ["contextmenu", "selectstart", "dragstart"]) window.addEventListener(type, (e) => e.preventDefault());
  document.body.classList.add("in-app");
  let shape: ScreenShape | undefined;
  try {
    const view = await api.getSpeakerView();
    shape = view.shape;
    drawView(view);
  } catch {
    // The next change from the app draws it.
  }
  const win = getCurrentWebviewWindow();
  void win.listen<LiveView>("live-changed", (e) => {
    drawLive(e.payload, e.payload.shape ?? shape);
    drawMessage(e.payload.speakerMessage);
  });
  void win.listen<string>("speaker-message", (e) => drawMessage(e.payload));
}

// ---------- on a tablet ----------

const KEY_STORE = "remnantscreens-speaker-key";

function tabletKey(): string {
  // The QR code opens the page with the key after a "#", which the browser
  // keeps to itself. It is kept on the tablet and taken out of the address.
  const fromLink = new URLSearchParams(location.hash.slice(1)).get("key");
  if (fromLink) {
    try {
      localStorage.setItem(KEY_STORE, fromLink);
    } catch {
      // Private browsing: the key lasts while the page is open.
    }
    history.replaceState(null, "", location.pathname + location.search);
    return fromLink;
  }
  try {
    return localStorage.getItem(KEY_STORE) ?? "";
  } catch {
    return "";
  }
}

function runOnTablet() {
  const key = tabletKey();
  useRemoteFiles((path) => `/file?p=${encodeURIComponent(path)}&k=${encodeURIComponent(key)}`);
  let version: number | null = null;
  let polls = 0;
  const showStatus = (text: string) => {
    status.hidden = !text;
    status.textContent = text;
  };
  if (!key) {
    showStatus("Scan the QR code in RemnantScreens, Settings → Speaker view, to open this page.");
    return;
  }
  const poll = async () => {
    polls += 1;
    const since = version !== null && polls % 10 !== 0 ? `&since=${version}` : "";
    try {
      const r = await fetch(`/api/speaker?k=${encodeURIComponent(key)}${since}`, { cache: "no-store" });
      if (r.status === 204) {
        showStatus("");
        return;
      }
      if (!r.ok) {
        const j = (await r.json().catch(() => ({}))) as { error?: string };
        showStatus(j.error ?? "The speaker view is off on the church computer.");
        return;
      }
      const view = (await r.json()) as SpeakerView & { version: number };
      version = view.version;
      showStatus("");
      drawView(view);
    } catch {
      showStatus("Can't reach the church computer. Trying again…");
    }
  };
  void poll();
  window.setInterval(() => void poll(), 1000);
  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible") {
      version = null;
      void poll();
    }
  });
}

if (inApp) void runInApp();
else runOnTablet();
