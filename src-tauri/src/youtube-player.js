// The YouTube player page's script (see youtube.rs). It passes the studio's
// video controls, which the sanctuary window (or the studio's Live preview)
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
  var captions = null;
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

  function setCaptions(on) {
    captions = on;
    if (on) {
      command("loadModule", ["captions"]);
      command("setOption", ["captions", "reload", true]);
    } else {
      command("unloadModule", ["captions"]);
    }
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
        if (captions !== null) setCaptions(captions);
      }
      var info = data.info;
      if ((data.event === "infoDelivery" || data.event === "initialDelivery") && info && typeof info === "object") {
        if (typeof info.currentTime === "number") state.time = info.currentTime;
        if (typeof info.duration === "number") state.duration = info.duration;
        if (typeof info.playerState === "number") state.playerState = info.playerState;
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
        break;
      case "pause":
        command("pauseVideo");
        break;
      case "restart":
        command("seekTo", [0, true]);
        command("playVideo");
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
    }
  });
})();
