// The church's fonts: loaded in Settings and used everywhere text can be
// formatted, and only a chosen few, not every font on the computer. Font files are loaded into the library's settings/fonts
// folder, so both computers have them, and every font list offers just the
// standard font, the serif font and these.

import { ask, open } from "@tauri-apps/plugin-dialog";
import { api, type FontChoice, type LibraryFont } from "../shared/api";
import { fontFamily } from "../shared/render";
import { ctx } from "./context";
import { h } from "./dom";
import { fullPath } from "./look";

const FONT_FILES = [{ name: "Fonts", extensions: ["ttf", "otf", "woff", "woff2"] }];
const SAMPLE = "The Lord is my shepherd; I shall not want.";

/** The fonts loaded into the library, sorted by name. */
export function libraryFonts(): LibraryFont[] {
  return ctx.overview?.library?.fonts ?? [];
}

/** The name to show for a font file in the library. */
export function fontName(path: string): string {
  return libraryFonts().find((f) => f.path === path)?.name ?? `${path.split("/").pop()} (missing)`;
}

/** Asks for font files and copies them into the library. Returns their library paths. */
export async function loadFonts(): Promise<string[]> {
  const picked = await open({ title: "Choose font files", filters: FONT_FILES, multiple: true });
  const files = typeof picked === "string" ? [picked] : (picked ?? []);
  const added: string[] = [];
  for (const file of files) {
    try {
      added.push(await api.bringInFile(file, "font"));
    } catch (e) {
      ctx.fail(e);
    }
  }
  if (added.length > 0) {
    await ctx.refresh();
    ctx.say(added.length === 1 ? `Loaded the font "${fontName(added[0] ?? "")}".` : `Loaded ${added.length} fonts.`);
  }
  return added;
}

/**
 * A font list: the standard font, the serif font, the library's fonts and
 * "Load a font file…". `standardLabel` names the first choice.
 */
export function fontSelect(
  current: FontChoice,
  pick: (font: FontChoice) => void,
  options: { serif?: boolean; standardLabel?: string } = {},
): HTMLSelectElement {
  const key = (f: FontChoice) => (f.kind === "file" ? `file:${f.path}` : f.kind);
  const fonts = libraryFonts();
  const missing = current.kind === "file" && !fonts.some((f) => f.path === current.path);
  const select = h(
    "select",
    {
      class: "font-select",
      onchange: async () => {
        const value = select.value;
        if (value === "load") {
          const [first] = await loadFonts();
          if (first) pick({ kind: "file", path: first });
          else select.value = key(current);
        } else if (value.startsWith("file:")) pick({ kind: "file", path: value.slice(5) });
        else pick({ kind: value as "standard" | "serif" });
      },
    },
    h("option", { value: "standard" }, options.standardLabel ?? "Standard (Helvetica or Arial)"),
    options.serif === false ? null : h("option", { value: "serif" }, "Serif (Georgia or Times)"),
    fonts.length > 0 ? h("optgroup", { label: "Church fonts" }, ...fonts.map((f) => h("option", { value: `file:${f.path}` }, f.name))) : null,
    missing && current.kind === "file" ? h("option", { value: key(current) }, fontName(current.path)) : null,
    h("option", { value: "load" }, "Load a font file…"),
  ) as HTMLSelectElement;
  select.value = key(current);
  return select;
}

/** The Fonts part of Settings: the library's fonts, with a sample of each. */
export function fontsSection(): HTMLElement {
  const fonts = libraryFonts();
  return h(
    "section",
    {},
    h("h3", {}, "Fonts"),
    h(
      "p",
      { class: "hint" },
      "Only these fonts, with the standard and serif fonts, show in the font lists for slides, freeform slides and announcements. They are kept in the library, so both computers have them. Font files end in .ttf, .otf, .woff or .woff2.",
    ),
    fonts.length === 0
      ? h("p", { class: "muted" }, "No fonts loaded yet.")
      : h(
          "ul",
          { class: "font-list" },
          ...fonts.map((f) => {
            const full = fullPath(f.path);
            const sample = h("div", { class: "font-sample" }, SAMPLE);
            if (full) sample.style.fontFamily = `"${fontFamily(full)}", sans-serif`;
            return h(
              "li",
              {},
              h("div", { class: "font-name" }, h("strong", {}, f.name), sample),
              h("button", { class: "btn small", onclick: () => void removeFont(f) }, "Remove"),
            );
          }),
        ),
    h("button", { class: "btn", onclick: () => void loadFonts() }, "Load font files…"),
  );
}

async function removeFont(f: LibraryFont) {
  const sure = await ask(
    `Remove the font "${f.name}" from the library? Words that use it will show in the standard font instead, on both computers.`,
    { title: "Remove a font", kind: "warning", okLabel: "Remove", cancelLabel: "Keep it" },
  );
  if (!sure) return;
  try {
    await api.removeFont(f.path);
    await ctx.refresh();
    ctx.say(`Removed the font "${f.name}".`);
  } catch (e) {
    ctx.fail(e);
  }
}
