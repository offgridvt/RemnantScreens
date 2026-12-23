// Settings, Remote control: turns on the page a phone or tablet on the
// church's Wi-Fi uses to move through the service (see src/remote and
// src-tauri/src/remote.rs). It belongs to this computer, not the library.
// While it is on, the status bar at the bottom of the window shows its
// address and PIN (remoteBadge); clicking the address pops up its QR code.

import { ask, save } from "@tauri-apps/plugin-dialog";
import { api, type RemoteInfo } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";
import { FIXED_ADDRESS_NOTE } from "./service-tools";

let info: RemoteInfo | null = null;
/** The QR code picture while it is shown; null while it is hidden. */
let qr: string | null = null;
const section = h("section", {});

/** Whether the remote control is on, so a phone or tablet can show the
 * speaker layout (and the message bar under Live is worth showing). */
export function remoteIsOn(): boolean {
  return !!info?.on;
}

/** The remote's address and PIN for the status bar; empty while it is off. */
export const remoteBadge = h("div", { class: "remote-badge", hidden: true });

function drawBadge() {
  const r = info;
  remoteBadge.hidden = !r?.on;
  if (!r?.on) {
    remoteBadge.replaceChildren();
    return;
  }
  remoteBadge.classList.toggle("error", !(r.running && r.address));
  remoteBadge.replaceChildren(
    ...(r.running && r.address
      ? [
          "Remote: ",
          h(
            "button",
            {
              class: "remote-address",
              title: "Show the QR code for a phone or tablet",
              onclick: () => void popUpQr(),
            },
            r.address,
          ),
          h("span", { class: "pin" }, "PIN: ", h("strong", {}, r.pin)),
        ]
      : ["Remote: not running (see Settings)"]),
  );
}

async function load() {
  try {
    info = await api.getRemote();
  } catch (e) {
    ctx.fail(e);
  }
  draw();
}

/** Looks again for the status bar only, so typing in Settings isn't lost. */
async function loadBadge() {
  try {
    info = await api.getRemote();
  } catch {
    // The next look tries again; Settings shows the error.
  }
  drawBadge();
}

/**
 * Fills the status bar's remote badge when the studio starts, and looks
 * again now and then, since the computer's address can change when it
 * joins another network.
 */
export function startRemoteBadge() {
  void loadBadge();
  window.setInterval(() => void loadBadge(), 30_000);
}

async function set(on: boolean, port: number) {
  qr = null;
  try {
    info = await api.setRemote(on, port);
    if (info.error) ctx.say(info.error, "error");
    else ctx.say(on ? "The remote control is on." : "The remote control is off.");
  } catch (e) {
    ctx.fail(e);
  }
  draw();
}

// The QR code holds the PIN, so it shows only when asked for and is hidden
// again each time Settings opens.
async function showQr() {
  try {
    qr = await api.remoteQr();
  } catch (e) {
    qr = null;
    ctx.fail(e);
  }
  draw();
}

/** The QR code pop-up from the status bar, while it is open. */
let popUp: HTMLElement | null = null;

/** Pops up the remote's QR code over the studio window, with its address
 * and PIN, from a click on the address in the status bar. */
async function popUpQr() {
  if (popUp) return;
  let svg: string;
  try {
    svg = await api.remoteQr();
  } catch (e) {
    ctx.fail(e);
    return;
  }
  const r = info;
  const close = () => {
    document.removeEventListener("keydown", onKey, true);
    popUp?.remove();
    popUp = null;
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  };
  const closeButton = h("button", { class: "btn primary", onclick: close }, "Close");
  const backdrop = h(
    "div",
    { class: "modal-backdrop", onclick: (e: Event) => e.target === backdrop && close() },
    h(
      "div",
      { class: "modal remote-qr-pop", role: "dialog", "aria-modal": "true", "aria-labelledby": "remote-qr-title" },
      h("h2", { id: "remote-qr-title" }, "Remote control"),
      h("img", { src: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`, alt: "QR code for the remote control" }),
      h(
        "p",
        {},
        "Point the phone's camera at the code and open the link. It opens ",
        h("strong", {}, r?.address ?? ""),
        " and signs in with the PIN ",
        h("strong", {}, r?.pin ?? ""),
        ". The code holds the PIN, so show it only to your team.",
      ),
      h("div", { class: "row modal-buttons" }, h("span", { class: "spacer" }), closeButton),
    ),
  );
  popUp = backdrop;
  document.addEventListener("keydown", onKey, true);
  document.body.append(backdrop);
  queueMicrotask(() => closeButton.focus());
}

async function saveQr() {
  const path = await save({
    title: "Save the QR code",
    defaultPath: "RemnantScreens remote QR code.png",
    filters: [{ name: "PNG picture", extensions: ["png"] }],
  });
  if (!path) return;
  try {
    await api.saveRemoteQr(path);
    ctx.say("QR code saved. It holds the PIN, so keep it where only your team can see it.", "ok");
  } catch (e) {
    ctx.fail(e);
  }
}

async function newPin() {
  const sure = await ask("Make a new PIN? Phones and tablets that are connected will have to enter the new one.", {
    title: "New PIN",
    kind: "warning",
    okLabel: "Make a new PIN",
    cancelLabel: "Keep this one",
  });
  if (!sure) return;
  try {
    info = await api.newRemotePin();
    ctx.say("Made a new PIN.");
    // A shown QR code would still hold the old PIN.
    if (qr !== null) qr = await api.remoteQr();
  } catch (e) {
    ctx.fail(e);
  }
  draw();
}

function draw() {
  drawBadge();
  const r = info;
  const port = h("input", { type: "number", min: 1024, max: 65535, value: String(r?.port ?? 8484), class: "narrow" });
  section.replaceChildren(
    h("h3", {}, "Remote control"),
    h(
      "p",
      { class: "hint" },
      "Move through the service from a phone or tablet on the same Wi-Fi as this computer: Next, Previous, Background only, and any part of the order of service, with large previews of the screen and of what comes next. It is set on this computer only.",
    ),
    h(
      "label",
      { class: "check" },
      h("input", {
        type: "checkbox",
        checked: !!r?.on,
        onchange: (e: Event) => void set((e.target as HTMLInputElement).checked, Number(port.value) || 8484),
      }),
      " Let a phone or tablet control the slides",
    ),
    ...(!r?.on
      ? []
      : [
      h(
        "div",
        { class: "remote-info" },
        r.running && r.address
          ? h("p", {}, "On the phone, open ", h("code", { class: "big-code" }, r.address), " in the web browser.")
          : h("p", { class: "error" }, r.error ?? "The remote isn't running."),
        h("p", {}, "PIN: ", h("code", { class: "big-code" }, r.pin)),
        r.running &&
          r.address &&
          h(
            "div",
            { class: "row wrap" },
            qr === null
              ? h("button", { class: "btn", onclick: () => void showQr() }, "Show QR code")
              : h("button", { class: "btn", onclick: () => ((qr = null), draw()) }, "Hide QR code"),
            h("button", { class: "btn", onclick: () => void saveQr() }, "Save QR code picture…"),
          ),
        qr !== null &&
          h(
            "div",
            { class: "remote-qr" },
            h("img", { src: `data:image/svg+xml;charset=utf-8,${encodeURIComponent(qr)}`, alt: "QR code for the remote control" }),
            h(
              "p",
              { class: "hint" },
              "Point the phone's camera at the code and open the link. It opens the remote page and signs in with the PIN. The code holds the PIN, so show or share it only with your team, and make a new PIN if it gets out.",
            ),
          ),
        h(
          "div",
          { class: "row wrap" },
          h("button", { class: "btn", onclick: () => void newPin() }, "New PIN"),
          h("label", {}, "Port", port),
          h("button", { class: "btn", onclick: () => void set(true, Number(port.value) || 8484) }, "Use this port"),
        ),
        h(
          "p",
          { class: "hint" },
          "The first time a phone connects, your computer may ask whether RemnantScreens can accept connections. Choose Allow. Only phones that enter the PIN can change the slides, and they can't change the library. Turn this off when it isn't needed.",
        ),
        h("p", { class: "hint" }, FIXED_ADDRESS_NOTE),
      ),
        ]),
  );
}

/** The Remote control settings; loads what the app has each time Settings opens. */
export function remoteSection(): HTMLElement {
  qr = null;
  void load();
  return section;
}
