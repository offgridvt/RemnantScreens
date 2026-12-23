// Keyboard shortcuts (plan, "Keyboard shortcuts"). They act only while the
// studio window is in front, because the browser only sends key presses to
// the focused window, so typing in another app never changes the sanctuary
// screen. They are also ignored while typing in a text box.
//
// | Action                               | Keys                                   |
// | ------------------------------------ | -------------------------------------- |
// | Next slide                           | Right, Down, Space, Page Down          |
// | Previous slide                       | Left, Up, Page Up                      |
// | Next item in the schedule            | Shift+Right                            |
// | Previous item in the schedule        | Shift+Left                             |
// | Go live with the selected item       | Enter                                  |
// | Default slide                        | Esc (also while typing in a search), D |
// | Default slide's background only      | B                                      |
// | Clear text, keep background (toggle) | C                                      |
// | Jump to verse 1–9 of the live song   | 1–9                                    |
// | Find a hymn / look up a passage      | Ctrl/Cmd+F / Ctrl/Cmd+L (studio only)  |
// | Note for the service log (when on)   | N                                      |
//
// Keep docs/SHORTCUTS.md in step with this table.

import { ctx } from "./context";
import { isTyping } from "./dom";

export interface ShortcutHandlers {
  findHymn: () => void;
  findPassage: () => void;
  /** Opens the service log's note box (0.10.0). */
  note: () => void;
}

export function installShortcuts(handlers: ShortcutHandlers) {
  window.addEventListener("keydown", (e) => {
    // Esc goes back to the default slide (0.8.0; it showed Background only
    // before). It works even while typing in a search box, so the operator
    // can always reach it, but not while renaming, where Esc cancels the
    // rename. Dialogs and pickers keep Esc for themselves.
    if (e.key === "Escape" && !e.metaKey && !e.ctrlKey && !e.altKey && !e.repeat) {
      const target = e.target as HTMLElement | null;
      if (target?.classList?.contains("rename") || target instanceof HTMLTextAreaElement || target?.isContentEditable) return;
      e.preventDefault();
      void ctx.goDefaultSlide();
      return;
    }
    const mod = e.metaKey || e.ctrlKey;
    if (mod && !e.shiftKey && !e.altKey) {
      if (e.key.toLowerCase() === "f") {
        e.preventDefault();
        handlers.findHymn();
      } else if (e.key.toLowerCase() === "l") {
        e.preventDefault();
        handlers.findPassage();
      }
      return;
    }
    if (mod || e.altKey || isTyping(e.target) || e.repeat) return;
    // A focused button would also react to Space or Enter; take those keys
    // for the shortcuts instead.
    if (e.shiftKey && (e.key === "ArrowRight" || e.key === "ArrowLeft")) {
      e.preventDefault();
      void ctx.stepItem(e.key === "ArrowRight");
      return;
    }
    switch (e.key) {
      case "ArrowRight":
      case "ArrowDown":
      case " ":
      case "PageDown":
        if (e.shiftKey) return;
        e.preventDefault();
        void ctx.step(true);
        return;
      case "ArrowLeft":
      case "ArrowUp":
      case "PageUp":
        if (e.shiftKey) return;
        e.preventDefault();
        void ctx.step(false);
        return;
      case "Enter":
        e.preventDefault();
        void ctx.goLiveWithSelection();
        return;
    }
    const key = e.key.toLowerCase();
    if (key === "d") {
      e.preventDefault();
      void ctx.goDefaultSlide();
    } else if (key === "b") {
      e.preventDefault();
      void ctx.control({ kind: "defaultBackground" });
    } else if (key === "c") {
      e.preventDefault();
      void ctx.control({ kind: "clear", on: !ctx.live?.clear });
    } else if (key === "n" && ctx.overview?.features.serviceLog) {
      e.preventDefault();
      handlers.note();
    } else if (/^[1-9]$/.test(key)) {
      e.preventDefault();
      void ctx.goToVerse(Number(key));
    }
  });
}
