#!/usr/bin/env node
// Builds content/kjv/kjv-red.tsv: which words of each verse in
// content/kjv/kjv.tsv are the words of Jesus, for the "red letters" option.
//
// Source: CrossWire Bible Society's own KJV module source, kjv.osis.xml, from
// https://gitlab.com/crosswire-bible-society/kjv (the same module kjv.tsv was
// converted from). It marks the words of Jesus with <q who="Jesus">, which
// may run across many verses. See content/kjv/SOURCE.md.
//
// Usage (from the repository root):
//   mkdir -p /tmp/kjvosis && curl -o /tmp/kjvosis/kjv.osis.xml \
//     "https://gitlab.com/api/v4/projects/crosswire-bible-society%2Fkjv/repository/files/kjv.osis.xml/raw?ref=HEAD"
//   node tools/kjv/build-red-letters.mjs /tmp/kjvosis/kjv.osis.xml
//
// Output format (one line per verse that has any words of Jesus):
//   <book id>\t<chapter>\t<verse>\t<word ranges>
// Words are counted from 0, splitting the verse's text in kjv.tsv at spaces.
// Ranges are "first-last" or a single number, joined by commas, e.g. "0-9" or
// "3-12,15". The words are matched to kjv.tsv letter by letter, so spacing and
// punctuation differences between the two files don't matter; the script
// stops if any verse's letters differ.

import { readFileSync, writeFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const osisPath = process.argv[2];
if (!osisPath) {
  console.error("usage: node tools/kjv/build-red-letters.mjs <path to kjv.osis.xml>");
  process.exit(1);
}

const ENTITIES = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" };
const decode = (s) => s.replace(/&(amp|lt|gt|quot|apos);/g, (_, e) => ENTITIES[e]);
const isLetter = (c) => /\p{L}/u.test(c);

// 1. Walk the OSIS file: for each verse, its letters (lower case) and whether
//    each is inside <q who="Jesus">.
const osis = readFileSync(osisPath, "utf8");
/** verse id ("Matt.5.3") -> { letters: string[], red: boolean[] } */
const source = new Map();
let verse = null;
const quotes = []; // stack: true for a <q who="Jesus">, false for another <q>
let skip = 0; // inside <note> (study notes are not part of the verse text)
const token = /<[^>]+>|[^<]+/g;
for (const [t] of osis.matchAll(token)) {
  if (t.startsWith("<")) {
    const name = /^<\/?\s*([A-Za-z]+)/.exec(t)?.[1];
    const closing = t.startsWith("</");
    const selfClosing = t.endsWith("/>");
    if (name === "verse") {
      const sid = /sID="([^"]+)"/.exec(t)?.[1];
      const eid = /eID="([^"]+)"/.exec(t)?.[1];
      if (sid) {
        verse = { letters: [], red: [] };
        source.set(sid, verse);
      } else if (eid) {
        verse = null;
      }
    } else if (name === "q" && !selfClosing) {
      if (closing) quotes.pop();
      else quotes.push(/who="Jesus"/.test(t));
    } else if (name === "note" && !selfClosing) {
      skip += closing ? -1 : 1;
    }
    continue;
  }
  if (!verse || skip > 0) continue;
  const red = quotes.includes(true);
  for (const c of decode(t)) {
    if (isLetter(c)) {
      verse.letters.push(c.toLowerCase());
      verse.red.push(red);
    }
  }
}
if (quotes.length !== 0) throw new Error(`unbalanced <q> elements (${quotes.length} left open)`);

// 2. Match each verse of kjv.tsv to it and note which words are red.
const tsv = readFileSync(join(root, "content", "kjv", "kjv.tsv"), "utf8").trimEnd().split("\n");
const out = [];
let redWords = 0;
let verses = 0;
for (const line of tsv) {
  const [book, chapter, v, text] = line.split("\t");
  const src = source.get(`${book}.${chapter}.${v}`);
  if (!src) throw new Error(`${book} ${chapter}:${v} is not in the OSIS file`);
  const words = text.split(" ");
  let at = 0;
  const red = words.map((w) => {
    const letters = [...w].filter(isLetter).map((c) => c.toLowerCase());
    let count = 0;
    for (const c of letters) {
      if (src.letters[at] !== c) throw new Error(`${book} ${chapter}:${v}: the letters differ at "${w}"`);
      if (src.red[at]) count++;
      at++;
    }
    // A word is red when most of its letters are (a quote can start inside "(Jesus").
    return letters.length > 0 && count * 2 > letters.length;
  });
  if (at !== src.letters.length) throw new Error(`${book} ${chapter}:${v}: the OSIS verse has more letters`);
  const ranges = [];
  for (let i = 0; i < red.length; i++) {
    if (!red[i]) continue;
    let j = i;
    while (j + 1 < red.length && red[j + 1]) j++;
    ranges.push(i === j ? `${i}` : `${i}-${j}`);
    redWords += j - i + 1;
    i = j;
  }
  if (ranges.length > 0) {
    out.push(`${book}\t${chapter}\t${v}\t${ranges.join(",")}`);
    verses++;
  }
}

writeFileSync(join(root, "content", "kjv", "kjv-red.tsv"), out.join("\n") + "\n", "utf8");
console.log(`wrote ${verses} verses with words of Jesus (${redWords} words) to content/kjv/kjv-red.tsv`);
