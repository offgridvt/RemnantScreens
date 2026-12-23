// Settings → Speaker view (0.10.0): what the person speaking sees, on the
// remote control's speaker layout (a phone or tablet), on a third display,
// or both. It belongs to this computer. While either can show it, the Live
// column has a message bar whose words only the speaker sees (speakerBar).

import { api, type SpeakerInfo, type SpeakerSettings } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { remoteIsOn } from "./remote-settings";

let info: SpeakerInfo | null = null;
const section = h("section", {});

/** True while the speaker can see a message: the third display is on, or
 * the remote control is (its speaker layout shows messages). */
export function speakerOn(): boolean {
  return (!!info && info.settings.screenOn) || remoteIsOn();
}

async function load() {
  try {
    info = await api.getSpeaker();
  } catch (e) {
    ctx.fail(e);
  }
  draw();
  drawBar();
}

/** Reads the speaker settings when the studio starts. */
export function loadSpeaker() {
  void load();
}

async function save(change: (s: SpeakerSettings) => void) {
  if (!info) return;
  const next = { ...info.settings };
  change(next);
  try {
    info = await api.setSpeaker(next);
  } catch (e) {
    ctx.fail(e);
  }
  draw();
  drawBar();
  await ctx.refresh();
}

function check(label: string, on: boolean, change: (s: SpeakerSettings, on: boolean) => void, hint?: string) {
  return h(
    "div",
    {},
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "checkbox",
        checked: on,
        onchange: (e: Event) => void save((s) => change(s, (e.target as HTMLInputElement).checked)),
      }),
      ` ${label}`,
    ),
    hint ? h("p", { class: "hint" }, hint) : null,
  );
}

function draw() {
  const s = info?.settings;
  if (!s) {
    section.replaceChildren(h("p", { class: "hint" }, "Loading…"));
    return;
  }
  const displays = ctx.overview?.displays ?? [];
  const same = (a: SpeakerSettings["display"], d: (typeof displays)[number]) =>
    !!a && a.x === d.display.x && a.y === d.display.y && a.width === d.display.width && a.height === d.display.height;
  const screenPart = s.screenOn
    ? h(
        "div",
        {},
        h("p", { class: "hint" }, "Pick the speaker's display. It can't be the sanctuary display or the one the studio window is on, so this needs three displays."),
        h(
          "ul",
          { class: "list" },
          ...displays.map((d) =>
            h(
              "li",
              { class: same(s.display, d) ? "selected" : "" },
              h("span", { class: "grow" }, d.label, d.isSanctuary ? "  (sanctuary)" : ""),
              same(s.display, d)
                ? h("strong", {}, info?.showing ? "Speaker view (showing)" : "Speaker view")
                : h(
                    "button",
                    {
                      class: "btn small",
                      disabled: d.isSanctuary,
                      onclick: () => void save((x) => (x.display = d.display)),
                    },
                    "Use for speaker",
                  ),
            ),
          ),
        ),
      )
    : null;
  const parts = [
    h(
      "p",
      { class: "hint" },
      "The speaker view shows the person speaking the slide on the screen now, the next slide, a plain clock and a message that only they see, typed under Live in the studio window. Kept on this computer only.",
    ),
    h("h3", {}, "On a phone or tablet"),
    h(
      "p",
      { class: "hint" },
      info?.remoteOn
        ? "Open the remote control on the speaker's phone or tablet (Settings → Remote control: scan its QR code, or enter the PIN) and tap Hide order of service at the top. The slide, the next slide, Previous and Next and the clock then fit a tablet on its side, and your messages show in red at the top."
        : "Turn on the remote control (Settings → Remote control), then open it on the speaker's phone or tablet and tap Hide order of service at the top. The slide, the next slide, Previous and Next and the clock then fit a tablet on its side, and your messages show in red at the top.",
    ),
    h("h3", {}, "Speaker screen"),
    check("Show the speaker view on a third display", s.screenOn, (x, on) => (x.screenOn = on)),
    screenPart,
    h("h3", {}, "What it shows"),
    check("Show the next slide under the one on the screen", s.showNext, (x, on) => (x.showNext = on)),
    check("Use a 24-hour clock", s.clock24h, (x, on) => (x.clock24h = on)),
  ];
  section.replaceChildren(...parts.filter((x): x is NonNullable<typeof x> => !!x));
}

/** Settings → Speaker view. */
export function speakerSection(): HTMLElement {
  if (!info) void load();
  else draw();
  return section;
}

// ---------- the message bar under Live ----------

const messageInput = h("input", {
  class: "speaker-message-input",
  placeholder: "Message for the speaker",
  maxlength: 280,
  onkeydown: (e: KeyboardEvent) => {
    if (e.key === "Enter") {
      e.preventDefault();
      void send(messageInput.value);
    }
  },
}) as HTMLInputElement;
const sent = h("p", { class: "hint speaker-sent" });

async function send(message: string) {
  try {
    await api.setSpeakerMessage(message);
    if (!message.trim()) messageInput.value = "";
  } catch (e) {
    ctx.fail(e);
  }
}

/** The message bar: shown only while the speaker view is on. */
export const speakerBar = h(
  "div",
  { class: "speaker-bar", hidden: true },
  h(
    "div",
    { class: "row" },
    messageInput,
    h("button", { class: "btn small", title: "Show this message to the speaker only", onclick: () => void send(messageInput.value) }, "Send"),
    h("button", { class: "btn small", title: "Take the message off the speaker's screen", onclick: () => void send("") }, "Clear"),
  ),
  sent,
);

/** Draws the bar again (the message on the speaker's screen now). */
export function drawBar() {
  speakerBar.hidden = !speakerOn();
  const now = ctx.live?.speakerMessage ?? "";
  sent.textContent = now ? `The speaker sees: ${now}` : "";
}
