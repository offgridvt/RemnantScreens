# RemnantScreens: copyright and license

Copyright © 2026 RemnantScreens contributors.

RemnantScreens is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License, version 3, as published by the Free Software Foundation (see [LICENSE](LICENSE)).

RemnantScreens is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

SPDX-License-Identifier: GPL-3.0-only

Versions up to 0.8.0 were released under the MIT license, and copies of them keep that license.

## Third-party software

RemnantScreens is built from the outside software below. The full license text of each one, and of every library they use in turn, is in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). That file ships inside the app, where **Settings → Help and updates → Licenses and credits** shows it, and it is installed beside the app as a plain file too.

### Built-in content

| Content | Source | License |
| --- | --- | --- |
| King James Version (1769 Oxford standard text) | [CrossWire Bible Society](https://gitlab.com/crosswire-bible-society/kjv) KJV module | Public domain, except in the United Kingdom, where it is under Crown copyright. See [content/kjv/SOURCE.md](content/kjv/SOURCE.md). |
| Red letter marks (which words Jesus spoke) | Word positions from the same CrossWire module | The module is distributed under the GNU GPL. |
| Sample hymns | [samples/hymnal](samples/hymnal/README.md) | Public domain |

The app's icon and its small line icons were drawn for RemnantScreens. The app ships no fonts, hymnals or church logos; each church adds its own.

### Main libraries

| Library | What it does in RemnantScreens | License |
| --- | --- | --- |
| [Tauri](https://tauri.app) and its dialog plugin | The app's windows, menus and file dialogs | MIT or Apache 2.0 |
| [pdf.js](https://mozilla.github.io/pdf.js/) | Shows PDF files in Media | Apache 2.0 |
| [Sentry](https://sentry.io) Rust SDK | Opt-in crash reports | MIT |
| [rustls](https://github.com/rustls/rustls) and [ureq](https://github.com/algesten/ureq) | Secure connections for the update check, the bulletin sheet and crash reports | Apache 2.0, ISC or MIT (rustls); MIT or Apache 2.0 (ureq) |
| [webpki-roots](https://github.com/rustls/webpki-roots) | The list of trusted certificate authorities | CDLA Permissive 2.0 (the list comes from Mozilla) |
| [qrcode](https://github.com/kennytm/qrcode-rust) | The remote control's QR code | MIT or Apache 2.0 |
| [zip](https://github.com/zip-rs/zip2) | Packs and backups | MIT |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | Reads hymn files saved in older text encodings | MIT or Apache 2.0, and BSD 3-Clause for its data |
| [serde](https://serde.rs) | Reads and writes the library's settings files | MIT or Apache 2.0 |
| The Rust standard library | Everywhere | MIT or Apache 2.0 |

These use about 300 smaller libraries in turn. Most are under the MIT license or the Apache License 2.0, and the rest under BSD, ISC, Zlib, the Unicode license, the Mozilla Public License 2.0 and similar licenses. THIRD-PARTY-NOTICES.txt lists them all.

The source code of each library is available from its own project.
