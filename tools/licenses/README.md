# Third-party notices

`make-notices.mjs` makes [THIRD-PARTY-NOTICES.txt](../../THIRD-PARTY-NOTICES.txt) at the top of the repository: the license text of every outside library that RemnantScreens is built from, which their licenses ask to ship with the app. The app shows it in **Settings → Help and updates → Licenses and credits** (bundled into the studio page), and the installers also put it beside the app as a plain file with `LICENSE` (`bundle.resources` in `src-tauri/tauri.conf.json`).

It gathers:

- **Rust libraries** from `Cargo.lock`, with [cargo-about](https://github.com/EmbarkStudios/cargo-about), for the Mac, Windows and Linux builds together (`about.toml`), laid out by `notices.hbs`. Build tools and test helpers are left out.
- **Web libraries** that are bundled into the app's pages (pdf.js and Tauri's JavaScript parts), from `node_modules`.
- **Built-in content** (the KJV and the sample hymns), written in the script itself.

## When to run it

Whenever `Cargo.lock` or the web libraries in `package.json` change. CI checks that the file is up to date and fails if it isn't.

```sh
cargo install cargo-about --version 0.9.3 --locked --features cli   # once
npm ci
node tools/licenses/make-notices.mjs            # write THIRD-PARTY-NOTICES.txt
node tools/licenses/make-notices.mjs --check    # what CI runs
```

## A library with a new license

`about.toml` lists the licenses that can be combined into a GPL v3 program. If a new library's license isn't on it, cargo-about stops with an error. Check that the license is compatible with the GPL v3 (the FSF's [list of licenses](https://www.gnu.org/licenses/license-list.html) says), then add it, or pick another library. Add a new web library that reaches the app's pages to the `web` list in the script, and a library important enough to name to the table in [NOTICE.md](../../NOTICE.md).
