// Undo for the slide editors (0.9.0): the freeform editor (freeform sets,
// the announcement pages and the freeform sermon template) and Settings →
// Slide template formats. Each keeps its own short list of how things were
// before each change, so a logo or text box moved by accident can be put
// back. The list is emptied when the editor is closed.
//
// Ctrl+Z (Cmd+Z on a Mac) undoes too, except while typing in a text box,
// where it undoes the typing as usual.

/** How many changes an editor can undo. */
export const UNDO_STEPS = 5;

/** The last few states of something being edited, newest last. */
export class UndoHistory<T> {
  private steps: T[] = [];

  constructor(private readonly limit = UNDO_STEPS) {}

  /** Keeps `state`, how things were before a change; the oldest goes past the limit. */
  push(state: T) {
    this.steps.push(state);
    while (this.steps.length > this.limit) this.steps.shift();
  }

  /** The newest kept state, taken off the list. */
  pop(): T | undefined {
    return this.steps.pop();
  }

  clear() {
    this.steps = [];
  }

  get size(): number {
    return this.steps.length;
  }
}

/** True for a box that takes typed words, where Ctrl/Cmd+Z undoes the typing. */
export function isTextEntry(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable || target instanceof HTMLTextAreaElement) return true;
  return target instanceof HTMLInputElement && !["button", "checkbox", "radio", "range", "color", "file", "submit", "reset"].includes(target.type);
}

/** True when `e` is Ctrl+Z or Cmd+Z, with no Shift or Alt. */
export function isUndoKey(e: KeyboardEvent): boolean {
  return (e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "z";
}

const MAC = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

/** The Undo shortcut as this computer writes it. */
export const UNDO_KEYS = MAC ? "Cmd+Z" : "Ctrl+Z";

/** The Undo button's tooltip: how many changes it can undo. */
export function undoTitle(count: number): string {
  if (count === 0) return `Nothing to undo yet. Undo puts back up to the last ${UNDO_STEPS} changes (${UNDO_KEYS}).`;
  return `Undo the last change (${UNDO_KEYS}). ${count === 1 ? "1 change" : `${count} changes`} can be undone.`;
}

/**
 * Calls `undo` when Ctrl/Cmd+Z is pressed while `active()` says the editor
 * is showing and the focus isn't in a text box. Installed once per editor.
 */
export function onUndoKey(active: () => boolean, undo: () => void) {
  window.addEventListener("keydown", (e) => {
    if (!isUndoKey(e) || e.repeat || !active() || isTextEntry(e.target)) return;
    e.preventDefault();
    undo();
  });
}
