// Checking for a new version: once a little after the app opens, and from
// Settings. A newer version is offered in a box at the bottom of the studio
// with Update now and Later. Nothing is downloaded or installed on its own,
// so a service is never interrupted: Update now opens the download page.

import { api, type NewVersion } from "../shared/api";
import { ctx } from "./context";
import { h } from "./dom";

/** The box that offers a newer version; hidden until there is one. */
export const updateAsk = h("div", { class: "crash-ask", hidden: true });

function offer(found: NewVersion) {
  const later = () => {
    updateAsk.hidden = true;
  };
  const now = async () => {
    try {
      await api.openUpdatePage();
      updateAsk.hidden = true;
      ctx.say(`The download page for RemnantScreens ${found.version} is open in your web browser.`, "ok");
    } catch (e) {
      ctx.fail(e);
    }
  };
  updateAsk.replaceChildren(
    h("strong", {}, `RemnantScreens ${found.version} is out. Update now?`),
    h(
      "p",
      {},
      "Update now opens its download page in your web browser. Install it when no service is running; your library stays as it is.",
    ),
    h(
      "div",
      { class: "row" },
      h("button", { class: "btn primary", onclick: () => void now() }, "Update now"),
      h("button", { class: "btn", onclick: later }, "Later"),
    ),
  );
  updateAsk.hidden = false;
}

/** Asks GitHub for a newer version. From Settings it also says when there is none. */
export async function checkForUpdates(fromSettings = false) {
  try {
    const found = await api.checkForUpdate();
    if (found) offer(found);
    else if (fromSettings) ctx.say(`RemnantScreens ${ctx.overview?.appVersion ?? ""} is the newest version, or GitHub couldn't be reached.`);
  } catch (e) {
    if (fromSettings) ctx.fail(e);
  }
}

/** The check a little after the app opens, so it never slows the start. */
export function checkSoon() {
  window.setTimeout(() => void checkForUpdates(), 8000);
}
