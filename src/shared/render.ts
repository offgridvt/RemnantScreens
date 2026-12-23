// Draws OutputContent onto a 1920 × 1080 stage that is scaled to fit its
// host. The sanctuary window and the studio's Live and Next previews all use
// this, so the previews always match the screen.
//
// A slide has two layers: the background (a picture or video) and the text.
// When the next slide has the same background, the background element is
// kept, so a moving background plays straight through a song, and only the
// text changes (plan: "Song background plays through").

import { convertFileSrc } from "@tauri-apps/api/core";
import { RED_MARK } from "./api";
import type {
  BackgroundTone,
  BoxPlace,
  DefaultLayout,
  FreeformPage,
  Layer,
  MediaEvent,
  OutputContent,
  PageBackground,
  ScreenShape,
  SlideBase,
  SlideStyle,
  TextLook,
  TextPlace,
  TextShadow,
  Transition,
} from "./api";
import { drawRich } from "./rich";
import "./slide.css";

/** The 16:9 stage that pages, templates and layouts are designed on. */
export const STAGE_WIDTH = 1920;
export const STAGE_HEIGHT = 1080;

/** The stage's width for each screen shape (0.10.0); the height is always
 * 1080, so text sizes in stage pixels mean the same on every shape. Keep in
 * step with remnant_core::look::ScreenShape::stage_width. */
export function stageWidthFor(shape: ScreenShape | undefined): number {
  return shape === "16:10" ? 1728 : shape === "4:3" ? 1440 : STAGE_WIDTH;
}
/** 30 pt on the 1920 × 1080 stage. Slide text is never drawn smaller. */
export const MIN_TEXT_PX = 40;
/** The smallest size the operator may choose on purpose (12 pt), which the
 * engine allows only for a size they fixed; automatic sizes are never below
 * MIN_TEXT_PX. */
export const MIN_CHOSEN_PX = 16;

const VIDEO_EXTENSIONS = ["mp4", "m4v", "mov", "webm"];

export function isVideoPath(path: string): boolean {
  const ext = path.split(".").pop()?.toLowerCase() ?? "";
  return VIDEO_EXTENSIONS.includes(ext);
}

let fileUrlFor: (path: string) => string = convertFileSrc;
/** True on the remote control page: video backgrounds show one still picture. */
let stillVideos = false;

/** A file on this computer, as a URL the web view can load. */
export function fileUrl(path: string): string {
  return fileUrlFor(path);
}

/**
 * For the remote control page in a phone's browser: library files come from
 * the app's remote server, and background videos show a still picture
 * rather than streaming over Wi-Fi.
 */
export function useRemoteFiles(url: (path: string) => string) {
  fileUrlFor = url;
  stillVideos = true;
}

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text?: string) {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

function testPattern(shapeName: string): HTMLElement {
  const wrap = el("div", "slide-test");
  const bars = el("div", "slide-test-bars");
  for (const color of ["#fff", "#ff0", "#0ff", "#0f0", "#f0f", "#f00", "#00f", "#000"]) {
    const bar = el("div", "slide-test-bar");
    bar.style.background = color;
    bars.append(bar);
  }
  wrap.append(bars, el("div", "slide-test-circle"), el("div", "slide-test-label", `RemnantScreens test picture · ${shapeName}`));
  return wrap;
}

const HEX = /^#[0-9a-fA-F]{6}$/;

/**
 * The background layer: a picture, a video, or nothing (black). With a tone
 * (the season's photo, faded), the color goes behind and the photo is drawn
 * see-through on top of it; with no photo the color fills the screen.
 */
function background(path: string | undefined, preview: boolean, tone?: BackgroundTone): HTMLElement {
  const layer = el("div", "slide-layer slide-background");
  if (tone && HEX.test(tone.behind)) layer.style.background = tone.behind;
  const opacity = tone ? Math.max(0, Math.min(100, 100 - tone.fade)) / 100 : 1;
  if (!path || opacity === 0) return layer;
  const media = backgroundMedia(path, preview);
  if (opacity < 1) media.style.opacity = String(opacity);
  layer.append(media);
  return layer;
}

function backgroundMedia(path: string, preview: boolean): HTMLElement {
  if (isVideoPath(path)) {
    const video = el("video", "slide-background-media");
    if (stillVideos) {
      video.src = `${fileUrl(path)}#t=0.5`;
      video.preload = "metadata";
      video.muted = true;
      video.playsInline = true;
      return video;
    }
    video.src = fileUrl(path);
    video.autoplay = true;
    video.loop = true;
    video.muted = true; // backgrounds never make sound
    video.playsInline = true;
    if (preview) video.preload = "metadata";
    return video;
  }
  const img = el("img", "slide-background-media");
  img.src = fileUrl(path);
  img.alt = "";
  return img;
}

/** Tells two backgrounds apart by their tone too, so a new fade redraws. */
function toneKey(tone: BackgroundTone | undefined): string {
  return tone ? `|${tone.fade}|${tone.behind}` : "";
}

/**
 * A picture, video or page of a guest's slides, filling the stage. The
 * whole picture shows (black bars if its shape differs from the screen).
 */
function mediaLayer(
  content: Extract<OutputContent, { kind: "media" }>,
  play: boolean,
  muted: boolean,
  volume: number,
): HTMLElement {
  const layer = el("div", "slide-layer slide-background slide-media-layer");
  if (content.video) {
    const video = el("video", "slide-media");
    video.src = stillVideos ? `${fileUrl(content.path)}#t=0.5` : fileUrl(content.path);
    video.playsInline = true;
    video.loop = false; // a video plays once and stops on its last frame
    video.muted = muted;
    video.volume = volume;
    video.preload = play ? "auto" : "metadata";
    if (play) {
      video.autoplay = true;
      video.play().catch(() => {
        // The operator can press Play in the studio window.
      });
    }
    layer.append(video);
  } else {
    const img = el("img", "slide-media");
    img.src = fileUrl(content.path);
    img.alt = "";
    layer.append(img);
  }
  return layer;
}

const SANS = '"Helvetica Neue", "Segoe UI", Arial, sans-serif';
const SERIF = 'Georgia, "Times New Roman", serif';
/** Top of the text area on the stage. Keep in step with `.slide-text`. */
const TEXT_TOP = 90;

/** The CSS font family for a text look. */
function familyOf(look: TextLook | undefined): string {
  if (look?.fontFile) return `"${fontFamily(look.fontFile)}", ${look.family === "serif" ? SERIF : SANS}`;
  return look?.family === "serif" ? SERIF : SANS;
}

/**
 * Adds a line's words to `node`. Words marked with RED_MARK (the words of
 * Jesus) go in a span of `redColor`, without the mark; with no color they
 * are shown plain.
 */
export function appendWords(node: HTMLElement, text: string, redColor?: string) {
  if (!text.includes(RED_MARK)) {
    node.append(text);
    return;
  }
  const color = redColor && /^#[0-9a-fA-F]{3}([0-9a-fA-F]{3})?$/.test(redColor) ? redColor : undefined;
  // Runs of red and plain words; the space between two red words is red.
  const runs: { red: boolean; text: string }[] = [];
  const add = (red: boolean, piece: string) => {
    const last = runs[runs.length - 1];
    if (last && last.red === red) last.text += piece;
    else runs.push({ red, text: piece });
  };
  let before = false;
  text.split(" ").forEach((word, i) => {
    const red = word.startsWith(RED_MARK);
    if (i > 0) add(before && red, " ");
    add(red, word.split(RED_MARK).join(""));
    before = red;
  });
  for (const run of runs) {
    if (run.red && color) {
      const span = el("span", "slide-red-letters", run.text);
      span.style.color = color;
      node.append(span);
    } else node.append(run.text);
  }
}

/** Text with the red letter marks taken out, for summaries. */
export function plainText(text: string): string {
  return text.split(RED_MARK).join("");
}

/** Applies font, color and alignment to a text layer. */
function applyTextLook(layer: HTMLElement, body: HTMLElement | null, look: TextLook | undefined) {
  if (!look) return;
  layer.style.fontFamily = familyOf(look);
  if (/^#[0-9a-fA-F]{3}([0-9a-fA-F]{3})?$/.test(look.color)) layer.style.color = look.color;
  layer.style.fontStyle = look.italic ? "italic" : "normal";
  if (!look.shadow) layer.classList.add("no-shadow");
  if (body) {
    body.style.fontWeight = look.bold ? "700" : "400";
    body.style.textAlign = look.align;
    body.style.alignItems = { left: "flex-start", center: "center", right: "flex-end" }[look.align];
    body.style.justifyContent = { top: "flex-start", middle: "center", bottom: "flex-end" }[look.vertical];
  }
}

/** The text layer for a text slide. */
function textLayer(content: Extract<OutputContent, { kind: "text" }>): HTMLElement {
  const layer = el("div", "slide-layer slide-foreground");
  const look = content.textLook;
  let body: HTMLElement | null = null;
  // The song's title, the hymn number and the Bible reference follow the
  // size of the words (0.10.0) and their color (the layer's), so they
  // change with Text formatting like the words do.
  const textSize = Math.max(content.size, MIN_CHOSEN_PX);
  const small = `${Math.max(MIN_TEXT_PX, Math.round(textSize * 0.65))}px`;
  if (content.heading) {
    const heading = el("div", "slide-heading", content.heading.text);
    // No larger than the size the title was fitted at, so it keeps to the
    // room the slide left for it.
    heading.style.fontSize = `${Math.max(Math.min(content.heading.size, textSize), MIN_CHOSEN_PX)}px`;
    heading.style.textAlign = look?.align ?? "center";
    layer.append(heading);
  }
  if (content.lines.length > 0) {
    body = el("div", "slide-text");
    body.style.fontSize = `${Math.max(content.size, MIN_CHOSEN_PX)}px`;
    if (content.heading) body.style.top = `${TEXT_TOP + content.heading.space}px`;
    for (const line of content.lines) {
      const row = el("div", "slide-line");
      if (line.verse !== undefined) {
        // Bible verse numbers are small and raised, like in a printed Bible.
        row.append(el("sup", "slide-verse-number", line.verse));
      }
      // A blank line still takes up a line's height.
      if (line.text === "") row.append(" ");
      else appendWords(row, line.text, look?.redColor);
      body.append(row);
    }
    layer.append(body);
  }
  if (content.corner) {
    const corner = el("div", `slide-corner ${spotClass(look?.cornerSpot ?? "topRight")}`, content.corner);
    corner.style.fontSize = small;
    layer.append(corner);
  }
  if (content.footer) {
    const spot = look?.footerSpot ?? "bottomCenter";
    // A Bible version's copyright line sits under the reference (0.10.0).
    const lift = content.credit && spot.startsWith("bottom") ? " above-credit" : "";
    const footer = el("div", `slide-footer ${spotClass(spot)}${lift}`, content.footer);
    footer.style.fontSize = small;
    layer.append(footer);
  }
  if (content.credit) layer.append(el("div", "slide-credit", content.credit));
  applyTextLook(layer, body, look);
  return layer;
}

/** Loads the church's font file once and returns the CSS family name for it. */
const loadedFonts = new Map<string, string>();
/** The CSS family name for a font file (full path), loading it once. */
export function fontFamily(path: string): string {
  let family = loadedFonts.get(path);
  if (!family) {
    family = `church-font-${loadedFonts.size + 1}`;
    loadedFonts.set(path, family);
    const face = new FontFace(family, `url("${fileUrl(path)}")`);
    document.fonts.add(face);
    // A font that fails to load falls back to the normal slide font.
    face.load().catch(() => {});
  }
  return family;
}

/** A freeform page's background: one color, or a picture or video. */
function pageBackground(bg: PageBackground, preview: boolean): HTMLElement {
  if (bg.kind === "file") return background(bg.path, preview, bg.tone);
  const layer = background(undefined, preview);
  // "usual" and "defaultSlide" are turned into a file or color by the app
  // before they are shown; black if not.
  if (bg.kind === "color" && HEX.test(bg.color)) layer.style.background = bg.color;
  return layer;
}

function pageBackgroundKey(bg: PageBackground): string {
  if (bg.kind === "file") return `free-file:${bg.path}${toneKey(bg.tone)}`;
  return bg.kind === "color" ? `free-color:${bg.color}` : `free-${bg.kind}`;
}

/**
 * The layers of a freeform page, each placed on the stage, first at the
 * back. A YouTube layer plays on the sanctuary screen only; previews show
 * a box in its place (the Live preview's, `playVideos`, says where it
 * plays).
 */
function freeformLayer(page: FreeformPage, preview: boolean, playVideos = !preview): HTMLElement {
  const layer = el("div", "slide-layer slide-foreground freeform");
  // A page built on the default slide shows its parts first, behind the layers.
  if (page.base?.shown) {
    const base = el("div", "slide-layer free-base");
    drawDefaultSlide(base, page.base.shown, page.base);
    layer.append(base);
  }
  for (const l of page.layers) layer.append(freeformItem(l, preview, playVideos));
  return layer;
}

/** What the stage sends a YouTube player page: a video control, or, once
 * the page has loaded, everything set so far. */
type YoutubeControl =
  | MediaEvent["control"]
  | { action: "start"; percent: number; captions: boolean; paused: boolean };

/** The app's own YouTube player page on this computer (see youtube.rs). */
const LOCAL_PLAYER = /^http:\/\/127\.0\.0\.1:\d+\/youtube\?/;

/** A left edge or width on the 16:9 design stage, moved in proportion on a
 * narrower screen (the stage sets --sx, its width over 1920). */
function across(px: number): string {
  return `calc(${px}px * var(--sx, 1))`;
}

export function freeformItem(l: Layer, preview: boolean, playVideos = !preview): HTMLElement {
  const box = el("div", `free-layer free-${l.kind}`);
  Object.assign(box.style, {
    left: across(l.x),
    top: `${l.y}px`,
    width: across(l.width),
    height: `${l.height}px`,
    opacity: String(Math.max(0, Math.min(100, l.opacity)) / 100),
  });
  switch (l.kind) {
    case "text": {
      const text = el("div", `free-text align-${l.align}`);
      drawRich(text, l.text);
      box.style.alignItems = l.vertical === "top" ? "flex-start" : l.vertical === "bottom" ? "flex-end" : "center";
      Object.assign(text.style, {
        fontSize: `${l.size}px`,
        color: /^#[0-9a-fA-F]{6}$/.test(l.color) ? l.color : "#ffffff",
        fontWeight: l.bold ? "700" : "400",
        fontStyle: l.italic ? "italic" : "normal",
        textAlign: l.align,
        fontFamily:
          l.font.kind === "file"
            ? `"${fontFamily(l.font.path)}", ${SANS}`
            : l.font.kind === "serif"
              ? SERIF
              : SANS,
      });
      if (!l.shadow) box.classList.add("no-shadow");
      box.append(text);
      break;
    }
    case "picture": {
      if (l.path) {
        const img = el("img", "free-picture");
        img.src = fileUrl(l.path);
        img.alt = "";
        box.append(img);
      }
      break;
    }
    case "shape": {
      const color = /^#[0-9a-fA-F]{6}$/.test(l.color) ? l.color : "#ffffff";
      const shape = el("div", `free-shape-${l.shape}`);
      shape.style.background = color;
      box.append(shape);
      break;
    }
    case "youtube": {
      // Only the sanctuary screen plays it, from the app's own player page,
      // which gives YouTube the Referer it needs (a page from tauri:// sends
      // none, and YouTube then shows Error 153). Previews show a box; the
      // Live preview's says where it plays, and its clock and controls are
      // under it. With no player page (it couldn't start) the sanctuary
      // screen shows nothing there, and the studio says why.
      if (preview || !l.videoId) {
        const words = !l.videoId
          ? l.url
            ? "Not a YouTube link"
            : "Paste a YouTube link"
          : playVideos
            ? LOCAL_PLAYER.test(l.player ?? "")
              ? "YouTube video · playing on the sanctuary screen"
              : "YouTube can't play on this computer right now"
            : "YouTube video";
        box.append(el("div", "free-youtube-placeholder", words));
      } else if (LOCAL_PLAYER.test(l.player ?? "")) {
        const frame = el("iframe", "free-youtube-frame");
        frame.src = l.player!;
        frame.allow = "autoplay; encrypted-media; picture-in-picture; fullscreen";
        frame.referrerPolicy = "strict-origin-when-cross-origin";
        frame.title = "YouTube video";
        // The studio's volume, captions and play or pause reach the video
        // once it loads (see Stage and the player page's script).
        frame.addEventListener("load", () => frame.dispatchEvent(new CustomEvent("remnant-youtube-loaded", { bubbles: true })));
        box.append(frame);
      }
      break;
    }
  }
  return box;
}

/**
 * The CSS filter that shades the default slide's words for a shadow choice.
 * It is a drop-shadow() filter, not a text-shadow, so a font's made-up bold
 * casts one shadow, not one for each time the letters are printed (see
 * slide.css). Shadows in a filter build on each other, so the outline is
 * four 2 px steps that together ring the letters, like the eight
 * text-shadows it replaces.
 */
export function shadowFilterCss(shadow: TextShadow | undefined): string {
  const kind = shadow?.kind ?? "soft";
  const hex = shadow && /^#[0-9a-fA-F]{6}$/.test(shadow.color) ? shadow.color : "#000000";
  const rgba = (a: number) =>
    `rgba(${parseInt(hex.slice(1, 3), 16)}, ${parseInt(hex.slice(3, 5), 16)}, ${parseInt(hex.slice(5, 7), 16)}, ${a})`;
  switch (kind) {
    case "none":
      return "none";
    case "strong":
      return `drop-shadow(0 3px 6px ${rgba(0.95)}) drop-shadow(0 0 24px ${rgba(0.85)})`;
    case "outline":
      return [
        `drop-shadow(2px 0 0 ${rgba(1)})`,
        `drop-shadow(-2px 0 0 ${rgba(1)})`,
        `drop-shadow(0 2px 0 ${rgba(1)})`,
        `drop-shadow(0 -2px 0 ${rgba(1)})`,
      ].join(" ");
    case "glow":
      return `drop-shadow(0 0 12px ${rgba(0.9)}) drop-shadow(0 0 28px ${rgba(0.7)})`;
    default:
      return `drop-shadow(0 2px 8px ${rgba(0.7)})`;
  }
}

/** The class that places a corner label or footer at one of six spots. */
function spotClass(spot: string): string {
  return `spot-${spot.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase())}`;
}

/** What the default slide shows: its logo, heading and the church's wording. */
interface DefaultSlideParts {
  heading: string;
  wording: string[];
  logo?: string;
  font?: string;
  color?: string;
  layout?: DefaultLayout;
  shadow?: TextShadow;
}

/** The default slide's overlay: logo, heading and the church's wording. */
function defaultSlideLayer(content: Extract<OutputContent, { kind: "defaultSlide" }>): HTMLElement {
  const layer = el("div", "slide-layer slide-foreground");
  drawDefaultSlide(layer, content);
  return layer;
}

type PartName = "logo" | "heading" | "wording";

/**
 * Draws the default slide's parts into `layer`. On a freeform page built on
 * the default slide, `parts` says which are hidden or moved. In the standard
 * centered column a hidden or moved part keeps its space (drawn see-through),
 * so the parts that follow Settings stay exactly where they are. Each part
 * that shows is marked with data-base-part so the editor can find it.
 */
export function drawDefaultSlide(layer: HTMLElement, d: DefaultSlideParts, parts?: SlideBase) {
  if (d.font) layer.style.fontFamily = `"${fontFamily(d.font)}", ${SANS}`;
  if (d.color && /^#[0-9a-fA-F]{3}([0-9a-fA-F]{3})?$/.test(d.color)) layer.style.color = d.color;
  layer.style.setProperty("--words-filter", shadowFilterCss(d.shadow));
  const state = (part: PartName) => parts?.[part] ?? { kind: "follow" as const };
  const logo = () => {
    const img = el("img", "default-slide-logo");
    img.src = fileUrl(d.logo!);
    img.alt = "";
    return img;
  };
  const placeBox = (node: HTMLElement, p: BoxPlace) => {
    node.classList.add("placed");
    Object.assign(node.style, { left: across(p.x), top: `${p.y}px`, width: across(p.width), height: `${p.height}px` });
    layer.append(node);
  };
  const placeText = (node: HTMLElement, p: TextPlace) => {
    node.classList.add("placed");
    Object.assign(node.style, {
      left: across(p.x),
      top: `${p.y}px`,
      width: across(p.width),
      fontSize: `${Math.max(p.size, MIN_CHOSEN_PX)}px`,
      textAlign: p.align,
    });
    layer.append(node);
  };
  const heading = () => el("div", "default-slide-heading", d.heading);
  const wordingBlock = () => {
    const block = el("div", "default-slide-wording-block");
    for (const line of d.wording) block.append(el("div", "default-slide-wording", line));
    return block;
  };
  const mark = (node: HTMLElement, part: PartName) => {
    node.dataset.basePart = part;
    return node;
  };

  // Parts that were moved go where the operator put them, whatever the layout.
  const moved = (part: PartName) => {
    const s = state(part);
    return s.kind === "moved" ? s.place : null;
  };
  const shown = (part: PartName) => state(part).kind === "follow";
  const logoMoved = moved("logo") as BoxPlace | null;
  const headingMoved = moved("heading") as TextPlace | null;
  const wordingMoved = moved("wording") as TextPlace | null;

  const layout = d.layout;
  if (layout) {
    // The church's own layout: each part is placed where it was put, in
    // stage pixels, at the sizes the operator chose (at least 12 pt; the engine checks).
    if (d.logo && (shown("logo") || logoMoved)) placeBox(mark(logo(), "logo"), logoMoved ?? layout.logo);
    if (d.heading && (shown("heading") || headingMoved)) placeText(mark(heading(), "heading"), headingMoved ?? layout.heading);
    if (d.wording.length > 0 && (shown("wording") || wordingMoved)) {
      placeText(mark(wordingBlock(), "wording"), wordingMoved ?? layout.wording);
    }
    return;
  }
  const box = el("div", "default-slide");
  const keepSpace = (node: HTMLElement, part: PartName) => {
    if (shown(part)) mark(node, part);
    else node.style.visibility = "hidden";
    return node;
  };
  if (d.logo) box.append(keepSpace(logo(), "logo"));
  if (d.heading) box.append(keepSpace(heading(), "heading"));
  for (const line of d.wording) box.append(keepSpace(el("div", "default-slide-wording", line), "wording"));
  layer.append(box);
  if (d.logo && logoMoved) placeBox(mark(logo(), "logo"), logoMoved);
  if (d.heading && headingMoved) placeText(mark(heading(), "heading"), headingMoved);
  if (d.wording.length > 0 && wordingMoved) placeText(mark(wordingBlock(), "wording"), wordingMoved);
}

/**
 * The engine sizes text with a table of Helvetica Bold widths. If the real
 * font turns out wider and the text overflows its box, shrink it a step at a
 * time, but never below 30 pt (40 px), and never below a smaller size the
 * operator chose on purpose.
 */
function shrinkToFit(layer: HTMLElement) {
  const body = layer.querySelector<HTMLElement>(".slide-text");
  if (!body) return;
  let size = parseFloat(body.style.fontSize);
  while (body.scrollHeight > body.clientHeight + 1 && size > MIN_TEXT_PX) {
    size = Math.max(MIN_TEXT_PX, size - 2);
    body.style.fontSize = `${size}px`;
  }
}

/**
 * On a screen narrower than 16:9, a freeform text box is narrower than it
 * was laid out, so its words can run onto more lines than fit. Shrink such
 * words a step at a time, never below 30 pt (40 px) or a smaller size the
 * operator chose.
 */
function shrinkFreeText(layer: HTMLElement) {
  for (const box of Array.from(layer.querySelectorAll<HTMLElement>(".free-layer.free-text"))) {
    const text = box.querySelector<HTMLElement>(".free-text");
    if (!text) continue;
    let size = parseFloat(text.style.fontSize);
    const floor = Math.min(size, MIN_TEXT_PX);
    while (text.scrollHeight > box.clientHeight + 1 && size > floor) {
      size = Math.max(floor, size - 2);
      text.style.fontSize = `${size}px`;
    }
  }
}

function styleOf(content: OutputContent): SlideStyle | null {
  return content.kind === "text" || content.kind === "defaultSlide" || content.kind === "media" || content.kind === "freeform"
    ? content.style
    : null;
}

const NO_TRANSITION: Transition = { kind: "cut", millis: 0 };

/** A stage inside `host` that keeps the screen's shape (16:9 unless set
 * otherwise) and scales to fit (letterboxed, never stretched). */
export class Stage {
  private readonly stage: HTMLElement;
  /** The screen's shape and the stage's width in px for it. */
  private shape: ScreenShape = "16:9";
  private width = STAGE_WIDTH;
  private bgLayer: HTMLElement | null = null;
  private bgKey: string | null = null;
  private fgLayer: HTMLElement | null = null;
  private generation = 0;
  /** Video volume, 0 to 1. */
  private volume = 1;
  /** Captions for a YouTube video, on or off; off until the operator turns
   * them on, as the studio's Captions button starts. */
  private captions = false;
  /** Whether the operator paused the YouTube video on the stage, so a
   * player that loads again (or late) stays paused. */
  private youtubePaused = false;
  /** The YouTube page on the stage, to keep it playing when sent again. */
  private youtubeKey: string | null = null;

  /**
   * `preview` stages (the studio's Live and Next) change instantly and keep
   * videos quiet; the sanctuary stage runs the transitions. `playVideos`
   * says whether a picked video starts playing: on the sanctuary screen and
   * the Live preview (muted) it does; in the Next preview it waits.
   */
  constructor(
    private readonly host: HTMLElement,
    private readonly preview = false,
    private readonly playVideos = !preview,
  ) {
    host.classList.add("stage-host");
    this.stage = el("div", "stage");
    this.stage.style.width = `${STAGE_WIDTH}px`;
    this.stage.style.height = `${STAGE_HEIGHT}px`;
    host.append(this.stage);
    this.stage.addEventListener("remnant-youtube-loaded", (e) => {
      // Everything set so far, in one message, for a player that loads
      // after the operator has already pressed something.
      this.youtubeControl(e.target as HTMLIFrameElement, {
        action: "start",
        percent: Math.round(this.volume * 100),
        captions: this.captions,
        paused: this.youtubePaused,
      });
    });
    this.resizes = new ResizeObserver(() => this.fit());
    this.resizes.observe(host);
    this.fit();
  }

  private readonly resizes: ResizeObserver;

  /** Lets go of a stage that is no longer needed: it stops watching its
   * host's size, and a video on it stops. */
  dispose() {
    this.resizes.disconnect();
    this.generation += 1;
    this.stage.replaceChildren();
    this.bgLayer = null;
    this.fgLayer = null;
  }

  /** Draws on a stage of another shape (0.10.0); the editors keep 16:9. */
  setShape(shape: ScreenShape | undefined) {
    const wanted = shape ?? "16:9";
    if (wanted === this.shape) return;
    this.shape = wanted;
    this.width = stageWidthFor(wanted);
    this.stage.style.width = `${this.width}px`;
    this.stage.style.setProperty("--sx", String(this.width / STAGE_WIDTH));
    this.stage.classList.toggle("narrow", this.width < STAGE_WIDTH);
    // Whatever is shown is drawn again at the new width.
    this.bgKey = null;
    this.fit();
  }

  private fit() {
    const scale = Math.min(this.host.clientWidth / this.width, this.host.clientHeight / STAGE_HEIGHT);
    const x = (this.host.clientWidth - this.width * scale) / 2;
    const y = (this.host.clientHeight - STAGE_HEIGHT * scale) / 2;
    this.stage.style.transform = `translate(${x}px, ${y}px) scale(${scale})`;
  }

  /** The video on the stage, if a video is showing. */
  video(): HTMLVideoElement | null {
    return this.bgLayer?.querySelector<HTMLVideoElement>("video.slide-media") ?? null;
  }

  /** The YouTube player on the stage, if a YouTube video is showing (the
   * newest one, during a transition). */
  youtubeFrame(): HTMLIFrameElement | null {
    const frames = this.stage.querySelectorAll<HTMLIFrameElement>("iframe.free-youtube-frame");
    return frames[frames.length - 1] ?? null;
  }

  /** Passes a control to the YouTube player page, which hands it to YouTube. */
  private youtubeControl(frame: HTMLIFrameElement, control: YoutubeControl) {
    let origin: string;
    try {
      origin = new URL(frame.src).origin;
    } catch {
      return;
    }
    // Only the app's own player page on this computer takes controls.
    if (!/^http:\/\/127\.0\.0\.1:\d+$/.test(origin)) return;
    frame.contentWindow?.postMessage({ remnant: "youtube-control", ...control }, origin);
  }

  /** Play, pause, restart, move or set the volume of the video on the
   * stage, or turn a YouTube video's captions on or off. */
  mediaControl(event: MediaEvent) {
    this.volume = Math.min(1, Math.max(0, event.volume / 100));
    const action = event.control.action;
    if (event.control.action === "captions") this.captions = event.control.on;
    if (action === "pause") this.youtubePaused = true;
    if (action === "play" || action === "restart") this.youtubePaused = false;
    // Each control goes to the player on its own (only the sanctuary
    // screen has one).
    const frame = this.youtubeFrame();
    if (frame) this.youtubeControl(frame, event.control);
    const video = this.video();
    if (!video) return;
    video.volume = this.volume;
    switch (event.control.action) {
      case "play":
        if (video.ended) video.currentTime = 0;
        video.play().catch(() => {});
        break;
      case "pause":
        video.pause();
        break;
      case "restart":
        video.currentTime = 0;
        video.play().catch(() => {});
        break;
      case "seek":
        if (Number.isFinite(event.control.seconds)) {
          const end = Number.isFinite(video.duration) ? video.duration : Infinity;
          video.currentTime = Math.min(Math.max(0, event.control.seconds), end);
        }
        break;
      case "volume":
      case "captions":
        break;
    }
  }

  /** Sets the volume for this and later videos (percent). */
  setVolume(percent: number) {
    this.mediaControl({ control: { action: "volume", percent }, volume: percent });
  }

  show(content: OutputContent) {
    // A YouTube page sent again unchanged (the studio draws the Live view
    // again after other changes) keeps playing where it is.
    const key = content.kind === "freeform" && content.page.layers.some((l) => l.kind === "youtube") ? JSON.stringify(content) : null;
    if (key !== null && key === this.youtubeKey && this.fgLayer) return;
    if (key !== this.youtubeKey) this.youtubePaused = false;
    this.youtubeKey = key;
    const generation = ++this.generation;
    const style = styleOf(content);
    const transition = this.preview ? NO_TRANSITION : (style?.transition ?? { kind: "fade", millis: 500 });
    const ms = transition.kind === "cut" ? 0 : transition.millis;

    // Work out the new layers.
    let newBgKey: string;
    let makeBg: () => HTMLElement;
    let fg: HTMLElement;
    switch (content.kind) {
      case "black":
        newBgKey = "";
        makeBg = () => background(undefined, this.preview);
        fg = el("div", "slide-layer slide-foreground");
        break;
      case "testPattern":
        newBgKey = "test";
        makeBg = () => {
          const layer = el("div", "slide-layer slide-background");
          layer.append(testPattern(this.shape));
          return layer;
        };
        fg = el("div", "slide-layer slide-foreground");
        break;
      case "text":
        newBgKey = `bg:${style?.background ?? ""}${toneKey(style?.tone)}`;
        makeBg = () => background(style?.background, this.preview, style?.tone);
        fg = textLayer(content);
        break;
      case "defaultSlide":
        newBgKey = `bg:${style?.background ?? ""}${toneKey(style?.tone)}`;
        makeBg = () => background(style?.background, this.preview, style?.tone);
        fg = defaultSlideLayer(content);
        break;
      case "freeform":
        // The same background on the next page keeps playing.
        newBgKey = pageBackgroundKey(content.page.background);
        makeBg = () => pageBackground(content.page.background, this.preview);
        fg = freeformLayer(content.page, this.preview, this.playVideos);
        break;
      case "media":
        // The same video sent again keeps playing where it is.
        newBgKey = `media:${content.path}`;
        makeBg = () => mediaLayer(content, this.playVideos, this.preview, this.volume);
        fg = el("div", "slide-layer slide-foreground");
        break;
    }

    const sameBackground = newBgKey === this.bgKey && this.bgLayer !== null;
    const oldBg = this.bgLayer;
    const oldFg = this.fgLayer;
    const newBg = sameBackground ? oldBg! : makeBg();

    const done = () => {
      if (generation !== this.generation) return;
      if (!sameBackground) oldBg?.remove();
      oldFg?.remove();
    };

    // Clear anything left from an interrupted transition.
    for (const child of Array.from(this.stage.children)) {
      if (child !== oldBg && child !== oldFg) child.remove();
    }

    if (!sameBackground) this.stage.append(newBg);
    this.stage.append(fg);
    shrinkToFit(fg);
    if (this.width < STAGE_WIDTH) shrinkFreeText(fg);
    this.bgLayer = newBg;
    this.bgKey = newBgKey;
    this.fgLayer = fg;

    if (ms === 0) {
      done();
      return;
    }

    if (transition.kind === "fadeThroughBlack" && !sameBackground) {
      // Old slide fades to black, then the new one fades in.
      const half = ms / 2;
      newBg.style.opacity = "0";
      fg.style.opacity = "0";
      for (const old of [oldBg, oldFg]) if (old) fade(old, 0, half);
      window.setTimeout(() => {
        if (generation !== this.generation) return;
        done();
        fade(newBg, 1, half);
        fade(fg, 1, half);
      }, half);
      return;
    }

    // Fade (and the text cross-fade over a steady background).
    if (!sameBackground) {
      newBg.style.opacity = "0";
      fade(newBg, 1, ms);
    }
    fg.style.opacity = "0";
    fade(fg, 1, ms);
    if (oldFg) fade(oldFg, 0, ms);
    window.setTimeout(done, ms + 50);
  }
}

function fade(node: HTMLElement, to: number, ms: number) {
  node.style.transition = `opacity ${ms}ms ease-in-out`;
  // Start the transition on the next frame so the starting opacity applies.
  requestAnimationFrame(() => {
    node.style.opacity = String(to);
  });
}
