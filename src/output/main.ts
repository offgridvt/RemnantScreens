// The sanctuary output window. It only shows what the studio sends; it has
// no controls, menus or cursor.

import { emitTo } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api, type MediaEvent, type OutputContent, type ScreenShape, youtubeStateOf } from "../shared/api";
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

// The screen's shape (0.10.0) comes before each change, so a new shape is
// in place before the slide is drawn.
void getCurrentWebviewWindow().listen<ScreenShape>("screen-shape", (event) => {
  stage.setShape(event.payload);
});

// Play, pause, restart and volume for a live video.
void getCurrentWebviewWindow().listen<MediaEvent>("media-control", (event) => {
  stage.mediaControl(event.payload);
});

// A YouTube video's player page says how far it has got; the studio shows
// it under the Live preview. Only the player on the stage is listened to.
window.addEventListener("message", (event) => {
  const frame = stage.youtubeFrame();
  if (!frame || event.source !== frame.contentWindow) return;
  const state = youtubeStateOf(event.data);
  if (!state) return;
  void emitTo("studio", "youtube-state", state).catch(() => {});
});

// Show whatever is live now (e.g. after the window is reopened), at the
// volume set in the studio.
api
  .getMediaVolume()
  .then((percent) => stage.setVolume(percent))
  .catch(() => {})
  .finally(() => {
    api
      .getLiveView()
      .then((view) => stage.setShape(view.shape))
      .catch(() => {})
      .finally(() => {
        api.getLive().then((content) => stage.show(content), () => stage.show({ kind: "black" }));
      });
  });
