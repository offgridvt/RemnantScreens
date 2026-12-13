// Drag and drop inside the studio window, with pointer events rather than
// HTML drag and drop (which each system's web view handles differently, and
// which Tauri's file-drop handling can swallow on Windows).
//
// A drag starts once the pointer has moved a few pixels with the button
// held, so a plain click still works. A small label follows the pointer.
// On release, the nearest element under the pointer that was registered
// with `dropTarget` gets the payload; the click that would follow the
// release is swallowed. Escape cancels a drag.

import type { ItemRef } from "../shared/api";

/** What is being dragged: a library item, or a schedule entry (by index). */
export type DragPayload = { kind: "item"; item: ItemRef; label: string } | { kind: "entry"; index: number; label: string };

/** Where on the target the pointer was let go: its top or bottom half. */
export type DropHalf = "top" | "bottom";

type DropHandler = (payload: DragPayload, half: DropHalf) => void;
type AcceptTest = (payload: DragPayload) => boolean;

const handlers = new WeakMap<HTMLElement, { drop: DropHandler; accepts: AcceptTest }>();
const START_DISTANCE = 6;

let current: { payload: DragPayload; ghost: HTMLElement; over: HTMLElement | null } | null = null;

/** True while something is being dragged. */
export function dragging(): boolean {
  return current !== null;
}

/** Makes `el` draggable. `payload` is read when the drag starts. */
export function draggable(el: HTMLElement, payload: () => DragPayload | null): HTMLElement {
  el.classList.add("draggable");
  el.addEventListener("pointerdown", (down: PointerEvent) => {
    if (down.button !== 0) return;
    // Text boxes and buttons inside keep their own pointer handling.
    const t = down.target as HTMLElement;
    if (t !== el && t.closest("input, textarea, select, button")) return;
    const startX = down.clientX;
    const startY = down.clientY;
    const move = (e: PointerEvent) => {
      if (!current) {
        if (Math.hypot(e.clientX - startX, e.clientY - startY) < START_DISTANCE) return;
        const p = payload();
        if (!p) return stop();
        const ghost = document.createElement("div");
        ghost.className = "drag-ghost";
        ghost.textContent = p.label;
        document.body.append(ghost);
        current = { payload: p, ghost, over: null };
        document.body.classList.add("is-dragging");
      }
      current.ghost.style.left = `${e.clientX + 12}px`;
      current.ghost.style.top = `${e.clientY + 8}px`;
      highlight(targetAt(e.clientX, e.clientY, current.payload), e.clientY);
    };
    const up = (e: PointerEvent) => {
      if (current) {
        const target = targetAt(e.clientX, e.clientY, current.payload);
        const dropped = current.payload;
        finish();
        if (target) {
          const rect = target.getBoundingClientRect();
          const half: DropHalf = e.clientY < rect.top + rect.height / 2 ? "top" : "bottom";
          handlers.get(target)!.drop(dropped, half);
        }
        // The click that follows a drag is not a click.
        window.addEventListener("click", swallow, { capture: true, once: true });
        setTimeout(() => window.removeEventListener("click", swallow, { capture: true }), 0);
      }
      stop();
    };
    const cancel = (e: KeyboardEvent) => {
      if (e.key === "Escape" && current) {
        e.stopPropagation();
        e.preventDefault();
        finish();
        stop();
      }
    };
    const stop = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("keydown", cancel, { capture: true });
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("keydown", cancel, { capture: true });
  });
  return el;
}

/** Lets `el` take drops that `accepts` agrees to. */
export function dropTarget(el: HTMLElement, drop: DropHandler, accepts: AcceptTest = () => true): HTMLElement {
  handlers.set(el, { drop, accepts });
  el.classList.add("drop-target");
  return el;
}

function swallow(e: Event) {
  e.stopPropagation();
  e.preventDefault();
}

function targetAt(x: number, y: number, payload: DragPayload): HTMLElement | null {
  let node = document.elementFromPoint(x, y) as HTMLElement | null;
  while (node) {
    const found = handlers.get(node);
    if (found) return found.accepts(payload) ? node : null;
    node = node.parentElement;
  }
  return null;
}

function highlight(target: HTMLElement | null, y: number) {
  if (!current) return;
  if (current.over && current.over !== target) current.over.classList.remove("drop-over", "drop-top", "drop-bottom");
  current.over = target;
  if (target) {
    const rect = target.getBoundingClientRect();
    const top = y < rect.top + rect.height / 2;
    target.classList.add("drop-over");
    target.classList.toggle("drop-top", top);
    target.classList.toggle("drop-bottom", !top);
  }
}

function finish() {
  if (!current) return;
  current.ghost.remove();
  current.over?.classList.remove("drop-over", "drop-top", "drop-bottom");
  document.body.classList.remove("is-dragging");
  current = null;
}
