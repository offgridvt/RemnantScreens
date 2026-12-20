// The YouTube player page's script (see youtube.rs). It passes the studio's
// video controls (play, pause, restart, a spot to go to, volume, captions),
// which the sanctuary window sends here, to YouTube's player, and sends back
// how far the video has got and what was last asked for, so the studio can
// show both under the Live preview. It talks only to the window that holds
// this page and to YouTube's own player.
//
// This page is the one place that makes a press stick: the studio shows
// what it reports and keeps no timers of its own.
(function () {
  "use strict";
  var YT = "https://www.youtube-nocookie.com";
  var frame = document.querySelector("iframe");
  if (!frame) return;
  var state = { time: 0, duration: 0, playerState: -1 };
  var volume = null;
  // Captions start off, as the studio's Captions button does.
  var captions = false;
  // What the operator last asked for, "play" or "pause", kept until the
  // next press. YouTube can miss a command (while it is still starting, is
  // buffering or is showing an ad), so it is sent again until the player
  // follows, and again whenever the player later starts or stops against
  // it (after an ad, for one).
  var wanted = null;
  var wantedAt = 0;
  var nudgeTimer = null;
  // Just after a jump, the spot asked for, reported until the player gets
  // there, so the studio's slider doesn't spring back.
  var seekTarget = null;
  var seekAt = 0;
  var HOLD_MS = 6000;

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
    var l = String(navigator.language || "en").slice(0, 2).toLowerCase();
    return /^[a-z]{2}$/.test(l) ? l : "en";
  })();
  var captionTimer = null;

  // Puts the captions the way the studio's button says. Called when the
  // player is ready, when the button is pressed and whenever the video
  // starts playing (YouTube may bring captions back, or drop them, after a
  // pause). YouTube remembers a viewer's "off", so turning them on picks a
  // track by name; the track loads in the background, so it is asked for
  // once more a moment later.
  function applyCaptions() {
    clearTimeout(captionTimer);
    if (captions) {
      command("loadModule", ["captions"]);
      command("setOption", ["captions", "track", { languageCode: lang }]);
      captionTimer = setTimeout(function () {
        if (captions) command("setOption", ["captions", "track", { languageCode: lang }]);
      }, 1000);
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
    if (!wanted || Date.now() - wantedAt > HOLD_MS) return;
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
    report(true);
  }

  // Reports are sent when something the studio shows changes, and at most
  // about twice a second for the clock alone.
  var lastSent = null;
  var lastSentAt = 0;
  function report(now) {
    var time = state.time;
    if (seekTarget !== null) {
      if (Math.abs(time - seekTarget) <= 2 || Date.now() - seekAt > HOLD_MS) seekTarget = null;
      else time = seekTarget;
    }
    var next = {
      remnant: "youtube-state",
      time: time,
      duration: state.duration,
      playing: isPlaying(state.playerState),
      ended: state.playerState === 0,
      wanted: wanted,
    };
    var was = lastSent;
    var same =
      was &&
      was.duration === next.duration &&
      was.playing === next.playing &&
      was.ended === next.ended &&
      was.wanted === next.wanted;
    if (same && (Math.floor(was.time) === Math.floor(next.time) || (!now && Date.now() - lastSentAt < 450))) return;
    lastSent = next;
    lastSentAt = Date.now();
    window.parent.postMessage(next, "*");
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
        if (volume !== null) command("setVolume", [volume]);
        applyCaptions();
        enforce();
      }
      var info = data.info;
      if ((data.event === "infoDelivery" || data.event === "initialDelivery") && info && typeof info === "object") {
        if (typeof info.currentTime === "number") state.time = info.currentTime;
        if (typeof info.duration === "number") state.duration = info.duration;
        if (typeof info.playerState === "number") {
          var was = state.playerState;
          state.playerState = info.playerState;
          // Starting to play again: put the captions back as the button says.
          if (info.playerState === 1 && was !== 1) applyCaptions();
          // The player went against the operator's last press (it started
          // after an ad or while loading, say): put it back.
          if (info.playerState !== was && against()) enforce();
        }
        report(false);
      }
      return;
    }
    if (event.source !== window.parent) return;
    var c = event.data;
    if (!c || c.remnant !== "youtube-control" || typeof c.action !== "string") return;
    switch (c.action) {
      // Sent once by the stage when this page has loaded: the volume,
      // captions and play or pause the operator has set so far.
      case "start":
        if (typeof c.percent === "number") volume = Math.max(0, Math.min(100, Math.round(c.percent)));
        captions = !!c.captions;
        if (c.paused) want("pause");
        if (volume !== null) command("setVolume", [volume]);
        applyCaptions();
        enforce();
        break;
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
        if (typeof c.percent === "number") {
          volume = Math.max(0, Math.min(100, Math.round(c.percent)));
          command("unMute");
          command("setVolume", [volume]);
        }
        break;
      case "captions":
        captions = !!c.on;
        applyCaptions();
        break;
      case "seek":
        if (typeof c.seconds === "number" && isFinite(c.seconds)) {
          var to = Math.max(0, c.seconds);
          if (state.duration > 0) to = Math.min(to, Math.max(0, state.duration - 0.5));
          command("seekTo", [to, true]);
          seekTarget = to;
          seekAt = Date.now();
          if (state.playerState === 0) state.playerState = 2;
          report(true);
        }
        break;
    }
  });
})();
