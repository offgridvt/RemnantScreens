# Changelog

All notable changes to RemnantScreens are recorded here.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Add a line under **Unreleased** with every change a user or the next developer would notice.

Version numbers are **major.minor.fix**: the last number goes up for a release that only fixes bugs or glitches, makes the code faster or leaner, or makes a very small change (such as a link in Settings), the middle number for a release that adds or changes features, and the first for a major new version. Numbers don't roll over at 9 (0.11.2 is fine). 0.x versions are the beta, 1.0.0 is the first out of beta, and 1.x.y builds on version 1 until version 2. See [CONTRIBUTING.md](CONTRIBUTING.md#version-numbers).

## Unreleased

## 0.10.1 - 2026-12-31

### Added

- **Editing the hymnal in Settings.** Under **Settings → Library → Hymnal → Edit hymns**, find a hymn by number or title and click **Edit** to change its title or words (its number stays the same), or **Delete** it. **Add a hymn** makes a new one under a number not in use. The Hymns tab and the order of service show a change at once, with no import. Only the library's copy changes, never the hymnal folder. Importing the folder again now warns first that it replaces hymns edited in the app and brings back deleted ones, so it can be used to start over; hymns added in the app stay. Nothing changes in the Hymns tab.

### Fixed

- A new schedule is made only from a plain template file name inside the library's Templates folder, and renaming a schedule checks its file name before anything is read, so a name with a folder in it (such as `../x`) can't reach a file outside the library.
- Opening a pack stops, and removes what it unpacked, if the pack would unpack more than 50,000 files or 16 GiB in all, so a damaged or crafted pack can't fill the disk. Real service packs, videos included, are far smaller.
- File names that come from the studio window are checked one way everywhere: schedules, templates, freeform sets, readings, songs, media, the schedule a pack opens and the one picked up after a surprise close. A name must be one plain file name, so names with a folder, a leading dot, a colon or a drive (such as `C:x.rstemplate`, which on Windows could point outside the library's folders) are refused. Names the app makes never have a colon.
- A pack whose info file (`pack.json`) is over 1 MB is refused before anything is read into memory or unpacked, so a crafted pack can't make the app run out of memory.
- A pack that unpacks but is missing its library or its schedule now has its unpacked files removed, as other refused packs do, instead of leaving them until the next pack is opened.
- The service log no longer grows forever: when the app opens, days older than six months are deleted from the library. Save a day as text under Settings → Service log to keep it longer. Only the log's own day files are touched.
- The message for a wrong look-up address in Settings now says it may start with https:// or http://, as the app has always allowed.

### Changed

- The service log's Note button now reads **Add service log note** and runs the full width of the Live and Next column. The N key and the button's hiding while the log is off are as before.
- AGENTS.md and CONTRIBUTING.md now say how test builds are numbered: the next version with `-rc.1`, `-rc.2` and so on, the clean number only when the maintainer is ready to publish, and a pushed version tag never reused.
- AGENTS.md has an 11th core rule: every network call has a time limit (usually 15 seconds), runs off the main thread, never holds the app's shared state while it waits, and ends with a plain message to the operator if it fails. It writes down how the app's network calls are already built, so new code can't freeze the studio window.
- The workflows' actions are pinned to exact commits (with their version beside each), so a moved version tag can't change what runs in CI or a release. Dependabot keeps the pins up to date.
- Docs: the known issues no longer say media can't be deleted in the app (it can, since 0.3.0); only songs can't yet. AGENTS.md names the README's About section as the one place with the maintainer's first name and the first church's denomination and region. Neutral wording in the CI workflow's comments.

## 0.10.0 - 2026-12-23

### Added

- **Bible versions from API.Bible.** A church can paste its own free [API.Bible](https://api.bible) key in the new **Settings → Bible** page, test it, tick the versions to offer (the Starter plan has the public domain versions and up to 3 more, such as the NKJV, NIV and NASB) and choose the default version. The Bible tab has a version box between the search bar and Look up, the three together as wide as the tab and the same height; a version picked there lasts until the app is closed. Slides show the version after the reference, such as *John 3:16 (NKJV)*, with the version's copyright line, on the first, the last or every slide (Settings → Slide template formats → Bible passages); unlike a song's credit, it can't be turned off or hidden on one part. Auto fill uses the default version. A Bible part in the order of service shows its version; picking it opens the Bible tab with that version, and choosing another fetches its slides again. Passages are kept in the library and fetched again before they are 30 days old; if one can't be fetched, its slides show the KJV and the status bar says why. The key is saved in the library, never in a pack. As API.Bible's terms ask, the app reports which passages were shown on the sanctuary screen, with no names or church details, saving the reports until there is internet. The KJV is still built in and needs no key or internet. The install and setup guide has a new section on getting a key, with pictures.
- **Sabbath morning check** (off until turned on in **Settings → During the service**). A button above the order of service looks the service over: empty parts, pictures and videos missing or still in the cloud, videos that won't play, Bible text not saved yet, and YouTube videos with no internet. Each line opens its part.
- **Rehearsal mode** (off until turned on in **Settings → During the service**). A **Rehearsal** button in the toolbar keeps Go live, Next and Previous in the studio window; the sanctuary screen keeps what it showed until rehearsal stops, when the default slide goes up.
- **Service log** (off until turned on in **Settings → Service log**). Each part that goes live, except the default slide, is noted with the time. A **Note** button at the bottom of Live and Next (or **N**) opens a small box for a note about the slide on the screen; with the service log off, the button and the key aren't there. The log is kept in the library, a file per day, and can be read and saved as text on any computer under Settings → Service log.
- **Words on phones** (off until turned on in **Settings → During the service**). Anyone on the church's Wi-Fi can open a page, with no PIN, that shows the words on the sanctuary screen in large print, with a QR code to share. It uses the remote control's port and can't change anything.
- **Speaker view.** The remote control can hide its order of service (**Hide order of service**), for the person speaking: the slide on the screen, the next slide, Previous and Next and a plain clock (no countdown) then fit a tablet on its side with no scrolling. Short messages from the operator, typed in a box under Live and Next, show in red at the top of the remote, with the order of service shown or hidden. It needs the remote's PIN. The new **Settings → Speaker view** page can also show a speaker view on a third display, and sets whether the next slide shows and the clock's kind.
- **16:10 and 4:3 screens.** **Settings → Sanctuary screen** has a screen shape: 16:9 (as before), 16:10 or 4:3. Slides fill the screen with no black bars; words are fitted to the narrower screen, and freeform pages, templates and the default slide's layout move in proportion. Nothing in an existing library changes, and it still shows as before on a 16:9 screen.

- **A backup before an update.** The first time a new version opens the library on a computer, it saves a backup first, without pictures, videos and fonts (an update never changes them), keeping the last three on that computer. **Settings → Library → Show backups folder** opens them. Nothing is asked of the operator.
- **Picking up after a surprise close.** If RemnantScreens closes without quitting (a crash, a force quit or a power cut), the next start opens the same schedule again and picks what was on the sanctuary screen, slide and all, for the operator to send again with Enter or Go live. The sanctuary screen shows the default slide meanwhile, as always.

### Changed

- **Undo no longer says how many changes it keeps.** Settings → Slide template formats no longer says "Puts back the last 5 changes on this page", and the guides don't give a number.
- **The Bible slides' footer names the version**, such as *Psalm 23 (KJV)*.
- **Two engine functions only the tests use** (`song_slides` and `Bible::total_verses`) are now built for the tests only, the last of the unused code a December review found. Nothing changes in the app.
- **The hymn title, hymn number and Bible reference follow the words.** On a song or Bible slide they now take the words' color (they were a little faded) and grow and shrink with the words' size, so changing Text formatting changes them too.
- **Save the words page's QR code** as a picture, to print or put in the bulletin, and a note in Settings on giving the church computer a fixed address in the router, so bookmarks and printed codes keep working.
- **A problem report can carry today's service log**, when the operator ticks it, to show what went live and when. It leaves out the church's name, and the operator reads the file before attaching it.
- **The Rehearsal button is at the far left of the toolbar**, away from Default slide.
- **Dragging verses into the order of service** no longer frames the verse numbers passed over on the way.
- **Empty lines in freeform text keep their height** on every phone and tablet (the remote on an iPad showed the lines closer together than the screen).
- Newer versions of the libraries and build tools the app is made with (the Rust libraries for zip files, the remote control's QR code and PIN; Vite 8 and TypeScript 7 for the web UI; the GitHub build actions). Nothing should look or work differently.

## 0.9.0 - 2026-12-20

Undo in the slide editors, and the first release under the GNU GPL v3. It also brings the changes made as 0.8.1 and 0.8.2, which weren't released on their own: licenses and credits in the app, a simpler YouTube Live preview and steadier YouTube controls, and fewer file reads when moving through the service.

### Added

- **Undo in the slide editors.** The freeform editor (freeform slides, the announcement pages and the freeform sermon template) and Settings → Slide template formats each have an **↶ Undo** button that puts back the last change, up to the last 5, so a logo or text box moved by accident can go back where it was. It undoes moves, resizes, text and style changes, and adding or deleting a box, and saves at once. Each editor keeps its own list, emptied when it is closed (Done, or leaving the page). Ctrl+Z (Cmd+Z on a Mac) does the same, except while typing in a text box, where it undoes the typing as usual. In the freeform editor a whole drag, or a run of typing in one text box, is one step. In Slide template formats the button stays at the top of the page as it scrolls.
- **Licenses and credits in the app.** **Settings → Help and updates** has a new **Licenses and credits** part that shows RemnantScreens' own license (the GNU GPL v3) and the license notices of the outside software it is built from: Tauri, pdf.js and about 300 other libraries, and the KJV from the CrossWire Bible Society. The two files are also installed beside the app (in the Mac app's Resources folder, and beside the program on Windows and Linux). The notices are in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt), made from the project's library list by [tools/licenses](tools/licenses/README.md); CI checks that it is up to date.
- **Credits on the README and a NOTICE file.** The README has a Credits section, and [NOTICE.md](NOTICE.md) gives the copyright, the license and a table of the main libraries and built-in content with their licenses.
- **How to make hymn files.** The install and setup guide has a new section, [Making hymn files](docs/INSTALL-AND-SETUP.md#making-hymn-files), with the file name, the title, credit lines, verse and refrain headings, saving as plain text and fixing files listed under Files to check. The README links to it under "Your hymnal and songs".
- **A "Start here" line on the README.** Near the top of the front page: what a computer needs to run RemnantScreens and a link to the install and setup guide.
- **Questions go to Discussions.** The repository's Discussions are on, and choosing **Ask a question** on the new issue page, the README and the wiki's Home page now open its Q&A category. Problems and ideas are still issues.
- **Making hymn files in the install guide's contents.** The list at the top of the guide now links the section.
- **A Features page and the quick start guide on the wiki.** The wiki now has a Features page, copied from the README's features part each time it changes, and its Home page and sidebar link the Features page and the printable quick start guide.
- **An About section on the README.** The front page now tells why RemnantScreens was made: Keynote and the other options fell short for a church media team, so it was built with AI's help, tested by others on the team, and ran its first live Sabbath service in December 2026. It thanks the people who tried it and gave feedback, and says to open a GitHub issue with questions, problems or ideas. The app itself is unchanged.
- **The README is a features page for churches.** The repository's front page now shows what RemnantScreens does, with pictures from the volunteer guide: running the service, the Bible, hymns and CCLI, Auto fill, announcements and video, the phone remote, preparing at home, and that it is free and open source. The download steps, the guides and the hymn and license notes are still there. Building from source, where the work stands and the next steps moved to the new [DEVELOPING.md](DEVELOPING.md), and the next steps no longer list the checks by hand, which the maintainer has done for every version up to 0.8.0. The app itself is unchanged.
- **A printable volunteer quick start guide.** [docs/quick-start/RemnantScreens-Volunteer-Quick-Start.pdf](docs/quick-start/RemnantScreens-Volunteer-Quick-Start.pdf) is 4 pages to print and keep beside the studio computer: the screens, colors and keys, preparing the schedule, running the service, hymns, Bible passages, readings, announcements and media, what to do when something goes wrong, and the occasional SOPs, with QR codes that open the matching sections of the volunteer guide on the wiki. The volunteer guide (and so its wiki page) links to it. The app itself is unchanged.

### Changed

- **The guides are up to date for 0.9.0.** The volunteer guide, the install and setup guide, the keyboard shortcuts, the printable quick start guide and the README cover Undo, the box in the Live preview for a YouTube video, what to do when YouTube hasn't sent the time or can't play, and Licenses and credits. The README no longer offers PowerPoint import, which was taken out in 0.2.0 (save a PowerPoint as a PDF and use Media → Add PDF slides).
- **The YouTube Live preview is a box.** The Live preview no longer plays its own muted copy of a YouTube video; it shows a box saying the video is playing on the sanctuary screen, with the slider, Play or Pause, Restart, the time, Captions and Volume under it as before, now fed only by the sanctuary screen's player. The church's internet downloads the video once instead of twice, and an ad on one player can no longer leave the two out of step (the maintainer's choice after a review of the code).
- **YouTube's Play and Pause are kept in one place.** The player page on the sanctuary screen keeps to the last press until YouTube follows (while it loads, buffers or shows an ad) and tells the studio both what it was asked and what it is doing, so the studio's button shows the press at once without timers of its own. A jump with the slider is held the same way until the video gets there. Captions are put back as the button says when the player is ready and whenever the video starts playing, with one short retry instead of several, and the player tells the studio how far it has got only when something changes (at most about twice a second for the clock) instead of several times a second.
- **No YouTube error page on the sanctuary screen.** If the app's small YouTube player page can't start on a computer, the sanctuary screen stays black where the video would be (it used to embed YouTube directly, which shows YouTube's Error 153 on a Mac), and the studio says YouTube can't play on this computer right now.
- **Next waits on fewer files.** The church settings, announcements, sermon template, freeform slides and readings are kept in memory once read, and read again only when the file has changed (an edit on the other computer is still seen), so a press of Next, Previous or Go live only checks each file's size and time. Noting a song in the CCLI usage log happens on its own thread, so Next never waits for the log.
- **Smaller tidy-ups from the same review.** Dragging the studio window's corner uses one waiting thread instead of one per step; the remote control's server waits for phones without checking ten times a second (turning the remote off wakes it); the four slide editors (default slide layout, slide template formats, and the freeform editor's layers and default slide parts) share one piece of code for dragging, resizing and snapping to the middle; a few engine functions nothing used were taken out; and the app's security settings no longer allow YouTube frames in its own pages, since only the player page holds one.
- **RemnantScreens is now under the GNU GPL v3.** From the next version, the license is the [GNU General Public License, version 3](LICENSE) in place of MIT. It is still free for any church to use, copy, share and change, and anyone who shares or sells a changed version must share its source code under the same license. Versions up to 0.8.0 were released under the MIT license, and copies of them keep it. The license in the app's package details changed to match.
- **The quick start guide downloads in one click.** Its links in the README, the volunteer guide and on the wiki (Home page, sidebar and the copied pages) now open the PDF file itself instead of GitHub's preview page.
- **Fixed a broken link in the volunteer guide.** In SOP 11's troubleshooting table, "A pack won't open and says it needs a newer version" now leads to section 18 of the install and setup guide, Updating to a new version.
- **Ideas get the enhancement label.** The "Suggest an idea" issue form now uses GitHub's built-in `enhancement` label.
- **The Keyboard Shortcuts page is for volunteers only.** Notes for developers moved from [docs/SHORTCUTS.md](docs/SHORTCUTS.md) (and so the wiki page) to [DEVELOPING.md](DEVELOPING.md).

## 0.8.0 - 2026-12-19

Offering and special music slides, filled from the bulletin sheet and each with its own format in Settings. Esc now goes back to the default slide, and on a tablet on its side the remote shows the order of service on the left.

### Added

- **An offering slide.** **Add offering** adds an *Offering* part with a **For** box: type what the offering is for, such as Local Church Budget. Its slide shows **Offering** and those words on the default slide, or **Offering** alone when the box is empty.
- **A special music slide.** **Add special music** adds a *Special music* part with a **Performer** box. Its slide shows **Special Music** and the name, or the heading alone.
- **Their own formats in Settings.** Settings → Slide template formats → Slide styles has **Offering** and **Special music**, laid out like the sermon's standard template: drag the heading and its line where you want them, set their size, font, colors and shadow, give the slide its own background, and choose which of the default slide's logo, heading and wording to keep.
- **Auto fill fills them from the bulletin sheet.** Settings → Auto-compile has two new kinds of row, **What the offering is for** and **Special music performer**, suggested for the template's *Offering designation* and *Special Music* rows, and any row can be set to them. If the schedule has no Offering part, Auto fill adds one after *Response to Prayer* (or *Prayer*); in a week with special music it adds a Special music part just before the *Scripture reading* if there is none. A library set up with 0.7 gets the two rows set for it, unless they are changed back to Not used.

### Changed

- **Esc goes back to the default slide, and B shows Background only.** Esc is the quickest key to reach, so it now does what D does (D still works), even while typing in a search box. Background only, which was on Esc, moved to B. C still clears the text. The volunteer guide and the shortcuts page say so.
- **The remote's order of service is on the left on a tablet on its side**, as in the studio window, with the slides and buttons on the right. A tablet or phone held upright shows one column as before.
- **The guides cover all of this.** The [volunteer guide](docs/VOLUNTEER-GUIDE.md), the [install and setup guide](docs/INSTALL-AND-SETUP.md) and the [shortcuts](docs/SHORTCUTS.md) describe the new parts, their formats and Auto fill rows, the new keys and the remote on a tablet.
- **Volunteer guide pictures show picked items in blue.** The 26 pictures that showed a picked part, row, card, tab or Settings page in the old gold now show it in 0.7.1's blue, as the app does. Live parts and the gold main buttons stay gold. The app itself is unchanged.

## 0.7.1 - 2026-12-17

Gold now means only live: whatever you pick is marked in blue.

### Changed

- **Blue for what you picked, gold for what's live.** Whatever you click to look at was marked in the same gold as the part on the sanctuary screen, so a picked part could be mistaken for the live one. Picked things are now a quiet blue in light and dark mode: parts of the order of service, rows in the tab lists, a hymn's or song's slides, the Bible tab's book, chapter and verses, Settings' pages, the main tabs, the freeform editor's page number and boxes, and the drop marks while dragging. Keyboard focus rings and the frames that show under the pointer are blue too. The live part, the Live preview, the Live label and the main buttons (Go live, Next, Save and the like) stay gold. A part that is picked and live shows a blue fill inside its gold frame. The pack bar stays gold. The volunteer guide and the install and setup guide say so.

### Added

- **Pictures in the volunteer guide.** Each step of the [volunteer guide](docs/VOLUNTEER-GUIDE.md) that has a button, message or screen to find now has a picture of it beside it, with a short caption, and SOP 1 opens with a labelled picture of the studio window naming its five main areas. The pictures are in `docs/images/volunteer-guide/`, taken from a sample library with no church's details in it, and show on the wiki too. The app itself is unchanged.

## 0.7.0 - 2026-12-16

Easier announcements, a sermon slide, filling a week's schedule from the church's bulletin sheet, and tidier Settings.

### Added

- **Typed announcements.** The Announcements tab is now a list: + Add announcement, then type it in one box, usually with its name in bold at the start; bold, italic, underline and bullets are kept. ↑ and ↓ change the order and ✕ deletes one. + Picture or QR code ▾ adds a picture (from the Media tab or this computer) that takes half the slide's width beside the words; a picture with no words fills a slide of its own on the announcements background. Pictures grow or shrink to fill their space without being cropped or changing shape. The app fits as many announcements on each slide as it can, in order, and splits one that is too long for a slide. The slides show on the right as you type and are saved as you go. With no typed announcements yet, the list starts from the words and pictures on the announcement pages.
- **Announcement template.** Settings → Slide template formats → Slide styles → Announcements sets how typed announcements look: the area they fill (drag its dashed box on the preview), the font, the color, lining up across and up and down, a shadow, the size and the space between announcements. The preview shows your first slide, or two made-up announcements while there are none.
- **Freeform announcement pages are still there.** In the same place, set **Announcements are** to **Freeform pages, laid out by hand** to go back to the 0.6.0 announcement pages. Typed announcements are kept, and come back when you switch back.
- **The sermon slide.** Add sermon, under the order of service, adds a part with the sermon title and the speaker, typed on the part itself. Settings → Slide template formats → Slide styles → Sermon sets how it looks: Standard puts the title and the speaker on the default slide (its season's photo and logo), with a dashed box for each to drag and resize, their size, lining up, bold and italic, a font, colors, the shadow and whether the default slide's logo, heading and wording show (each where the default slide puts it); a long title gets smaller to fit on three lines. Freeform opens the freeform editor on one page, built on the default slide, where [Sermon title] and [Speaker] mark where each sermon's words go. The sermon has its own background and transition, and a part can have its own background under Look.
- **Auto fill from the bulletin sheet.** Settings → Auto-compile takes the link to the church's bulletin sheet (a Google Sheet shared as "anyone with the link can view", with one row for each item, named down its first column, and one column for each week, with the week's date at the top; its first tab is read unless the link or a tab's name says another). Read the sheet's rows lists each row (headings with nothing beside them are left out) with what it fills, suggested from its name: a hymn number, a Bible reading, the sermon title or speaker (each for a part of the order of service, by its name), an announcement, or nothing. With Show Auto fill on each week's schedule ticked, a week's schedule has an **Auto fill** button beside Pack… and Close. It reads the sheet's column for the schedule's date and fills those parts and the announcements ("Label: words" in the sheet becomes the label in bold). A part that already holds something is replaced only if you say so, each time. A hymn number that isn't in the hymnal leaves its part empty, and the message says so, as it does for rows still empty in the sheet. The settings are kept in the library, so every computer that shares it uses the same. Reading the sheet gives up after about 15 seconds with a plain message, and has a Cancel button; each read is noted in the problem report's log (how it went, never the link).
- **A blank bulletin template**, [docs/bulletin-template.xlsx](docs/bulletin-template.xlsx): an Excel file laid out the way Auto fill reads it, with no names in it. **Get the bulletin template** in Settings → Auto-compile downloads it, and the install and setup guide says how to bring it into Google Sheets and set up Auto fill.
- **YouTube controls.** A YouTube link from Media now plays in the Live preview too, muted, as a video file does, with the video controls under it: play or pause, restart, how far it has got and the volume, and a **Captions** button that turns the video's closed captions on or off on the sanctuary screen. Captions start off and stay as the button says through pauses and restarts. A slider across the Live column shows how far the video has got; drag or click it to go to any spot, and the sanctuary screen follows (this works for video files too). The sanctuary screen's YouTube video takes no clicks or keys, so nobody can change it there by accident, and the Live preview is brought back in step with the sanctuary screen if the two drift apart (not while an ad or loading holds the video still). One click of Pause or Play is always enough: the player keeps to the last press, even if YouTube starts the video after an ad or while it loads. YouTube may play an ad first on some videos, and it can't be skipped from the studio; no ad showed during testing, so how ads behave will be checked at the church.
- **A small studio window.** Every panel fits a small studio window without a sideways scroll bar: the video and YouTube controls, the toolbar and the order of service's buttons wrap onto more lines, a tab's list sits above its item instead of beside it when the window is narrow, and Settings' menu goes across the top.
- **Rename a schedule.** Each saved schedule in the list has a Rename button, beside Delete. The date and everything in the schedule stay the same, and its file is renamed to match. A schedule open on another computer is left alone until it is closed there.
- **The studio window opens at its last size.** The size it had last (saved a moment after each resize, and when the window closes or the app quits) is kept on this computer only (not in the library), and only the size, not where it was.
- **QR code from the status bar.** While the remote control is on, click its address at the bottom of the window to pop up its QR code, with the address and PIN. Close or Escape takes it away. Scanning it signs a phone in to the remote without typing the PIN.

### Fixed

- **Scanning the remote's QR code signs the phone in.** Before, the remote page asked for the PIN anyway, though the code held it.

### Changed

- **The remote control page has the studio's colors**, night blue and dawn gold, light or dark as the phone is set. Only the colors changed.
- The empty Media picker named a "+ Add" button that isn't there; it now names the Media tab's own buttons, such as Add pictures, videos….
- **Settings → Look of the slides is now Slide template formats.**
- **Remote control has its own page in Settings**, instead of being under During the service.
- The install and setup guide, the volunteer guide and the keyboard shortcuts (and so the wiki) are written for 0.6.0: each part's Go live button, a part's own words under Look, the steps for making and changing freeform slides, and what happens to a page when a picture or video it uses is deleted.

### For developers

- New `settings/auto-fill.json` in the library (Auto-compile: the sheet's link and the row mappings) and `studioSize` in this computer's `computer-settings.json`; the YouTube player page loads a small script, `/youtube.js`, served beside it on 127.0.0.1, that passes the video controls to YouTube's player.
- New `announcements/list.json` (typed announcements) and `settings/sermon.rsfree` (the freeform sermon template) in the library, the `sermon` schedule item, and `announcementLook` and `sermonLook` in `settings/look.json`; see [docs/FILE-FORMATS.md](docs/FILE-FORMATS.md). Packs and the "on this computer" check carry their files. 0.6.0 and older show the announcement pages and ignore the new settings, but can't open a schedule or pack that has a sermon part, so update both computers before adding one.

What comes next is listed under [Next steps](DEVELOPING.md#next-steps) in DEVELOPING.md.

## 0.6.0 - 2026-12-14

New ways to make freeform slides, and a way to quiet a bold season's photo. Planned in [docs/plans/0.6.0.md](docs/plans/0.6.0.md).

### Added

- **Build on the default slide.** A freeform page (or an announcement page) can be built on the default slide: tick Build on the default slide in the page's settings (click the page's background). The default slide's logo, heading and wording are drawn behind the page's own layers, on the season's photo, and follow Settings: when the default slide changes, every page built on it changes too. Each page can hide any of the three parts, or drag it somewhere else and resize it by its corner; a moved part keeps its new place while its picture, words, font, color and shadow still follow Settings. The Layers list shows the three parts under Default slide, with Hide or Show, Put back, Put all back and Change the default slide…, which opens Settings → Look of the slides. A new page after one built on the default slide is built on it too; a new set still starts blank.
- **The default slide's background** is a new choice for any freeform page's background: the season's photo from Settings, faded as set there.
- **Pictures and videos from the Media tab.** + Picture ▾, a picture's Choose another picture ▾, and a page background's Picture or video each offer From the Media tab… and From this computer…. From the Media tab… shows the Media tab's pictures (and videos for a background) with a search box, and uses the Media tab's own file; nothing is copied. A YouTube layer has From the Media tab… too, which fills in a saved link.
- A picture layer whose file is missing shows a box naming the file, with Choose another….
- Deleting a picture or video in the Media tab also names the freeform sets and announcements that use it. Those pages keep the layer's place with nothing in it, and a page background that used it turns black.
- **Fade the season's photo.** Settings → Look of the slides → Default slide has Fade the photo (0% to 100%) and Color behind the photo (with Black and White buttons) under the season's photo. Only the photo fades, toward that color; the logo and words don't. With no photo, the color is the default slide's background. It shows on the Default slide, Background only and pages using the default slide's background.

### Changed

- **Go live on every part of the schedule.** Each part of the Order of service that has something in it has its own **Go live** button, shown whether it is picked or not, so one click puts it on the sanctuary screen without picking it first. The part that is live shows **Live** instead, so it can't be started over at its first slide by mistake.
- **Double-clicking a part no longer presses one of its buttons by mistake.** The part's buttons (Rename, ↑, ↓, Empty and the rest) appear under it after the first click, so the second click of a double-click could land on one. For a moment after they appear, a click on them does nothing, and a double-click there goes live as it does on the rest of the part.
- **Settings → Look of the slides is grouped by slide style.** Under **Slide styles**, each of Hymns and songs, Bible passages, Announcements, Readings, and Pictures and videos opens to show everything for that kind of slide in one place: its background, its **Text formatting** (the font, color, lining up and size, which was "Words on the slides"), where the hymn number or reference goes, the words of Jesus in red (Bible), the song credit line (Hymns and songs) and its transition. The default slide's transition is in the Default slide section. Fonts, used by every style, stay in their own section. Every saved setting keeps its value; only where it is shown changed.
- Freeform sets and announcement pages that use the default slide are saved as format version 2. Older versions of the app say to update rather than show them wrong. Sets that don't use it are saved exactly as before (version 1).

### Fixed

- **Bold text with a shadow looked like several copies stacked up** on the sanctuary screen, the phone remote's live view and in previews, most of all with a church font that has no bold of its own (such as a script font). Safari and the Mac app make up the bold by printing the letters several times a pixel apart, and each printing cast its own shadow onto the one before. Shadows are now drawn once over the finished words (a CSS drop-shadow filter instead of text-shadow), for song and Bible text, headings, the credit line, the default slide's words and freeform text. This was in earlier versions too.
- **Picking verses lower in a long chapter jumped the verse numbers back to the top** in the Bible tab. They now stay where they were scrolled to, and a newly opened chapter scrolls to its marked verses.
- **Clicking a slide in a long list jumped the list back to the top** (in the Bible, Hymns, Songs, Readings, Media and Freeform tabs), because the list was drawn again from scratch on every click. It now stays where it was scrolled while the same item shows; another passage or item starts at its picked slide, and Next or the arrow keys scroll just enough to keep the picked slide in sight. Picking a verse in the Bible tab no longer redraws the chapter and verse numbers either; only their marks change.
- **A Bible passage could only be dragged into the order of service by its name above the slides**, which was easy to miss under the chapter and verse numbers. Now a chapter number can be dragged in for the whole chapter, and a verse number for that verse, or for the whole marked passage when the verse is marked. This was the same in earlier versions.

## 0.5.1 - 2026-12-14

A release that makes the app faster and lighter, after a review of the code for wasted work. Nothing looks or works differently.

### Fixed

- Adding a big video or picture in the Media tab, or a background, no longer holds up the rest of the app while it copies: Next, Previous and the phone remote keep working. The file is copied a piece at a time instead of being read into memory whole, and a file already in the library is compared the same way, after checking its size. Importing a hymnal and opening a PDF no longer tie up the app's background workers either.
- Searching the hymnal or the added songs: an answer that comes back late no longer replaces the results for what is typed now.

### Changed

- Typing in a search box no longer draws the Live and Next previews again for each letter; they are drawn only when what is live changes.
- The phone remote works out the order of service once per full update instead of twice.
- The freeform slide editor and the default slide layout editor draw the slide at most once per screen refresh while typing, picking a color or dragging a box. While dragging, the boxes still follow the pointer at once.
- Adding a hymn to an open pack reads only that hymn's file, instead of every hymn file in the library and the pack.
- Fitting words on a slide finds the largest size that fits in a handful of tries instead of trying every size, and long paragraphs in Readings are split onto slides with far less measuring. The slides come out the same (tested against the old way).
- Smaller things: hymn titles are prepared for searching once when the hymnal loads; saving a song reads only that song's file again; the pictures of deleted parts in the order of service are let go; the computer's name is asked once per run; lists of media are sorted with fewer copies; song files without Windows line endings are not copied again while reading.

## 0.5.0 - 2026-12-14

### Added

- The Bible tab has a second way to find a passage. Under the search bar, which stays at the top, the 66 books are listed in Bible order (Genesis to Revelation, Old and New Testament) in a column only as wide as the longest name. Click a book to see its chapters, and a chapter to see its verses and its slides. Click a verse number to pick that verse, or Shift-click to pick a run of verses. Books with one chapter, such as Jude, open straight to their verses.
- Looking up a reference in the search bar, or picking a Bible passage in the order of service, opens the browser at that book and chapter with the passage's verses marked, so the chapter before or after is one click away.

## 0.4.1 - 2026-12-14

### Added

- Settings → Help and updates has a User guides button that opens the install and setup guide, the volunteer guide and the shortcuts on the RemnantScreens wiki in the web browser.

### Fixed

- With a pack open, the Default slide button, the D key and the remote's Default slide showed the library's default slide (or a plain one on a computer without the library). They now show the pack's, as Background only already did.
- Download now no longer holds up the rest of the app while it asks the computer to download each file, so Next and Previous keep working meanwhile.
- Next and Previous read the library's files for the order of service once per press instead of twice.
- The studio window draws a press of Next once instead of twice.
- Typing in the Songs search box searches the songs already loaded instead of reading every song file again for each letter. Opening the Songs tab still reads the songs folder again, for songs added on the other computer.

## 0.4.0 - 2026-12-14

### Added

- Pack: the order of service has a Pack… button that saves the open schedule and every file it uses as one `.rspack` file, for a USB stick or another computer. A pack holds the schedule, its hymns, songs, readings, pictures, videos, PDF slides, freeform slides and announcements, their backgrounds and fonts, the default slide's photo, logo and wording, the church name and the look of the slides. It holds no computer settings and no passwords. Files the schedule uses that can't be found are named and left out.
- Open a pack…: runs a service straight from a pack, on any computer with RemnantScreens. Nothing is copied into the library, and the library is not changed. The tabs still show the library, and a part added to the pack's order of service comes in as the library has it. Changes stay in the pack until Save (back to the pack file) or Save as… (a new pack). Close pack goes back to the library's schedules. Closing the pack, opening another or quitting with changes not saved asks: Save, Save as, Don't save or Cancel.
- A small picture of each part's first slide beside it in the order of service.
- An icon beside the name of each tab, and a faint icon over the hint in an empty list.

- docs/INSTALL-AND-SETUP.md: installing RemnantScreens on a Mac or Windows PC (with the warnings an unsigned app gets), connecting the sanctuary screen, choosing a local or cloud library folder kept on the computer, the church details and hymnal, the look of the slides, the remote control, the order of service template, a first backup and a second computer.
- docs/VOLUNTEER-GUIDE.md: step-by-step procedures for volunteers new to the app: finding your way around, preparing the schedule, running the service, hymns and songs, Bible passages and readings, announcements and media, the remote control, backing up and restoring the library, the CCLI report, and what to do when something goes wrong.
- The README links both guides from the Download section and the Documentation table.

### Changed

- A new look from the app's icon: night blue panels and a warm dawn gold in place of the standard blue, in dark mode; light mode keeps light panels with the same gold. The part of the service that is live and the Live screen are framed in gold.
- The Settings tab is a gear at the end of the tabs (named Settings for screen readers and in its tooltip).
- The remote control's PIN page says the PIN is at the bottom of the RemnantScreens window, or in Settings → During the service → Remote control.

### Fixed

- In dark mode, the box for typing freeform and announcement words had a white background under light words.
- The Release workflow finds the installers inside the folders their artifacts keep. Before, it tried to attach the folders, and the first draft release had no files.

## 0.3.0 - 2026-12-13

### Added

- Media: each picture, video, set of PDF slides and YouTube link has a Delete button. It asks first and names any schedules or templates that use it; those parts stay, with nothing in them. Something on the sanctuary screen can't be deleted until something else is shown.
- Text boxes in freeform slides and announcements: Ctrl+B, Ctrl+I and Ctrl+U (⌘ on a Mac) make the chosen words bold, italic or underlined. Underline is new, with its own U button and the mark `__underline__` in files (see FILE-FORMATS.md). A single `_` is still a plain underscore; older text with `__` in it now shows underlined.
- The status bar at the bottom of the window shows the remote control's address and PIN whenever the remote is on.
- Settings → Library → Back up library… saves the whole library folder as one zip file, named with the day's date, wherever you choose. Unzipping it gives a library folder the app can open. Hidden files and the markers for schedules open on a computer are left out, and any file that can't be read (such as one still in the cloud) is named.
- A Download link at the top of the README leads to the newest GitHub Release, where anyone can download the Mac and Windows apps without a GitHub account. The Release workflow writes the release notes from this changelog, with which file to download and how to open an unsigned app the first time.
- Settings → Library says that a library in a cloud folder must keep all of its files on the computer (in Google Drive, Available offline), and to check that every folder came across after copying a library into a cloud folder.

### Changed

- Settings is in five pages, with a menu down the left: Library (the library folder, church name and CCLI number, the hymnal), Sanctuary screen (which display, the test picture), Look of the slides (words, default slide, backgrounds, fonts, song credits, transitions), During the service (the Readings look-up page, the CCLI usage report, the remote control) and Help and updates (updates, crash reports, reporting a problem). Settings reopens on the page last used while the app is open.
- The schedule panel keeps the templates at the bottom; the schedules, newest date first, scroll above them.
- Dates show as MM/DD/YYYY in the schedule panel, in delete warnings and in the CCLI report (on screen and in the spreadsheet). Files and file names still use YYYY-MM-DD.
- American English spelling throughout the app and its documents (color, center, license).
- Settings no longer suggests iCloud for the library folder: it can be a local folder or a cloud folder.

### Fixed

- A color box now shows the chosen color. Before, the box's padding hid the color on a Mac, so it looked white whatever was chosen.

## 0.2.0 - 2026-12-13

### Added

- Readings: the Paragraphs box takes one number, a range or a list (3, 1-5, 1, 3, 5 or 1-3, 7). The pasted paragraphs take the numbers in turn; a block pasted as one, or the last block when there are more numbers than blocks, shows all the numbers left ("paragraphs 1–5"). The passage's name, the slide labels and the reference at the bottom of each slide show them. Saved passages from 0.1.0 read as before.
- Readings: a Look up button opens a web page in the browser, to find a passage there and copy it in. The page is set in Settings → Readings → Look-up page, saved in the library; it is empty to begin with, and the app names no site.
- Settings → Hymnal: Save sample hymn file… writes a public-domain hymn in the hymn file format, as a pattern for a church's own files.
- Settings → Remote control: Show QR code shows a code that opens the remote page on a phone and signs in with the PIN; Save QR code picture… saves it as a PNG. It shows only when asked for and is hidden again each time Settings opens, since it holds the PIN. The PIN in the code's address comes after a `#`, so the phone never sends it in the address, and the page takes it out of the address once it has read it.
- Updates: a little after the app opens, and from Settings → Updates → Check for updates, the app asks GitHub for the newest published release. If it is newer, a box offers Update now (opens the release's download page in the browser) or Later. The app never downloads or installs anything by itself.
- A Release workflow (started by hand) that builds the three apps and makes a draft GitHub Release of the current version for the maintainer to publish.

### Changed

- A new app icon: the screen shows the Second Coming, with a glowing cloud, rays of light, a dark curved earth and four people in the light, in place of the cross.

### Removed

- Freeform → Bring in PowerPoint… It brought in raw text only, with no fonts, pictures or placement. It may come back when it can be done properly; until then, save the PowerPoint as a PDF and use Media → Add PDF slides.

## 0.1.0 - 2026-12-13

The first release.

### Added

#### Two windows

- Studio window: a normal, resizable window for the operator, in four areas: the order of service on the left, the library tabs in the middle (Hymns, Songs, Bible, Readings, Announcements, Media, Freeform and Settings), and Live and Next on the right with Previous and Next buttons. Next shows exactly what the next press will put on the screen. On macOS the studio window cannot go full screen, and the library tabs wrap onto a second row when the window is narrow.
- Sanctuary window: a borderless window that exactly fills the chosen display, with no cursor or menus, showing only what the operator sends. It never opens on the studio's screen, hides when its display is unplugged, when only one display is left or when the studio window is moved onto it, and comes back when the display returns. When run from Terminal on a Mac, the app prints the display geometry it used.
- Choosing the sanctuary display in Settings, remembered on each computer, with a suggestion when exactly two displays are connected, and a test picture (Settings → Sanctuary display → Show test picture).
- The app starts on the default slide.

#### Showing slides

- Go live, Next and Previous: picking an item only previews it; Go live, Enter or a double-click sends it. Next and Previous move slide by slide and carry on into the next or previous part of the order of service.
- Background only (Esc): shows the default slide's background with no words and no logo, without leaving the live item, so Next carries on. There is no black screen button or key.
- Clear text: takes the words off the screen and keeps the background.
- Keyboard shortcuts for Next, Previous, the next and previous part, Go live, the default slide, Background only, Clear text, jumping to verse 1 to 9, finding a hymn and looking up a passage. Page Down and Page Up work, so a presentation clicker does too. See `docs/SHORTCUTS.md`.
- Text fitting: slide text is the largest size that fits the screen (up to 96 px on the 1920 × 1080 stage) and never smaller than 30 pt (40 px), unless the operator fixes a smaller size. Every slide of a hymn uses the same size. A verse too long to fit is split into parts ("Verse 1 (part 1 of 2)"). Bible passages are grouped several verses to a slide and split between verses; a single very long verse is split at a comma or full stop.
- Slides have separate background and text layers, so a background that stays the same (such as a video behind a hymn) keeps playing while the words change.

#### Hymns, songs and the Bible

- Hymnal import from a folder of `NNN - Title.txt` files: adds and updates hymns, never deletes, reports files it can't read, reads UTF-8 and Windows-1252, and reads optional author, music, copyright and CCLI song number lines. No hymns ship with the app; three public-domain sample hymns are in `samples/hymnal/`.
- Hymn search by number or title. A hymn's name shows at the top of its first slide in its own smaller size, and its number in a corner of every slide (top right, top left, bottom left, bottom right or off).
- Songs tab: songs that are not in the hymnal are kept in the library's `songs/` folder, one plain text file per song in the hymn file format. Search, type a new song, change one, or bring in song files. Songs get the same fitting, credit line and CCLI usage log as hymns.
- KJV Bible built in (31,102 verses from the CrossWire KJV module, with LORD, GOD, JEHOVAH and JAH in capitals), looked up by reference such as `John 3:16-18`, `Ps 23`, `1 Cor 13:4-7`, `Gen 1:31-2:3` or `Jude 24`, with plain error messages. Verse numbers are small and raised, as in a printed Bible. The reference can go in any of six places.
- Red letters, as an option in Settings → Look of the words: the words of Jesus in Bible passages in red or another color, from CrossWire's KJV (see `content/kjv/SOURCE.md`).
- Readings tab: paste a passage from a book. Reference codes at the end of each paragraph, like `{AA 9.1}`, give each paragraph its book, page and paragraph; without them, choose the book, page and first paragraph. Each slide shows its reference. Readings have their own background, look of the words, transition and reference spot. Passages are kept in the library's `writings/` folder.

#### Song credits and CCLI

- Song credit line: a small line on a song's first slide (or last, or none) with the words and music credits, the copyright, the CCLI song number and the church's CCLI license number. Empty fields are left out, and the license number shows only for songs with a CCLI song number. A song in the schedule can hide its credit line.
- CCLI usage log and report: each song with a CCLI song number is noted once a day when it goes on the screen. Settings → CCLI usage report lists the songs and how many days each was used, and saves the list as a CSV spreadsheet for CCLI's reporting site. Public-domain hymns are not counted, and nothing is sent anywhere.

#### Schedules

- Schedules (order of service) for a date, made from a template: fill each part with a hymn, song, passage, picture, video, freeform set, reading, the announcements or the default slide; add, rename, move, empty and remove parts ("Are you sure?" first). Drag items into the order of service and drag parts into a new order. Schedules are saved after every change in the library's `schedules/` folder, so they can be made at home and used at church, and can be deleted.
- Templates in `templates/`, with a starter "Sabbath" template. Any schedule can be saved as a template, and templates can be copied, renamed and deleted.
- Look for one part of the service: a background and a transition for that part only, instead of the usual ones.
- Deleting freeform slides or a reading that a schedule uses warns first and names the schedules. An item that is missing is skipped by Next.

#### The look of the slides

- Default slide: the season's photo with the church's logo, name (or another heading) and wording on top, in the church's own font if one is chosen, with a choice of shadow (soft, strong, outline, glow or none, in any color). Press D or the Default slide button to send it at any time. Its layout can be the standard centered one or the church's own, with the logo, heading and wording moved and sized by dragging on a preview, with centering and snapping to the middle.
- Look of the words, for each kind of slide: font, color, bold, italic, shadow, line-up, up-and-down placement, and the size, either fitted to the screen up to a largest size or one fixed size. A schedule part and an announcement page can have their own look. A size the operator fixes may go down to 12 pt, with a warning under 30 pt.
- Fonts, in Settings → Fonts: font files are copied into the library's `settings/fonts/` folder and offered in every font list, alongside the standard and serif fonts. The computer's own fonts are not listed, so both computers offer the same ones.
- One background (picture or video) and one transition (cut, fade or fade through black, with its length) for each kind of slide, saved in the library so both computers match.

#### Freeform slides, announcements and media

- Freeform tab: make your own slides. Each set has pages; each page has a background (a color, picture or video) and layers stacked front to back: text boxes, pictures, shapes and YouTube videos. Drag to move and resize, with centering and snapping, and set how see-through a layer is. Pictures may be up to four screens wide and high, with Fill the screen and Fit on the screen. Sets are saved in the library's `freeform/` folder and can be copied, renamed and deleted.
- Rich text in text boxes: some words bold or italic and others not, bullet points and paragraphs.
- PowerPoint files: Freeform → Bring in PowerPoint… makes a new freeform set from a `.pptx` that can be changed. Text, pictures, filled shapes, lines and the slide background come across; tables, charts, diagrams, videos and other picture formats are left out, and the app says how many.
- Announcements tab: one small freeform page per announcement, made in the same editor, with the announcements background from Settings or a page's own.
- YouTube: links on freeform pages and in the Media tab play on the sanctuary screen from YouTube's privacy-enhanced site, through a small player page the app serves on this computer only. They need internet during the service, and YouTube may show its own controls or ads. The studio's previews show a placeholder.
- Media tab: pictures and videos copied into the library's `media/` folder, and a guest's slides brought in from a PDF, one picture per page. Pictures and slides show whole, with black bars if their shape differs from the screen.
- Video controls under the Live preview: play or pause, restart, the time, and the volume. A video plays once, with sound, and stops on its last frame.

#### Remote control

- Settings → Remote control turns on a small web page on this computer. A phone or tablet on the same Wi-Fi opens the address shown and types the PIN to get a large preview of what is showing, the next slide, Previous and Next, Background only, Default slide, and the order of service to jump to any part. It is off until turned on, works only on the local network, and New PIN signs every phone out.

#### The library folder and safety checks

- A library folder that can live in iCloud Drive or another cloud folder, holding everything the church makes. Picked pictures, videos, logos and fonts are copied into it, so the other computer has them too.
- When a schedule opens, the app lists any files it needs that are missing or still in the cloud, with Download now and Check again. A schedule open on another computer shows "This schedule is also open on …", so changes aren't made on both.

#### Problem reports

- Report a problem, in Settings: Save problem report writes a text file with the app's version, the system and the app's own log (no songs, schedules or names), and Open the report page opens a new GitHub issue.
- Crash reports through Sentry, off until the operator says yes on first start (changeable in Settings). A report sends the app's version, the system, the crash message and where in the app's code it happened, and leaves out the computer's name, user details and file names. Only builds made with a Sentry DSN can send reports.

#### For developers

- A Tauri 2 app (`src-tauri`) with the engine in its own Rust crate (`crates/remnant-core`) and a TypeScript web UI built with Vite, with automatic tests for the engine and the app.
- CI on GitHub Actions: formatting, lint and tests, and app builds for macOS, Windows and Linux.
- Project notes for people and AI agents: `AGENTS.md`, `CLAUDE.md`, `docs/PLAN.md`, `docs/STATUS.md`, `docs/ARCHITECTURE.md`, `docs/DECISIONS.md`, `docs/FILE-FORMATS.md`, `docs/SHORTCUTS.md`, `docs/TESTING-ON-MAC.md`, `CONTRIBUTING.md`, and issue and pull request templates.
