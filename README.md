# RemnantScreens

Free, open-source presentation software for church services. It runs on a Mac or a Windows PC with two screens: a normal **studio window** for the operator, and a clean full-screen **sanctuary screen** for the congregation. The operator can keep working while slides are live.

- KJV Bible built in, looked up by reference (`John 3:16-18`, `Ps 23`, `1 Cor 13:4-7`) or by browsing book, chapter and verse.
- Each church imports its own hymnal from a folder of text files; no hymns ship with the app.
- CCLI license and song credit details.
- Everything the church makes lives in a library folder, a local folder or a cloud folder, so it can be prepared at home and shown at church.
- Pack one service and every file it uses as one file, and run it on another computer or from a USB stick without touching that computer's library.

> **Status: version 0.6.0 (beta), waiting for the maintainer's review; 0.5.1 is the newest release.** Everything a normal Sabbath service needs is in place and is being tried at the first church. See [CHANGELOG.md](CHANGELOG.md) for what it does, [Next steps](#next-steps) below for what comes next, and [docs/STATUS.md](docs/STATUS.md) for the details.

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

Version 0.6.0, in review, lets a freeform or announcement page be built on the default slide (its logo, heading and wording follow Settings, and each page can hide, move or resize them), lets the freeform editor use pictures, videos and YouTube links already in the Media tab without a copy, and adds a slider to fade the season's photo toward a color behind it. Version 0.5.1 is the newest release on the [Releases page](https://github.com/offgridvt/RemnantScreens/releases/latest). It makes the app faster and lighter: adding a big video no longer holds up Next and the remote, typing in a search box no longer redraws the previews, and the slide editors and slide fitting do less work. Version 0.5.0 adds a second way to find a Bible passage: browsing the books in Bible order, then a chapter, then its verses. Version 0.4.1 fixes the Default slide while a pack is open, keeps Next working while Download now asks for files, makes Next and the Songs search lighter, and adds a User guides button in Settings → Help and updates that opens the guides on the [wiki](https://github.com/offgridvt/RemnantScreens/wiki). Version 0.4.0 added Pack and Open a pack (one schedule and every file it uses as one file, run straight from a USB stick without touching the library, with Save, Save as, Don't save and Cancel for changes), a new look in night blue and dawn gold with the live part and the Live screen framed in gold, a small picture of each part's slide in the order of service, icons on the tabs with Settings as a gear, and empty lists with an icon and a hint. Everything is in [CHANGELOG.md](CHANGELOG.md), and the [install and setup guide](docs/INSTALL-AND-SETUP.md) and [volunteer guide](docs/VOLUNTEER-GUIDE.md) cover it.

After that:

1. **Try 0.6.0, 0.5.1, 0.5.0, 0.4.1 and 0.4.0 by hand.** For 0.6.0, building on the default slide, the Media tab picker and fading the season's photo (items 51 to 55); for 0.5.1, the speed fixes (items 46 to 50); for 0.5.0, the Bible browser (items 41 to 45). The checks are in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md): packing a service, opening the pack on a computer without the library, changing it and saving it, the question when closing or quitting with changes, and the new look in light and dark mode. The 0.2.0 and 0.3.0 checks still to finish are there too: the Look up button with a real look-up page, the remote control's QR code on a phone, the new icon, and the update check once a newer version is published.
2. **Try the guides.** Follow [docs/INSTALL-AND-SETUP.md](docs/INSTALL-AND-SETUP.md) on a Mac and a Windows PC from the Releases page, and have a volunteer new to the app run a practice service with [docs/VOLUNTEER-GUIDE.md](docs/VOLUNTEER-GUIDE.md). Fix any step that doesn't match the app, and keep both guides current when a button changes.
3. **Updates that install themselves, after asking.** The app checks GitHub for a newer version and asks, and Update now opens the download page. For the app to download and install the update itself (still only after Update now), each release needs a signed update file, which needs a signing key that the maintainer keeps as a GitHub secret. Once that is set up, test that an update installs on an unsigned Mac build.
4. **Try it in a real service.** The first church runs a Sabbath service, and what they find is fixed in fix releases.
5. **Check what hasn't been tried on a Mac yet.** Still to try on a Mac with two screens: transitions, video files and video backgrounds, YouTube on the sanctuary screen, the remote control on a phone over church Wi-Fi, and a library shared between two computers through a cloud folder. The checklist is in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md).
6. **Get ready to share with other churches.** A tested Windows installer, and code signing for Mac and Windows so they open without warnings.
7. **Later.** A presenter display on a third screen, sending CCLI reports automatically if CCLI allows it, and Bible word search.
8. **Smaller gaps.** Deleting added songs in the app, reopening the last schedule when the app starts, and a few open questions for the maintainer.

Version 1.0.0 comes when the app is out of beta. The full roadmap is under Build phases in [docs/PLAN.md](docs/PLAN.md), and open questions are in [docs/STATUS.md](docs/STATUS.md).

## Hymns and copyright

RemnantScreens never ships hymn texts. Each church imports the hymnal it is entitled to use. The three sample hymns in `samples/hymnal/` are in the public domain. The built-in KJV comes from the CrossWire Bible Society; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).

RemnantScreens is an independent project and is not affiliated with or endorsed by any church or church organization. Church names, logos and hymnals belong to their owners; none ship with the app.

## License

RemnantScreens is released under the [MIT License](LICENSE). The KJV text is in the public domain; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).
