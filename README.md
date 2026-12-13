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

These changes are agreed for the next version (0.2.0) and haven't been built yet:

- **Take out PowerPoint import for now.** It brings in raw text only, with no fonts, pictures or placement. It comes back when it can be done properly; until then, save the PowerPoint as a PDF and use Add PDF slides.
- **Paragraph ranges in Readings.** The paragraph box takes a range or a list, such as 1-5 or 1, 3, 5, and the reference on the slides shows them.
- **A Look up button in Readings.** It opens a web page in the browser, so a passage can be found there and copied back in. The page's address is set in Settings; it is empty to begin with, and the app names no site. Needs a hands-on test.
- **A sample hymn file.** A Save sample hymn file button in Settings writes a .txt file that shows the hymn file format.
- **A QR code for the remote control.** It opens the remote page with the PIN already in it, so a phone can sign in by scanning. It shows only when opened, since anyone who sees it can control the screen, and Export saves it as a picture.
- **A new app icon.** The screen in the icon shows the Second Coming instead of a cross: a glowing cloud near the top, with rays of light shining from within it down onto a dark, curved earth, and four small people standing on the earth in the light, the two outer ones with arms raised. Kept simple enough to read at dock size.
- **Updates that ask first.** When it opens, the app checks GitHub Releases for a newer version and offers Update now or Later; it never updates by itself, so it can't disrupt a service. This needs each version published as a GitHub Release with a signed update file, and a test that updates install on an unsigned Mac build.

After that:

1. **Try it in a real service.** The first church runs a Sabbath service with 0.1.0, and what they find is fixed in 0.1.x releases.
2. **Check what hasn't been tried on a Mac yet.** Most testing so far was on Linux. Still to try on a Mac with two screens: the sanctuary output with real text, transitions, video files and video backgrounds, YouTube on the sanctuary screen, real PowerPoint files, the remote control on a phone over church Wi-Fi, and a library shared between two computers through iCloud Drive. The checklist is in [docs/TESTING-ON-MAC.md](docs/TESTING-ON-MAC.md).
3. **Get ready to share with other churches.** A Pack command (one schedule and all its files in a single file, for a USB stick or another church), a tested Windows installer, code signing for Mac and Windows so they open without warnings, and a setup guide for other churches.
4. **Later.** A presenter display on a third screen, sending CCLI reports automatically if CCLI allows it, and Bible word search.
5. **Smaller gaps.** Deleting songs and media in the app, reopening the last schedule when the app starts, and a few open questions for the maintainer.

Version 1.0.0 comes when the app is out of beta. The full roadmap is under Build phases in [docs/PLAN.md](docs/PLAN.md), and open questions are in [docs/STATUS.md](docs/STATUS.md).

## Hymns and copyright

RemnantScreens never ships hymn texts. Each church imports the hymnal it is entitled to use. The three sample hymns in `samples/hymnal/` are in the public domain. The built-in KJV comes from the CrossWire Bible Society; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).

RemnantScreens is an independent project and is not affiliated with or endorsed by any church or church organization. Church names, logos and hymnals belong to their owners; none ship with the app.

## License

RemnantScreens is released under the [MIT License](LICENSE). The KJV text is in the public domain; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).
