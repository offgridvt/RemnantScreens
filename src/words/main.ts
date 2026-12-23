// Words on phones (0.10.0): the words of the slide on the sanctuary screen,
// in large print, on any phone on the church's Wi-Fi. The app serves this
// page with no PIN (see src-tauri/src/remote.rs); it only reads the words
// and can't change anything. It asks for changes about once a second.

import "./words.css";

interface WordsState {
  version: number;
  title: string | null;
  lines: string[];
}

const SIZE_STORE = "remnantscreens-words-size";
const app = document.getElementById("app")!;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text?: string) {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

const title = el("p", "title");
const words = el("div", "lines");
const status = el("p", "status");
const smaller = el("button", "size", "A−");
const larger = el("button", "size", "A+");
smaller.setAttribute("aria-label", "Smaller words");
larger.setAttribute("aria-label", "Larger words");
const bar = el("header", "bar");
// The reference sits with the words, so it grows with A+ and A− and has
// their color (0.10.0); the bar keeps only the size buttons.
bar.append(el("span", "spacer"), smaller, larger);
app.append(bar, words, status);

let size = Number(localStorage.getItem(SIZE_STORE) ?? "") || 30;
function setSize(px: number) {
  size = Math.max(18, Math.min(64, px));
  words.style.fontSize = `${size}px`;
  try {
    localStorage.setItem(SIZE_STORE, String(size));
  } catch {
    // Private browsing: the size lasts while the page is open.
  }
}
smaller.addEventListener("click", () => setSize(size - 4));
larger.addEventListener("click", () => setSize(size + 4));
setSize(size);

function draw(s: WordsState) {
  title.textContent = s.title ?? "";
  if (s.lines.length === 0) {
    words.replaceChildren(el("p", "empty", "No words on the screen right now."));
    return;
  }
  words.replaceChildren(...(s.title ? [title] : []), ...s.lines.map((line) => el("p", "line", line || "\u00a0")));
  window.scrollTo({ top: 0 });
}

let version: number | null = null;
let polls = 0;
async function poll() {
  polls += 1;
  const since = version !== null && polls % 10 !== 0 ? `?since=${version}` : "";
  try {
    const r = await fetch(`/api/words${since}`, { cache: "no-store" });
    if (r.status === 204) {
      status.textContent = "";
      return;
    }
    if (!r.ok) {
      status.textContent = "Words on phones is off on the church computer.";
      return;
    }
    const s = (await r.json()) as WordsState;
    status.textContent = "";
    if (s.version !== version) draw(s);
    version = s.version;
  } catch {
    status.textContent = "Can't reach the church computer. Trying again…";
  }
}
void poll();
window.setInterval(() => void poll(), 1000);
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") {
    version = null;
    void poll();
  }
});
