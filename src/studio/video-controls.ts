// The video controls under the Live preview: play or pause, restart, how
// far the video has got (a slider to go to any spot), and the volume. They show only while a video is
// live. The buttons tell the sanctuary window what to do; the Live preview
// plays the same video, muted, so its clock is what the operator sees.
//
// A YouTube video (a YouTube link from Media) plays on the sanctuary screen
// only; the Live preview shows a box in its place. Its clock and what was
// last pressed come from the player there ("youtube-state"), and it also
// has a Captions button. The sanctuary screen's video takes no clicks, so
// these controls are the only way to work it. The player page keeps to the
// last press (see youtube-player.js), so the studio keeps no timers of its
// own: it shows what the player reports.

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

/** The YouTube video the screen shows, by its page and video, and whether
 * the app's player page could give it a player; null for none. */
function youtubeOnScreen(view: LiveView | null): { key: string; playable: boolean } | null {
  const c = view?.content;
  if (c?.kind !== "freeform") return null;
  const layer = c.page.layers.find((l) => l.kind === "youtube");
  if (!layer || layer.kind !== "youtube" || !layer.videoId) return null;
  return { key: `${c.page.id}:${layer.videoId}`, playable: !!layer.player };
}

export function videoControls(livePreview: Stage) {
  let bound: HTMLVideoElement | null = null;
  /** The YouTube video on the screen, as its player last said; null while
   * none is live. */
  let youtube: YoutubeState | null = null;
  let youtubeKey: string | null = null;
  /** Whether the app could give the live YouTube video a player. */
  let youtubePlayable = true;
  /** When the YouTube video went live (for "Starting…"). */
  let youtubeSince = 0;
  /** A press the player hasn't reported back yet, so the button shows it
   * at once; cleared by the player's next report that carries it. */
  let pressed: "play" | "pause" | null = null;
  /** Captions for YouTube videos, on or off, until the app closes. */
  let captionsOn = false;

  const send = async (control: MediaControl) => {
    try {
      await api.mediaControl(control);
    } catch (e) {
      ctx.fail(e);
    }
  };

  /** Whether the YouTube video shows as playing: what was last pressed
   * (the player keeps to it while YouTube catches up), else what it does. */
  const youtubePlaying = (y: YoutubeState) => {
    if (y.ended) return false;
    const wanted = pressed ?? y.wanted;
    return wanted ? wanted === "play" : y.playing;
  };
  const playing = () => (youtube ? youtubePlaying(youtube) : !!bound && !bound.paused);
  const press = (action: "play" | "pause" | "restart") => {
    if (youtube) {
      pressed = action === "pause" ? "pause" : "play";
      youtube = { ...youtube, ended: false };
      showState();
    }
    void send({ action });
  };
  const playButton = h(
    "button",
    {
      class: "btn small",
      onclick: () => press(playing() ? "pause" : "play"),
    },
    "Pause",
  );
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
  const restartButton = h(
    "button",
    {
      class: "btn small",
      title: "Play from the beginning",
      onclick: () => press("restart"),
    },
    "Restart",
  );
  const time = h("span", { class: "media-time" });
  /** While the operator drags the slider, it isn't moved by the video. */
  let dragging = false;
  const duration = () => (youtube ? youtube.duration : bound && Number.isFinite(bound.duration) ? bound.duration : 0);
  const seek = h("input", {
    type: "range",
    class: "media-seek",
    min: "0",
    max: "0",
    step: "1",
    value: "0",
    title: "Drag or click to go to any spot in the video",
    "aria-label": "Spot in the video",
    hidden: true,
  }) as HTMLInputElement;
  seek.addEventListener("input", () => {
    dragging = true;
    time.textContent = `${clock(Number(seek.value))} / ${clock(duration())}`;
  });
  seek.addEventListener("change", () => {
    dragging = false;
    const seconds = Number(seek.value);
    if (!Number.isFinite(seconds)) return;
    // The player reports the spot asked for until it gets there.
    if (youtube) {
      youtube = { ...youtube, time: seconds, ended: false };
      showState();
    }
    void send({ action: "seek", seconds });
  });
  // A click that doesn't move the slider ends the drag too.
  seek.addEventListener("blur", () => {
    if (dragging) {
      dragging = false;
      showState();
    }
  });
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
    seek,
    playButton,
    restartButton,
    time,
    captionsButton,
    h("span", { class: "spacer" }),
    h("label", { class: "volume" }, "Volume", volume, volumeText),
  );

  const showSeek = (now: number, total: number) => {
    seek.hidden = !(total > 0);
    if (dragging || !(total > 0)) return;
    seek.max = String(Math.max(1, Math.ceil(total)));
    seek.value = String(Math.min(Math.max(0, Math.round(now)), Math.ceil(total)));
  };
  const showState = () => {
    if (youtube) {
      showSeek(youtube.time, youtube.duration);
      if (dragging) return;
      playButton.textContent = youtubePlaying(youtube) ? "Pause" : "Play";
      time.textContent = !youtubePlayable
        ? "YouTube can't play on this computer right now. Restart RemnantScreens to try again."
        : youtube.duration > 0
          ? `${clock(youtube.time)} / ${clock(youtube.duration)}${youtube.ended ? " (ended)" : ""}`
          : Date.now() - youtubeSince < 15000
            ? "Starting…"
            : "YouTube hasn't sent the time (is the sanctuary output on?)";
      return;
    }
    if (!bound) return;
    showSeek(bound.currentTime, Number.isFinite(bound.duration) ? bound.duration : 0);
    playButton.textContent = bound.paused ? "Play" : "Pause";
    if (dragging) return;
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
  // The sanctuary screen's YouTube player says how far it has got and what
  // it was last asked for.
  void listen<YoutubeState>("youtube-state", (event) => {
    if (!youtube) return;
    const next = event.payload;
    if (pressed && next.wanted === pressed) pressed = null;
    youtube = next;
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
      const onScreen = isVideo ? null : youtubeOnScreen(view);
      const key = onScreen?.key ?? null;
      const isYoutube = key !== null;
      element.hidden = !isVideo && !isYoutube;
      captionsButton.hidden = !isYoutube;
      if (key !== youtubeKey) {
        youtubeKey = key;
        youtubePlayable = onScreen?.playable ?? true;
        youtube = isYoutube ? { time: 0, duration: 0, playing: true, ended: false, wanted: null } : null;
        youtubeSince = Date.now();
        pressed = null;
        dragging = false;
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
