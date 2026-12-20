// Makes THIRD-PARTY-NOTICES.txt: the licenses of the outside software that
// RemnantScreens is built from. The file ships inside the app (Settings >
// Help and updates > Licenses and credits) and sits at the top of the
// repository. See tools/licenses/README.md.
//
//   node tools/licenses/make-notices.mjs          write the file
//   node tools/licenses/make-notices.mjs --check  fail if it is out of date
//
// Needs cargo-about (see the README) and `npm ci` first.

import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..", "..");
const out = join(root, "THIRD-PARTY-NOTICES.txt");
const rule = "-".repeat(80);

function read(path) {
  const full = join(root, path);
  if (!existsSync(full)) {
    console.error(`Missing ${path}. Run \`npm ci\` first.`);
    process.exit(1);
  }
  return readFileSync(full, "utf8").replace(/\r\n/g, "\n").replace(/^\n+/, "").trimEnd();
}

function npmVersion(name) {
  return JSON.parse(read(`node_modules/${name}/package.json`)).version;
}

// The Rust libraries, gathered by cargo-about from Cargo.lock.
const rust = execFileSync(
  "cargo",
  ["about", "generate", "--locked", "-c", "tools/licenses/about.toml", "tools/licenses/notices.hbs"],
  { cwd: root, encoding: "utf8", maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "inherit"] },
);

// The web libraries that are bundled into the app's pages. Only these three
// reach the app; the rest of package.json is build tools.
const web = [
  {
    name: "pdf.js (pdfjs-dist)",
    pkg: "pdfjs-dist",
    note: "Copyright Mozilla Foundation and pdf.js contributors. Shows PDF files in Media.",
    texts: ["node_modules/pdfjs-dist/LICENSE"],
  },
  {
    name: "Tauri JavaScript API (@tauri-apps/api)",
    pkg: "@tauri-apps/api",
    note: "Licensed under the MIT license or the Apache License 2.0.",
    texts: ["node_modules/@tauri-apps/api/LICENSE-MIT", "node_modules/@tauri-apps/api/LICENSE-APACHE-2.0"],
  },
  {
    name: "Tauri dialog plugin, JavaScript part (@tauri-apps/plugin-dialog)",
    pkg: "@tauri-apps/plugin-dialog",
    note:
      "Licensed under the MIT license or the Apache License 2.0, the same as the Tauri JavaScript API above " +
      "and the tauri-plugin-dialog crate below. The package carries no license text of its own.",
    texts: [],
  },
];

const parts = [
  `RemnantScreens: third-party notices

RemnantScreens is free software under the GNU General Public License,
version 3 (see LICENSE, shown in the app beside this file). It is built from
the outside software listed here, each under its own license.

This file is made by tools/licenses/make-notices.mjs from Cargo.lock and
node_modules. Don't edit it by hand.

Contents
1. Built-in content
2. Web libraries in the app's pages
3. The Rust standard library
4. Rust libraries`,
  `${rule}
1. Built-in content

King James Version (Authorized Version, 1769 Oxford standard text), from the
CrossWire Bible Society's KJV module (https://gitlab.com/crosswire-bible-society/kjv).
The text is in the public domain everywhere except the United Kingdom, where
it is under Crown copyright. The red letter marks (which words Jesus spoke)
are word positions taken from the same module, which CrossWire distributes
under the GNU GPL. See content/kjv/SOURCE.md in the source code.

The sample hymns offered in Settings are in the public domain. See
samples/hymnal/README.md in the source code.`,
  `${rule}
2. Web libraries in the app's pages`,
];

for (const lib of web) {
  parts.push(`${rule}
${lib.name} ${npmVersion(lib.pkg)}

${lib.note}${lib.texts.map((t) => `\n\n${read(t)}`).join("")}`);
}

parts.push(
  `${rule}
3. The Rust standard library

Copyright (c) The Rust Project Contributors. Licensed under the MIT license
or the Apache License 2.0, whose texts are in part 4.`,
  `${rule}
4. Rust libraries

Each license below lists the libraries that use it, then gives its text.
${rust.replace(/\r\n/g, "\n").trimEnd()}`,
);

const text = `${parts.join("\n\n").replace(/[ \t]+$/gm, "")}\n`;

if (process.argv.includes("--check")) {
  const now = existsSync(out) ? readFileSync(out, "utf8") : "";
  if (now !== text) {
    console.error(
      "THIRD-PARTY-NOTICES.txt is out of date. Run `node tools/licenses/make-notices.mjs` and commit the result.",
    );
    process.exit(1);
  }
  console.log("THIRD-PARTY-NOTICES.txt is up to date.");
} else {
  writeFileSync(out, text);
  console.log(`Wrote ${out}`);
}
