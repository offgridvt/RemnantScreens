// Settings → Speaker view (0.10.0): what the person speaking sees, on a
// third display, a tablet, or both. Off until turned on; it belongs to this
// computer. While it is on, the Live column has a message bar whose words
// only the speaker sees (speakerBar).

import { api, type SpeakerInfo, type SpeakerSettings } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";

let info: SpeakerInfo | null = null;
let qr: string | null = null;
const section = h("section", {});

/** True while the speaker view is on in either form. */
export function speakerOn(): boolean {
  return !!info && (info.settings.screenOn || info.settings.tabletOn);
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
  qr = null;
  try {
    info = await api.setSpeaker(next);
    if (info.settings.tabletOn && info.error) ctx.say(info.error, "error");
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
  const tabletPart = s.tabletOn
    ? h(
        "div",
        {},
        info?.address
          ? h(
              "div",
              {},
              h("p", { class: "hint" }, "Open this address on the speaker's tablet, on the church's Wi-Fi, or scan the QR code. It needs no PIN: the address carries its own key. New key takes the page off every tablet that has it."),
              h("p", {}, h("code", {}, info.address)),
              h(
                "div",
                { class: "row" },
                h(
                  "button",
                  {
                    class: "btn",
                    onclick: async () => {
                      try {
                        qr = qr ? null : await api.speakerQr();
                      } catch (e) {
                        ctx.fail(e);
                      }
                      draw();
                    },
                  },
                  qr ? "Hide QR code" : "Show QR code",
                ),
                h(
                  "button",
                  {
                    class: "btn",
                    onclick: async () => {
                      try {
                        info = await api.newSpeakerKey();
                        qr = null;
                        ctx.say("The speaker page has a new key. Scan the new QR code on the tablet.");
                      } catch (e) {
                        ctx.fail(e);
                      }
                      draw();
                    },
                  },
                  "New key",
                ),
              ),
              qr ? h("img", { class: "qr", src: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(qr)}`, alt: "QR code for the speaker's tablet" }) : null,
            )
          : h("p", { class: "hint warn-note" }, info?.error ?? "The tablet page isn't running yet."),
        h("p", { class: "hint" }, "The tablet page uses the remote control's port (Settings → Remote control), whether or not the remote itself is on."),
      )
    : null;
  const parts = [
    h(
      "p",
      { class: "hint" },
      "The speaker view shows the person speaking the slide on the screen now, the next slide, a plain clock and a message that only they see, typed under Live in the studio window. Turn on one or both ways to show it. Kept on this computer only.",
    ),
    h("h3", {}, "Speaker screen"),
    check("Show the speaker view on a third display", s.screenOn, (x, on) => (x.screenOn = on)),
    screenPart,
    h("h3", {}, "Speaker tablet"),
    check("Show the speaker view on a tablet on the church's Wi-Fi", s.tabletOn, (x, on) => (x.tabletOn = on)),
    tabletPart,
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
