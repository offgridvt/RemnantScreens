# RemnantScreens

Free, open-source presentation software for church services. It runs on a Mac (Windows later) with two screens: a normal **studio window** for the operator, and a clean full-screen **sanctuary screen** for the congregation. The operator can keep working while slides are live.

- KJV Bible built in, looked up by reference (`John 3:16-18`, `Ps 23`, `1 Cor 13:4-7`).
- Each church imports its own hymnal from a folder of text files; no hymns ship with the app.
- CCLI license and song credit details.
- Everything the church makes lives in a library folder that can sit in iCloud Drive or another cloud folder, so it can be prepared at home and shown at church.

> **Status: version 0.1.0, the first release (beta).** Everything a normal Sabbath service needs is in place and is being tried at the first church. See [CHANGELOG.md](CHANGELOG.md) for what it does, [Next steps](#next-steps) below for what comes next, and [docs/STATUS.md](docs/STATUS.md) for the details.

## Try it

The easiest way is to download a build from GitHub Actions; see [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md). Builds are not signed yet, so macOS asks you to allow the app the first time.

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
| [docs/PLAN.md](docs/PLAN.md) | What RemnantScreens will do, and the build phases |
| [docs/STATUS.md](docs/STATUS.md) | Where the work stands and what's next |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | How the code fits together |
| [docs/DECISIONS.md](docs/DECISIONS.md) | Decisions and why they were made |
| [docs/FILE-FORMATS.md](docs/FILE-FORMATS.md) | Hymn files, the library folder and settings files |
| [AGENTS.md](AGENTS.md) | Rules and instructions for AI coding agents and contributors |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report problems and propose changes |
| [CHANGELOG.md](CHANGELOG.md) | What changed in each version |

## Next steps

Version 0.2.0 is built (see [CHANGELOG.md](CHANGELOG.md)) and waiting to be tried.

These changes are agreed for the next version (0.3.0) and haven't been built yet:

- **Delete media.** Pictures, videos, PDF slides and YouTube links can be deleted in the Media tab, after an "Are you sure?" that names the schedules and templates that use them.
- **Schedules and templates.** With no schedule open, the templates stay at the bottom of the panel and the list of schedules scrolls above them, newest date first.
- **Bold, italic and underline keys.** Cmd+B, Cmd+I and Cmd+U (Ctrl on Windows) work in freeform text boxes and announcements. Underline is a new style next to bold and italic.
- **Remote PIN in the status bar.** While the remote control is on, the status bar at the bottom of the window always shows its address and PIN.
- **A tidier Settings tab.** A short menu down the left side with five pages: **Library** (library folder, church name, CCLI number, hymnal import and sample file), **Sanctuary screen** (choosing the display and the test picture), **Look of the slides** (words, default slide, backgrounds, fonts, song credits and transitions), **During the service** (Readings look-up page, remote control and CCLI usage report) and **Help and updates** (update check, crash reports and report a problem).
- **American English.** Words in the app and its docs use American spelling: center, color and so on.
- **Font colors show in the color box.** After a color is chosen for the words, the color box shows that color; it shows white whatever is chosen today.
- **Library folder wording.** Settings suggests a local folder or a cloud folder for the library, without naming iCloud.
- **Dates as MM/DD/YYYY.** Schedule dates show as month, day and year, such as 12/20/2026.

After that:

1. **Try 0.2.0 by hand.** The Look up button with a real look-up page, paragraph ranges and lists in Readings, the remote control's QR code on a phone, the new icon in the Dock and the taskbar, and the update check once a newer version is published as a GitHub Release. The checklist is in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md).
2. **Updates that install themselves, after asking.** 0.2.0 checks GitHub for a newer version and asks, and Update now opens the download page. For the app to download and install the update itself (still only after Update now), each release needs a signed update file, which needs a signing key that the maintainer keeps as a GitHub secret. Once that is set up, test that an update installs on an unsigned Mac build.
3. **Try it in a real service.** The first church runs a Sabbath service, and what they find is fixed in fix releases.
4. **Check what hasn't been tried on a Mac yet.** Most testing so far was on Linux. Still to try on a Mac with two screens: the sanctuary output with real text, transitions, video files and video backgrounds, YouTube on the sanctuary screen, the remote control on a phone over church Wi-Fi, and a library shared between two computers through iCloud Drive. The checklist is in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md).
5. **Get ready to share with other churches.** A Pack command (one schedule and all its files in a single file, for a USB stick or another church), a tested Windows installer, code signing for Mac and Windows so they open without warnings, and a setup guide for other churches.
6. **Later.** A presenter display on a third screen, sending CCLI reports automatically if CCLI allows it, and Bible word search.
7. **Smaller gaps.** Deleting songs and media in the app, reopening the last schedule when the app starts, and a few open questions for the maintainer.

Version 1.0.0 comes when the app is out of beta. The full roadmap is under Build phases in [docs/PLAN.md](docs/PLAN.md), and open questions are in [docs/STATUS.md](docs/STATUS.md).

## Hymns and copyright

RemnantScreens never ships hymn texts. Each church imports the hymnal it is entitled to use. The three sample hymns in `samples/hymnal/` are in the public domain. The built-in KJV comes from the CrossWire Bible Society; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).

RemnantScreens is an independent project and is not affiliated with or endorsed by any church or church organization. Church names, logos and hymnals belong to their owners; none ship with the app.

## License

RemnantScreens is released under the [MIT License](LICENSE). The KJV text is in the public domain; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).
