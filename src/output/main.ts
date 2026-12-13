// The sanctuary output window. It only shows what the studio sends; it has
// no controls, menus or cursor.

import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, type MediaEvent, type OutputContent } from "../shared/api";
import { Stage } from "../shared/render";
import "./output.css";

const stage = new Stage(document.getElementById("stage-host")!);
stage.show({ kind: "black" });

// Block anything that could put a menu or selection on the sanctuary screen.
for (const type of ["contextmenu", "selectstart", "dragstart"]) {
  window.addEventListener(type, (e) => e.preventDefault());
}

void getCurrentWebviewWindow().listen<OutputContent>("output-show", (event) => {
  stage.show(event.payload);
});

// Play, pause, restart and volume for a live video.
void getCurrentWebviewWindow().listen<MediaEvent>("media-control", (event) => {
  stage.mediaControl(event.payload);
});

// Show whatever is live now (e.g. after the window is reopened), at the
// volume set in the studio.
api
  .getMediaVolume()
  .then((percent) => stage.setVolume(percent))
  .catch(() => {})
  .finally(() => {
    api.getLive().then((content) => stage.show(content), () => stage.show({ kind: "black" }));
  });
