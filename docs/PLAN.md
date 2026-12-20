# RemnantScreens plan

Plan written December 12, 2026. Copied from the planning document (rev 42) into the repository on December 12, 2026.

> This file is the product spec. Change it only when the maintainer changes a decision, and record the change in [DECISIONS.md](DECISIONS.md).

## Summary

RemnantScreens is a free, open-source presentation app for churches: simpler than EasyWorship and built around a typical Sabbath service. It runs on a Mac mini today and on Windows later, ships with the KJV Bible, lets each church import its own hymnal, and lets the operator keep working while slides are live. No code exists yet; an AI coding agent will build it from this plan, which will also live in the GitHub repository as the agent's spec.

How to read this plan: statements are decisions the maintainer made. Lines marked **(suggestion)** came from Claude during planning and the maintainer can change them. Anything still undecided is in Open questions at the end.

### Goals

- Run a full Sabbath service from one Mac mini with a studio screen and a sanctuary screen.
- Show the default slide, announcements, hymns, Bible verses, other songs and media, either on the fly or stepped through a prepared order of service.
- Never lock the operator out of the computer while slides are showing.
- Prepare the service at home and open it at church through the church's own cloud folder.
- Stay simple enough for a volunteer to run with a short introduction.
- Run on Windows too, so other churches can use it for free.
- Keep everything, including instructions for AI coding agents, in one GitHub repository.

### Non-goals (not in this plan)

- Livestreaming, recording or camera control. A separate computer and HDMI mixer handle the stream.
- Countdown timers and looping or timed announcements.
- Online accounts, logins or a hosted service.
- Full slide design like Keynote. Guest decks are shown as they are, not edited.
- The presenter (stage) display, video default backgrounds, Bible word search and direct PowerPoint import. These are planned for later versions, not v1.

## Hardware, screens and windows

The target is a Mac (such as a Mac mini) on a recent macOS with two screens; Windows support comes from the same code.

| Screen | Where it is seen | Window type | Notes |
| --- | --- | --- | --- |
| Screen 1 | Studio only | Normal resizable window, never full screen | The operator's control window. Can be moved, resized and sit beside other apps. |
| Screen 2 | Sanctuary, through an HDMI splitter | Full screen, borderless, 16:9 | Shows only what the operator sends. No menus, cursor or pop-ups ever appear here. |
| Screen 3 (future) | Presenter / stage | Full screen | Shows notes, the current and next slide. Planned for a later release. |

- Output is 16:9 widescreen. If a display reports a different shape, the slide is letterboxed, never stretched. (suggestion)
- The operator picks which display is the sanctuary output in Settings. The choice is remembered, and the app restores it when the display reconnects. (suggestion)
- If the sanctuary display is unplugged during a service, the app keeps running and shows a clear warning in the studio window. (suggestion)
- Livestreaming happens on a separate computer with a camera and an HDMI mixer that fades between the screen feed and the camera. RemnantScreens only needs to put a clean picture on Screen 2.

## The core rule: the operator is never locked out

The sanctuary screen shows only what the operator sends to it, and the operator keeps full use of the computer while it does. This fixes the biggest problem with Keynote, which takes over the computer while presenting.

While a slide is live, the operator can:

- keep building and editing the order of service, including items not yet reached;
- type or edit announcements;
- look up hymns and Bible verses and preview them;
- switch to other apps, such as a browser or email.

Nothing changes on the sanctuary screen until the operator deliberately sends something (Go live, Next, Previous, a shortcut, or the iPad remote). Editing a slide that is currently live does not change the screen until it is re-sent **(suggestion)**.

For AI coding agents, this is a hard rule: the app must never take over the studio screen, never go full screen on Screen 1, and never show dialogs, cursors or system pop-ups on Screen 2.

## Content types

Six kinds of item can go on the sanctuary screen: the default slide, announcements, hymns, other songs, Bible passages and media.

### Default slide

The default slide shows whenever nothing else is on screen.

- Background: a still photo the operator chooses by hand to match the season. Video backgrounds may come later.
- Foreground overlay: the church name, the church's wording and the church's logo, in the church's own font. The maintainer already has the logo, font and wording.
- One keyboard shortcut sends the default slide at any time.
- The overlay is set up once in Settings; changing the season's photo is a quick pick from the library **(suggestion)**.

### Announcements

- Typed by the operator inside the app.
- One shared background theme for all announcement slides.
- A slide can hold one long announcement or several short ones; the operator decides how they are grouped.
- Advanced manually, like any other slide. No loop and no timer.

### Hymnal (imported by each church)

The app ships without any hymns. Each church imports its own hymnal from a folder of text files, one file per hymn, which keeps the app simple and avoids hymn copyright questions. The maintainer already has these files for the church's hymnal. Importing the folder again updates any hymns that changed **(suggestion)**.

- File name: `NNN - Title.txt`, for example `024 - Every Star Shall Sing A Carol.txt`. The number is the hymn number.
- File contents: the title on the first line, then blocks headed `Verse 1`, `Refrain`, `Verse 2`, and so on, separated by blank lines. In the sample file the refrain is written out again after every verse, so the file is already in sung order.
- Some hymns have no refrain. All files otherwise follow the same format.
- Each verse and each refrain becomes its own slide, in the order the file lists them. A title slide comes first **(suggestion)**.
- The hymn number appears in a corner of every slide.
- Look up a hymn by number or by title.
- The operator can jump to any verse during the song, for example to skip verse 3 **(suggestion)**.

### Other songs

- The operator can add songs that are not in the hymnal, such as special music.
- They use the same format as hymn files so one importer handles both **(suggestion)**: title, then `Verse 1`, `Refrain`, `Chorus`, `Bridge` and so on.
- Added songs live in the church's own library, not inside the app, and are searchable next to the hymnal.

### Song credits and CCLI license

The app can show CCLI license information on hymns and songs.

- **Church license (suggestion):** the church's CCLI license number is entered once in Settings.
- **Per-song details (suggestion):** each hymn or song has optional fields for author, copyright and CCLI song number. The operator can type them in, and the import reads them when a file includes them, for example as `Author:`, `Copyright:` and `CCLI:` lines after the title. Files without these lines still import.
- **Credit line (suggestion):** a small line such as "Words: \[author\] · © \[year, holder\] · CCLI Song # \[number\] · CCLI License # \[church number\]" shows on the song's first or last slide. The operator picks first or last in Settings and can turn it off for a single song. This line may be smaller than 30 pt.
- Fields left empty are simply left out of the credit line, so public-domain hymns can show only the author or nothing at all **(suggestion)**.

### CCLI usage reporting

CCLI has no public way for software to send reports; only its paid partner products (such as EasyWorship, ProPresenter, Proclaim and Planning Center) can submit automatically. So version 1 prepares the report and the church submits it on CCLI's website. FreeShow, another free and open-source presenter, works the same way for the same reason ([FreeShow CCLI reporting](https://freeshow.app/docs/advanced/ccli-reporting)).

- **Usage log (suggestion):** when a song with a CCLI song number goes live, the app records it with the date. Songs that are only scheduled and never shown are not counted.
- **Counting (suggestion):** each song counts once per service, however many of its slides were shown.
- **Public-domain hymns (suggestion):** hymns with no CCLI song number are skipped.
- **Export (suggestion):** a Report button lists the songs used in a chosen date range, with title, CCLI song number and times used, as a CSV file or a printable page laid out to match CCLI's online reporting form. The log lives in the library folder so it syncs with everything else.
- **Later:** apply to CCLI to become a reporting partner, and add automatic submission only if CCLI grants access.
- **Not planned:** a script that fills in CCLI's website automatically. It would be unofficial, could break CCLI's terms, and would stop working whenever the site changes.

### Bible passages

- The King James Version is built in. It is public domain, so it can ship with the app.
- Look up by reference, for example `John 3:16-18`, `Ps 23` or `1 Cor 13:4-7`. Common abbreviations are accepted **(suggestion)**.
- The reference appears on every slide of the passage.
- Long passages split automatically across slides; see Text sizing.
- Search by words is planned for a later version.
- **Browse the books (built in 0.5.0, the maintainer's ask, 2026-12-14).** A second way to find a passage, beside the reference search, which stays at the top of the Bible tab. Under the search bar, the 66 books in their traditional order (Genesis to Revelation, not alphabetical) scroll in a list. The books column is only as wide as the longest book name needs, so the chapters and verses get the rest of the tab's width (the maintainer's ask, 2026-12-14). Clicking a book shows its chapters; clicking a chapter shows that chapter's verses as numbers and selects the whole chapter as slides, the same as typing the reference. Clicking a verse number selects that verse, and Shift-click selects a run of verses. Books with one chapter (Obadiah, Philemon, 2 and 3 John, Jude) open straight to their verses. The books list stays in view, so going back to another book or chapter is one click. A reference typed in the search bar also opens the browser at that book and chapter, with the found verses marked, so the operator can step to the chapter before or after without typing again (the maintainer's ask, 2026-12-14).

### Media

- Images and videos, shown full screen on the sanctuary display.
- Guest Keynote or PowerPoint presentations **(suggestion)**: the guest exports the deck as a PDF (or images), and the app imports it as one slide per page. This avoids depending on Keynote or PowerPoint being installed. Direct .pptx import is planned for later.
- Video controls in the studio window: play, pause, restart and volume **(suggestion)**.

## Text sizing, backgrounds and transitions

### Text sizing

- Text is never smaller than 30 pt. When a verse or passage is too long to fit at 30 pt, it splits onto more slides. The CCLI credit line is one exception and may be smaller. The other is a size the operator fixes on purpose in the look of the words or the default slide layout: The maintainer asked (2026-12-13) for an option to go under 30 pt, so a fixed size may go down to 12 pt, and the studio warns while it is under 30 pt. Automatic sizing still never goes under 30 pt.
- Short text is drawn larger, up to a maximum size, so it fills the screen well.
- A song uses one font size from start to finish: verse 1, the refrain and every other verse match. The app finds the largest size at which the longest section of the song fits, and uses it for all slides of that song.
- A Bible passage splits between verses rather than mid-verse where possible **(suggestion)**.
- 30 pt is measured on the 1920 × 1080 output, so it looks the same on any 16:9 screen **(suggestion)**.

### Backgrounds

| Content type | Background | Can change |
| --- | --- | --- |
| Default slide | Seasonal still photo | By hand, any time |
| Announcements | One shared theme | By hand |
| Hymns and songs | One background for all songs | By hand, plus an optional override for a single song |
| Bible passages | One background for all passages | By hand |
| Media | None; the image or video fills the screen | n/a |

The background and the text are separate layers. When a song has a moving background, it keeps playing smoothly through every verse and refrain instead of restarting on each slide, the way the first church's current Keynote setup works. Only the text changes between slides.

### Transitions

Each content type has its own transition type and duration, and any single item can override it.

| Content type | Default transition (suggestion) | Default duration (suggestion) |
| --- | --- | --- |
| Default slide | Fade | 1.0 s |
| Announcements | Fade | 0.5 s |
| Hymns and songs | Text cross-fade over the steady background | 0.5 s |
| Bible passages | Text cross-fade | 0.5 s |
| Media | Fade | 0.5 s |

Transition types for v1 **(suggestion)**: cut, fade, and fade through black. More can come later.

## Schedule, live control, shortcuts and iPad remote

### Order of service

- A weekly template holds the usual order of service and is reused every week.
- Each week's schedule starts from the template and can be changed freely for special weeks, without changing the template.
- Items can be added, removed and reordered at any time, including during the service.
- A typical template **(suggestion)**: Default slide, Announcements, Opening hymn, Scripture reading, Prayer, Hymn, Children's story, Sermon (with its verses), Closing hymn, Default slide. The first church's real order replaces this.

### Two ways to show things

- **Queued:** step through the prepared schedule, slide by slide and item by item.
- **On the fly:** pull up any hymn, verse, announcement or media item and send it straight to the screen without adding it to the schedule. Adding it to the schedule afterwards is one click **(suggestion)**.

### Keyboard shortcuts

Keyboard and mouse are the main controls. Proposed keys **(suggestion)**, all changeable in Settings:

| Action | Key |
| --- | --- |
| Next slide | Right arrow, Down arrow, Space, Page Down |
| Previous slide | Left arrow, Up arrow, Page Up |
| Go live with the selected item | Enter |
| Go to the default slide | D |
| Black screen (toggle) | B |
| Clear text, keep background (toggle) | C |
| Next item in schedule | Shift + Right arrow |
| Previous item in schedule | Shift + Left arrow |
| Jump to verse 1, 2, 3 … of the live song | Number keys 1–9 |

Shortcuts act only when the studio window is in front, so typing in another app never changes the sanctuary screen **(suggestion)**.

### iPad remote

- Optional. Lets someone advance slides from an iPad.
- **(suggestion)** The app serves a small web page on the church Wi-Fi. The iPad opens it in Safari, often from a QR code shown in the studio window. Nothing needs installing, and Android tablets and phones work too.
- The remote shows the live slide, the next slide, Next and Previous buttons, the schedule list, and buttons for default slide and black screen.
- A short PIN shown in the studio window stops other people on the Wi-Fi from taking control **(suggestion)**.

## Studio window layout

**(suggestion)** The studio window shows four areas at once, so the operator can see what is on screen, what comes next and the rest of the service without switching views. The maintainer hasn't specified a layout; this sketch is a starting point.

```
+------------------------------------------------------------------+
| Toolbar: Black | Clear text | Default slide | display status     |
+--------------------+---------------------------+-----------------+
| Order of service   | Library                   | Live            |
| (this week's       | (hymns, Bible, songs,     | (what the       |
|  schedule, live    |  announcements, media;    |  sanctuary sees)|
|  item highlighted) |  search; slides of the    +-----------------+
|                    |  selected item)           | Next            |
+--------------------+---------------------------+-----------------+
```

- **Toolbar:** Black, Clear text and Default slide buttons, and whether the sanctuary display is connected.
- **Order of service:** this week's schedule; the live item is highlighted.
- **Library:** tabs for hymns, Bible, songs, announcements and media, a search box, and the slides of the selected item.
- **Live and Next:** what the sanctuary sees now, and what the next press will send. Only Live reaches the screen.

The window shrinks gracefully: on a small window, Live and Next stay visible and the library collapses into a tab **(suggestion)**.

## Weekly workflow

The service is prepared at home during the week and run at church on Sabbath, with the church's cloud folder carrying it between the two computers.

### Friday prep at home

1. Open RemnantScreens on the home computer, pointed at the church library folder in the cloud.
2. Create this week's schedule from the weekly template.
3. Fill in the hymn numbers, the Scripture reading and the sermon verses.
4. Type or update the announcements.
5. Add any special music, videos, images or a guest's exported presentation.
6. Adjust the order if it is a special week.
7. Preview the slides, then close the schedule. The cloud service syncs it to the church computer.

### Sabbath morning at church

1. Turn on the Mac mini and the sanctuary display. Open RemnantScreens.
2. Open this week's schedule. The app checks that every hymn, image and video it needs is present and fully downloaded, and warns about anything missing.
3. Send the default slide to the sanctuary screen.
4. Run the service: step through the schedule, and add or show anything unplanned on the fly.
5. Make last-minute edits, such as a new announcement, while slides are live.
6. Finish on the default slide.

## Data, files and sync

RemnantScreens uses a mixed approach: the KJV Bible ships inside the app, and everything the church creates or imports, including its hymnal, lives as plain files in a library folder the church picks, which can sit in its own cloud service.

### Where each kind of data lives

| Data | Where | Why |
| --- | --- | --- |
| KJV Bible | Inside the app, read-only | Always present on every computer; updated with the app. |
| Imported hymnal, schedules, templates, announcements, added songs, backgrounds, media, church settings | Library folder chosen by the user (iCloud Drive, OneDrive, Dropbox, Google Drive, a USB drive or a plain local folder) | Build at home, open at church; the church controls its own data and cloud account. |
| Per-computer settings, such as which display is the sanctuary output and window positions | On each computer only **(suggestion)** | The home computer and church computer have different screens. |
| Search index | On each computer only, rebuilt when needed | A database inside a syncing folder can be corrupted by the sync service. |

### Options the maintainer weighed

| Approach | Pros | Cons |
| --- | --- | --- |
| Everything in a shared cloud folder | Any computer sees the whole library; works with any cloud service; no accounts to build | A live database there can corrupt; files may not be downloaded yet; two computers can edit at once |
| Everything packed inside each schedule file | One file is the whole service; easy to email or copy | Big files every week; media duplicated; song and announcement edits don't carry forward |
| Mixed (chosen) | Built-in content is always there; church files sync as plain files; a Pack command covers one-off sharing | Needs the safety checks below |

### Library folder layout (suggestion)

```
RemnantScreens Library/
  library.json            (library format version, church name)
  settings/               (default-slide overlay, logo, fonts, themes, transitions, CCLI license number)
  hymnal/                 (the church's imported hymn files, one per hymn)
  templates/              (weekly order-of-service templates)
  schedules/              (one file per service, e.g. 2026-12-19 Sabbath.rsched)
  announcements/
  songs/                  (songs added by the church, same format as hymn files)
  backgrounds/
  media/                  (images, videos, imported guest decks)
```

- All files are plain text (JSON or the hymn text format), except images and video, so they sync cleanly and can be read by a person **(suggestion)**.
- Schedules refer to media by its path inside the library, never by a full path on one computer, so the same schedule opens on both machines.

### Safety checks

- **Missing or not-yet-downloaded files:** when a schedule opens, the app checks every file it refers to. Cloud services like iCloud can leave a placeholder that isn't downloaded yet; the app asks the system to download it and warns the operator about anything still missing.
- **Open on another computer:** when a schedule opens, the app leaves a small marker file naming the computer. If another computer has the same schedule open, the app warns before editing.
- **Pack command:** bundles one schedule and every file it uses into a single file, for a USB stick or for sharing with another church. Unpacking adds the files to the library. (Changed in 0.4.0: a pack runs on its own and adds nothing to the library; see DECISIONS.md.)

## Technology choice

**(suggestion)** Build RemnantScreens with Tauri: a Rust "engine" for the heavy lifting and a user interface made with web technology (HTML, CSS and TypeScript). One codebase produces a Mac app and a Windows app, and the download stays small. The maintainer leaned toward Rust; this keeps Rust at the core.

### What each part does

| Part | Built with | Responsibilities |
| --- | --- | --- |
| Engine | Rust | Reading hymn and song files, Bible lookup, schedules and templates, library folder and sync checks, the Pack command, the iPad remote web server, crash reporting |
| Studio window | Web UI inside Tauri | Schedule, library, editors, preview, Live and Next panels, settings |
| Sanctuary output window | Separate web view, full screen on the chosen display | Draws background and text layers, plays video, runs transitions |
| Built-in content | Data files bundled with the app | KJV text only. Hymns are never bundled; each church imports its own. |

### Pros and cons

- **Pros:** one codebase for Mac and Windows; web layout is very good at fitting text to a box, which the 30 pt rule and the one-size-per-song rule depend on; video, fades and layered backgrounds come built in; the iPad remote can reuse the same interface code; small installer (roughly 10–20 MB, not 150 MB).
- **Cons:** the Mac and Windows web views are different engines (Safari's on Mac, Edge's on Windows), so slides must be tested on both; some video formats play on one and not the other, so the app should recommend MP4 (H.264); two languages (Rust and TypeScript) instead of one.

### Options set aside

- **Pure Rust interface (egui, iced, Slint):** rejected because fitting text, rendering fonts nicely and playing video are much harder there.
- **Electron:** works well but makes a much larger download and uses more memory.
- **Swift (Mac only):** would not run on Windows.
- **C++ and Qt:** capable but harder for AI agents and newcomers to change safely, and it ties the project to Qt's licensing.

### Distribution

- **Code signing:** Mac apps need an Apple Developer ID (US$99 per year) and notarization, or macOS warns that the app can't be opened. Windows apps should be signed too, or SmartScreen shows a warning. Until then, the app can be shared unsigned with instructions for opening it.
- **Updates:** Tauri's built-in updater can check GitHub Releases for new versions **(suggestion)**.

## GitHub repository, AI agent instructions and bug reports

Everything lives in one GitHub repository under the maintainer's account: the code, this plan, the instructions any AI agent needs, tests, and the release builds.

### Repository layout (suggestion)

```
remnantscreens/
  AGENTS.md          (the main guide for any AI coding agent)
  CLAUDE.md          (one line pointing Claude Code to AGENTS.md)
  README.md          (what the app is, how to install it, screenshots)
  docs/
    PLAN.md          (this document)
    ARCHITECTURE.md  (how the parts fit together)
    DECISIONS.md     (a dated log of decisions and why)
    FILE-FORMATS.md  (hymn, song, schedule and library formats)
  src-tauri/         (Rust engine)
  src/               (studio window and sanctuary output UI)
  content/           (KJV source files; no hymn texts)
  tests/
  .github/           (automatic builds and tests, issue templates)
```

### What AGENTS.md tells an agent

AGENTS.md is the file most AI coding tools read first (Claude Code reads CLAUDE.md, which points to it). It covers:

- what RemnantScreens is and who uses it, in a few lines;
- how to install the tools, run the app, and run the tests on Mac and Windows;
- where each kind of code lives;
- the hard rules, for example: never take over or full-screen the studio window; never show anything on the sanctuary screen the operator didn't send; one font size per song; never below 30 pt; never send church content in crash reports; never add copyrighted hymn texts to the repository;
- how to make a change: small steps, tests with every change, update DECISIONS.md when a decision changes, open a pull request rather than pushing to the main branch.

This keeps any agent (Claude Code, Grok, or others) working the same way, and lets the maintainer switch agents without losing anything.

### Crash and bug reports

- **Automatic crash reports (opt-in):** Sentry collects crashes and errors. Sentry offers free plans for open-source projects. The first time the app starts, it asks whether to send crash reports; the answer can be changed in Settings.
- **Report a problem button:** saves recent logs to a file and opens a pre-filled GitHub issue in the browser with the app version, operating system and a description box. The person attaches the log file if they choose.
- **Privacy rule:** reports never include church content, such as announcements, schedules, file names or song text. Only technical details like app version, operating system and the error itself.
- Filing a GitHub issue needs a free GitHub account. An email address for reports is an alternative for churches without one **(suggestion)**.

## Name, licensing and trademarks

The name is RemnantScreens. Leaving hymns out of the app settles the hymn copyright question; the code is open source (MIT at first, the GNU GPL v3 from 2026-12-20).

### Name check (December 12, 2026)

- GitHub: no repository named RemnantScreens or "remnant screens" turned up in a search.
- Web: no software called RemnantScreens turned up. Nearby names exist but are unrelated: several church apps called "The Remnant" in the App Store, and the *Remnant* video game series.
- Not checked yet: trademark databases, and whether remnantscreens.org or .com is free.
- The name avoids church and denominational trademarks.

### Hymns, song copyright and CCLI

- The public app ships no hymns in any version. Each church imports its own hymnal files and is responsible for having the right to project them, as it is today.
- This matters because a church hymnal usually mixes public-domain hymns with hymns still under copyright, each owned separately, so each hymn has to be judged on its own.
- Churches that project copyrighted songs often hold a CCLI license. The app shows the church's license number and each song's credits, as described under Song credits and CCLI license.
- The GitHub repository holds no copyrighted hymn texts; its tests use public-domain samples **(suggestion)**.

### Logo and trademarks

- Church and denominational names and logos belong to their owners. The first church can use its logo on its own default slide, but no logo ships inside the public app, and the app is not described as belonging to any denomination. Each church adds its own logo.

### Open-source license

The GNU GPL v3, chosen on 2026-12-20 (see [LICENSE](../LICENSE) and DECISIONS.md). It replaced MIT, chosen on 2026-12-13, which let anyone reuse the code, including in closed, paid products. Versions up to 0.8.0 were MIT.

Sources: [The Remnant in the App Store](https://apps.apple.com/us/app/id1501899281).

## Alternatives considered

- **EasyWorship:** the model for what the maintainer wants, but paid, broader than needed and not built around a church's own hymnal.
- **Keynote:** what the church uses now; good-looking, but it takes over the computer while presenting and has no hymn or Bible lookup.
- **DeckCraft:** an open-source presentation project (MIT/Apache) that the maintainer found; useful later for importing .pptx files, not a base for live church presenting.
- **Electron:** a way to build the app with web technology like Tauri, set aside for its larger download and memory use (see Technology choice).

## Build phases

**(suggestion)** Build in four phases, so the first church can use version 1 before any work goes into sharing it with other churches.

The phase names ("Version 1", "Version 1.1") are names for groups of work, not version numbers. Version numbers follow the rule in [CONTRIBUTING.md](../CONTRIBUTING.md#version-numbers): 0.x is the beta, and 1.0.0 comes when the maintainer says the app is out of beta.

**Where the phases stand (version 0.4.0):** phases 1 and 2 are built and waiting on the phase 2 gate. From phase 3, the remote control is already built (for any phone or tablet, not only an iPad), and the app ships no church logo. The Pack command is built (0.4.0). From phase 4, the default slide can have a video background (not yet tried on a Mac). Still to do: a tested Windows installer, Mac and Windows code signing, a setup guide for other churches, the presenter display, CCLI auto-reporting and Bible word search. Built beyond this plan, at the first church's request: freeform slides with layers and YouTube, announcements as freeform pages with rich text, fonts kept in the library, the look of the words for each kind of slide, the default slide's own layout, red letters, and readings pasted from books. [CHANGELOG.md](../CHANGELOG.md) lists everything each version does. PowerPoint import was built in 0.1.0 and taken out in 0.2.0 (see DECISIONS).

1. **Foundation** (the app skeleton)
   - Repo with AGENTS.md and the plan
   - Studio window and sanctuary window
   - Pick the sanctuary display
   - Library folder setup
   - KJV built in, hymnal import
   - Automatic tests on Mac and Windows
2. **Version 1** (ready for Sabbath)
   - Default slide with seasonal photo
   - Announcements
   - Hymns with number in the corner
   - Other songs, CCLI credits, report
   - Bible lookup by reference
   - Images, videos, guest decks (PDF)
   - Text never below 30 pt
   - One font size per song
   - Backgrounds per content type
   - Song background plays through
   - Transitions per content type
   - Weekly template and schedule
   - Show items on the fly
   - Keyboard shortcuts
   - Sync safety checks
   - Crash reports, Report a problem

   *Gate: The maintainer runs a real Sabbath service with it.*
3. **Version 1.1** (ready to share)
   - iPad remote
   - Pack command (moved up to version 0.4.0 at the maintainer's ask, 2026-12-14, and built there)
   - Windows installer tested
   - Mac and Windows code signing
   - Public build without church logo
   - Setup guide for other churches

   *Gate: open-source license chosen (done: MIT, then the GPL v3 from 2026-12-20).*
4. **Later versions** (after 1.1)
   - Presenter display (third screen)
   - Video default background
   - CCLI auto-reporting, if CCLI allows
   - Bible word search
   - Direct PowerPoint import
   - Freeform pages built on the default slide as a linked base, and pictures and videos from the Media tab used on freeform pages without a second copy, and a fade slider with a color behind the season's photo (0.6.0, the maintainer's ask, 2026-12-14; built and in review; see [plans/0.6.0.md](plans/0.6.0.md))

Version 1 is everything a normal Sabbath needs; the iPad remote and Pack wait for 1.1 because the service can run without them. Each phase is built in small steps, each with its tests, and the maintainer tries each step on the Mac mini before the next begins.

## Testing approach

**(suggestion)** Most checks run automatically every time code changes, so a non-coder can trust that a change didn't break Sabbath; a short hands-on checklist covers what only a person can judge.

### Automatic tests (run on every change, on both Mac and Windows)

- **Hymn import:** every hymn file loads; numbers and titles match file names; verses and refrains come out in sung order; hymns with no refrain work; optional author, copyright and CCLI lines are read when present. Tests use only public-domain sample hymns (suggestion).
- **Bible lookup:** references like `John 3:16-18`, `Ps 23`, `1 Cor 13:4-7` and chapter-only references return the right verses; bad references give a clear message.
- **Text fitting:** no slide text except the credit line (and a size the operator fixed under 30 pt) goes below 30 pt; every slide of a song uses the same size; long passages split; the reference and hymn number appear on every slide; the CCLI credit line appears on the chosen slide.
- **Schedules:** a schedule saved on one computer opens identically on another; templates copy correctly; Pack and unpack round-trip every file.
- **Sync checks:** missing files, cloud placeholders and "open on another computer" each trigger their warning.
- **Picture checks:** sample slides are drawn and compared with saved reference images to catch layout changes.

### Hands-on checklist (before each release)

1. On the Mac mini with both screens: the studio window stays a normal window; the sanctuary screen stays full screen and clean.
2. Run a mock service from a template, using only the keyboard.
3. While a slide is live, edit the schedule, type an announcement and switch apps; confirm the sanctuary screen doesn't change.
4. Song with a moving background: confirm it doesn't restart between verses.
5. iPad remote on the church Wi-Fi.
6. Unplug and replug the sanctuary display.
7. Build at home, open at church through the cloud folder.
8. Repeat steps 1–3 on a Windows computer.

## Open questions

None of these blocks starting v1 for the maintainer's own church; the name question matters before giving the app to other churches.

- [ ] **CCLI partnership:** apply to CCLI to become a reporting partner, so usage reports could be sent automatically later?
- [x] **Open-source license:** MIT (2026-12-13), changed to the GNU GPL v3 (2026-12-20).
- [ ] **Name:** check trademarks and whether remnantscreens.org or .com is free.
- [ ] **Hymnal source files:** confirm the full set of hymn files, and whether any hymns have extra parts (for example a second refrain or a descant), and whether they include author and copyright details or those will be typed in.
- [x] **Title slide:** no separate title slide; the hymn's name is at the top of its first slide, and Settings can turn it off.
- [ ] **Hymn number corner:** the corner is chosen in Settings (any of the four, or off). Still open: should the slide also show which verse it is?
- [x] **Song backgrounds:** a picture or a video for each kind of slide, chosen in Settings (video not yet tried on a Mac).
- [x] **Shortcuts from other apps:** slide keys work only when the studio window is in front.
- [ ] **Order of service:** The first church's actual weekly order, to become the starter template.
- [ ] **Fonts:** sizes and font for songs, Bible and announcements, and the maximum size for short text.
- [ ] **Code signing:** pay for an Apple Developer ID (US$99 per year) before sharing the app with other churches?
- [ ] **Bug reports without GitHub:** add an email address for churches without a GitHub account?
- [ ] **Other Bible versions:** KJV only, or allow churches to add other versions they hold rights to?
