# RemnantScreens

**RemnantScreens is free, open-source presentation software for church services.** It shows hymns, Bible passages, announcements, sermons and videos on the sanctuary screen while the operator keeps working on a second screen. No subscription, no account and no ads: download it, set it up once, and use it every week.

![The sanctuary screen showing the first verse of a hymn over the season's photo](docs/images/volunteer-guide/sop1-sanctuary-screen.png)

_What the congregation sees: one clean slide, here the first verse of a hymn over the season's photo._

**[Download the newest version](https://github.com/offgridvt/RemnantScreens/releases/latest)** for Mac or Windows. No GitHub account is needed.

**Start here:** you need a Mac with macOS 11 (Big Sur) or newer, Apple silicon or Intel, or a Windows 10 or Windows 11 PC, with a projector or TV connected as a second screen. The [install and setup guide](docs/INSTALL-AND-SETUP.md) takes you from the download to your first service.

## At a glance

| | |
| --- | --- |
| **Price** | Free, for any church, forever |
| **License** | Free and open source ([GNU GPL v3](LICENSE)): use it, share it, change it, and it stays free |
| **Runs on** | Mac (Apple silicon and Intel) and Windows; a Linux build comes with each release too |
| **Screens** | Two: the studio window for the operator and the sanctuary screen (projector or TV), in 16:9, 16:10 or 4:3. An optional speaker view on the remote or a third screen |
| **Bible** | King James Version built in, works without internet. Other versions, such as the NKJV or NIV, with the church's own free API.Bible key |
| **Hymns** | The church's own hymnal, brought in from plain text files |
| **Your data** | Stays in a library folder the church owns, on the computer or in a cloud folder |
| **Status** | Beta (version 0.10.0), first used for a live Sabbath service in December 2026 |

## Run the service calmly

![The studio window with its five areas numbered](docs/images/volunteer-guide/sop1-studio-window-labelled.png)

_The studio window: the order of service on the left, the tabs in the middle, and what is live and next on the right._

- **Two screens, one job each.** The operator prepares and picks in the studio window. Nothing shows in the sanctuary until it goes live, so the next slide can be checked while the current one is up.
- **Gold means live, blue means picked.** What the congregation sees is always framed in gold, so it is never confused with what the operator is only looking at.
- **One click to go live.** Every part of the order of service has its own **Go live** button, and Next and Previous move through it slide by slide.
- **A safe key for any surprise.** **Esc** puts up the welcome slide at once. **B** shows the background alone for prayer or quiet moments, and **C** takes the words off and keeps the picture.
- **Works with a clicker.** Arrow keys, Space, Page Up and Page Down all move the slides, so an ordinary presentation clicker works. Keys **1** to **9** jump to that verse of the hymn on screen.
- **Words that fit.** Slide text is sized to the largest size that fits and is never too small to read. Long verses are split for you, and Bible passages are grouped a few verses to a slide.
- **Smooth changes.** Cut, fade or fade through black between slides, with a background video that keeps playing while the words change.
- **Any screen shape.** 16:9, 16:10 or 4:3: slides fill the screen with no black bars.

Each of these is off until the church turns it on in Settings:

- **Sabbath morning check.** One click looks the service over before it starts: empty parts, pictures or videos missing or still in the cloud, videos that won't play, Bible text not saved yet, and YouTube with no internet. Click a line to open that part.
- **Rehearsal mode.** Practice the service in the studio window while the sanctuary screen keeps what it shows.
- **Service log.** Each part that goes live is noted with the time, and **N** adds a note to the slide on the screen, such as a verse that came up late. The log is kept in the library, so it can be read at home later in the week.

## Bible passages in seconds

![The Bible tab with a passage looked up and its slides beside it](docs/images/volunteer-guide/sop5-bible-lookup.png)

_Type a reference, or browse book, chapter and verse._

- **The KJV is built in**, all 31,102 verses, with no internet needed.
- **Type a reference** such as `John 3:16-18`, `Ps 23` or `1 Cor 13:4-7`, or **browse** the books in Bible order and click the verses. The slides are ready at once, so a passage the speaker calls out can go up on the fly.
- **Other versions from API.Bible**, such as the NKJV, NIV or NASB, with the church's own free key: pick the church's default in Settings, or another version for one passage. The slides show the version, such as *John 3:16 (NKJV)*, with its copyright line. Passages are kept in the library, so the service doesn't need the internet.
- **Red letters** for the words of Jesus in the KJV, as an option.
- **Readings** from other books: paste a passage, and each slide shows its book, page and paragraph.

## Your hymnal and songs

- **The church's own hymnal.** Bring it in from a folder of plain text files, one per hymn: [Making hymn files](docs/INSTALL-AND-SETUP.md#making-hymn-files) shows the pattern, step by step. Find a hymn by number or title. Fix a typo, add or delete a hymn in Settings; importing the folder again sets the hymnal back. No hymns ship with the app, so each church uses the hymnal it is entitled to use.
- **Songs not in the hymnal** are typed in or brought in from files, and work just like hymns.
- **Song credits and CCLI.** A small credit line shows the words and music credits, the copyright and the church's CCLI license number. Each song with a CCLI number is noted when it is used, and the **CCLI usage report** saves the list as a spreadsheet for CCLI's reporting site. Nothing is sent anywhere.

## Fill the week's schedule from the bulletin

![A schedule after Auto fill, with the hymns filled in and a message saying what was filled](docs/images/volunteer-guide/sop2-auto-fill.png)

_Auto fill reads the church's bulletin sheet and fills the week's order of service._

- **Order of service templates.** Each week's schedule starts from the church's template, and parts can be added, renamed, moved and dragged into a new order.
- **Auto fill from the bulletin sheet.** Point Settings at the church's Google Sheet, and one click fills the week's hymns, Scripture reading, sermon title and speaker, offering, special music and announcements. A free bulletin template is included to start from.
- **Ready-made slides** for the sermon, the offering and special music, each on the church's own default slide, with a format in Settings to place the words and choose fonts and colors.

## Announcements, pictures and video

![A typed announcement with a picture beside it on the slide](docs/images/volunteer-guide/sop6-announcement-picture.png)

_Type the announcements, and the app lays them out on slides, with a picture or QR code beside them._

- **Typed announcements.** Type each one in a box, with bold, italic and bullets. The app fits as many as it can on each slide, in order, and splits one that is too long.
- **Pictures and QR codes** beside an announcement, or a picture on a slide of its own.
- **Freeform slides** for anything else: text, pictures, shapes and YouTube videos on a page, dragged into place. **Undo** puts back a change, here and in the slide formats in Settings, so a box moved by accident goes straight back.
- **A guest speaker's slides** as a **PDF** (a PowerPoint or Keynote talk saved as a PDF), one slide per page.
- **Videos and YouTube** on the sanctuary screen, with play, pause, restart, volume and a slider to jump to any spot. YouTube videos can show their closed captions.
- **A welcome slide** with the season's photo, the church's logo, name and wording, in the church's own fonts.

## A remote on your phone or tablet

![The remote control on a phone: the PIN page, the live and next slides with Previous and Next, and the order of service](docs/images/volunteer-guide/sop7-phone-remote.png)

_The remote on a phone: what is on the screen, Previous and Next, and the order of service._

- **The speaker can move the slides** from a phone or tablet on the church Wi-Fi. No app to install: scan the QR code in the studio and it signs in.
- **See what is on the screen and what comes next**, with Previous, Next, Background only, Default slide and the order of service to jump to any part.
- **On a tablet on its side**, the order of service is on the left, as in the studio window.
- **Protected by a PIN**, off until turned on, and only on the local network.
- **Words on phones**, if the church turns it on: anyone on the church Wi-Fi can follow the words on the screen in large print on their own phone. It shows only the words and can't change anything.
- **For the speaker:** one tap hides the remote's order of service, leaving the slides, Previous and Next and a clock on one screen of a tablet, and short messages from the operator show at the top. A speaker view can also show on a third screen.

## Prepare at home, run at church

- **One library folder** holds everything the church makes. Keep it in a cloud folder, and the schedule made at home on Thursday is ready on the church computer on Sabbath.
- **Two computers, no clashes.** If a schedule is open on another computer, the app says so. When a schedule opens, it lists any picture or video that is missing or still in the cloud.
- **Pack a service** and every file it uses as one file, for a USB stick or a spare computer, and run it there without touching that computer's library.
- **Back up the whole library** as one zip file, named with the day's date.

## Made for volunteers

- **Easy to learn.** A new volunteer who watched one service found it intuitive.
- **Step-by-step guides with pictures**: the [Volunteer guide](docs/VOLUNTEER-GUIDE.md) for each week, a printable [quick start](https://github.com/offgridvt/RemnantScreens/raw/main/docs/quick-start/RemnantScreens-Volunteer-Quick-Start.pdf) to keep beside the computer, the [install and setup guide](docs/INSTALL-AND-SETUP.md) and the [keyboard shortcuts](docs/SHORTCUTS.md). **Settings → Help and updates → User guides** opens them.
- **Updates when you want them.** The app checks for a newer version and asks before doing anything.
- **Private by default.** Crash reports are off unless the operator says yes, and they leave out the computer's name, user details and file names.

<!-- The wiki's Features page is the README down to this line. -->

## Download

**[Download the newest version](https://github.com/offgridvt/RemnantScreens/releases/latest)** from the Releases page. No GitHub account is needed.

- **Mac** (Apple silicon or Intel): download the `.dmg` file, open it and drag **RemnantScreens** into **Applications**.
- **Windows**: download the `-setup.exe` file and run it (the `.msi` installs the same app).
- **Linux**: download the `.deb` file.

The apps are not code-signed yet, so the first time you open one:

- **Mac:** macOS says it can't verify the app. Open **System Settings → Privacy & Security**, scroll down, click **Open Anyway** next to the RemnantScreens message and confirm.
- **Windows:** if "Windows protected your PC" shows, click **More info**, then **Run anyway**.

You only do this once for each version. Then follow [Installing and setting up RemnantScreens](docs/INSTALL-AND-SETUP.md), which takes a church from the download to a computer ready for its first service.

## Guides

| | |
| --- | --- |
| [Installing and setting up](docs/INSTALL-AND-SETUP.md) | From the download to a computer ready for its first service |
| [Volunteer guide](docs/VOLUNTEER-GUIDE.md) | Step-by-step procedures for preparing and running a service each week |
| [Volunteer quick start](https://github.com/offgridvt/RemnantScreens/raw/main/docs/quick-start/RemnantScreens-Volunteer-Quick-Start.pdf) | Four pages to print and keep beside the studio computer |
| [Keyboard shortcuts](docs/SHORTCUTS.md) | The keys and clicker buttons that move the slides |
| [What changed in each version](CHANGELOG.md) | Every release, newest first |

The same guides are on the [RemnantScreens wiki](https://github.com/offgridvt/RemnantScreens/wiki).

## Hymns and copyright

RemnantScreens never ships hymn texts. Each church imports the hymnal it is entitled to use. The three sample hymns in `samples/hymnal/` are in the public domain. The built-in KJV comes from the CrossWire Bible Society; see [content/kjv/SOURCE.md](content/kjv/SOURCE.md).

## About RemnantScreens

RemnantScreens was made by Ben, who helps the media team at a Seventh-day Adventist church in northern Vermont.

For Sabbath services, the team used Apple Keynote, and it came with compromises. It was hard to change a presentation partway through the service, or to add a hymn or a Bible passage on the fly. The team looked at other options, including EasyWorship, but it had compromises too, and they weren't worth its cost.

So Ben built RemnantScreens, writing the code with the help of AI. A few others on the media team tried it on their own computers and gave feedback, and each version was shaped by what they found.

RemnantScreens ran its first live Sabbath service in December 2026. Bible passages went up as they were called for, the schedule changed and slides were added during the service, and no backup Keynote presentation was needed.

It is free and open source so that any church can run its screens the same way, with a service that can change as it goes.

**Thank you** to everyone who has tried RemnantScreens and shared feedback. It has been very valuable.

**Questions?** [Ask in Discussions](https://github.com/offgridvt/RemnantScreens/discussions/categories/q-a), where other churches can see the answer too. **Problems or ideas?** [Open an issue on GitHub](https://github.com/offgridvt/RemnantScreens/issues) and pick **Report a problem** or **Suggest an idea**. Both need a free GitHub account.

## Free and open source

RemnantScreens is released under the [GNU General Public License, version 3](LICENSE) (GPL v3). Any church can use it, copy it and share it at no cost, and anyone can read the code, [report a problem](https://github.com/offgridvt/RemnantScreens/issues), [ask a question](https://github.com/offgridvt/RemnantScreens/discussions/categories/q-a), or help make it better (see [CONTRIBUTING.md](CONTRIBUTING.md)).

The GPL v3 keeps it free: anyone who shares or sells a changed version must share its full source code under the same license, so nobody can turn it into a closed, paid product. A church can still change its own copy without sharing it. Versions up to 0.8.0 were released under the MIT license, and copies of them keep that license.

Copyright © 2026 RemnantScreens contributors. RemnantScreens comes with no warranty; see the license for details. The built-in KJV text is in the public domain.

RemnantScreens is an independent project and is not affiliated with or endorsed by any church or church organization. Church names, logos and hymnals belong to their owners, and none ship with the app.

## Credits

RemnantScreens is built with [Tauri](https://tauri.app), [pdf.js](https://mozilla.github.io/pdf.js/), [rustls](https://github.com/rustls/rustls), the [Sentry](https://sentry.io) Rust SDK and about 300 other open-source libraries, mostly under the MIT license or the Apache License 2.0. Its Bible is the King James Version from the [CrossWire Bible Society](https://gitlab.com/crosswire-bible-society/kjv). Thank you to everyone who made them.

[NOTICE.md](NOTICE.md) lists the main parts and their licenses, and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) has the full license text of every library. The app shows both in **Settings → Help and updates → Licenses and credits**.

## For developers

Building from source, how the code fits together, where the work stands and what comes next are in [DEVELOPING.md](DEVELOPING.md).
