// The video controls under the Live preview: play or pause, restart, how
// far the video has got, and the volume. They show only while a video is
// live. The buttons tell the sanctuary window what to do; the Live preview
// plays the same video, muted, so its clock is what the operator sees.

import { listen } from "@tauri-apps/api/event";
import { api, type LiveView, type MediaControl, type MediaEvent } from "../shared/api";
import type { Stage } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";

function clock(seconds: number): string {
  if (!Number.isFinite(seconds)) return "0:00";
  const s = Math.floor(seconds);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

export function videoControls(livePreview: Stage) {
  let bound: HTMLVideoElement | null = null;

  const send = async (control: MediaControl) => {
    try {
      await api.mediaControl(control);
    } catch (e) {
      ctx.fail(e);
    }
  };

  const playButton = h("button", { class: "btn small", onclick: () => void send({ action: bound && !bound.paused ? "pause" : "play" }) }, "Pause");
  const restartButton = h("button", { class: "btn small", title: "Play from the beginning", onclick: () => void send({ action: "restart" }) }, "Restart");
  const time = h("span", { class: "media-time" });
  const volume = h("input", {
    type: "range",
    min: "0",
    max: "100",
    step: "5",
    value: "100",
    title: "Volume on the sanctuary screen",
    onchange: (e: Event) => void send({ action: "volume", percent: Number((e.target as HTMLInputElement).value) }),
  });
  const volumeText = h("span", { class: "media-volume" }, "100%");
  volume.addEventListener("input", () => (volumeText.textContent = `${volume.value}%`));
  const element = h(
    "div",
    { class: "row media-bar", hidden: true },
    playButton,
    restartButton,
    time,
    h("span", { class: "spacer" }),
    h("label", { class: "volume" }, "Volume", volume, volumeText),
  );

  const showState = () => {
    if (!bound) return;
    playButton.textContent = bound.paused ? "Play" : "Pause";
    time.textContent = `${clock(bound.currentTime)} / ${clock(bound.duration)}${bound.ended ? " (ended)" : ""}`;
  };
  const bind = (video: HTMLVideoElement | null) => {
    if (video === bound) return;
    bound = video;
    if (!video) return;
    for (const type of ["timeupdate", "play", "pause", "ended", "loadedmetadata"]) {
      video.addEventListener(type, () => {
        if (video === bound) showState();
      });
    }
    showState();
  };

  // The sanctuary window gets the same event; mirror it in the preview.
  void listen<MediaEvent>("media-control", (event) => {
    livePreview.mediaControl(event.payload);
    volume.value = String(event.payload.volume);
    volumeText.textContent = `${event.payload.volume}%`;
  });
  api
    .getMediaVolume()
    .then((percent) => {
      volume.value = String(percent);
      volumeText.textContent = `${percent}%`;
    })
    .catch(() => {});

  return {
    element,
    /** Call after the Live preview has shown `view`. */
    update(view: LiveView | null) {
      const isVideo = view?.content.kind === "media" && view.content.video;
      element.hidden = !isVideo;
      bind(isVideo ? livePreview.video() : null);
    },
  };
}
