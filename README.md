# RemnantScreens

Free, open-source presentation software for church services. It runs on a Mac (Windows later) with two screens: a normal **studio window** for the operator, and a clean full-screen **sanctuary screen** for the congregation. The operator can keep working while slides are live.

- KJV Bible built in, looked up by reference (`John 3:16-18`, `Ps 23`, `1 Cor 13:4-7`).
- Each church imports its own hymnal from a folder of text files; no hymns ship with the app.
- CCLI license and song credit details.
- Everything the church makes lives in a library folder, a local folder or a cloud folder, so it can be prepared at home and shown at church.

> **Status: version 0.3.0 (beta).** Everything a normal Sabbath service needs is in place and is being tried at the first church. See [CHANGELOG.md](CHANGELOG.md) for what it does, [Next steps](#next-steps) below for what comes next, and [docs/STATUS.md](docs/STATUS.md) for the details.

## Download

**[Download the newest version](https://github.com/offgridvt/RemnantScreens/releases/latest)** from the Releases page. No GitHub account is needed.

- **Mac** (Apple silicon or Intel): download the `.dmg` file, open it and drag **RemnantScreens** into **Applications**.
- **Windows**: download the `-setup.exe` file and run it (the `.msi` installs the same app).

The apps are not code-signed yet, so the first time you open one:

- **Mac:** macOS says it can't verify the app. Open **System Settings → Privacy & Security**, scroll down, click **Open Anyway** next to the RemnantScreens message and confirm.
- **Windows:** if "Windows protected your PC" shows, click **More info**, then **Run anyway**.

You only do this once for each version. The app checks for newer versions on the same Releases page and asks before doing anything.

Step-by-step help: [Installing and setting up RemnantScreens](docs/INSTALL-AND-SETUP.md) takes a church from the download to a computer ready for its first service, and the [volunteer guide](docs/VOLUNTEER-GUIDE.md) has the weekly procedures for preparing and running a service.

## Build from source

You need Rust (stable) and Node.js 20 or newer, plus the platform tools listed in [AGENTS.md](AGENTS.md#setup-build-run-and-test).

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
| [AGENTS.md](AGENTS.md) | Rules and instructions for AI coding agents and contributors |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report problems and propose changes |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each version |

## Next steps

Version 0.3.0 is the first release on the [Releases page](https://github.com/offgridvt/RemnantScreens/releases/latest), with an install and setup guide and a volunteer guide in [docs](docs/INSTALL-AND-SETUP.md). What it added is in [CHANGELOG.md](CHANGELOG.md): deleting media, the template list at the bottom of the schedule panel, bold, italic and underline keys, the remote's PIN in the status bar, Settings in five pages, American spelling, color boxes that show their color, a note to keep a cloud library's files on the computer, dates as MM/DD/YYYY, a Back up library button that saves the library as one dated zip file, and a Download link to the Releases page.

After that:

1. **Try 0.3.0 by hand.** The new checks are in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md), with the 0.2.0 checks still to finish: the Look up button with a real look-up page, the remote control's QR code on a phone, the new icon, and the update check once a version newer than 0.3.0 is published.
2. **Try the guides.** Follow [docs/INSTALL-AND-SETUP.md](docs/INSTALL-AND-SETUP.md) on a Mac and a Windows PC from the Releases page, and have a volunteer new to the app run a practice service with [docs/VOLUNTEER-GUIDE.md](docs/VOLUNTEER-GUIDE.md). Fix any step that doesn't match the app, and keep both guides current when a button changes.
3. **The next version, 0.4.0: a new look and a Pack command.** Both approved by the maintainer on 2026-12-14; not built yet.
   - **Pack and open a pack.** Schedule panel → Pack…: saves one schedule with every file it uses (hymns, songs, readings, pictures, videos, PDF slides, freeform slides, the announcements, its own backgrounds and fonts, the default slide's photo and logo, and the look of the slides) as one file, for a USB stick or another computer, so a bad library sync can't stop a service. Open a pack… runs the service straight from the pack: nothing is copied into the library folder, and the library is left as it was. While a pack is open its schedule can be changed: parts can be removed, and anything added from the library comes in as the library's version (remove an edited hymn and add the same hymn from the library, and it is the library's). Changes are kept in the pack, never in the library. Close pack goes back to the library; when the pack has unsaved changes, closing it or quitting the app asks Save (update the pack file), Save as (save a copy as a new pack), Don't save (close and lose the changes) or Cancel (stay in the pack). A pack has no secrets or computer settings in it, and YouTube videos still need the internet. It holds the church's own hymn and song files, so share one with another church only where their copyright allows. Add packing and opening a pack to the volunteer guide.
   - **A new look.** Colors from the new icon: deep night blue panels (about `#0f1a2e`, with the title and status bars darker at about `#0a1322` and items at about `#16233d`) and a warm dawn gold accent (about `#e9b44c`) in place of today's standard blue. The current item and the Live screen are framed in gold, so what the congregation sees is always obvious. Each part of the order of service has a small picture of its slide beside it. Each top tab (Hymns, Songs, Bible, Readings, Announcements, Media, Freeform) has an icon beside its name, and Settings becomes a gear icon alone, with "Settings" as its tooltip and its name for screen readers. Empty lists show an icon and a one-line hint. Light mode keeps working, with the same gold accent. Update the install and volunteer guides where they name the Settings tab.
4. **Updates that install themselves, after asking.** The app checks GitHub for a newer version and asks, and Update now opens the download page. For the app to download and install the update itself (still only after Update now), each release needs a signed update file, which needs a signing key that the maintainer keeps as a GitHub secret. Once that is set up, test that an update installs on an unsigned Mac build.
5. **Try it in a real service.** The first church runs a Sabbath service, and what they find is fixed in fix releases.
6. **Check what hasn't been tried on a Mac yet.** Still to try on a Mac with two screens: transitions, video files and video backgrounds, YouTube on the sanctuary screen, the remote control on a phone over church Wi-Fi, and a library shared between two computers through a cloud folder. The checklist is in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md).
7. **Get ready to share with other churches.** A tested Windows installer, and code signing for Mac and Windows so they open without warnings.
8. **Later.** A presenter display on a third screen, sending CCLI reports automatically if CCLI allows it, and Bible word search.
9. **Smaller gaps.** Deleting added songs in the app, reopening the last schedule when the app starts, and a few open questions for the maintainer.

Version 1.0.0 comes when the app is out of beta. The full roadmap is under Build phases in [docs/PLAN.md](docs/PLAN.md), and open questions are in [docs/STATUS.md](docs/STATUS.md).

## Hymns and copyright

RemnantScreens never ships hymn texts. Each church imports the hymnal it is entitled to use. The three sample hymns in `samples/hymnal/` are in the public domain. The built-in KJV comes from the CrossWire Bible Society; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).

RemnantScreens is an independent project and is not affiliated with or endorsed by any church or church organization. Church names, logos and hymnals belong to their owners; none ship with the app.

## License

RemnantScreens is released under the [MIT License](LICENSE). The KJV text is in the public domain; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).
