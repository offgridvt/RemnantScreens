// Rich text in freeform text boxes and announcements: some parts of the
// text bold and others not, bullet points and paragraphs. It is kept as plain text with a few marks, so files stay
// readable and older text boxes still show the same:
//
//   **bold**   *italic*   __underline__
//   \* for a real star, \_ for a real underscore, \\ for a real backslash
//   a line that starts with "• " is a bullet point
//   an empty line is a gap between paragraphs
//
// docs/FILE-FORMATS.md describes the same rules.

export interface RichRun {
  text: string;
  bold: boolean;
  italic: boolean;
  underline: boolean;
}

export interface RichLine {
  bullet: boolean;
  runs: RichRun[];
}

export const BULLET = "• ";

/** Reads marked text into lines of runs. */
export function parseRich(text: string): RichLine[] {
  // Text pasted from elsewhere can end its lines with a carriage return or
  // a Unicode line or paragraph separator instead of "\n". Each browser
  // draws those differently inside one line (the Mac's showed the empty
  // lines, an iPad's dropped them), so every kind becomes its own line.
  return text.replace(/\r\n?|[\u2028\u2029\u0085\v\f]/g, "\n").split("\n").map((raw) => {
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
    let underline = false;
    let current = "";
    const flush = () => {
      if (current) runs.push({ text: current, bold, italic, underline });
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
      } else if (c === "_" && line[i + 1] === "_") {
        flush();
        underline = !underline;
        i++;
      } else {
        current += c;
      }
    }
    flush();
    return { bullet, runs };
  });
}

function escape(text: string): string {
  return text.replace(/\\/g, "\\\\").replace(/\*/g, "\\*").replace(/_/g, "\\_");
}

/** Writes lines of runs as marked text. */
export function writeRich(lines: RichLine[]): string {
  return lines
    .map((line) => {
      let out = line.bullet ? BULLET : "";
      let bold = false;
      let italic = false;
      let underline = false;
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
        if (run.underline !== underline) {
          out += "__";
          underline = run.underline;
        }
        let text = escape(run.text);
        if (i === 0 && !line.bullet && text.startsWith(BULLET)) text = `\\${text}`;
        out += text;
      });
      if (bold) out += "**";
      if (italic) out += "*";
      if (underline) out += "__";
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
    // An empty line (or one of spaces only) still takes a line's height.
    if (line.runs.every((r) => r.text.trim() === "")) {
      row.append("\u00a0");
      node.append(row);
      continue;
    }
    for (const run of line.runs) {
      if (!run.bold && !run.italic && !run.underline) {
        row.append(run.text);
        continue;
      }
      const span = document.createElement("span");
      if (run.bold) span.style.fontWeight = "700";
      if (run.italic) span.style.fontStyle = "italic";
      if (run.underline) span.style.textDecoration = "underline";
      span.textContent = run.text;
      row.append(span);
    }
    node.append(row);
  }
}
