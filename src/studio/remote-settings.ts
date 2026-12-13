// Settings, Remote control: turns on the page a phone or tablet on the
// church's Wi-Fi uses to move through the service (see src/remote and
// src-tauri/src/remote.rs). It belongs to this computer, not the library.

import { ask } from "@tauri-apps/plugin-dialog";
import { api, type RemoteInfo } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";

let info: RemoteInfo | null = null;
const section = h("section", {});

async function load() {
  try {
    info = await api.getRemote();
  } catch (e) {
    ctx.fail(e);
  }
  draw();
}

async function set(on: boolean, port: number) {
  try {
    info = await api.setRemote(on, port);
    if (info.error) ctx.say(info.error, "error");
    else ctx.say(on ? "The remote control is on." : "The remote control is off.");
  } catch (e) {
    ctx.fail(e);
  }
  draw();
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
  } catch (e) {
    ctx.fail(e);
  }
  draw();
}

function draw() {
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
      ),
        ]),
  );
}

/** The Remote control settings; loads what the app has each time Settings opens. */
export function remoteSection(): HTMLElement {
  void load();
  return section;
}
