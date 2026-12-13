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
// | Default slide                        | D                                      |
// | Default slide's background only      | Esc (also while typing in a search)    |
// | Clear text, keep background (toggle) | C                                      |
// | Jump to verse 1–9 of the live song   | 1–9                                    |
// | Find a hymn / look up a passage      | Ctrl/Cmd+F / Ctrl/Cmd+L (studio only)  |
//
// Keep docs/SHORTCUTS.md in step with this table.

import { ctx } from "./context";
import { isTyping } from "./dom";

export interface ShortcutHandlers {
  findHymn: () => void;
  findPassage: () => void;
}

export function installShortcuts(handlers: ShortcutHandlers) {
  window.addEventListener("keydown", (e) => {
    // Esc clears the screen to the default slide's background.
    // It works even while typing in a search box, so the operator can always
    // reach it, but not while renaming, where Esc cancels the rename.
    if (e.key === "Escape" && !e.metaKey && !e.ctrlKey && !e.altKey && !e.repeat) {
      const target = e.target as HTMLElement | null;
      if (target?.classList?.contains("rename") || target instanceof HTMLTextAreaElement || target?.isContentEditable) return;
      e.preventDefault();
      void ctx.control({ kind: "defaultBackground" });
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
    } else if (key === "c") {
      e.preventDefault();
      void ctx.control({ kind: "clear", on: !ctx.live?.clear });
    } else if (/^[1-9]$/.test(key)) {
      e.preventDefault();
      void ctx.goToVerse(Number(key));
    }
  });
}
