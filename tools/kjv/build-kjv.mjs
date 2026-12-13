#!/usr/bin/env node
// Builds content/kjv/kjv.tsv from the CrossWire KJV module data.
//
// Source: the npm package @metaxia/scriptures-source-crosswire-kjv (v2.1.0),
// which is a JSON conversion of the CrossWire Bible Society KJV module
// (https://gitlab.com/crosswire-bible-society/kjv). The KJV text itself is in
// the public domain outside the United Kingdom. See content/kjv/SOURCE.md.
//
// Usage (from the repository root):
//   mkdir -p /tmp/kjv && cd /tmp/kjv && npm pack @metaxia/scriptures-source-crosswire-kjv@2.1.0
//   tar xzf metaxia-scriptures-source-crosswire-kjv-2.1.0.tgz
//   cd - && node tools/kjv/build-kjv.mjs /tmp/kjv/package/data/crosswire-KJV
//
// Output format (one verse per line, UTF-8, LF line endings):
//   <book id>\t<chapter>\t<verse>\t<text>
// Book ids are OSIS ids (Gen, Exod, ... Rev) in canonical order.
//
// Changes made to the text during conversion:
//   - The converter that made the npm package lost CrossWire's <divineName>
//     markup, so "LORD", "GOD", "JEHOVAH" and "JAH" came out as "Lord",
//     "God", "Jehovah" and "Jah". We restore them: one of those words tagged
//     with Strong's H3068, H3069 or H3050 (the Hebrew divine name) is written
//     in capitals, as printed KJV Bibles do.
//   - Whitespace inside brackets ("[ but ]") is tidied to "[but]".

import { readFileSync, readdirSync, writeFileSync, mkdirSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const BOOKS = [
  "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "Ruth", "1Sam", "2Sam",
  "1Kgs", "2Kgs", "1Chr", "2Chr", "Ezra", "Neh", "Esth", "Job", "Ps", "Prov",
  "Eccl", "Song", "Isa", "Jer", "Lam", "Ezek", "Dan", "Hos", "Joel", "Amos",
  "Obad", "Jonah", "Mic", "Nah", "Hab", "Zeph", "Hag", "Zech", "Mal",
  "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1Cor", "2Cor", "Gal", "Eph",
  "Phil", "Col", "1Thess", "2Thess", "1Tim", "2Tim", "Titus", "Phlm", "Heb",
  "Jas", "1Pet", "2Pet", "1John", "2John", "3John", "Jude", "Rev",
];

// Strong's numbers for the Hebrew divine name (YHWH) and its short form (Jah).
const DIVINE_NAME = new Set(["H3068", "H3069", "H3050"]);
// Printed KJV Bibles set these words in capitals when they translate the divine name.
const DIVINE_WORDS = new Set(["Lord", "God", "Jehovah", "Jah"]);

function numericDirEntries(dir) {
  return readdirSync(dir)
    .map((name) => name.replace(/\.json$/, ""))
    .filter((name) => /^\d+$/.test(name))
    .map(Number)
    .sort((a, b) => a - b);
}

function restoreDivineName(verse) {
  let text = verse.text;
  let cursor = 0;
  for (const word of verse.words ?? []) {
    const idx = text.indexOf(word.text, cursor);
    if (idx < 0) continue;
    cursor = idx + word.text.length;
    const isDivine = (word.strongs ?? []).some((s) => DIVINE_NAME.has(s));
    if (!isDivine) continue;
    // Word texts carry their punctuation ("Lord." or "God,"), so find the bare word inside.
    const match = /[A-Za-z]+/.exec(word.text);
    if (!match || !DIVINE_WORDS.has(match[0])) continue;
    const start = idx + match.index;
    text = text.slice(0, start) + match[0].toUpperCase() + text.slice(start + match[0].length);
  }
  return text;
}

function tidy(text) {
  return text
    .replace(/\[\s+/g, "[")
    .replace(/\s+\]/g, "]")
    .replace(/\s+/g, " ")
    .trim();
}

const src = process.argv[2];
if (!src) {
  console.error("usage: node tools/kjv/build-kjv.mjs <path to crosswire-KJV data folder>");
  process.exit(2);
}

const lines = [];
let verseCount = 0;
let divineCount = 0;
for (const book of BOOKS) {
  const bookDir = join(src, book);
  for (const chapter of numericDirEntries(bookDir)) {
    const chapterDir = join(bookDir, String(chapter));
    const verses = numericDirEntries(chapterDir);
    verses.forEach((v, i) => {
      if (v !== i + 1) throw new Error(`${book} ${chapter}: verse numbering gap at ${v}`);
    });
    for (const v of verses) {
      const verse = JSON.parse(readFileSync(join(chapterDir, `${v}.json`), "utf8"));
      const restored = restoreDivineName(verse);
      if (restored !== verse.text) divineCount++;
      const text = tidy(restored);
      if (/[\t\n]/.test(text) || text.length === 0) throw new Error(`bad text at ${book} ${chapter}:${v}`);
      lines.push(`${book}\t${chapter}\t${v}\t${text}`);
      verseCount++;
    }
  }
}

if (verseCount !== 31102) throw new Error(`expected 31102 verses, got ${verseCount}`);

const here = dirname(fileURLToPath(import.meta.url));
const outDir = join(here, "..", "..", "content", "kjv");
mkdirSync(outDir, { recursive: true });
writeFileSync(join(outDir, "kjv.tsv"), lines.join("\n") + "\n", "utf8");
console.log(`wrote ${verseCount} verses (${divineCount} with the divine name restored) to content/kjv/kjv.tsv`);
