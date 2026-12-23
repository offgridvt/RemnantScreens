// The remote control page, opened on a phone or tablet on the church's
// Wi-Fi. The app serves it (see src-tauri/src/remote.rs). It asks for the
// PIN shown in the app's Settings, then shows a large preview of the screen
// and of what comes next, Next and Previous, Background only, and the order
// of service to jump to any part. It asks the app what is live about once a
// second; nothing on this page can change the library.
//
// The order of service can be hidden (0.10.0), for the person speaking: the
// page then fits an iPad on its side. A clock (no countdown) and the
// operator's messages for the speaker show either way.

import type { LiveView, OutputContent } from "../shared/api";
import { plainText, Stage, useRemoteFiles } from "../shared/render";
import { h } from "../studio/dom";
import "./remote.css";

interface RemoteEntry {
  id: string;
  label: string;
  canShow: boolean;
}

interface RemoteState {
  version: number;
  live: LiveView;
  schedule: RemoteEntry[];
  scheduleTitle: string | null;
  /** Settings → Speaker view's choices, for the layout with the order of service hidden. */
  speaker?: { showNext: boolean; clock24h: boolean };
}

useRemoteFiles((path) => `/file?p=${encodeURIComponent(path)}`);

const app = document.getElementById("app")!;
let state: RemoteState | null = null;
let busy = false;

// ---------- talking to the app ----------

class SignedOut extends Error {}

async function call(path: string, body?: unknown): Promise<Response> {
  const r = await fetch(path, {
    method: body === undefined ? "GET" : "POST",
    headers: body === undefined ? {} : { "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    credentials: "same-origin",
    cache: "no-store",
  });
  if (r.status === 401 && path !== "/api/login") throw new SignedOut();
  return r;
}

async function problemOf(r: Response): Promise<string> {
  try {
    const j = (await r.json()) as { error?: string };
    return j.error ?? "Something went wrong.";
  } catch {
    return "Something went wrong.";
  }
}

// ---------- signing in ----------

const pinInput = h("input", {
  type: "password",
  inputmode: "numeric",
  autocomplete: "off",
  maxLength: 8,
  placeholder: "PIN",
  class: "pin",
});
const pinMessage = h("p", { class: "message" });
const signIn = h(
  "form",
  {
    class: "sign-in",
    onsubmit: (e: Event) => {
      e.preventDefault();
      void login();
    },
  },
  h("h1", {}, "RemnantScreens remote"),
  h("p", { class: "hint" }, "Enter the PIN shown at the bottom of the RemnantScreens window, or in Settings → Remote control."),
  pinInput,
  h("button", { class: "btn primary big", type: "submit" }, "Connect"),
  pinMessage,
);

async function login() {
  pinMessage.textContent = "";
  try {
    const r = await call("/api/login", { pin: pinInput.value });
    if (!r.ok) {
      pinMessage.textContent = await problemOf(r);
      pinInput.select();
      return;
    }
    pinInput.value = "";
    showRemote();
  } catch {
    pinMessage.textContent = "Can't reach the church computer. Is this phone on the same Wi-Fi?";
  }
}

function showSignIn() {
  stopPolling();
  state = null;
  document.body.classList.remove("speaker-layout");
  app.replaceChildren(signIn);
  pinInput.focus();
}

// ---------- the remote ----------

const statusLine = h("div", { class: "status" });
const livePreviewHost = h("div", { class: "preview live" });
const liveCaption = h("p", { class: "caption" });
const nextPreviewHost = h("div", { class: "preview next" });
const nextCaption = h("p", { class: "caption" });
const message = h("p", { class: "message" });
const prevButton = h("button", { class: "btn big", onclick: () => void act("/api/previous") }, "◀ Previous");
const nextButton = h("button", { class: "btn primary big", onclick: () => void act("/api/next") }, "Next ▶");
const backgroundButton = h(
  "button",
  { class: "btn", onclick: () => void act("/api/background") },
  "Background only",
);
const defaultButton = h("button", { class: "btn", onclick: () => void act("/api/default") }, "Default slide");
const scheduleTitle = h("h2", {}, "Order of service");

// ---------- hiding the order of service ----------

// "Hide order of service" gives the person speaking a page with just the
// slides, Previous and Next, a clock and the operator's messages, which
// fits an iPad on its side with no scrolling (0.10.0). The phone remembers
// the choice. The operator's message and the clock show either way.
const LAYOUT_STORE = "remnantscreens-remote-layout";
let sidebarHidden = false;
try {
  sidebarHidden = localStorage.getItem(LAYOUT_STORE) === "speaker";
} catch {
  // Private browsing: the order of service shows.
}
const clock = h("div", { class: "clock" });
const speakerMessage = h("div", { class: "speaker-message", hidden: true, role: "status" });
const sidebarButton = h("button", { class: "btn sidebar-toggle", onclick: () => setSidebarHidden(!sidebarHidden) });
const layoutBar = h("div", { class: "layout-bar" }, sidebarButton, clock);

function setSidebarHidden(hidden: boolean) {
  sidebarHidden = hidden;
  try {
    localStorage.setItem(LAYOUT_STORE, hidden ? "speaker" : "remote");
  } catch {
    // Kept while the page is open.
  }
  drawLayout();
  // The previews change size with the layout.
  window.dispatchEvent(new Event("resize"));
}

function drawLayout() {
  document.body.classList.toggle("speaker-layout", sidebarHidden);
  sidebarButton.textContent = sidebarHidden ? "Show order of service" : "Hide order of service";
  sidebarButton.setAttribute("aria-pressed", String(sidebarHidden));
  const message = state?.live.speakerMessage ?? "";
  speakerMessage.hidden = !message;
  document.body.classList.toggle("has-message", !!message);
  speakerMessage.textContent = message;
  const showNext = !sidebarHidden || (state?.speaker?.showNext ?? true);
  for (const el of [nextHeading, nextPreviewHost, nextCaption]) el.hidden = !showNext;
  tick();
}

function tick() {
  const d = new Date();
  const m = String(d.getMinutes()).padStart(2, "0");
  clock.textContent = state?.speaker?.clock24h
    ? `${String(d.getHours()).padStart(2, "0")}:${m}`
    : `${d.getHours() % 12 === 0 ? 12 : d.getHours() % 12}:${m} ${d.getHours() < 12 ? "AM" : "PM"}`;
}
window.setInterval(tick, 1000);
const nextHeading = h("h2", {}, "Next");
const scheduleList = h("ol", { class: "schedule" });
const liveStage = new Stage(livePreviewHost, true, false);
const nextStage = new Stage(nextPreviewHost, true, false);

const remoteView = h(
  "div",
  { class: "remote-view" },
  h(
    "section",
    { class: "main" },
    layoutBar,
    statusLine,
    speakerMessage,
    h(
      "div",
      { class: "now" },
      h("h2", {}, "On the screen"),
      livePreviewHost,
      liveCaption,
      h("div", { class: "row steps" }, prevButton, nextButton),
    ),
    h(
      "div",
      { class: "after" },
      h("div", { class: "row" }, backgroundButton, defaultButton),
      message,
      nextHeading,
      nextPreviewHost,
      nextCaption,
    ),
  ),
  h("section", { class: "side" }, scheduleTitle, scheduleList),
);

async function act(path: string, body: unknown = {}) {
  if (busy) return;
  busy = true;
  message.textContent = "";
  try {
    const r = await call(path, body);
    if (!r.ok) message.textContent = await problemOf(r);
    await poll(true);
  } catch (e) {
    if (e instanceof SignedOut) showSignIn();
    else message.textContent = "Can't reach the church computer.";
  } finally {
    busy = false;
  }
}

function caption(live: LiveView): string {
  if (live.black) return "Black screen";
  if (live.clear) return `Words cleared · ${live.title ?? ""}`;
  if (live.title && live.slideCount > 1 && live.slideLabel)
    return `${live.title} · ${live.slideLabel} (${live.slide + 1} of ${live.slideCount})`;
  if (live.title) return live.title;
  return describe(live.content);
}

function describe(content: OutputContent): string {
  switch (content.kind) {
    case "black":
      return "Black screen";
    case "testPattern":
      return "Test picture";
    case "defaultSlide":
      return content.heading ? "Default slide" : "Default slide's background only";
    case "text":
      return content.lines.length === 0 ? "Words cleared" : plainText(content.lines[0]?.text ?? "");
    case "media":
      return content.video ? "Video" : "Picture";
    case "freeform":
      return "Freeform slide";
  }
}

function draw(s: RemoteState) {
  const live = s.live;
  liveStage.setShape(live.shape);
  nextStage.setShape(live.shape);
  liveStage.show(live.content);
  liveCaption.textContent = caption(live);
  nextStage.show(live.next?.content ?? { kind: "black" });
  nextCaption.textContent = live.next ? plainText(live.next.label) : "Nothing after this";
  nextButton.disabled = !live.next;
  prevButton.disabled = !live.item;
  scheduleTitle.textContent = s.scheduleTitle ? `Order of service · ${s.scheduleTitle}` : "Order of service";
  if (s.schedule.length === 0) {
    scheduleList.replaceChildren(h("li", { class: "muted" }, "No schedule is open on the church computer."));
    return;
  }
  scheduleList.replaceChildren(
    ...s.schedule.map((e) =>
      h(
        "li",
        {},
        h(
          "button",
          {
            class: `entry ${live.scheduleEntry === e.id ? "live" : ""}`,
            disabled: !e.canShow,
            onclick: () => void act("/api/entry", { id: e.id }),
          },
          e.label || "Untitled part",
        ),
      ),
    ),
  );
}

// ---------- staying up to date ----------

let timer: number | undefined;
let polls = 0;

async function poll(full = false) {
  // Ask for everything now and then, in case a change was missed.
  polls += 1;
  const since = state && !full && polls % 10 !== 0 ? `?since=${state.version}` : "";
  try {
    const r = await call(`/api/state${since}`);
    statusLine.textContent = "";
    statusLine.className = "status";
    if (r.status === 204) return;
    if (!r.ok) throw new Error(await problemOf(r));
    const next = (await r.json()) as RemoteState;
    const changed = !state || JSON.stringify(next) !== JSON.stringify(state);
    state = next;
    if (changed) {
      draw(next);
      drawLayout();
    }
  } catch (e) {
    if (e instanceof SignedOut) {
      showSignIn();
      return;
    }
    statusLine.textContent = "Can't reach the church computer. Trying again…";
    statusLine.className = "status warn";
  }
}

function startPolling() {
  stopPolling();
  timer = window.setInterval(() => void poll(), 1000);
}

function stopPolling() {
  if (timer !== undefined) window.clearInterval(timer);
  timer = undefined;
}

function showRemote() {
  app.replaceChildren(remoteView);
  drawLayout();
  void poll(true);
  startPolling();
}

// A phone that wakes up again catches up at once.
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible" && timer !== undefined) void poll(true);
});

// A QR code from Settings opens this page with the PIN after a "#", which
// the browser keeps to itself. It is taken out of the address at once, so
// it isn't left in the phone's history or bookmarks.
const pinFromLink = new URLSearchParams(location.hash.slice(1)).get("pin");
if (pinFromLink !== null) history.replaceState(null, "", location.pathname + location.search);

/** The sign-in, filled in and sent at once when the QR code gave the PIN. */
function signInFromLink() {
  showSignIn();
  if (pinFromLink) {
    pinInput.value = pinFromLink;
    void login();
  }
}

// Start: already signed in if the cookie is still good, else sign in with
// the PIN from the QR code, else ask for it. A phone that isn't signed in
// gets "401", which call() turns into SignedOut, so the QR code's PIN is
// used on that path too.
call("/api/state")
  .then((r) => {
    if (r.ok) return showRemote();
    signInFromLink();
  })
  .catch(() => signInFromLink());
