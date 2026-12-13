// A small editor for rich text (bold, italic, underline, bullet points,
// paragraphs),
// used for freeform text boxes and announcements. What it shows is what the
// slide shows; it saves the plain marked text described in shared/rich.ts.

import { BULLET, parseRich, writeRich, type RichLine } from "../shared/rich";
import { h } from "./dom";

function escapeHtml(text: string): string {
  return text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

/** Marked text as HTML for the editor. */
export function richToHtml(text: string): string {
  let html = "";
  let inList = false;
  for (const line of parseRich(text)) {
    const inner = line.runs
      .map((r) => {
        let t = escapeHtml(r.text);
        if (r.underline) t = `<u>${t}</u>`;
        if (r.italic) t = `<i>${t}</i>`;
        if (r.bold) t = `<b>${t}</b>`;
        return t;
      })
      .join("");
    if (line.bullet && !inList) html += "<ul>";
    if (!line.bullet && inList) html += "</ul>";
    inList = line.bullet;
    html += line.bullet ? `<li>${inner || "<br>"}</li>` : `<div>${inner || "<br>"}</div>`;
  }
  if (inList) html += "</ul>";
  return html;
}

const BLOCKS = new Set(["DIV", "P", "LI", "H1", "H2", "H3", "H4", "BLOCKQUOTE"]);

/** Reads the editor's contents back into marked text. */
export function htmlToRich(root: HTMLElement): string {
  const lines: RichLine[] = [{ bullet: false, runs: [] }];
  let afterBlock = false;
  const current = () => lines[lines.length - 1] as RichLine;
  const newLine = (bullet: boolean) => {
    lines.push({ bullet, runs: [] });
    afterBlock = false;
  };
  const startBlock = (bullet: boolean) => {
    if (current().runs.length === 0 && !afterBlock) current().bullet = bullet;
    else newLine(bullet);
    afterBlock = false;
  };
  const walk = (node: Node, bold: boolean, italic: boolean, underline: boolean, bullet: boolean) => {
    if (node.nodeType === Node.TEXT_NODE) {
      const text = (node.textContent ?? "").replace(/\n/g, " ").replace(/ /g, " ");
      if (!text) return;
      if (afterBlock) newLine(false);
      current().runs.push({ text, bold, italic, underline });
      return;
    }
    if (!(node instanceof HTMLElement)) return;
    const tag = node.tagName;
    if (tag === "BR") {
      const parent = node.parentElement;
      // The <br> that holds an empty block open is not a line of its own.
      const placeholder = parent && parent !== root && BLOCKS.has(parent.tagName) && node === parent.lastChild;
      if (!placeholder) newLine(false);
      return;
    }
    const weight = node.style.fontWeight;
    const b = bold || tag === "B" || tag === "STRONG" || weight === "bold" || Number(weight) >= 600;
    const i = italic || tag === "I" || tag === "EM" || node.style.fontStyle === "italic";
    const decoration = `${node.style.textDecoration} ${node.style.textDecorationLine}`;
    const u = underline || tag === "U" || tag === "INS" || decoration.includes("underline");
    const isBlock = BLOCKS.has(tag);
    const li = tag === "LI";
    if (isBlock) startBlock(li || (bullet && tag !== "DIV"));
    for (const child of Array.from(node.childNodes)) walk(child, b, i, u, li || bullet);
    if (isBlock || tag === "UL" || tag === "OL") afterBlock = true;
  };
  for (const child of Array.from(root.childNodes)) walk(child, false, false, false, false);
  // Drop the trailing empty line a browser leaves after a list or block.
  while (lines.length > 1 && (lines[lines.length - 1] as RichLine).runs.length === 0 && !(lines[lines.length - 1] as RichLine).bullet) lines.pop();
  return writeRich(lines);
}

/**
 * The editor: B, I, U and bullet buttons over an editable box, and the
 * usual keys (Ctrl or ⌘ with B, I or U). `change` gets
 * the marked text after every edit; `done` when the box loses focus.
 */
export function richEditor(text: string, change: (text: string) => void, done?: () => void): HTMLElement {
  const box = h("div", { class: "rich-edit", contenteditable: "true", spellcheck: "true" });
  box.innerHTML = richToHtml(text);
  const changed = () => change(htmlToRich(box));
  box.addEventListener("input", changed);
  box.addEventListener("blur", () => done?.());
  // Pasted words come in plain, so another program's fonts and colours don't.
  box.addEventListener("paste", (e) => {
    e.preventDefault();
    const plain = e.clipboardData?.getData("text/plain") ?? "";
    document.execCommand("insertText", false, plain);
  });
  const command = (name: string) => (e: Event) => {
    e.preventDefault();
    box.focus();
    document.execCommand(name);
    changed();
  };
  // Ctrl or ⌘ with B, I or U. The box handles these itself so they work
  // the same in every system's web view, and don't reach the studio's keys.
  const keys: Record<string, string> = { b: "bold", i: "italic", u: "underline" };
  box.addEventListener("keydown", (e) => {
    if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return;
    const name = keys[e.key.toLowerCase()];
    if (!name) return;
    e.preventDefault();
    e.stopPropagation();
    document.execCommand(name);
    changed();
  });
  const button = (label: string, title: string, name: string, cls = "") =>
    h("button", { class: `btn small ${cls}`, title, onmousedown: command(name) }, label);
  return h(
    "div",
    { class: "rich" },
    h(
      "div",
      { class: "row rich-tools" },
      button("B", "Bold the chosen words (Ctrl or ⌘ + B)", "bold", "rich-b"),
      button("I", "Italic for the chosen words (Ctrl or ⌘ + I)", "italic", "rich-i"),
      button("U", "Underline the chosen words (Ctrl or ⌘ + U)", "underline", "rich-u"),
      button(`${BULLET.trim()} List`, "Make the chosen lines bullet points, or plain lines again", "insertUnorderedList"),
    ),
    box,
  );
}
