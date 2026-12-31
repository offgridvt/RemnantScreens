# Decisions

A dated log of decisions and why they were made. Newest at the bottom. Product decisions come from the maintainer (see [PLAN.md](PLAN.md)); implementation decisions were made while coding and can be revisited. When you change one, add a new entry that says what it replaces rather than editing the old one.

## 2026-12-12: The hymnal is not shipped; each church imports its own

**Who:** The maintainer. **Why:** keeps the app simple and avoids hymn copyright questions. The app imports a folder of `NNN - Title.txt` files. No copyrighted hymn text is ever committed to this repository; tests use three public-domain hymns in `samples/hymnal/`.

## 2026-12-12: Show CCLI license information; the credit line may be smaller than 30 pt

**Who:** The maintainer. Hymn files may carry author, music, copyright and CCLI song number lines after the title, and the church's CCLI license number is entered once in Settings. The app reads and stores these and shows them in a small credit line on a song's slides.

## 2026-12-12: Build with Tauri 2, with the engine in a separate Rust crate

**Who:** plan suggestion, adopted. The logic lives in `crates/remnant-core`, which has no Tauri dependency, so it can be tested quickly on any computer and in CI without a window system. `src-tauri` stays thin. The web UI is plain TypeScript with no framework, to keep the build simple and the code easy for any agent to read.

## 2026-12-12: KJV source is the CrossWire KJV module

**Why:** CrossWire's KJV is a widely used, carefully proofed electronic KJV. We take it from the npm package `@metaxia/scriptures-source-crosswire-kjv` 2.1.0 (a JSON conversion) and convert it to a simple tab-separated file compiled into the app. The converter had lost the small-capitals markup for the divine name, so our script restores LORD, GOD, JEHOVAH and JAH from the Strong's numbers. Details and the UK Crown copyright caveat are in `content/kjv/SOURCE.md`.

## 2026-12-12: Church settings live in `settings/church.json`, not in `library.json`

**Why:** the plan suggested putting the church name in `library.json`. We keep `library.json` as a small marker with the format version only, and put every church setting the operator edits (name, CCLI license number, and later fonts, themes and overlay) in `settings/`, so there is one place for them and the marker never changes after it is written.

## 2026-12-12: On macOS the sanctuary output is a borderless window above the menu bar, not macOS full-screen mode

**Why:** macOS full-screen mode moves a window to its own Space, which can switch what the operator sees and makes the output fragile when displays change. "Simple full screen" hides the menu bar and Dock for the whole app, which would also affect the studio window. A borderless window that exactly covers the chosen display, raised above the menu bar and shown on every Space, keeps the studio window untouched. **To verify on the Mac mini:** that the menu bar and Dock don't appear on the sanctuary display, and that Mission Control or switching Spaces leaves the output in place.

## 2026-12-12: The studio window cannot go full screen on macOS

**Why:** core rule: the studio window is never taken over. Its green button zooms instead.

## 2026-12-12: The output never opens on the studio's screen, and hides when its display goes away

**Why:** core rules. If the chosen display is unplugged, only one display is connected, or the studio window is moved onto the chosen display, the output hides and the studio window says why. It comes back by itself when the display returns.

## 2026-12-12: The sanctuary display is remembered by name, position and size

**Why:** monitor names alone can repeat (two identical TVs) and positions change when cables are swapped. Matching tries name + position + size first, then looser matches, and only accepts a unique match.

## 2026-12-12: Agents open pull requests; nothing is pushed to `main` directly

**Why:** The maintainer reviews and merges every change. Each stage is built on its own branch.

## 2026-12-13: On macOS the sanctuary window's frame is set in one step

**Why:** The first test on a Mac with a second display showed the output mostly above that display's top edge. Setting the position and then the size fails on macOS because AppKit keeps a window's bottom edge fixed when it resizes, so the window grew upwards. The app now finds the matching screen in AppKit's list and sets the window's frame to that screen's frame with one call (`setFrame:display:`). The geometry maths is in `remnant_core::displays` with tests for Retina and non-Retina screens placed beside, above, left of and below the main one.

## 2026-12-13: Bible verse numbers are superscript, and may be smaller than 30 pt

**Who:** The maintainer asked for superscript verse numbers. A superscript is smaller than the text around it by nature, so the verse number (0.55 of the text size) is a second exception to the 30 pt rule, beside the CCLI credit line. The verse text itself still follows the rule. The number is kept apart from the text in `SlideLine.verse`, so the renderer can draw it as `<sup>`.

## 2026-12-13: Text is measured in the engine with a width table, and the renderer only checks

**Why:** one size per song and splitting a long verse need to know how much text fits before anything is drawn, and the result must be testable without a window. The engine measures text with the character widths of Liberation Sans Bold (metric-compatible with Helvetica Bold and Arial Bold, the fonts the slides use on Mac and Windows), adds 6% to spare and wraps like the browser. The renderer still shrinks text that overflows (for a font that is wider than expected), but never below 40 px, so the 30 pt rule holds either way. The width table is in `remnant_core::fit`; if the slide font changes, the table must change with it.

## 2026-12-13: A song's sections are split until each part fits at 30 pt, then the whole song shares one size

**Why:** the plan says one font size per song and never below 30 pt. Splitting first means no part ever needs less than 30 pt; taking the smallest of the parts' best sizes means the size doesn't jump from verse to verse. Bible passages instead aim for 64 px and put as many whole verses on a slide as fit, because a reading is easier to follow with a few verses at a time than one verse per slide at a huge size.

## 2026-12-13: Schedule entries have ids, and the live item remembers its entry by id

**Why:** the operator may reorder the schedule during a service. Remembering the live entry by position would make Next jump to the wrong item after a move; an id follows the entry wherever it goes. Ids are random hex strings made by the app; a hand-edited file with missing or repeated ids gets new ones when it is read.

## 2026-12-13: The open schedule is saved after every change

**Why:** a schedule is usually made at home and used at church through a synced folder. Saving after every edit (atomically) means there is no Save button to forget and nothing is lost if the app or the computer stops.

## 2026-12-13: Picked pictures, videos and fonts are copied into the library

**Why:** the plan keeps everything the church adds in the library folder so the home and church computers share it, and paths are stored relative to the library. A photo picked from the Desktop at home would be missing at church, so the app copies it into `backgrounds/` (or `settings/` for the logo and fonts) and stores that path. A file already in the library is used where it is, and picking the same file twice doesn't copy it twice.

## 2026-12-13: The windows may load files only from the open library

**Why:** backgrounds, logos and fonts are local files, which a web page can't load without Tauri's asset protocol. Its scope starts empty and the app allows only the open library folder, so the windows can't read other files on the computer.

## 2026-12-13: The look lives in its own file, `settings/look.json`

**Why:** it changes more often than the church name and license (a new season's photo), and keeping it apart from `church.json` means an older app reading `church.json` is never confused by it. Every field has a default, so an empty or partial file works.

## 2026-12-13: The credit line shows the license number only next to a CCLI song number

**Why:** CCLI asks churches to show the song's credits and the church's license number with songs covered by the license. A public-domain hymn has no CCLI song number, and printing the church's license number under it would suggest a license is involved when it isn't. Words and music credits still show for any song that has them. When the words and music are by the same person the line says "Words and music:". The line is built in the engine (`remnant_core::ccli::credit_line`) so it is tested and the same on every screen.

## 2026-12-13: CCLI usage is noted once per song per day, when it goes live, in the library

**Why:** CCLI's report asks how many times each song was used; showing a song in a service is one use however many slides are shown, and a song repeated later the same day (for example in Sabbath School and the Divine Service) is rare enough that counting days is the safest reading. It is noted when the song goes on the screen, not when it is put in a schedule, because schedules change. Hiding the credit line doesn't stop a song from being counted. The log lives in the library (`settings/ccli-usage.json`) so the report covers both computers; the date comes from the local clock (the `chrono` crate in the app; the engine is given the date so its tests don't depend on the clock). CCLI has no way for this kind of app to send the report, so the app lists the songs and saves a CSV for the church to copy into CCLI's site; nothing is sent anywhere.

## 2026-12-13: Added songs are plain text files, and a song is known by its file name

**Why:** songs that aren't in the hymnal (choruses, special music) use the same text format as hymn files, so a church can write them in any text editor or bring in files it already has, and they sync like everything else. A schedule refers to a song by its file name in `songs/`, which the app never changes when the song is edited, so fixing a typo in the title doesn't break this week's schedule. A new song typed in the app is named after its title. Deleting songs is not in the app yet; it needs a "Are you sure?" step and a check of which schedules use the song.

## 2026-12-13: A guest's slides come in as a PDF, drawn into pictures by pdf.js in the studio window

**Why:** the plan's suggestion: the guest exports from Keynote or PowerPoint as a PDF, which every presentation app can do, so the church needs neither app. pdf.js (Mozilla's PDF reader, Apache 2.0, npm `pdfjs-dist`) draws each page in the studio window's web view at the size of the screen, and the app saves each page as a PNG in a folder in `media/`. Drawing once at import, rather than every time a slide shows, means a page appears instantly on Sabbath, looks the same on both computers, and the sanctuary window never runs a PDF reader. Nothing in the PDF runs (no scripts or forms). Version 6 is used because version 5 had a security problem with malicious PDFs (GHSA-hq66-cqwq-w95j). The legacy build is used so older Safari versions work. A Rust PDF renderer was not used because the good ones need the PDFium library shipped for each platform.

## 2026-12-13: Pictures, videos and guest slides show whole, with black bars

**Why:** a photo or a 4:3 slide deck cropped to fill a 16:9 screen loses its edges, which for a guest's slides can be words. Backgrounds behind words still fill the screen (cropped), because there nothing important is at the edge.

## 2026-12-13: A video plays once, with sound, and the studio has the controls

**Why:** a video in a service (a mission story, a baptism) is watched once and should end on its last frame rather than start again. The sanctuary window plays it; the studio window's Play/Pause, Restart and volume send a `media-control` event to both windows, and the Live preview plays the same video muted so its clock shows how far it has got. The volume applies to every video until the app is closed. Sending the same video again doesn't restart it; Restart does. Black takes the video off the screen (and stops its sound); bringing the slide back starts it again from the beginning.

## 2026-12-13: A schedule open on another computer is noticed with a marker file next to it

**Decision:** while a schedule (or template) is open, the app writes `<schedule file>.open` next to it with a random id for this computer, its name and the time. Opening a schedule with another computer's marker shows a warning naming that computer; the app then writes its own marker. Closing the schedule, opening another one, choosing another library or quitting removes this computer's marker only.

**Why:** the plan asks for a warning when the library is open on another computer, and iCloud Drive and OneDrive give no locks. A plain file next to the schedule syncs like the schedule does. The marker is not hidden (no leading dot) because some sync services skip hidden files. A random id, not the computer's name, tells the computers apart, because two Macs can have the same name. If the app crashes the marker stays; the warning shows when it was opened, so a stale one is easy to judge, and it goes away the next time that computer opens and closes the schedule. The warning is a warning, not a lock, so a forgotten marker never stops a service.

## 2026-12-13: Files still in the cloud are found by their placeholders, and downloaded only when the operator asks

**Decision:** a file counts as "still in the cloud" when iCloud's `.Name.icloud` placeholder is there instead, when macOS marks it dataless (`SF_DATALESS`), or when Windows marks it offline or recall-on-open (OneDrive's online-only files). The schedule panel lists them; Download now asks the system for them (`brctl download` on macOS, otherwise reading the file, which makes OneDrive fetch it).

**Why:** a missing background on Sabbath morning should be found when the schedule opens, not when the hymn goes live. Downloading only on a button keeps the app from pulling large videos over a church's connection without the operator knowing.

## 2026-12-13: Problem reports are a local file and a prefilled GitHub issue

**Decision:** the app keeps its own log (warnings and crashes, never church content) in the system's log folder. Settings → Help and updates → Report a problem saves it with the version and system as a `.txt` file and opens a new issue on GitHub with a short form. The operator attaches the file themselves.

**Why:** nothing leaves the computer unless the operator attaches the report, and they can read it first.

## 2026-12-13: Crash reports go to Sentry only after a yes, with the DSN set at build time

**Decision:** the `sentry` crate (panics only; `ureq` with rustls, no debug images, logs or breadcrumbs) is turned on only when the build has a DSN and the operator said yes on that computer. The DSN comes from the `SENTRY_DSN` setting at build time; CI passes the repository's `SENTRY_DSN` secret to the Build the app step. Before an event is sent, the computer's name, user, request, breadcrumbs and extras are removed, and a crash message with any word that looks like a file path or file name is replaced with "(message left out: it named a file)".

**Why:** the plan asks for opt-in crash reports with no church content. A DSN only lets someone send events to the project, so it can live in a build, but keeping it in a secret keeps it out of the repository and lets the maintainer change it without a code change. Developer builds have no DSN and never ask. File names can hold song and schedule names, and a name can have spaces, so a message that names a file is dropped whole rather than trimmed. The maintainer's Sentry account was not connected from the agent's side: the Sentry project and its DSN are his to make.

## 2026-12-13: Esc shows the default slide's background, and there is no black screen

**Decision:** there is no Black button or black-screen key. A Background only button and the Esc key show the default slide's background with no words and no logo, without leaving the live item, so Next carries on. Esc works even while typing in a search box (it is the operator's way out), but not while renaming or in a multi-line text box, where Esc is expected to cancel.

**Why:** The maintainer chose the default background with no words or logo in place of a black screen, and no keyboard shortcut for a black screen. Keeping the live item means pressing Esc during a hymn and then Next goes on with the hymn.

## 2026-12-13: The look of the words can be changed; only a size the operator fixes may go below 30 pt

**Decision:** each kind of slide (hymns and songs, Bible passages, announcements) has its own look of the words: font, color, bold, italic, shadow, line-up, up-and-down placement, and size. The size either fits the screen up to a largest size (the default) or is fixed. A schedule part and an announcement slide can override it. Automatic sizing and a hymn's name keep the 30 pt (40 px) floor. A size the operator fixes (in the look of the words, a part's or an announcement slide's own look, or the default slide layout) may go down to 12 pt (16 px), and the studio shows a warning while it is under 30 pt. Apart from that, the credit line and verse numbers are still the only smaller text. A serif or church font is measured as a little wider than the standard font, so the fitting stays safe.

**Why:** The maintainer asked for formatting options, with a choice between the default sizing and a fixed size, and then for a fixed size to be allowed under 30 pt. The 30 pt floor still protects everything the app sizes by itself; going under it is always the operator's own choice, made in plain view with a warning. 12 pt is a sanity limit so a typo can't make words vanish.

## 2026-12-13: A hymn's name goes on its first slide, at its own size, without changing the one-size rule

**Decision:** the name is a heading at the top of the first slide (up to 72 px, at least 40 px, wrapping when long). The first verse gets the space below it, is split if it has to be, and the one size for the whole hymn is worked out with that smaller space included. The hymn number stays in the corner of every slide and can be moved to the top left or turned off.

**Why:** The maintainer asked for the name at the top of the first slide and the number on each slide. Working the size out over every slide, the first one included, keeps every slide of a hymn the same size.

## 2026-12-13: The default slide can have its own layout

**Decision:** Settings → Look of the slides → Default slide → Layout → My own stores a place for the logo (left, top, width, height) and the heading and wording (left, top, width, size, line-up), set by dragging on a preview or typing numbers. Standard keeps everything centered. The app keeps every part on the stage and sizes at least 12 pt, with a warning under 30 pt.

**Why:** The maintainer asked for custom size and placement of the logo, heading and wording.

## 2026-12-13: Freeform slides are their own files, with layers on the stage, and YouTube plays only on the sanctuary screen

**Decision:** a freeform set is a `.rsfree` file in `freeform/`, named once when it is made; renaming changes only its title, so schedules that use it keep working. A page is a background plus layers (text, picture, shape, YouTube) placed in stage pixels, the same coordinates the renderer uses, so the editor's preview is the slide. The page background goes in the renderer's background layer, so a video background keeps playing from page to page, and Clear text takes the text layers away. A YouTube layer is an iframe from `www.youtube-nocookie.com` (the content security policy allows only that site in frames) and plays only in the sanctuary window; the studio's previews show a placeholder so the sound doesn't play twice.

**Why:** The maintainer asked for a freeform section where people make their own slides with their own layout and layers, and chose YouTube links for video. Keeping YouTube to one site and one window keeps the rest of the app offline and the operator's screen quiet. The cost, to tell the church: YouTube needs internet during the service and may show its own controls or ads.

## 2026-12-13: YouTube plays through a player page the app serves on 127.0.0.1

**Decision:** a YouTube layer on the sanctuary screen loads `http://127.0.0.1:<port>/youtube?v=<id>&start=<s>`, a page the app serves itself (`src-tauri/src/youtube.rs`), and that page embeds `youtube-nocookie.com` with the referrer policy `strict-origin-when-cross-origin`. The server binds to 127.0.0.1 only, on a port the system picks, starts the first time a YouTube layer is shown, answers only GET requests for that one path with a valid 11-character video id and its own `Host`, and serves no files. The app's content security policy allows frames from `http://127.0.0.1:*` as well as `https://www.youtube-nocookie.com`.

**Why:** YouTube now refuses embedded videos whose request has no `Referer` ("Error 153"), and the app's pages on macOS and Linux come from `tauri://localhost`, from which the web view sends none (the maintainer saw Error 153 on a Mac). Serving only the player page from a normal web origin fixes it without moving the whole app off `tauri://`, which would weaken its isolation. `127.0.0.1` rather than `localhost`, because macOS's App Transport Security doesn't apply to IP addresses.

## 2026-12-13: Red letters come from CrossWire's KJV, lined up with our KJV text

**Decision:** which words Jesus spoke comes from CrossWire's public-domain KJV module (`<q who="Jesus">` marks), lined up letter by letter with `content/kjv/kjv.tsv` by `tools/kjv/build-red-letters.mjs` into `content/kjv/kjv-red.tsv` (word ranges per verse). A marked word carries a private-use character that takes no room when fitting and tells the renderer to draw it in the chosen color. The option is off by default (Settings → Look of the slides → Words on the slides; since 0.6.0, Slide styles → Bible passages).

**Why:** The maintainer asked for red letters as an option. Keeping the marks in a separate file leaves the verse text, its tests and its fitting unchanged, and the build script stops if the two texts ever differ.

## 2026-12-13: Font lists offer only the fonts kept in the library

**Decision:** Settings → Look of the slides → Fonts loads font files into `settings/fonts/`, and every font list offers the standard font, the serif font and those, named by the full name inside each file (`remnant_core::fonts`). The computer's own fonts are not listed.

**Why:** The maintainer wanted only a few chosen fonts, loaded into the shared library, rather than every font on the computer. It also means both computers always have every font a slide asks for.

## 2026-12-13: Announcements are freeform pages, and text boxes take rich text as marked plain text

**Decision:** each announcement is one page of a freeform set kept in `announcements/announcements.rsfree`, edited in the freeform editor, with a `usual` page background that means the announcements background from Settings. Text layers take rich text kept as plain text with a few marks (`**bold**`, `*italic*`, `• ` bullets, blank lines between paragraphs; `src/shared/rich.ts` and `freeform::write_rich`). The old `announcements.json` is read once to make the pages, escaping any stars so the words show as typed.

**Why:** The maintainer wanted each announcement to become a small freeform slide with formatting options: parts of the text bold and others not, bullets, paragraphs and a photo. One editor for both keeps one set of code and one file format. Marks in plain text rather than HTML keep the files readable, keep older text boxes looking the same, and leave nothing that a web page could run.

## 2026-12-13: PowerPoint files are read by our own small reader, with miniz_oxide

**Decision:** `remnant_core::pptx` reads a `.pptx` (a zip of XML parts) into a freeform set: text boxes, shapes, pictures and the background, scaled to the stage. It unzips with `miniz_oxide`, which Tauri already brings in, and reads the XML with a small reader of its own, with limits on part size, number of parts and nesting. Nothing in the file is run. Tables, charts, diagrams, videos and other picture formats are left out and counted.

**Why:** The maintainer wanted PowerPoint files to come in as freeform slides that can be changed, like the PDF import but editable. A full PowerPoint library would add a large dependency for the few things a freeform page can show; the limits keep a broken or hostile file from using up memory.

## 2026-12-13: Readings are pasted; the app doesn't fetch text from outside sites

**Decision:** the Readings tab keeps passages the operator pastes, reading a reference code at the end of each paragraph when there is one (`{AA 9.1}`). The app does not fetch text from any outside site. Readings have their own background, look, transition and reference spot.

**Why:** the maintainer chose pasting, and asked us to look into fetching. Sites that hold such texts generally offer no public, documented way to fetch them, and their terms allow little more than brief quotations without permission. Pasting brief passages for a service stays within that, and keeps the app offline.

## 2026-12-13: The remote control is a small web page served by the app, behind a PIN

**Decision:** `src-tauri/src/remote.rs` serves the remote page (`remote.html`, built by Vite with the app) and a small JSON interface on the local network, on port 8484 unless changed, only while Settings → During the service → Remote control is on (off by default, kept per computer). It uses the standard library's TCP listener, not a web framework. A phone signs in with a six-digit PIN and gets a random session cookie (HttpOnly, SameSite=Strict, 12 hours); five wrong PINs from one address lock it out for a minute, and New PIN signs every phone out. POST requests must come from the page's own origin. Library files are served only from inside the library and only if they are pictures, videos or fonts. The page polls for changes once a second and draws its previews with the same renderer as the studio; videos show as stills. PINs and session ids come from the system's random numbers (`getrandom`, which the app already used through other crates). Actions go through the same commands as the studio's buttons, so the studio and the sanctuary screen follow.

**Why:** The maintainer asked for work to start on a web server for remote control, with a large preview of what is showing and the next slide. A web page needs nothing installed on the phone. Plain HTTP on the local network is all a church's Wi-Fi allows without certificates, so the PIN, the cookie rules and the origin check are what keep a visitor on the same Wi-Fi from taking over the screen; anyone who can see the PIN can still use it. The remote is off unless turned on, and where the computer's firewall is on, it asks before the first phone can connect.

## 2026-12-13: CI spends as few Actions minutes as it can

**Decision:** pushes to a branch build nothing. A pull request runs the checks once on Linux and builds only the Mac app. Windows and Linux apps are built after a merge to `main`, or when the workflow is run by hand (its `apps` input picks which). Changes to docs alone start nothing, and the app builds don't repeat the checks.

**Why:** the repository was private then, with a monthly allowance of Actions minutes that was running out in December 2026 (macOS minutes count ten times). In a public repository GitHub's standard runners are free, so this can be loosened. The maintainer tries the Mac build, so that is the one a pull request needs.

## 2026-12-13: The code is open source under the MIT license, in a public repository

**Decision:** RemnantScreens is released under the MIT license (`LICENSE`, copyright "RemnantScreens contributors"). The code moved to a new public repository with a fresh history; the earlier history stays private.

**Why:** the maintainer chose MIT so other churches can use and change the app freely. Starting the public repository with a fresh history keeps personal details from the early work out of it.

## 2026-12-13: Version numbers are major.minor.fix, starting at 0.1.0

**Decision:** the last number goes up for a release that only fixes bugs or glitches, the middle number for new or changed features, and the first for a major new version. Numbers don't roll over at 9, so 0.11.2 is a normal version. Versions starting with 0 are the beta; 1.0.0 is the first version out of beta, and 1.x.y versions build on version 1 until version 2. The public repository starts at 0.1.0, with everything built so far as the first release.

**Why:** the maintainer's rule. It tells everyone from the number alone whether a release only fixes problems. The version is kept the same in `Cargo.toml`, `package.json` and `src-tauri/tauri.conf.json`.

## 2026-12-13: PowerPoint import is taken out for now

**Decision:** replaces "PowerPoint files are read by our own small reader". Freeform → Bring in PowerPoint… and `remnant_core::pptx` are removed in 0.2.0. A guest's slides come in as a PDF (Media → Add PDF slides), as before.

**Why:** the maintainer tried it with real files: only the raw text came across, with no fonts or pictures and odd placement, so it didn't help. It may come back when it can be done properly.

## 2026-12-13: The Readings Look up button opens a page the church chooses

**Decision:** the Readings tab's Look up button opens, in the web browser, the address set in Settings → During the service → Readings → Look-up page (`readingsLookupUrl` in `settings/church.json`). It is empty until the church sets it, and the app names no site. The address must start with `https://` or `http://`.

**Why:** it saves looking for the site each time a passage is needed. The app still fetches nothing from the site (see "Readings are pasted"); the operator copies the passage and pastes it. Keeping the address as a setting keeps any one site out of the app.

## 2026-12-13: The remote control's QR code carries the PIN after a #

**Decision:** Settings → During the service → Remote control → Show QR code shows a code for `http://<address>:<port>/#pin=<PIN>`; Save QR code picture… saves it as a PNG. The QR code is made in the app with the `qrcode` crate (only the code itself, no picture libraries) and drawn as an SVG to show and a PNG (the `png` crate, already used by Tauri) to save.

**Why:** the maintainer wanted phones to sign in by scanning. Anything after a `#` stays in the phone's browser and is never sent to the computer, so the PIN doesn't appear in requests or logs; the page signs in with it and takes it out of the address so it isn't left in history or bookmarks. Since the code holds the PIN, it shows only when asked for, and a new PIN makes old codes useless.

## 2026-12-13: Updates are offered, never installed on their own

**Decision:** a little after the app opens, and from Settings → Help and updates, the app asks GitHub's API for the newest published release (`src-tauri/src/updates.rs`, with `ureq`, already in the dependency tree). If it is newer, a box offers Update now or Later. In 0.2.0, Update now opens the release's download page in the browser. A Release workflow (started by hand) builds the three apps and makes a draft release, which the maintainer publishes. Drafts and pre-releases are never offered.

**Why:** the maintainer: ask first, so an update can never disrupt a service. Installing in the app (Tauri's updater) needs every release signed with a private key kept as a GitHub secret by the maintainer; until that is set up, opening the download page is the safe half of it.

## 2026-12-13: The library is backed up as one zip file

**Decision:** Settings → Library → Back up library… saves the whole library folder as `RemnantScreens library backup YYYY-MM-DD.zip` wherever the operator chooses (`remnant_core::backup`). The zip holds a `RemnantScreens Library` folder; to bring a backup back, unzip it and choose that folder as the library. Hidden files (`.DS_Store`, iCloud placeholders, a PDF import under way) and `*.open` markers are left out; a file that can't be opened is left out and named. Pictures, videos and PDFs are stored as they are, everything else compressed. The `zip` crate is used with only its deflate support (the pure-Rust `zlib-rs` back end), so no C libraries or encryption code come with it.

**Why:** the maintainer asked for an easy backup now that the library lives in a cloud folder, where a bad copy or a sync problem could lose files. One file is easy to keep on a USB drive. A plain zip opens on every computer without the app. Writing to a `.part` file first means a backup that fails never leaves a broken zip under the chosen name, and refusing a zip inside the library keeps it from being synced or backed up into itself.

## 2026-12-13: Downloads come from GitHub Releases

**Decision:** the README's Download link goes to `releases/latest`, the newest published GitHub Release. The Release workflow (started by hand) builds the apps and makes a draft release whose notes say which file to download, how to open an unsigned app the first time, and what is new (this version's part of CHANGELOG.md). The maintainer reads the draft and publishes it.

**Why:** the maintainer wants to share the repository and have churches download the app from it. Release files can be downloaded by anyone without a GitHub account and don't expire, unlike CI build artifacts (signed-in only, 30 days). The app's update check reads the same releases, so one published release serves both. Publishing stays a person's choice, since it makes the files public.

## 2026-12-14: A new look from the icon's colors (built in 0.4.0)

**Decision:** the studio window takes its colors from the new icon: deep night blue panels (about `#0f1a2e`; title and status bars about `#0a1322`; items about `#16233d`) and a warm dawn gold accent (about `#e9b44c`) instead of the standard blue. The current item and the Live screen are framed in gold. Each part of the order of service shows a small picture of its slide. Each top tab has an icon beside its name, and the Settings tab is a gear icon alone, with "Settings" as its tooltip and accessible name. Empty lists show an icon and a one-line hint. Light mode stays, with the same gold accent. Built in 0.4.0.

**Why:** the maintainer found the plain grays and standard blue bland, and approved this look from a mockup. Gold on the Live screen makes what the congregation sees obvious at a glance, and the icon's colors make the app and its icon feel like one thing.

## 2026-12-14: Pack moves up to 0.4.0, and a pack runs on its own

**Decision:** the Pack command comes in 0.4.0 with the new look, instead of waiting for version 1.1. Pack… saves one schedule and every file it uses, with the look of the slides, as one file. Open a pack… runs the service from the pack itself: nothing is copied into the library folder, and the library is left untouched. A pack's schedule can be changed while it is open: parts can be removed, and items added from the library come in as the library's versions. Changes are kept in the pack, never the library. Close pack goes back to the library; with unsaved changes, closing the pack or quitting asks Save (update the pack file), Save as (a copy as a new pack), Don't save or Cancel. Reopening the last schedule, a presenter screen, code signing and self-installing updates stay low priority. Built in 0.4.0: a pack is a zip file named `.rspack`, opened into a folder of the app's own, and the question is the app's own (the system's message box has only two or three buttons). While a pack is open, the tabs still show and edit the library; only the order of service is the pack's.

**Why:** the maintainer's choice: a pack shouldn't fill the library with its files, and the service should show exactly what was packed. Changes made in a packed service are saved back to a pack, the maintainer's choice too. A pack on a USB stick lets a service go ahead even if the library's cloud sync fails, which matters now that libraries live in cloud folders.

## 2026-12-14: The guides live in docs and on the wiki; the app links to the wiki (0.4.1)

**Decision:** the install and setup guide, the volunteer guide and the shortcuts are written in the `docs/` folder, and the Wiki workflow copies them to the GitHub wiki after each change on `main`. The wiki is never edited by hand. In 0.4.1 the app links to the wiki from Settings → Help and updates → User guides, which opens it in the web browser. Planned for 0.5.0, it came in 0.4.1 at the maintainer's request.

**Why:** volunteers read the guides on the web without a copy of the repository, and the docs folder stays the one source, reviewed with the code.

## 2026-12-14: 0.4.1 is a fix release after a code review

**Decision:** a review of 0.4.0 found the code in good shape, with one bug and a few slow spots. 0.4.1 fixes the bug (the Default slide in a pack), lets Download now ask for files without holding up the app, reads the order of service's files once per press of Next, draws a press of Next once in the studio, and searches songs from memory while typing. Left for after the first real service: keeping the announcements and church settings in memory instead of reading them for each Next, redrawing only the part of the studio that changed, a list of the church's fonts kept in memory, and one "open" marker per computer instead of one shared file.

**Why:** the maintainer's choice: small, low-risk fixes before a service; larger changes wait until the app has run a real service.

## 2026-12-14: Browsing the Bible by book, chapter and verse (0.5.0)

**Decision:** 0.5.0 adds a second way to find a passage in the Bible tab. The reference search bar stays at the top of the tab. Under it, the books scroll in their traditional order, Genesis to Revelation, not alphabetically, in a column only as wide as the longest name needs, so the chapters and verses have room. Clicking a book shows its chapters, and clicking a chapter shows its verses. A reference typed in the search bar also opens the browser at that book and chapter, with the found verses marked, so the next or previous chapter is one click away. Clicking a chapter selects the whole chapter as slides and shows its verse numbers; clicking a verse number selects that verse, and Shift-click a run of verses, so a passage can be found and picked without typing. Books with one chapter open straight to their verses. The engine gives the book list with each chapter's verse count (`Bible::outline`) and where a reference lies (`Bible::locate`), so the browser follows any passage that is selected, from the search bar or the order of service.

**Why:** the maintainer's ask. Not every operator knows a reference or how to type it, and browsing in the order of the Bible is how people find a book in a printed one.

## 2026-12-14: What each part of the version number is for

**Decision:** in the maintainer's words: "the first digit in a release version is for major releases (and exiting beta), second is for feature upgrades, third is for bug fixes and code optimizations and very minor tweaks (like adding the help link to settings in the last release)." So 1.0.0 leaves the beta, a release with a new or changed feature raises the middle number (the Bible browser is 0.5.0), and a release with only fixes, faster or leaner code or a very small change raises the last number (0.4.1). CONTRIBUTING.md, AGENTS.md and the changelog say the same.

**Why:** the maintainer's rule, written down so every release and every agent numbers versions the same way.

## 2026-12-14: 0.5.1 is a speed release, and two suggestions were left out

**Decision:** the maintainer had a review of the code for wasted work made, and asked for 0.5.1 with the fixes that were checked and found worth doing (copying big files without holding up the app, fewer redraws while typing and dragging, fewer file reads, faster slide fitting). Two of the review's suggestions were left out on purpose. Release builds keep Rust's default of unwinding a panic, and keep their symbols: `panic = "abort"` would close the app on any crash, where `AppState::lock` is written so a crash cannot stop a service, and stripping would make crash reports unreadable. And the order of service's slide pictures and the Next preview still build the whole item: a song's slides all use one size, so its first slide can't be fitted without the others. Remembering built items between edits would remove that work, and is left for later.

**Why:** speed is worth having only where nothing a service depends on changes.

## 2026-12-14: 0.6.0 plan: freeform pages built on the default slide, media from the Media tab, and fading the season's photo

**Decision:** 0.6.0 (a feature release, after 0.5.1) lets a freeform page build on the default slide as a linked base: its background, logo, heading and wording show under the page's own layers, and a change to the default slide in Settings shows on every page built on it. Each page can hide or move parts of the base; those changes stay with that page, and every part left alone keeps following the default slide (a logo moved on one page shows a new logo picture in its moved spot). The page stores only the link and its own changes, never a copy of the default slide, the same way the announcements' "usual" background works. 0.6.0 also lets the freeform editor use pictures and videos already in the Media tab directly, without copying them. And in Settings the season's photo gets a slider to fade it and a color behind it (black, white or any), so a bold photo can be toned down; the defaults keep today's look. The fade is for the season's photo only, not the other backgrounds (the maintainer's choice). Also his choices: hiding a part on a page leaves the others where they were, a page can resize a base part as well as move it, and a new freeform set starts blank with Build on the default slide one click away. The full plan, with the maintainer's answers and the remaining suggestions, is [plans/0.6.0.md](plans/0.6.0.md). Not built until the maintainer has tried 0.5.1 and asks.

**Why:** the maintainer's ask. He chose hide-or-move over a locked base so a page can make room for its own content while still following the default slide, asked for Media tab files so a picture isn't brought into the library twice, and asked to tone down a bold photo with a color showing through.

## 2026-12-14: How 0.6.0 was built

**Decision:** built to the plan in [plans/0.6.0.md](plans/0.6.0.md), with the plan's suggestions taken (the maintainer's word). A few choices made while building: the default slide's parts get amber dashed boxes in the freeform editor, so they read as part of the default slide and not as the page's own layers; the Default slide rows in the Layers list use the words Hide and Show rather than an eye picture; a part moved out of the standard centered column is measured where the preview drew it, with a little room on each side so its words don't wrap differently; the Media tab picker is a window over the studio with a search box, and a YouTube link from it is read by a small new command (`read_youtube_link`, which reads only a `.youtube` file straight inside `media/`) and copied into the layer; and the fade slider moves in steps of 5%. Both computers need 0.6.0 to open a set built on the default slide (format version 2); sets that don't use it still open in 0.5.x.

**Why:** each keeps the plan's rules (the page stores only the link and its own changes; the sanctuary screen only draws what it is sent) while keeping the editor simple to read.

## 2026-12-15: 0.7.0 announcements, sermon slide and Settings changes (stage 1)

**Decision:** in the maintainer's words, announcements were "far to fiddly" as freeform pages, so they are typed: "one text box per announcement, keeping formatting style (usually there is a bold announcement name, then standard weight content, sometimes underline, etc.)", applied to an announcement template, "fitting as many on a sheet as possible"; a picture or QR code (an uploaded picture) "should sit beside it", and a picture alone is shown full screen without stretching. Freeform announcement pages stay as a choice in Settings ("Announcements are"), with typed announcements the default. A sermon template in Settings places and formats the sermon title and speaker, "it will generally use the default slide settings, but allow override if someone chooses to freeform a template". Settings → Look of the slides is renamed Slide template formats, Remote control gets its own Settings page, and clicking the remote's address in the status bar pops up its QR code. Built in two stages at the maintainer's choice: this stage, then Auto fill from the bulletin sheet with the smaller items.

Choices made while building: typed announcements are kept in their own file (`announcements/list.json`) and laid out by the engine into ordinary freeform pages, so the renderer, packs and the sanctuary screen need nothing new; each announcement is one rich text box (the first test build had a separate title box; after trying it the maintainer said "we can get rid of the title part of announcement and just offer a rich text box", so an old title is moved into the words in bold, and stage 2's Auto fill will put a sheet's "Label:" in bold at the start); a picture beside the words "should take about half the slide width", and a picture alone sits on the announcements background "in case the photo doesnt fill the screen"; with no list yet, one is made from the announcement pages' words so nothing typed is lost; an announcement too tall for a slide is split at its lines rather than shrunk below the template's size. The sermon is a new schedule item, `sermon`, holding its own title and speaker, so a pack or another week keeps them; its standard template is drawn as a page built on the default slide, and can show or hide the default slide's logo, heading and wording ("on and off", as freeform pages built on the default slide do); and its freeform template is a one-page set in `settings/sermon.rsfree` with [Sermon title] and [Speaker] marks.

Testing also showed that scanning the remote's QR code still asked for the PIN: the page's start-up treated the "not signed in" answer as an error before reaching the PIN from the code. It now signs in with that PIN on both paths; the PIN stays after the "#", which the phone's browser never sends, and is taken out of the address at once.

**Why:** the maintainer's asks; the choices keep one way of drawing slides, let stage 2 fill announcements and the sermon from data, and keep older files working.

## 2026-12-15: 0.7.0 stage 2, Auto fill from the bulletin sheet and smaller asks

**Decision:** in the maintainer's words, "there should be a auto-compile tab in settings that allows people to enable it. once its enabled, when someone creates a new schedule for a week, at the top of the schedule, by "pack" and "close" there should be a button to auto fill", from "a google sheet link placed in the auto-compile tab of settings", with mappings made in Settings. The settings are "in the library folder. that way its shared among computers"; the week is "the date listed in order of service "new schedule for""; a part that is already filled is replaced only if the operator says so, each time ("ask each time"); a hymn number not in the hymnal leaves its part empty with a note. The church's own sheet link is never put in the repository. A blank bulletin template ("Excel file", no personal information, made-up entries) is in the help docs with suggested mappings. The same stage brings the remote page's colors in line with the studio's ("continuity of design", following the phone's light or dark setting), play and caption controls for YouTube from Media ("player controls, and closed caption controls under the live window"), the studio window's last size ("stored locally, not in the library", size only), the Media picker's wording, and "the sermon title" for "the sermon's title".

Choices made while building: the sheet is read as CSV from Google's export address with no sign-in (so it must be shared as anyone with the link can view), and any other `https://` CSV address works too; rows are matched by their names in the first column, not by row numbers, so a row added in the middle doesn't break anything; each mapping names a schedule part by its name ("Opening hymn"), as the order of service shows it; the work out of what would change is done in the engine (`auto_fill::plan`, tested) and the studio asks and saves. YouTube's controls go through the app's own player page: it loads a small script from the same 127.0.0.1 server (`script-src 'self'`, no inline script), which talks only to its parent window and to YouTube's player, and takes controls only from its parent; the studio sends controls only to that page's own address.

**Why:** the maintainer's asks; matching rows by name and planning in the engine keep Auto fill working when the sheet grows, and keep it testable without the network.

Fixes after the maintainer's first test of stage 2 (2026-12-15): the sheet's rows were listed as dates because a link with no `gid` was read as `gid=0`, which is the tab made first, not the first tab; such a link now reads the first tab as the tabs are ordered (`export?format=csv` with no `gid`), and rows with nothing beside their name (section headings) are not offered. The church's own template ("here is a template that you can link to in the auto-compile tab of settings") replaces the one made for stage 2, with its song title rows left blank ("Leave titles blank") and the town's name taken out of its help text; Settings links to it. A YouTube video from Media stuck on Starting… and the maintainer saw no video under the Live window, so the Live preview now plays a muted copy from the same player page (`&mute=1`), as it does for video files, and its clock is used when the sanctuary screen's isn't heard; this changes the 2026-12-13 choice that only the sanctuary screen plays YouTube. A YouTube page drawn again unchanged keeps playing instead of starting over. The studio window's size is now saved a second after each resize and when the window closes, as well as on quitting, because closing the window quits the app after the window has gone.

Fixes after the maintainer's second test (2026-12-15): Settings stopped opening once Read the sheet's rows had listed a hymn or reading row. The read itself worked; drawing the list failed, because `h()` set an input's `list` as a property, which can only be read, and in a module that throws. Settings remembers its page while the app runs, so every later visit failed too. Now `h()` sets such a property as an attribute, a Settings page that can't be drawn shows a note in its place (the rest of Settings works), one part of the studio that fails to draw no longer stops the others from being drawn, and each such failure is noted once in the log. Reading the sheet gives up after 15 seconds in the app and 25 in the studio, has a Cancel button, and each read is logged (why, how long, the counts or the reason, never the link). YouTube: a pause or play that YouTube misses (while loading or buffering) is sent again until the player follows, for up to six seconds; the volume is no longer sent with every control; a player that loads again stays paused if it was paused; the Play/Pause button shows what was asked for at once and takes its clock from the sanctuary player once that has reported, instead of taking turns with the Live preview's copy. Captions start off everywhere, as the button does, are turned off with an empty caption track as well as unloading YouTube's captions, and are put back as the button says each time the video starts playing again. `settings/auto-fill.json` edited by hand still reads: a missing or `null` field is empty and a fill this version doesn't know is Not used; a file that can't be read at all leaves the page empty with a note saying why.

A small studio window (2026-12-16, the maintainer's ask after the third test): the volume slider under the Live preview ran off the edge and several panels needed a sideways scroll bar at the smallest window size (820 by 560). Rows of controls now wrap onto more lines (`.row` wraps by default), inputs never grow past their box, the library tabs put their list above the item when the window is under 1000 points wide, and Settings' menu goes across the top under 1100. Wrapping and stacking were chosen over shrinking text, so everything stays readable for a volunteer.

YouTube captions, a time slider, no clicks on the sanctuary video and renaming a schedule (2026-12-16, the maintainer's asks after testing item 77): the Captions button no longer turned captions on, because turning them off sets an empty caption track (needed so YouTube doesn't bring them back after a pause), and YouTube then kept them off. Turning them on now asks for a track by the computer's language (English if it can't tell), again once the captions have loaded. The sanctuary screen's YouTube video takes no clicks (`pointer-events: none`) or keys (`disablekb=1`), so the operator can't change it there in front of the church and the studio is the only control; because of that, the studio gets a slider to go to any spot in the video (a `seek` control, for video files too). The Live preview's muted copy is told to jump or play or pause when it is more than two seconds, or a play state, away from the sanctuary screen's player, at most every three seconds. A saved schedule can be renamed from the schedule list; its file name follows its title and date, as when it was made. One open on another computer (its open marker) is not renamed, because that computer would keep saving under the old name and make a second copy.

One click of Pause, and ads (2026-12-16, the maintainer's report that Pause sometimes took two clicks, and question about ads): the player page dropped the operator's Pause as soon as YouTube said it wasn't playing, which it also says while starting or showing an ad, so YouTube then played anyway; and the studio's button went back after a fixed 2.5 seconds. Now the player page keeps the last Pause or Play until the next press, sends it again for six seconds, and puts the player back whenever it later starts or stops against it; the studio's button keeps what was pressed until the sanctuary screen's player agrees (six seconds at most). Ads: a video whose owner allows ads can show them in the embedded player, the privacy-enhanced embed doesn't stop them, and YouTube's player can't be told to skip one, so with clicks off a skippable ad plays to its end. The Live preview's catch-up now waits while either clock stands still (an ad or loading), so it doesn't fight an ad. A YouTube Premium sign-in in the app was looked at and left out: Google blocks Google account sign-ins in apps' web views (macOS included), WebKit keeps the embedded player from seeing a sign-in, and Google doesn't say Premium removes ads in other apps' embeds. Videos from a channel without ads, or a video file in Media where allowed, avoid ads.

## 2026-12-17: Blue for what's picked, gold only for what's live (0.7.1)

**Decision:** the maintainer found that the volunteer guide says "gold means live", while whatever the operator clicked got the same gold frame and a pale gold fill, and chose to change the color ("Change the color"). Picked things now use a quiet blue (`--select`, `--select-soft` and `--on-select` in `studio.css`: about `#2563eb`, `#e1eafd` and white in light mode, `#60a5fa`, `#1b3561` and night blue in dark mode): order of service parts, list rows (with a thin blue bar at the left), slide cards, the Bible tab's chapter and marked verses, Settings' menu, the active tab's line and icon, the freeform editor's current page number (a new `.btn.selected`, in place of the gold primary button) and its picked default-slide part (blue and still dashed), and the drag-and-drop marks. Keyboard focus rings and hover frames are blue too, so no gold appears just from pointing at something. Gold stays for the live part, the Live preview, the Live label, the main buttons, and the brand touches that aren't about picking (the empty-list icons, the pack bar, the edges of pop-ups). A part that is both picked and live keeps the gold frame over the blue fill. The remote page shows nothing as picked, so it is unchanged.

**Why:** gold on the sanctuary screen's content is how a volunteer sees at a glance what the congregation sees; sharing it with selection made the guide's rule half true and could be mixed up during a service. Blue is the usual color for a selection, stands apart from the gold in both modes, and keeps its contrast (blue frames about 4.3:1 or better against their backgrounds; text on the pale and dark blue fills over 10:1).


## 2026-12-19: Offering and special music slides, filled from the bulletin sheet (0.8.0)

**Decision:** the maintainer asked for an offering slide that takes the bulletin sheet's offering designation, and a special music slide with the performer's name. The offering slide is the title "Offering" and the designation only (not the person taking it, the maintainer's choice); the special music slide is the title "Special Music" and the performer, with no song line because the sheet has no song field. Both rows can be mapped in Settings → Auto-compile like the others, and the first church's sheet has them as *Offering designation* and *Special Music*. The two are new item kinds, `offering` and `specialMusic`, with the default slide's content kind (its photo, fade and transition). An empty line shows the heading alone. The first test build drew them as the default slide with its heading and wording replaced; after trying it (2026-12-19) the maintainer asked for a format of their own in Settings, like the sermon's, to place the filled-in parts and keep or override the default slide's elements. Each now has a format in `look.json` (`offeringLook`, `specialMusicLook`) of the same shape as the sermon template, drawn by the same code as the standard sermon template; there is no freeform choice for them, which the maintainer didn't ask for. They are added with Add offering and Add special music, typed on the part like the sermon, or filled by Auto fill (fill kinds `offering` and `specialMusic`).

Choices made while building: the maintainer asked for an Offering part after Response to Prayer and a Special Music part after it and before the Scripture reading, matching the sheet, but those parts were in no existing template, so Auto fill adds whichever the schedule lacks at that place (the offering after *Response to Prayer*, else *Prayer*; special music just before the Scripture reading), and adds special music only in a week whose row names someone, since not every week has it. An existing part is always filled, empty or not. Settings saved by 0.7 listed the two rows as Not used, because nothing could use them then; a new `suggested` number in `auto-fill.json` gives them their suggestion once, so the first church doesn't have to change Settings, while a row set back to Not used stays so. The starter template is unchanged.

**Why:** using the default slide keeps the two slides matching the church's own look with nothing new to set up in Settings; adding the parts where the sheet has them lets Auto fill work on the first church's existing template.

## 2026-12-19: Esc goes back to the default slide; Background only moves to B (0.8.0)

**Decision:** the maintainer asked for Esc to send the default slide ("Esc is a more intuitive quick keystroke to get back to the default slide"), with D still doing the same and C still clearing the text, and chose B for Background only, which had been on Esc since 2026-12-13 (see that entry). Esc keeps its old reach: it works while typing in a search box, but not while renaming or in a multi-line or announcement box, and dialogs, pickers and drags still take Esc for themselves. B follows the other letter keys and is ignored while typing.

**Why:** a volunteer reaching for a key in a hurry reaches for Esc, and the safe place to go back to is the default slide; Background only is used less often, for prayer, and B names it.

## 2026-12-20: The license changes from MIT to the GNU GPL v3

**Decision:** from the version after 0.8.0, RemnantScreens is released under the GNU General Public License, version 3 only (`LICENSE`, SPDX `GPL-3.0-only` in `Cargo.toml` and `package.json`), still copyright "RemnantScreens contributors". Releases up to 0.8.0 were MIT and copies of them keep that license. This replaces the MIT decision of 2026-12-13.

**Why:** the maintainer didn't want the MIT license's freedom for anyone to make a closed, paid product from the app. Under the GPL v3, anyone who shares or sells a changed version must share its source under the same terms. The libraries the app uses are under permissive licenses (mostly MIT or Apache 2.0, a few BSD, ISC, Zlib, Unicode or MPL 2.0), all of which can be used in a GPL v3 app.

## 2026-12-20: License notices ship inside the app

The maintainer compared the project with another open-source church presentation app that lists the software it uses, and asked whether RemnantScreens credits its libraries properly. Every library's license is compatible with the GPL v3, but the installers carried no license texts, while the MIT, BSD and Apache licenses ask for their notices to go with copies of the program and the GPL asks for its own text to go with it too. The maintainer chose all four fixes:

- `THIRD-PARTY-NOTICES.txt` at the top of the repository holds the license text of every outside library, made by `tools/licenses/make-notices.mjs` with cargo-about (Rust libraries in `Cargo.lock`, for all three systems) and from `node_modules` (the web libraries bundled into the pages). It is committed rather than made during each build, so a local build has it and changes to it show in pull requests; CI fails if it no longer matches `Cargo.lock`.
- The app shows `LICENSE` and the notices in Settings → Help and updates → Licenses and credits, loaded only when opened, and `bundle.resources` installs both files beside the app.
- The README has a Credits section, and `NOTICE.md` gives the copyright, the license and a table of the main parts.

`tools/licenses/about.toml` lists the licenses accepted, all compatible with the GPL v3; a library under any other license stops the script until someone checks it.

## 2026-12-20: Cleanups from a review for stacked fixes

**Decision:** after a review of the code for fixes layered on fixes and wasted work (the maintainer asked for it and chose every suggested cleanup), these were changed:

- The Live preview shows a box for a YouTube video instead of playing its own muted copy (the maintainer's choice). The studio's video controls take their clock only from the sanctuary screen's player, so the code that kept the two players in step (and the player page's `mute=1`) is gone.
- The player page (`youtube-player.js`) is the one place that keeps the operator's last Play or Pause, and a jump with the slider, until YouTube follows; it reports `wanted` beside the real state, so the studio's own six-second holds are gone. When the page loads, the stage sends it one `start` message with the volume, captions and pause so far, instead of three. It reports only changes, at most about twice a second for the clock.
- Captions are applied when the player is ready, when the button is pressed and whenever playing starts, with one retry a second later.
- With no player page, the sanctuary screen shows nothing where the video would be, and the studio says why, instead of embedding YouTube directly (which shows Error 153 on a Mac and can't take the studio's controls). The content security policy's `frame-src` keeps only `http://127.0.0.1:*`.
- Small library files that Next, Previous and Go live read (church settings, announcement pages and list, the sermon template, freeform sets, readings) go through `remnant_core::file_cache`: kept in memory once read whole, and read again when the file's size, change time or (on macOS and Linux) the file itself differs. A missing or unreadable file is read every time, so its message is unchanged. CCLI usage is noted on a thread of its own (`UsageLog::note`), with writes taking turns.
- The studio window's size is saved by one waiting thread per drag; the remote control's server blocks in `accept` and is woken by a connection from the app when it should stop; dragging in the four slide editors is shared code (`box-drag.ts`); unused engine functions were removed.

**Why:** the YouTube controls took five changes in 0.7.0, each adding timers on top of the last, so it was hard to tell which was in charge; two players also meant two downloads and ads out of step. Reading files while the app is locked is the most likely way a press of Next could be slow with a cloud library. Left alone on purpose: the studio redrawing on every change (each part already skips work when its data hasn't changed) and the two announcement styles (both are choices in Settings). The full review is outside the repository.

## 2026-12-20: Undo in the freeform editor and Slide template formats (0.9.0)

**Who:** the maintainer asked for an Undo button in the freeform editor and in Slide template formats, where a logo or text could be moved by accident, holding no more than 5 changes, and agreed to this reading of it: it undoes moves, resizes, text and style changes, and adding or deleting a box; each editor keeps its own 5 and empties them when it closes; Ctrl+Z (Cmd+Z on a Mac) undoes too, except while typing in a text box, where it undoes the typing as usual. There is no Redo; the maintainer didn't ask for one.

Choices made while building: Undo keeps whole copies of how things were before each change (a freeform set, or `look.json`'s settings) rather than a list of separate edits, since both are small and every change goes through one save, so no kind of change can be missed. In the freeform editor a step is kept when the editor saves, a moment after the change, so a drag or a run of typing in one text box is one step and not dozens; a change still waiting to be saved is the one Undo puts back. Undo brings back the page and layer the change was on. Renaming a freeform set is not undone (it renames a file). In Slide template formats each save is one step; files brought into the library for a photo, logo or font stay there when their choice is undone. Leaving the Slide template formats page or Settings counts as closing it; leaving the Announcements tab closes the announcement pages, as it already did for saving. The shared parts are in `src/studio/undo.ts`.

## 2026-12-23: API.Bible and the opt-in features (0.10.0)

**Who:** the maintainer asked for Bible versions from API.Bible and six new features, each with its own switch in Settings and off until turned on, and agreed to the reading of each before coding. These were the maintainer's decisions: the church's API.Bible key is saved in the library (one library is one church); passages are kept in the library and fetched again before 30 days; past 30 days with no internet the app warns and shows the KJV; the bulletin sheet doesn't name a version, so Auto fill uses the default from Settings → Bible; the copyright line is placed like the hymn and song credits; the version box sits to the right of the Bible search bar, and the search bar, version box and Look up fill the width of the tab at one height (the search bar stretches; it takes the version box's place when there is none), and a version chosen there lasts until the app is closed; a Bible part shows its version, and picking it opens the Bible tab at that version, where changing it fetches the part again; usage is reported to API.Bible without names; the Note button sits at the bottom of Live and Next and opens a small box that doesn't block anything; the service log is kept in the library; the speaker view has its own Settings page with a third display, a plain clock and no countdown, and a message only the speaker sees (after trying the first test build, the maintainer folded the tablet page into the remote control as a Speaker view layout, with the remote's PIN); rehearsal mode keeps everything in the studio; the screen shapes are 16:9, 16:10 and 4:3; and Undo no longer gives a number.

**Choices made while building** (the maintainer can change any):

- API.Bible lists over 250 versions for any key, most in other languages, so Settings → Bible has a ticked list with a filter: only ticked versions show in the Bible tab, and the default must be one of them.
- The footer now names the version for the KJV too (*Psalm 23 (KJV)*), so every passage says which it is. The KJV shows no copyright line; red letters are for the KJV only, since API.Bible's text has no marks for the words of Jesus.
- A passage that can't be fetched shows the KJV for now, with a note in the status bar and on the schedule part; the part keeps its version, so it shows that version once the text arrives. A kept passage 30 days old or more that can't be fetched again is deleted, as API.Bible's terms ask.
- The key never goes in a pack, but the kept text of the passages a pack's schedule uses does, so a packed service runs without internet.
- Usage reports are sent only for passages put on the sanctuary screen, not previews and not during rehearsal mode, with a random number for the computer and one for each run of the app. They wait in `bible-usage.json` while there is no internet (at most 2,000).
- Rehearsal mode is the same for the whole church library (its switch is in `settings/features.json`), but the app always opens with it off, and stopping it puts the default slide on the sanctuary screen so nothing stale stays up. The words page and the speaker view follow the studio in rehearsal: the words page shows what the sanctuary screen holds, the speaker view what the studio shows.
- The Sabbath morning check names an empty part but says that's fine for a prayer or a heading, since many orders of service have such parts on purpose. Videos are checked by loading them in the studio for up to 8 seconds; YouTube only by whether youtube.com answers.
- The service log leaves out the default slide, which goes up many times a service, and keeps one file a day in the computer's own time.
- Words on phones uses the remote control's port, and its server runs when either is on. The words page needs no PIN, as asked, and shows only words.
- On the remote, the maintainer chose one button, Hide or Show order of service, in place of Remote and Speaker view tabs. Hidden, the page keeps Background only and Default slide and fits a tablet on its side with no scrolling (the slide on the screen is as large as the height allows, the rest in a column on the right); the phone remembers the choice. The clock and the operator's message show either way, the message in white on a strong red that nothing else uses. The message box under Live and Next shows while the remote or the third display is on.
- From the second test build: the copyright line goes on the first, the last or every slide, with no Off choice, and the words page shows the reference with the words, in their color and growing with A+ and A−.
- From the first test build (the maintainer's choices): a Bible part has no Hide credit button, since API.Bible's publishers ask for their line; the Rehearsal button sits at the far left of the toolbar; the hymn title, hymn number and Bible reference take the words' color and a size from the words' (about two thirds of it, never under 30 pt for the number and reference; the title no larger than it was fitted at); the words page's QR code can be saved; Settings tells the church to give the computer a fixed address in the router.
- The maintainer asked for an option to send the service log with crash reports. Crash reports go to Sentry by themselves, and the project's rule is that they never carry church content, so the option is on the problem report instead: a tick box, off by default, shown when the service log is on, that adds today's log without the church's name to the file the operator reads and attaches. AGENTS.md's rule 7 names this one exception.
- The remote on an iPad showed a freeform page's lines closer together than the screen: its empty lines were dropped. It couldn't be reproduced here. Each line of rich text now has at least one line's height, line ends from pasted text (a carriage return or a Unicode line or paragraph separator, which browsers draw differently) become ordinary line breaks, a line of spaces only counts as empty, and the remote page turns off Safari's text autosizing (an iPad enlarges small-looking text on its own, which is the likeliest cause, since the previews are the slide scaled down); item 132 checks it.
- Screen shapes keep every saved position in the 1920 × 1080 stage and scale left and width sideways on a narrower stage, so no library file changes and a 16:9 church sees nothing new. Text slides are fitted to the narrower box. The editors stay 16:9, so the Next preview is where to check a page on a 4:3 screen. Freeform text is made smaller on a narrower stage, never below 40 px.
- The Undo count was also taken out of the Undo button's tooltip and the freeform editor's hint.

## 2026-12-23: A backup before an update, and picking up after a surprise close (0.10.0)

**Who:** the maintainer agreed to a quiet library backup before an update changes stored data, to the app picking up where it was after it closes mid-service, and to finishing the cleanups from the December review; code signing is left for later, as it costs money.

- **When the backup is made.** The app can't tell in advance which update will change a file, so it backs up the first time each newer version opens the library on each computer (`lastVersion` in the computer settings). Pre-release test builds count as versions, so a tester gets a backup too.
- **What it holds and where.** Pictures, videos, sounds, PDFs and fonts are left out: no update changes them, and they would make the backup slow and large at every update. Files still in the cloud are left out so the app never waits on a download as it starts. It goes in the app's data folder on the computer, not in the library, so it isn't synced or copied into a backup of itself; the newest three are kept. Settings → Library shows the newest and opens the folder.
- **Picking up after a surprise close.** What is open and live is written to a small file on the computer after each change (on its own thread) and deleted on a normal quit, so its presence at start means the app didn't quit. The schedule opens again and what was on the screen is picked, not sent: the sanctuary screen keeps the default slide until the operator presses Enter or Go live, so nothing appears on the screen that no one sent (core rule 2). The file is deleted as soon as it is read, so a schedule that makes the app close can't do it at every start. A pack isn't opened again by itself (its unpacked copy is cleared at start, and its changes since the last save are gone); the status bar names it. During rehearsal mode nothing is noted as live.
- **The review's cleanups.** 0.8.2 did nearly all of them (the YouTube changes, files kept in memory for Next, one thread for a window resize, the remote's server waiting without waking, one shared drag and resize helper, and most of the unused code). The last two functions only tests used are now built for the tests only.

## 2026-12-25: Fixes from a code review, pinned actions and the README's About section

**Who:** the maintainer asked for one pull request with fixes from a code review, and chose to pin the workflows' actions and to keep the README's About section as it is.

- **Plain file names before a path is built.** Making a schedule from a template and renaming a schedule now check the file name with the engine's own checks (`schedule::template_path`, `schedule::schedule_path`) before anything is read, like opening a schedule already did.
- **A cap on what a pack unpacks.** 50,000 files and 16 GiB in all. A service's pack holds a few hundred files at most, and 16 GiB leaves room for several long videos while stopping a zip that would unpack to far more than any disk holds. The bytes are counted as they are written, not taken from what the zip says, and a refused pack's folder is removed.
- **Actions pinned to commits.** GitHub's security guide advises pinning third-party actions to a full commit SHA, since a version tag can be moved to other code. Each pin keeps its version in a comment and Dependabot keeps them current.
- **The README's About section** gives the maintainer's first name and the first church's denomination and region (no town, surname or contact details). The maintainer chose to keep it, so AGENTS.md rules 9 and 10 name it as the one exception.

## 2026-12-29: The code review's three follow-ups

**Who:** the maintainer approved the three gaps GitHub's review of the previous fixes found, in one pull request.

- **One plain file name, on every system.** Every name from the web UI that is joined onto a library folder (schedules, templates, freeform sets, readings, songs, media, a pack's schedule and the schedule picked up after a surprise close) goes through `library::is_plain_file_name`: one normal path part, no slash, backslash, colon or NUL, not hidden. The colon rule is what stops a Windows drive-relative name like `C:x.rstemplate`, which `Path::join` would follow out of the folder; on Mac and Linux such a name is one plain part, so the path check alone wouldn't catch it there. Names the app makes come from `safe_file_name`, which never leaves a colon. A file someone put in the library by hand with a colon in its name (on a Mac, a `/` typed in the Finder is stored as `:`) may still be listed, but the app won't open, edit or delete it; rename it in the Finder.
- **A cap on `pack.json`.** 1 MiB, read with one byte to spare, so the zip's own claimed size isn't trusted. A real one is a few hundred bytes.
- **A pack missing its library or schedule is cleared** like any other refused pack.
- **Core rule 11, network calls.** The maintainer asked for a rule that every network call has a time limit (usually 15 seconds, as the Bible, bulletin sheet and update check calls use), runs off the main thread, never holds the shared state lock while it waits, and ends with a plain message to the operator if it fails, so a slow connection can never freeze the studio window during a service.
- **The service log keeps six months.** The maintainer chose six months, with no setting, so a library that syncs through the cloud doesn't fill with years of day files. The old days are deleted on a thread of their own when the app opens, so opening never waits, and a file that can't be deleted is left. Only files named as a day's log are touched.
- **Editing the hymnal.** The maintainer asked for a way to fix a hymn without editing its file and importing again, in Settings → Library → Hymnal and not in the Hymns tab, so a volunteer can't change one by mistake during a service. The number is locked (schedules and Auto fill find a hymn by its number); the title and words can change, and a hymn can be added under an unused number or deleted. Only the library's copy changes. Importing the folder again stays the way to start over: it replaces edited hymns and brings back deleted ones, with a warning first, and never deletes a hymn added in the app. A deleted hymn's parts stay in schedules and say it isn't in the hymnal, so importing it again puts them right. The editor is a plain text box like the song editor, in the hymn file format. This ships as a fix release, by the maintainer's choice.
