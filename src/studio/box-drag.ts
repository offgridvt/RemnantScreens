// Moving and resizing a box with the pointer in the slide editors: the
// default slide layout, the slide template formats, and the freeform
// editor's layers and default slide parts all use these, so dragging works
// the same way everywhere and a fix to it is made once.

/** How close (in screen dots) a dragged box comes to the middle before it snaps there. */
export const SNAP = 16;

/** Where a box `size` long goes so its middle is the middle of `whole`. */
export const centered = (size: number, whole: number) => Math.round((whole - size) / 2);

/** `pos` moved to the middle when the box's middle is within SNAP of it. */
export function snapToMiddle(pos: number, size: number, whole: number): { pos: number; snapped: boolean } {
  const mid = centered(size, whole);
  return Math.abs(pos - mid) <= SNAP ? { pos: mid, snapped: true } : { pos, snapped: false };
}

/** The two lines that show a box has snapped to the middle of the screen. */
export interface Guides {
  x: HTMLElement;
  y: HTMLElement;
}

/**
 * A box at `x`, `y` and `width` by `height` snapped to the middle of a
 * `stageWidth` by `stageHeight` screen when it is near it, showing a guide
 * line for each way it snapped.
 */
export function snapBox(
  guides: Guides,
  x: number,
  y: number,
  width: number,
  height: number,
  stageWidth: number,
  stageHeight: number,
): { x: number; y: number } {
  const across = snapToMiddle(x, width, stageWidth);
  const down = snapToMiddle(y, height, stageHeight);
  guides.x.hidden = !across.snapped;
  guides.y.hidden = !down.snapped;
  return { x: across.pos, y: down.pos };
}

/**
 * Follows the pointer pressed in `e` until it is let go: `move` gets how far
 * it has gone, in screen dots (the editor's preview is drawn at `scale`),
 * and `end` is called once when it is let go or the system takes it away.
 * The guide lines are hidden at the end.
 */
export function followPointer(
  e: PointerEvent,
  scale: number,
  guides: Guides,
  move: (dx: number, dy: number) => void,
  end: () => void,
) {
  e.preventDefault();
  e.stopPropagation();
  const sx = e.clientX;
  const sy = e.clientY;
  const target = e.currentTarget as HTMLElement;
  target.setPointerCapture(e.pointerId);
  const onMove = (m: PointerEvent) => move((m.clientX - sx) / scale, (m.clientY - sy) / scale);
  const onUp = () => {
    guides.x.hidden = true;
    guides.y.hidden = true;
    target.removeEventListener("pointermove", onMove);
    target.removeEventListener("pointerup", onUp);
    target.removeEventListener("pointercancel", onUp);
    end();
  };
  target.addEventListener("pointermove", onMove);
  target.addEventListener("pointerup", onUp);
  target.addEventListener("pointercancel", onUp);
}
