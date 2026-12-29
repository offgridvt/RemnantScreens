# AGENTS.md

This is the guide for any AI coding agent (or person) working on RemnantScreens. Read it all before changing code, then read [docs/STATUS.md](docs/STATUS.md) to see where the work stands.

## What RemnantScreens is

RemnantScreens is a free, open-source presentation app for churches. An operator runs it on one computer with two screens: a normal **studio window** on the operator's screen, and a full-screen **sanctuary output** on the projector or TV. It shows the KJV Bible (built in), hymns from a hymnal the church imports itself, songs, announcements and media.

The first user is the first church, which runs it on a Mac mini. Windows support comes later but the code must build and test on Windows from day one.

The full product spec is [docs/PLAN.md](docs/PLAN.md). Statements in the plan are the maintainer's decisions; lines marked **(suggestion)** can be changed. Anything that changes a decision goes in [docs/DECISIONS.md](docs/DECISIONS.md).

## Where things are

| Path | What it holds |
| --- | --- |
| `crates/remnant-core/` | The engine, in plain Rust with no Tauri dependency: hymn and song files, hymnal import and search, library folder, Bible references and lookup, display choice, what the sanctuary shows. Almost all logic and tests live here. |
| `src-tauri/` | The desktop app: windows, the sanctuary output placement, the display watcher, the commands the web UI calls, and the remote control's web server (`remote.rs`). |
| `src/studio/` | The studio window UI (TypeScript, no framework). |
| `src/output/` | The sanctuary output page. It only draws what it is sent. |
| `src/remote/` | The remote control page for a phone or tablet (`remote.html`). |
| `src/words/` | The words-on-phones page (`words.html`), served by the remote's server. |
| `src/speaker/` | The speaker view in a window on a third display (`speaker.html`); on a phone or tablet it is the remote with its order of service hidden. |
| `src/shared/` | Code both pages use: typed command wrappers (`api.ts`) and the slide renderer (`render.ts`, `slide.css`). |
| `content/kjv/` | The built-in KJV text (`kjv.tsv`), the red letter marks (`kjv-red.tsv`) and where they came from (`SOURCE.md`). |
| `tools/kjv/` | The scripts that regenerate `kjv.tsv` and `kjv-red.tsv`. |
| `tools/licenses/` | The script that makes `THIRD-PARTY-NOTICES.txt`, the license texts of every outside library, which ships in the app. Run it whenever `Cargo.lock` or the web libraries change; CI checks it. |
| `samples/hymnal/` | Three public-domain hymns for tests and trying the app. |
| `docs/` | Plan, architecture, decisions, file formats, status, how to test on a Mac, and the guides for churches: installing and setting up, the volunteer guide, and its printable quick start guide (`docs/quick-start/`). |
| `.github/` | CI, Release and Wiki workflows, the Dependabot settings (`dependabot.yml`; see [DEVELOPING.md](DEVELOPING.md#library-updates-dependabot)), the script that makes the wiki's pages, issue and pull request templates. |

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for how the parts talk to each other.

## Setup, build, run and test

You need Rust (stable, 1.94 or newer; `rustup update` gets it) and Node.js 20.19 or newer (Vite 8 needs it; CI uses Node 22). CI always uses the newest stable Rust, whose clippy can add new lints, so run `rustup update` before clippy to see what CI will see.

- **macOS:** install the Xcode command line tools (`xcode-select --install`).
- **Windows:** install the Visual Studio C++ build tools and WebView2 (already present on Windows 10/11).
- **Linux:** `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libxdo-dev libssl-dev build-essential`

```sh
npm ci                       # install the web UI tools
npm run tauri dev            # run the app with live reload
npm run tauri build          # build an installable app (macOS .app/.dmg, Windows .msi/.exe)

cargo test --workspace       # all Rust tests
cargo test -p remnant-core   # engine tests only (fast, no system libraries needed)
cargo fmt --all -- --check   # formatting
cargo clippy --workspace --all-targets -- -D warnings
npm run build                # type-check and bundle the web UI
```

CI (`.github/workflows/ci.yml`) runs these checks once on Linux for every pull request and builds the Mac app; Windows and Linux apps are built after a merge to `main`, or when the workflow is run by hand (its `apps` input picks which). Pushes to a branch build nothing, and changes to docs alone start nothing. The built apps are uploaded as artifacts on the run's page for 30 days. The Mac app is built on the project's own Mac, a self-hosted runner in the maintainer's macOS virtual machine, which must be running; a pull request from a fork uses a GitHub-hosted Mac instead, and Run workflow can choose it too (see [docs/MAC-BUILD-MACHINE.md](docs/MAC-BUILD-MACHINE.md)). These limits date from when the repository was private and had a monthly allowance of Actions minutes; in this public repository GitHub's standard runners are free. Whether to build more often is the maintainer's call (see Open questions in [docs/STATUS.md](docs/STATUS.md)); don't change the workflow's triggers without asking. The Release workflow (`.github/workflows/release.yml`) runs only when started by hand and makes a draft release; see [CONTRIBUTING.md](CONTRIBUTING.md#version-numbers). The Wiki workflow (`.github/workflows/wiki.yml`) copies the install and setup guide, the volunteer guide and the shortcuts from `docs/`, and the README's features part (down to the marked line) as a Features page, into the GitHub wiki after each change to them on `main`, with links rewritten by `.github/scripts/wiki_pages.py`. The wiki's Home page also links the printable quick start guide. The docs folder and the README are the source: change a guide there, never on the wiki, where the copied pages are replaced.

AI agents usually can't use a Mac. Test what you can on Linux, say in `docs/STATUS.md` what wasn't tried on a Mac, and add it to [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md) for the maintainer.

## Core rules (never break these)

1. **The studio window is never taken over.** It is a normal, resizable window. Never make it full screen, never hide it, never let a slide or pop-up cover it. The operator must always be able to keep working while slides are live.
2. **The sanctuary screen shows only what the operator sent.** No menus, cursor, dialogs, errors, notifications or debug text ever appear there. If something goes wrong, show it in the studio window.
3. **The sanctuary output never opens on the studio screen.** If the chosen display is missing, or only one display is connected, the output stays closed and the studio window says why.
4. **Text is never smaller than 30 pt** on the 1920 × 1080 stage (40 px). Long text splits onto more slides instead. The only exceptions are the CCLI credit line, the superscript Bible verse numbers, and a size the operator fixes on purpose, which may go down to 12 pt with a warning in the studio (the maintainer's choice, 2026-12-13). The app never picks a size under 30 pt by itself.
5. **One font size per song.** Every slide of a song uses the size that fits its longest section.
6. **No copyrighted hymn or song text in this repository**, not even in tests. Use the public-domain samples in `samples/hymnal/` or make up text. The app never ships a hymnal; each church imports its own.
7. **Never put church content in crash or bug reports** (song text, announcements, schedules, file names). Technical details only. The one exception is today's service log in a problem report, added only when the operator ticks it (the maintainer's choice, 0.10.0), without the church's name; crash reports never carry it.
8. **Library files stay plain and portable.** They sync through iCloud, OneDrive and the like, so write them atomically (temp file, then rename), store paths relative to the library, and never keep a live database in the library folder.
9. **No hymnal, logo or church trademark ships in the app.** Each church adds its own. Describe the app as presentation software for churches, without naming a denomination. The one exception is the About RemnantScreens section of the README, which tells how the app came to be at the first church (the maintainer's choice, 2026-12-25).
10. **This repository is public.** Never commit secrets (the Sentry DSN, keys, tokens) or personal details: no names, email addresses, phone numbers or descriptions of anyone's own computers in code, docs, tests, commit messages or pull requests. Refer to "the maintainer" and "the first church", and use made-up names in tests. The one exception is the About RemnantScreens section of the README, which may give the maintainer's first name and the first church's denomination and region, but no town, surname or contact details (the maintainer's choice, 2026-12-25).
11. **No network call can freeze the studio.** Every call to the internet or the local network (API.Bible, the bulletin sheet, the update check, anything new) has a time limit, usually 15 seconds; runs off the main thread (`tauri::async_runtime::spawn_blocking`, or a thread of its own for work that runs all the time, like sync); never holds the app's shared state lock while it waits; and, if it fails or runs out of time, ends with a plain message to the operator in the studio window.

## How to make a change

- Work in small steps. Each step builds, passes tests and leaves the app usable.
- Put logic in `remnant-core` with unit tests. Keep `src-tauri` thin.
- Add or update tests with every change. Engine code without tests is not done.
- Run `cargo fmt`, `cargo clippy` and the tests before committing.
- Write clear commit messages: a short summary line, then why.
- Work on a branch and open a pull request for the maintainer to review. Never push straight to `main`, never force-push `main`, never rewrite published history.
- Update these files as part of the same change:
  - `CHANGELOG.md`: add a line under **Unreleased** for anything a user or the next agent would notice.
  - `docs/STATUS.md`: at the end of every working session, say what was done, what is in progress, what is next, and what was and wasn't tested.
  - `docs/DECISIONS.md`: when you make or change a decision, with the date and why.
  - `docs/FILE-FORMATS.md`: when any file format changes. Bump the format version if old files would read differently.
  - `docs/INSTALL-AND-SETUP.md` and `docs/VOLUNTEER-GUIDE.md`: when a button, label, message or step that they describe changes. The printable quick start guide (`docs/quick-start/RemnantScreens-Volunteer-Quick-Start.pdf`, 4 pages, made by the maintainer) sums up the same steps and keys and has no source in the repository: when a step or key it shows changes, say so in `docs/STATUS.md` so the maintainer can update it. Its QR codes open the SOP headings of the volunteer guide on the wiki (`Volunteer-Guide#sop-1-find-your-way-around` and so on), so don't rename those headings. Volunteers follow them word for word. The volunteer guide's pictures are in `docs/images/volunteer-guide/` (named `sopN-what-it-shows.png`); when a screen they show changes, say in `docs/STATUS.md` which pictures need retaking, since only the maintainer can take them. Link them as Markdown images (`![...](images/volunteer-guide/....png)`), not HTML, so the wiki copy can point them at the repository. Pictures must come from a sample library and show no personal folder paths, user names or a real church's details.
- Ask the maintainer rather than guess when a choice changes what the church sees, costs money, or can't be undone. Open questions are listed at the end of `docs/PLAN.md` and in `docs/STATUS.md`.
- Version numbers are **major.minor.fix**: the last number for a release that only fixes bugs or glitches, makes the code faster or leaner, or makes a very small change (such as a link in Settings), the middle one for new or changed features, the first for a major new version or leaving the beta. Numbers don't roll over at 9 (0.11.2 is fine); 0.x is the beta, 1.0.0 leaves beta, and 1.x.y builds on version 1 until 2.0.0. The version is set in `Cargo.toml`, `package.json` and `src-tauri/tauri.conf.json` (with `Cargo.lock` and `package-lock.json` following), which must match. A build the maintainer will try gets the next version with a pre-release ending, `-rc.1`, then `-rc.2` and so on (such as 0.10.1-rc.1), set in all those files; the clean number (0.10.1) is set only when the maintainer is ready to tag and publish the release. A version tag, once pushed, is never used again: if a tagged release fails or is pulled before it is published, skip to the next fix number. Change nothing else about the version unless the maintainer asks; see [CONTRIBUTING.md](CONTRIBUTING.md#version-numbers).

## Crash reports and the `SENTRY_DSN` secret

Crash reports are built into an app only when the `SENTRY_DSN` setting is present at build time (`option_env!` in `src-tauri/src/crash.rs`); otherwise the app never asks and never sends. CI takes it from the repository's Actions secret `SENTRY_DSN`. To set it up:

1. In Sentry, make a project for the platform Rust and copy its DSN (Project settings → Client Keys).
2. On GitHub: the repository's Settings → Secrets and variables → Actions → New repository secret, named `SENTRY_DSN`, with the DSN as its value. Only the maintainer can do this.
3. The next CI build's "Say whether crash reports are built in" step says yes or no, without printing the DSN.

Never write the DSN into the repository, a workflow file or a log. Pull requests from forks don't get the secret, so their builds have no crash reports. To try crash reports in a local build, set the variable for that one build: `SENTRY_DSN=... npm run tauri build`.

## Conventions

- Rust: edition 2021, `cargo fmt` defaults, no `unwrap()` on anything that comes from a file or the user. Errors that reach the operator are plain sentences ("John has 21 chapters, so there is no chapter 30.").
- TypeScript: strict mode, no framework. Keep UI text plain and friendly.
- Spelling: American English everywhere, in the app, code and docs (color, center, license, recognize). Quoted Bible text stays as published.
- JSON files use camelCase keys.
- User-facing words: "studio window", "sanctuary screen" or "sanctuary display", "library folder", "hymnal". Avoid "projector mode", "presentation mode".

## Where to find status

- [docs/STATUS.md](docs/STATUS.md): handoff notes, the current version, what wasn't tested, next steps, known issues and open questions.
- [DEVELOPING.md](DEVELOPING.md): building from source, where the work stands and the roadmap's next steps. The README is the front page for churches: what the app does, the download and the guides.
- [docs/PLAN.md](docs/PLAN.md), Build phases: what is built and what is still to come.
- [CHANGELOG.md](CHANGELOG.md): what changed, by version.
- [docs/DECISIONS.md](docs/DECISIONS.md): why things are the way they are.
- GitHub issues and pull requests on https://github.com/offgridvt/RemnantScreens.
