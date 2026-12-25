# Developing RemnantScreens

This page is for people who build, test and change RemnantScreens. What the app does, how to download it and the guides for churches are in the [README](README.md).

RemnantScreens is a Tauri 2 app: the engine is a Rust crate (`crates/remnant-core`), the app shell is in `src-tauri`, and the studio window, sanctuary screen and phone remote are a TypeScript web UI built with Vite. [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how it fits together.

## Build from source

You need Rust (stable) and Node.js 20.19 or newer, plus the platform tools listed in [AGENTS.md](AGENTS.md#setup-build-run-and-test).

```sh
npm ci
npm run tauri dev          # run the app
cargo test --workspace     # run the tests
npm run tauri build        # build an installable app
```

## Documentation

| | |
| --- | --- |
| [docs/INSTALL-AND-SETUP.md](docs/INSTALL-AND-SETUP.md) | Installing the app and setting it up the first time |
| [docs/VOLUNTEER-GUIDE.md](docs/VOLUNTEER-GUIDE.md) | Step-by-step procedures for volunteers: preparing and running a service |
| [docs/SHORTCUTS.md](docs/SHORTCUTS.md) | Keyboard shortcuts |
| [docs/PLAN.md](docs/PLAN.md) | What RemnantScreens will do, and the build phases |
| [docs/STATUS.md](docs/STATUS.md) | Where the work stands and what's next |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How the code fits together |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions and why they were made |
| [docs/FILE-FORMATS.md](docs/FILE-FORMATS.md) | Hymn files, the library folder and settings files |
| [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md) | The checks by hand on a Mac for each version |
| [AGENTS.md](AGENTS.md) | Rules and instructions for AI coding agents and contributors |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report problems and propose changes |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each version |
| [NOTICE.md](NOTICE.md) and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) | The license, the main libraries and built-in content, and the license text of every library. Remake the notices file with [tools/licenses](tools/licenses/README.md) whenever `Cargo.lock` or the web libraries change. |

## Where it stands

Version 0.10.0 (beta) is the newest release on the [Releases page](https://github.com/offgridvt/RemnantScreens/releases/latest). Everything a normal Sabbath service needs is in place, and the first church ran its first Sabbath service with it on 2026-12-19. The maintainer has done the checks by hand for every version up to 0.10.0.

Version 0.10.0 adds Bible versions from API.Bible with the church's own free key (KJV stays built in), six features each off until turned on in Settings (a Sabbath morning check, rehearsal mode, a service log, words on phones, a speaker view on the remote or a third screen, and 16:10 and 4:3 screens), a backup of the library before an update, and picking up where the service was after a surprise close. Version 0.9.0 added Undo to the freeform editor and Slide template formats, showed licenses and credits in Settings, gave YouTube a simpler Live preview and steadier controls, read fewer files while moving through the service, and was the first release under the GNU GPL v3. Version 0.8.0 added an offering slide and a special music slide, each with its own format in Settings and filled by Auto fill from the bulletin sheet; puts the remote control's order of service on the left on a tablet on its side; and makes Esc send the default slide, with Background only on B. Version 0.7.1 marks what the operator picks in blue, so gold means only live. Version 0.7.0 added typed announcements laid out by the app, a sermon slide, Auto fill of a week's schedule from the church's bulletin sheet, and YouTube controls under the Live screen. Version 0.6.0 let a freeform or announcement page be built on the default slide and added a fade for the season's photo; 0.5.x added the Bible browser and speed fixes, and 0.4.x added packs and the night blue and dawn gold look. Everything is in [CHANGELOG.md](CHANGELOG.md), and the details are in [docs/STATUS.md](docs/STATUS.md).

## Keyboard shortcuts

The shortcuts table in [docs/SHORTCUTS.md](docs/SHORTCUTS.md) is also in `src/studio/shortcuts.ts`. Keep the two the same. SHORTCUTS.md is copied to the wiki's Keyboard Shortcuts page for volunteers, so notes for developers go here, not there.

- There is no black screen button or key (the maintainer's choice, 2026-12-13); B shows the default slide's background instead.
- Since 0.8.0, Esc goes back to the default slide, like D, and Background only moved from Esc to B (the maintainer's choice, 2026-12-19).

## Library updates (Dependabot)

Dependabot (`.github/dependabot.yml`) checks once a month for newer Rust libraries, web UI libraries and workflow actions, and opens at most one pull request for each of the three, with that area's updates grouped in it. Security fixes come as soon as GitHub knows of them, also grouped per area, but only while "Dependabot security updates" is on in the repository's settings (Settings → Code security), which only the maintainer can turn on. Nothing merges by itself.

Before a Dependabot pull request can merge:

- **Remake the license notices.** Any change to `Cargo.lock` or the web libraries makes CI's notices check fail until `THIRD-PARTY-NOTICES.txt` is remade with [tools/licenses](tools/licenses/README.md) and pushed to the same branch.
- **Keep Tauri's two halves together.** The `tauri` Rust crates and the `@tauri-apps` npm packages must be on the same major and minor version, or the app won't build. They come in different pull requests (Rust and web UI), so when Tauri moves, put both updates in one pull request and merge them together.
- **Expect a Mac build.** A pull request that changes the libraries or a workflow builds the Mac app like any other, on the project's own Mac when it is running.
- **Actions are pinned to commits.** Each `uses:` line in `.github/workflows/` names a full commit SHA with its version in a comment (`actions/checkout@<sha> # v7.0.1`). Dependabot updates the SHA and the comment together. When adding an action by hand, pin it the same way. `dtolnay/rust-toolchain` is pinned to a commit of its `stable` branch, which has no version tags, so Dependabot can't move it; update it by hand now and then with `git ls-remote https://github.com/dtolnay/rust-toolchain refs/heads/stable`.
- **Big version jumps** (a new major version of Tauri, Vite or pdf.js, say) can need code changes. If one stops the monthly pull request from building, take it out into a change of its own.

Updates ship with the next release, like any other change; Dependabot pull requests don't change the version number.

## Next steps

1. **Try the guides.** Follow [docs/INSTALL-AND-SETUP.md](docs/INSTALL-AND-SETUP.md) on a Mac and a Windows PC from the Releases page, and have a volunteer new to the app run a practice service with [docs/VOLUNTEER-GUIDE.md](docs/VOLUNTEER-GUIDE.md). Fix any step that doesn't match the app, and keep both guides current when a button changes.
2. **Updates that install themselves, after asking.** The app checks GitHub for a newer version and asks, and Update now opens the download page. For the app to download and install the update itself (still only after Update now), each release needs a signed update file, which needs a signing key that the maintainer keeps as a GitHub secret. Once that is set up, test that an update installs on an unsigned Mac build.
3. **Keep using it in real services.** The first church ran its first Sabbath service with it on 2026-12-19; what they find is fixed in later releases. Each new version gets its own checks by hand in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md).
4. **Get ready to share with other churches.** A tested Windows installer, and code signing for Mac and Windows so they open without warnings.
5. **Later.** A presenter display on a third screen, sending CCLI reports automatically if CCLI allows it, and Bible word search.
6. **Smaller gaps.** Deleting added songs in the app, reopening the last schedule when the app starts, and a few open questions for the maintainer.

Version 1.0.0 comes when the app is out of beta. The full roadmap is under Build phases in [docs/PLAN.md](docs/PLAN.md), and open questions are in [docs/STATUS.md](docs/STATUS.md).
