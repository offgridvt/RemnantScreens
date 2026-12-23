// Settings → Bible (0.10.0): the church's own API.Bible key, the versions
// it allows and the default version. The KJV is built in and always there.
// The key is saved in the library (one library is one church), so every
// computer of the church has it; it never comes back to this window, only
// its last four characters.

import { api, type BibleView } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";

let info: BibleView | null = null;
let busy = false;
const section = h("section", {});
const keyInput = h("input", {
  type: "password",
  autocomplete: "off",
  spellcheck: false,
  placeholder: "Paste the key from API.Bible",
  class: "bible-key",
}) as HTMLInputElement;

async function load() {
  try {
    info = await api.getBibleSettings();
  } catch (e) {
    ctx.fail(e);
  }
  draw();
}

async function act(work: () => Promise<BibleView>, done: string) {
  if (busy) return;
  busy = true;
  draw();
  try {
    info = await work();
    ctx.say(done, "ok");
  } catch (e) {
    ctx.fail(e);
  }
  busy = false;
  keyInput.value = "";
  draw();
  await ctx.refresh();
}

function draw() {
  const b = info;
  const versions = b?.versions ?? [];
  const defaultBox = h(
    "select",
    {
      disabled: busy || versions.length === 0,
      onchange: (e: Event) => {
        const id = (e.target as HTMLSelectElement).value || null;
        void act(() => api.setDefaultBible(id), "Default Bible version saved in the library.");
      },
    },
    h("option", { value: "", selected: !b?.defaultBible }, "KJV, King James Version (built in)"),
    ...versions.map((v) => h("option", { value: v.id, selected: v.id === b?.defaultBible }, `${v.abbreviation}, ${v.name}`)),
  );
  section.replaceChildren(
    h(
      "p",
      { class: "hint" },
      "The King James Version is built in and needs nothing. For other versions, such as the NKJV, each church uses its own free API.Bible key: sign up at API.Bible, choose your versions there, then paste the key here. The install and setup guide shows how, step by step. The key is saved in the library, so every computer the church uses has it, and it is never put in a pack.",
    ),
    h("h3", {}, "API.Bible key"),
    b?.hasKey
      ? h("p", {}, "A key is saved, ending in ", h("code", {}, b.keyEnd), ".")
      : h("p", { class: "hint" }, "No key yet: only the KJV is offered."),
    h("label", {}, b?.hasKey ? "Replace the key" : "Key", keyInput),
    h(
      "div",
      { class: "row" },
      h(
        "button",
        {
          class: "btn primary",
          disabled: busy,
          onclick: () => {
            const key = keyInput.value.trim();
            if (!key) {
              ctx.say("Paste the key first.", "error");
              return;
            }
            void act(() => api.saveBibleKey(key), "API.Bible accepted the key. It is saved in the library.");
          },
        },
        busy ? "Checking…" : "Save and test",
      ),
      b?.hasKey &&
        h(
          "button",
          { class: "btn", disabled: busy, title: "Ask API.Bible again which versions the key allows", onclick: () => void act(() => api.testBibleKey(), "API.Bible answered. The list of versions is up to date.") },
          "Test",
        ),
      b?.hasKey &&
        h(
          "button",
          {
            class: "btn",
            disabled: busy,
            title: "Take the key out of the library; only the KJV is offered after that",
            onclick: () => void act(() => api.saveBibleKey(""), "The key is taken out. Only the KJV is offered now."),
          },
          "Remove key",
        ),
    ),
    h("h3", {}, "Versions"),
    versions.length > 0
      ? h("ul", { class: "list compact" }, ...versions.map((v) => h("li", {}, h("strong", {}, v.abbreviation), ` ${v.name}`)))
      : h("p", { class: "hint" }, "Save a key to see the versions it allows."),
    h("label", {}, "Default version", defaultBox),
    h(
      "p",
      { class: "hint" },
      "The Bible tab starts on this version each time the app opens, and Auto fill uses it for the Scripture reading. The version box beside the Bible tab's search changes it until the app closes.",
    ),
    h(
      "p",
      { class: "hint" },
      "Passages in other versions are saved in the library when they are looked up, so they show without internet during the service. API.Bible asks that saved text be fetched again at least every 30 days; the app does that by itself when the computer is online. Text more than 30 days old that couldn't be fetched again is shown as the KJV, and the studio says so. The app also tells API.Bible how often each passage is shown, with no names or church details, as API.Bible asks.",
    ),
  );
}

/** Settings → Bible. */
export function bibleSection(): HTMLElement {
  if (!info) void load();
  else draw();
  return section;
}
