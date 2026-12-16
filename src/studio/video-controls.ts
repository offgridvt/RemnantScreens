// The video controls under the Live preview: play or pause, restart, how
// far the video has got (a slider to go to any spot), and the volume. They show only while a video is
// live. The buttons tell the sanctuary window what to do; the Live preview
// plays the same video, muted, so its clock is what the operator sees.
//
// A YouTube video (a YouTube link from Media) plays on the sanctuary screen
// and, muted, in the Live preview; its clock comes from the player there
// ("youtube-state") or from the preview's copy, and it also has a Captions
// button. The sanctuary screen's video takes no clicks, so these controls
// are the only way to work it, and the preview's copy is brought back in
// step with the sanctuary screen whenever the two drift apart.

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

  /** After Play or Pause, the button shows what was asked for until the
   * sanctuary screen's player agrees, or at most this long. */
  const HOLD_MS = 6000;
  let heldUntil = 0;
  const playing = () => (youtube ? youtube.playing : !!bound && !bound.paused);
  const playButton = h(
    "button",
    {
      class: "btn small",
      onclick: () => {
        const action = playing() ? "pause" : "play";
        if (youtube) {
          youtube = { ...youtube, playing: action === "play", ended: false };
          heldUntil = Date.now() + HOLD_MS;
          showState();
        }
        void send({ action });
      },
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
      onclick: () => {
        if (youtube) {
          youtube = { ...youtube, playing: true, ended: false };
          heldUntil = Date.now() + HOLD_MS;
          showState();
        }
        void send({ action: "restart" });
      },
    },
    "Restart",
  );
  const time = h("span", { class: "media-time" });
  /** While the operator drags the slider, it isn't moved by the video. */
  let dragging = false;
  /** Just after a jump, the time shows the spot asked for this long, while
   * the player catches up. */
  let seekHeldUntil = 0;
  let seekTarget = 0;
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
    if (youtube) {
      youtube = { ...youtube, time: seconds, ended: false };
      seekTarget = seconds;
      seekHeldUntil = Date.now() + HOLD_MS;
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
  // A YouTube video's clock: from the sanctuary screen's player once it
  // has reported, else from the Live preview's muted copy. (The two never
  // take turns, which made the Play/Pause button flip.)
  let fromScreen = false;
  const take = (next: YoutubeState, screen: boolean) => {
    if (!youtube) return;
    const now = Date.now();
    // Once the sanctuary screen's player does what was asked, show it as it is.
    if (screen && now < heldUntil && next.playing === youtube.playing) heldUntil = 0;
    // Just after Play or Pause, keep showing what was asked for.
    let shown = now < heldUntil ? { ...next, playing: youtube.playing } : next;
    // Just after a jump, keep showing the spot until the player gets there.
    if (now < seekHeldUntil && Math.abs(next.time - seekTarget) > 2) shown = { ...shown, time: seekTarget };
    youtube = shown;
    showState();
  };
  /** The Live preview's muted copy, as it last said, and whether its clock
   * moved since the report before. */
  let preview: (YoutubeState & { at: number; moving: boolean }) | null = null;
  /** The sanctuary screen's player, as it last said. */
  let screenWas: YoutubeState | null = null;
  /** Whether a clock moved on between two reports. While YouTube shows an
   * ad (or is still loading) the video's own clock stands still. */
  const moved = (was: YoutubeState | null, now: YoutubeState) =>
    !!was && now.time > was.time + 0.05 && now.time - was.time < 5;
  /** When the preview was last nudged back in step. */
  let nudgedAt = 0;
  /** Brings the preview's copy back in step with the sanctuary screen: the
   * same spot (within two seconds) and the same play or pause. */
  const keepPreviewInStep = (screen: YoutubeState, screenMoving: boolean) => {
    const now = Date.now();
    if (!preview || now - preview.at > 3000) return;
    // During an ad or while loading, on either screen, wait: the clocks stand
    // still, and a jump would fight the ad.
    if (screen.playing && !screenMoving) return;
    if (preview.playing && !preview.moving) return;
    // Both were just told the same thing; give them time to follow.
    if (now < heldUntil || now < seekHeldUntil || now - nudgedAt < 3000) return;
    if (screen.duration <= 0 || preview.duration <= 0) return;
    let nudged = false;
    if (!screen.ended && Math.abs(preview.time - screen.time) > 2) {
      livePreview.youtubeOnly({ action: "seek", seconds: screen.time });
      nudged = true;
    }
    if (!screen.ended && preview.playing !== screen.playing) {
      livePreview.youtubeOnly({ action: screen.playing ? "play" : "pause" });
      nudged = true;
    }
    if (nudged) nudgedAt = now;
  };
  void listen<YoutubeState>("youtube-state", (event) => {
    if (!youtube) return;
    fromScreen = true;
    take(event.payload, true);
    const screenMoving = moved(screenWas, event.payload);
    screenWas = event.payload;
    keepPreviewInStep(event.payload, screenMoving);
  });
  window.addEventListener("message", (event) => {
    const frame = livePreview.youtubeFrame();
    if (!youtube || !frame || event.source !== frame.contentWindow) return;
    const d = event.data as Partial<YoutubeState> & { remnant?: string };
    if (d?.remnant !== "youtube-state") return;
    const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
    const state = { time: num(d.time), duration: num(d.duration), playing: d.playing === true, ended: d.ended === true };
    preview = { ...state, at: Date.now(), moving: moved(preview, state) };
    // The sanctuary screen's own clock, once it reports, is the one shown.
    if (!fromScreen) take(state, false);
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
        fromScreen = false;
        heldUntil = 0;
        seekHeldUntil = 0;
        preview = null;
        screenWas = null;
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
