// Rich text in freeform text boxes and announcements: some parts of the
// text bold and others not, bullet points and paragraphs. It is kept as plain text with a few marks, so files stay
// readable and older text boxes still show the same:
//
//   **bold**   *italic*   \* for a real star   \\ for a real backslash
//   a line that starts with "• " is a bullet point
//   an empty line is a gap between paragraphs
//
// docs/FILE-FORMATS.md describes the same rules.

export interface RichRun {
  text: string;
  bold: boolean;
  italic: boolean;
}

export interface RichLine {
  bullet: boolean;
  runs: RichRun[];
}

export const BULLET = "• ";

/** Reads marked text into lines of runs. */
export function parseRich(text: string): RichLine[] {
  return text.split("\n").map((raw) => {
    let line = raw;
    let bullet = false;
    if (line.startsWith(BULLET)) {
      bullet = true;
      line = line.slice(BULLET.length);
    } else if (line.startsWith(`\\${BULLET}`)) {
      line = line.slice(1);
    }
    const runs: RichRun[] = [];
    let bold = false;
    let italic = false;
    let current = "";
    const flush = () => {
      if (current) runs.push({ text: current, bold, italic });
      current = "";
    };
    for (let i = 0; i < line.length; i++) {
      const c = line[i];
      if (c === "\\" && i + 1 < line.length) {
        current += line[i + 1];
        i++;
      } else if (c === "*" && line[i + 1] === "*") {
        flush();
        bold = !bold;
        i++;
      } else if (c === "*") {
        flush();
        italic = !italic;
      } else {
        current += c;
      }
    }
    flush();
    return { bullet, runs };
  });
}

function escape(text: string): string {
  return text.replace(/\\/g, "\\\\").replace(/\*/g, "\\*");
}

/** Writes lines of runs as marked text. */
export function writeRich(lines: RichLine[]): string {
  return lines
    .map((line) => {
      let out = line.bullet ? BULLET : "";
      let bold = false;
      let italic = false;
      line.runs.forEach((run, i) => {
        if (!run.text) return;
        if (run.bold !== bold) {
          out += "**";
          bold = run.bold;
        }
        if (run.italic !== italic) {
          out += "*";
          italic = run.italic;
        }
        let text = escape(run.text);
        if (i === 0 && !line.bullet && text.startsWith(BULLET)) text = `\\${text}`;
        out += text;
      });
      if (bold) out += "**";
      if (italic) out += "*";
      return out;
    })
    .join("\n");
}

/** The words without the marks, for lists and summaries. */
export function plainRich(text: string): string {
  return parseRich(text)
    .map((l) => (l.bullet ? BULLET : "") + l.runs.map((r) => r.text).join(""))
    .join("\n");
}

/** Draws marked text into `node`: one block per line, bullets indented. */
export function drawRich(node: HTMLElement, text: string) {
  node.replaceChildren();
  for (const line of parseRich(text)) {
    const row = document.createElement("div");
    row.className = line.bullet ? "rich-line rich-bullet" : "rich-line";
    if (line.runs.length === 0) row.append(" ");
    for (const run of line.runs) {
      if (!run.bold && !run.italic) {
        row.append(run.text);
        continue;
      }
      const span = document.createElement("span");
      if (run.bold) span.style.fontWeight = "700";
      if (run.italic) span.style.fontStyle = "italic";
      span.textContent = run.text;
      row.append(span);
    }
    node.append(row);
  }
}
