// Packs: Pack… saves the open schedule and every file it uses as one
// .rspack file (for a USB stick or another computer), and Open a pack…
// runs a service straight from one. The library is never changed by an
// open pack: its parts come from the pack, a part added from a tab comes in
// as the library has it, and changes are kept in the pack until Save.
//
// Closing the pack, opening another, or quitting with changes not saved
// asks: Save, Save as, Don't save or Cancel.

import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import { api, type PackReport } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";

export const PACK_EXTENSION = "rspack";
const FILTERS = [{ name: "RemnantScreens pack", extensions: [PACK_EXTENSION] }];

/** Set by schedule.ts: reads the library's schedules again. */
let reload: () => Promise<void> = async () => {};

let busy = false;

function size(bytes: number): string {
  if (bytes >= 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
  if (bytes >= 1_000_000) return `${Math.round(bytes / 1_000_000)} MB`;
  return `${Math.max(1, Math.round(bytes / 1000))} KB`;
}

function packName(): string {
  const file = ctx.schedule?.file ?? "Service";
  return `${file.replace(/\.[^.]+$/, "")}.${PACK_EXTENSION}`;
}

function report(r: PackReport, verb: string, name: string) {
  const files = r.files === 1 ? "1 file" : `${r.files} files`;
  if (r.missing.length > 0) {
    const list = r.missing.slice(0, 5).join(", ") + (r.missing.length > 5 ? "…" : "");
    ctx.say(
      `${verb} ${name} with ${files} (${size(r.bytes)}), but ${r.missing.length === 1 ? "1 file it uses was" : `${r.missing.length} files it uses were`} not found and left out: ${list}.`,
      "error",
    );
  } else {
    ctx.say(`${verb} ${name} with ${files} (${size(r.bytes)}).`);
  }
}

function baseName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** Pack…: the open schedule (from the library) and its files as one file. */
export async function packSchedule() {
  if (busy) return;
  const path = await save({ title: "Pack this service", defaultPath: packName(), filters: FILTERS });
  if (!path) return;
  busy = true;
  ctx.say("Packing the service. With videos this can take a minute.");
  try {
    report(await api.packSchedule(path), "Packed", baseName(path));
  } catch (e) {
    ctx.fail(e);
  } finally {
    busy = false;
  }
}

/** Open a pack…: shows the pack's schedule. Asks first about unsaved changes. */
export async function openPack() {
  if (busy) return;
  if (!(await settleChanges("open"))) return;
  const path = await open({ title: "Open a pack", multiple: false, directory: false, filters: FILTERS });
  if (typeof path !== "string") return;
  busy = true;
  ctx.say("Opening the pack…");
  try {
    ctx.setSchedule(await api.openPack(path));
    ctx.say(`Opened ${baseName(path)}. The service runs from the pack; your library is not changed.`);
  } catch (e) {
    ctx.fail(e);
  } finally {
    busy = false;
  }
}

/** Save: writes the pack back to its own file. Returns true when saved. */
export async function savePack(): Promise<boolean> {
  if (busy) return false;
  busy = true;
  ctx.say("Saving the pack…");
  try {
    const view = await api.savePack();
    ctx.setSchedule(await api.getSchedule());
    ctx.say(`Saved ${view.name}.`);
    return true;
  } catch (e) {
    ctx.fail(e);
    return false;
  } finally {
    busy = false;
  }
}

/** Save as: writes a copy as a new pack, which becomes the open one. */
export async function savePackAs(): Promise<boolean> {
  if (busy) return false;
  const current = ctx.schedule?.pack?.name ?? packName();
  const path = await save({
    title: "Save the pack as",
    defaultPath: current.replace(/\.rspack$/i, " copy.rspack"),
    filters: FILTERS,
  });
  if (!path) return false;
  busy = true;
  ctx.say("Saving the pack…");
  try {
    const view = await api.savePack(path);
    ctx.setSchedule(await api.getSchedule());
    ctx.say(`Saved ${view.name}. It is the open pack now.`);
    return true;
  } catch (e) {
    ctx.fail(e);
    return false;
  } finally {
    busy = false;
  }
}

/** Close pack: back to the library's schedules. Asks first about unsaved changes. */
export async function closePack() {
  if (!(await settleChanges("close"))) return;
  try {
    await api.closePack();
    ctx.setSchedule(null);
    await reload();
  } catch (e) {
    ctx.fail(e);
  }
}

type Answer = "save" | "saveAs" | "discard" | "cancel";

/**
 * When the open pack has changes not saved, asks what to do with them.
 * Returns true when it is fine to go on (saved, or the operator chose
 * Don't save), false for Cancel or a save that failed.
 */
async function settleChanges(why: "close" | "open" | "quit"): Promise<boolean> {
  const pack = ctx.schedule?.pack;
  if (!pack?.dirty) return true;
  const answer = await askChanges(pack.name, why);
  if (answer === "save") return savePack();
  if (answer === "saveAs") return savePackAs();
  return answer === "discard";
}

let asking: Promise<Answer> | null = null;

/** The question, in the studio window (the system dialog has only two or three buttons). */
function askChanges(name: string, why: "close" | "open" | "quit"): Promise<Answer> {
  if (asking) return asking;
  asking = new Promise<Answer>((resolve) => {
    const done = (answer: Answer) => {
      backdrop.remove();
      document.removeEventListener("keydown", onKey, true);
      asking = null;
      resolve(answer);
    };
    const onKey = (e: KeyboardEvent) => {
      // Keep the service shortcuts from acting while the question is up.
      e.stopPropagation();
      if (e.key === "Escape") {
        e.preventDefault();
        done("cancel");
      }
    };
    const before = { close: "closing it", open: "opening another pack", quit: "quitting" }[why];
    const saveButton = h("button", { class: "btn primary", onclick: () => done("save") }, "Save");
    const backdrop = h(
      "div",
      { class: "modal-backdrop" },
      h(
        "div",
        { class: "modal", role: "dialog", "aria-modal": "true", "aria-labelledby": "pack-ask-title" },
        h("h2", { id: "pack-ask-title" }, `Save the changes to ${name}?`),
        h(
          "p",
          {},
          `The order of service in this pack was changed. Save the changes before ${before}, or they are lost. Your library is not changed either way.`,
        ),
        h(
          "div",
          { class: "row modal-buttons" },
          saveButton,
          h("button", { class: "btn", title: "Save a copy as a new pack", onclick: () => done("saveAs") }, "Save as…"),
          h("button", { class: "btn", onclick: () => done("discard") }, "Don't save"),
          h("span", { class: "spacer" }),
          h("button", { class: "btn", onclick: () => done("cancel") }, "Cancel"),
        ),
      ),
    );
    document.addEventListener("keydown", onKey, true);
    document.body.append(backdrop);
    queueMicrotask(() => saveButton.focus());
  });
  return asking;
}

/** Wires up the pack commands. `reloadSchedules` reads the library's schedules again. */
export function initPacks(reloadSchedules: () => Promise<void>) {
  reload = reloadSchedules;
  // Closing the window or quitting from the menu with changes not saved.
  void listen("pack-quit-asked", async () => {
    if (await settleChanges("quit")) {
      try {
        await api.quitApp();
      } catch (e) {
        ctx.fail(e);
      }
    }
  });
}
