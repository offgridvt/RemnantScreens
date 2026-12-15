// The video controls under the Live preview: play or pause, restart, how
// far the video has got, and the volume. They show only while a video is
// live. The buttons tell the sanctuary window what to do; the Live preview
// plays the same video, muted, so its clock is what the operator sees.
//
// A YouTube video (a YouTube link from Media) plays on the sanctuary screen
// and, muted, in the Live preview; its clock comes from the player there
// ("youtube-state") or from the preview's copy, and it also has a Captions
// button.

import { listen } from "@tauri-apps/api/event";
import { api, type LiveView, type MediaControl, type MediaEvent, type YoutubeState } from "../shared/api";
import type { Stage } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";

function clock(seconds: number): string {
  if (!Number.isFinite(seconds)) return "0:00";
  const s = Math.floor(seconds);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

/** The YouTube video the screen shows, by its page and video; null for none. */
function youtubeOnScreen(view: LiveView | null): string | null {
  const c = view?.content;
  if (c?.kind !== "freeform") return null;
  const layer = c.page.layers.find((l) => l.kind === "youtube");
  return layer && layer.kind === "youtube" ? `${c.page.id}:${layer.videoId ?? layer.url}` : null;
}

export function videoControls(livePreview: Stage) {
  let bound: HTMLVideoElement | null = null;
  /** The YouTube video on the screen, as its player last said; null while
   * none is live. */
  let youtube: YoutubeState | null = null;
  let youtubeKey: string | null = null;
  /** When the YouTube video went live (for "Starting…"). */
  let youtubeSince = 0;
  /** Captions for YouTube videos, on or off, until the app closes. */
  let captionsOn = false;

  const send = async (control: MediaControl) => {
    try {
      await api.mediaControl(control);
    } catch (e) {
      ctx.fail(e);
    }
  };

  const playing = () => (youtube ? youtube.playing : !!bound && !bound.paused);
  const playButton = h("button", { class: "btn small", onclick: () => void send({ action: playing() ? "pause" : "play" }) }, "Pause");
  const captionsButton = h(
    "button",
    {
      class: "btn small",
      title: "Turn the video's closed captions on or off on the sanctuary screen",
      "aria-pressed": "false",
      hidden: true,
      onclick: () => {
        captionsOn = !captionsOn;
        showCaptions();
        void send({ action: "captions", on: captionsOn });
      },
    },
    "Captions: off",
  );
  const showCaptions = () => {
    captionsButton.textContent = captionsOn ? "Captions: on" : "Captions: off";
    captionsButton.setAttribute("aria-pressed", String(captionsOn));
  };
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
    captionsButton,
    h("span", { class: "spacer" }),
    h("label", { class: "volume" }, "Volume", volume, volumeText),
  );

  const showState = () => {
    if (youtube) {
      playButton.textContent = youtube.playing ? "Pause" : "Play";
      time.textContent =
        youtube.duration > 0
          ? `${clock(youtube.time)} / ${clock(youtube.duration)}${youtube.ended ? " (ended)" : ""}`
          : Date.now() - youtubeSince < 15000
            ? "Starting…"
            : "YouTube hasn't sent the time";
      return;
    }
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
  // A YouTube video's clock: from the sanctuary screen's player while it
  // reports, else from the Live preview's muted copy.
  let fromScreenAt = 0;
  void listen<YoutubeState>("youtube-state", (event) => {
    if (!youtube) return;
    fromScreenAt = Date.now();
    youtube = event.payload;
    showState();
  });
  window.addEventListener("message", (event) => {
    const frame = livePreview.youtubeFrame();
    if (!youtube || !frame || event.source !== frame.contentWindow) return;
    const d = event.data as Partial<YoutubeState> & { remnant?: string };
    if (d?.remnant !== "youtube-state" || Date.now() - fromScreenAt < 3000) return;
    const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
    youtube = { time: num(d.time), duration: num(d.duration), playing: d.playing === true, ended: d.ended === true };
    showState();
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
      const key = isVideo ? null : youtubeOnScreen(view);
      const isYoutube = key !== null;
      element.hidden = !isVideo && !isYoutube;
      captionsButton.hidden = !isYoutube;
      if (key !== youtubeKey) {
        youtubeKey = key;
        youtube = isYoutube ? { time: 0, duration: 0, playing: true, ended: false } : null;
        youtubeSince = Date.now();
        fromScreenAt = 0;
        if (isYoutube) {
          const mine = key;
          window.setTimeout(() => {
            if (youtubeKey === mine) showState();
          }, 15500);
        }
        showCaptions();
        showState();
      }
      bind(isVideo ? livePreview.video() : null);
    },
  };
}
