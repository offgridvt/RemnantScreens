// The YouTube player page's script (see youtube.rs). It passes the studio's
// video controls (play, pause, restart, a spot to go to, volume, captions), which the sanctuary window (or the studio's Live preview)
// sends here, to YouTube's player, and sends back how far the video has
// got, so the studio can show it under the Live preview. It talks only to
// the window that holds this page and to YouTube's own player.
(function () {
  "use strict";
  var YT = "https://www.youtube-nocookie.com";
  var frame = document.querySelector("iframe");
  if (!frame) return;
  var state = { time: 0, duration: 0, playerState: -1 };
  var volume = null;
  // Captions start off, as the studio's Captions button does, and are put
  // back the way the button says whenever the video starts playing again
  // (YouTube may bring them back after a pause).
  var captions = false;
  // What the operator last asked for, "play" or "pause", kept until the
  // next press. YouTube can miss a command (while it is still starting, is
  // buffering or is showing an ad), so it is sent again until the player
  // follows, and again whenever the player later starts or stops against
  // it (after an ad, for one).
  var wanted = null;
  var wantedAt = 0;
  var nudgeTimer = null;
  // The studio's Live preview plays a muted copy (mute=1); it never takes
  // the volume.
  var muted = /[?&]mute=1(&|$)/.test(location.search);

  function command(func, args) {
    if (!frame.contentWindow) return;
    frame.contentWindow.postMessage(JSON.stringify({ event: "command", func: func, args: args || [] }), YT);
  }

  function listen() {
    if (frame.contentWindow) frame.contentWindow.postMessage(JSON.stringify({ event: "listening", id: 1, channel: "widget" }), YT);
  }

  // The language to ask YouTube's captions for: the computer's own
  // (such as "en" from "en-US"), or English.
  var lang = (function () {
    var l = String((navigator.language || "en")).slice(0, 2).toLowerCase();
    return /^[a-z]{2}$/.test(l) ? l : "en";
  })();
  var captionTimers = [];

  function setCaptions(on) {
    captions = on;
    applyCaptions(true);
  }

  // Asks for a caption track by name. YouTube remembers a viewer's "off"
  // (and an empty track turns them off for good), so turning them on has
  // to pick a track again rather than only load the captions.
  function pickTrack() {
    if (captions) command("setOption", ["captions", "track", { languageCode: lang }]);
  }

  // Puts the captions the way the studio's button says. `full` also has
  // YouTube load the caption track again when turning them on.
  function applyCaptions(full) {
    captionTimers.forEach(clearTimeout);
    captionTimers = [];
    if (captions) {
      command("loadModule", ["captions"]);
      if (full) command("setOption", ["captions", "reload", true]);
      pickTrack();
      // The captions load in the background; ask again once they have.
      captionTimers.push(setTimeout(pickTrack, 600), setTimeout(pickTrack, 1500));
    } else {
      // An empty track turns them off for good; unloading the module alone
      // lets YouTube bring them back after a pause.
      command("setOption", ["captions", "track", {}]);
      command("unloadModule", ["captions"]);
    }
  }

  function isPlaying(playerState) {
    return playerState === 1 || playerState === 3;
  }

  // Whether the player is doing something other than what the operator
  // asked for: playing (or about to) after Pause, or stopped after Play.
  // An ended video is left alone.
  function against() {
    var ps = state.playerState;
    if (wanted === "pause") return isPlaying(ps);
    if (wanted === "play") return ps === 2 || ps === 5;
    return false;
  }

  function enforce() {
    if (wanted === "pause") command("pauseVideo");
    else if (wanted === "play") command("playVideo");
  }

  // Sends the wanted play or pause again every 0.7 seconds for the first
  // six seconds after a press. While the player is still starting (it
  // reports neither playing nor paused) a pause is sent anyway, since
  // YouTube may be about to start.
  function nudge() {
    if (!wanted || Date.now() - wantedAt > 6000) return;
    var ps = state.playerState;
    var settled = wanted === "pause" ? ps === 2 || ps === 0 : isPlaying(ps) || ps === 0;
    if (!settled) enforce();
    clearTimeout(nudgeTimer);
    nudgeTimer = setTimeout(nudge, 700);
  }

  function want(what) {
    wanted = what;
    wantedAt = Date.now();
    clearTimeout(nudgeTimer);
    nudgeTimer = setTimeout(nudge, 700);
  }

  function report() {
    window.parent.postMessage(
      {
        remnant: "youtube-state",
        time: state.time,
        duration: state.duration,
        playing: state.playerState === 1 || state.playerState === 3,
        ended: state.playerState === 0,
      },
      "*",
    );
  }

  frame.addEventListener("load", function () {
    listen();
    // YouTube answers "listening" only once it is ready; ask a few times.
    var tries = 0;
    var timer = setInterval(function () {
      tries += 1;
      if (state.duration > 0 || tries > 20) clearInterval(timer);
      else listen();
    }, 500);
  });

  window.addEventListener("message", function (event) {
    if (event.source === frame.contentWindow && event.origin === YT) {
      var data;
      try {
        data = typeof event.data === "string" ? JSON.parse(event.data) : event.data;
      } catch (e) {
        return;
      }
      if (!data || typeof data !== "object") return;
      if (data.event === "onReady") {
        if (muted) command("mute");
        else if (volume !== null) command("setVolume", [volume]);
        applyCaptions(captions);
        if (wanted === "pause") command("pauseVideo");
      }
      var info = data.info;
      if ((data.event === "infoDelivery" || data.event === "initialDelivery") && info && typeof info === "object") {
        if (typeof info.currentTime === "number") state.time = info.currentTime;
        if (typeof info.duration === "number") state.duration = info.duration;
        if (typeof info.playerState === "number") {
          var was = state.playerState;
          state.playerState = info.playerState;
          // Starting to play again: put the captions back as the button says.
          if (info.playerState === 1 && was !== 1) applyCaptions(false);
          // The player went against the operator's last press (it started
          // after an ad or while loading, say): put it back.
          if (info.playerState !== was && against()) enforce();
        }
        report();
      }
      return;
    }
    if (event.source !== window.parent) return;
    var c = event.data;
    if (!c || c.remnant !== "youtube-control" || typeof c.action !== "string") return;
    switch (c.action) {
      case "play":
        if (state.playerState === 0) command("seekTo", [0, true]);
        command("playVideo");
        want("play");
        break;
      case "pause":
        command("pauseVideo");
        want("pause");
        break;
      case "restart":
        command("seekTo", [0, true]);
        command("playVideo");
        want("play");
        break;
      case "volume":
        if (!muted && typeof c.percent === "number") {
          volume = Math.max(0, Math.min(100, Math.round(c.percent)));
          command("unMute");
          command("setVolume", [volume]);
        }
        break;
      case "captions":
        setCaptions(!!c.on);
        break;
      case "seek":
        if (typeof c.seconds === "number" && isFinite(c.seconds)) {
          var to = Math.max(0, c.seconds);
          if (state.duration > 0) to = Math.min(to, Math.max(0, state.duration - 0.5));
          command("seekTo", [to, true]);
          state.time = to;
          if (state.playerState === 0) state.playerState = 2;
          report();
        }
        break;
    }
  });
})();
