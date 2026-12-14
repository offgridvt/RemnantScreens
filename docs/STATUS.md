# Status and handoff notes

Update this file at the end of every working session. The next person or agent should be able to pick up from here without any other context.

## Where things stand

**Version:** 0.6.0, in review as a pull request (not released): a freeform or announcement page can be built on the default slide (its logo, heading and wording follow Settings, and each page can hide, move or resize them), the freeform editor can use the Media tab's pictures, videos and YouTube links without a copy, and the season's photo can be faded toward a color in Settings. See [plans/0.6.0.md](plans/0.6.0.md). 0.5.1 is the newest published release: speed fixes from a review of the code for wasted work, with nothing that looks or works differently (adding a big video no longer holds up Next and the remote, typing in a search box no longer redraws the previews, a late search answer no longer replaces newer results, the slide editors draw once per frame, slide fitting and pack hymns do less work). In 0.5.0 the Bible tab can be browsed by book (in Bible order), chapter and verse under the search bar, and a looked-up passage opens the browser at its chapter with its verses marked. 0.4.1, a fix release after a code review, fixes the Default slide while a pack is open, lets Download now ask for files without holding up the app, reads the order of service's files once per press of Next, draws a press of Next once, searches songs from memory while typing, and adds a User guides button (Settings → Help and updates) that opens the wiki. 0.1.0 was the first release and covers phases 1 and 2 of the Build phases in [PLAN.md](PLAN.md): version 1, "ready for Sabbath". 0.2.0 adds paragraph ranges and a Look up button in Readings, a sample hymn file, a QR code for the remote control, an update check that asks first and a new icon, and takes out PowerPoint import. 0.2.0 ran well on the church's Mac mini. 0.3.0 adds deleting media, underline and the bold, italic and underline keys, the remote's PIN in the status bar, Settings in five pages, templates pinned under the schedules, MM/DD/YYYY dates, American spelling, a note to keep a cloud library's files on the computer, color boxes that show their color, a Back up library button (one dated zip file) and a Download link to the Releases page; it is the first GitHub Release. 0.4.0 adds Pack… and Open a pack… (one schedule and its files in one `.rspack` file, run from the pack with the library left untouched, editable, with Save, Save as…, Don't save and Cancel when closing or quitting), a new look in the icon's night blue and dawn gold with gold around the Live screen, slide pictures in the order of service, tab icons with a gear for Settings, and an icon and hint in empty lists. Everything is listed in [CHANGELOG.md](../CHANGELOG.md). The code is open source under the MIT license.

**Next:** the maintainer tries the 0.6.0 test build (items 51 to 55 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md)), merges it and makes the release, then tries 0.5.1 (items 46 to 50), 0.5.0 (items 41 to 45), 0.4.1 (items 37 to 40 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md)) and 0.4.0 (items 29 to 36 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md) are new; 14, 17, 19 and 21 are left from 0.2.0), including a pack opened on a second computer. Keep the [install and setup guide](INSTALL-AND-SETUP.md) and [volunteer guide](VOLUNTEER-GUIDE.md) current when a button or label changes. Reopening the last schedule, a presenter screen, code signing and updates that install themselves stay low priority; updates that install themselves wait on a signing key (see Open questions). Then the first church runs a real Sabbath service with it (the phase 2 gate in the plan), and what they find is fixed. After that comes the rest of phase 3 (a tested Windows installer, code signing, a setup guide for other churches); see Build phases in [PLAN.md](PLAN.md).

## What was tested, and how

0.6.0 (by an agent on Linux): `cargo test -p remnant-core` (194 tests; new ones check that a set without the default slide saves at version 1 byte for byte, that a set built on it saves at version 2 without the filled-in default slide, that a page following every part shows the same as the Default slide, that a moved logo shows a new logo picture in its moved spot, that moved parts are kept on the stage and at least 12 pt, the default slide's background with its fade, color and a missing file, Clear text keeping the logo, the files the sync check and packs need, finding the sets that use a file, and the fade's limits in `look.json`), clippy and fmt on the engine, and the studio's TypeScript checked with stand-ins for the Tauri packages; the app crate, `npm run build` and the Mac build in CI. The project's npm packages and the Linux system libraries for the app were not installed on the agent's computer (installing them needs the maintainer's yes), so the app was not run there: the editor's dragging and resizing of the default slide's parts, the Media tab picker, the missing-picture box, the fade slider and the sanctuary screen are all to try by hand (items 51 to 55 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md)). There is no test runner for the studio's TypeScript, so the picker's filter (`mediaChoices`) is checked by hand too.

0.5.1 (by an agent on Linux): `cargo test -p remnant-core` (183 tests; new ones check big-file import, finding a hymn's file by number, reading one saved song again, and that the faster slide fitting and long-paragraph splitting give the same results as the old way), clippy on the engine, `npx tsc --noEmit` and `npm run build` locally; the app crate and the Mac build in CI. The app was not run on a screen: see items 46 to 50 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md). Left from the same review, on purpose: caching built slides for the order of service's pictures and the Next preview (a song's first slide depends on all its slides, so it can't be built alone), and release-build settings that would make a crash close the app.

0.5.0 (by an agent on Linux): `cargo test -p remnant-core` (178 tests, two new for the Bible outline and locating a reference), clippy on the engine, `npx tsc --noEmit` and `npm run build` locally; the app crate and the Mac, Windows and Linux builds in CI. The Bible browser was not seen on a screen (the agent could not run the app): see items 41 to 45 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md).

0.4.1 (by an agent on Linux): `cargo test -p remnant-core` (177 tests), clippy on the engine and `npx tsc --noEmit` locally; the app crate's tests, clippy and the Mac and Windows builds in CI. The fixes were not tried by hand on a screen: see items 37 to 40 of [TESTING-ON-MAC.md](TESTING-ON-MAC.md).

Still to do from the 0.4.0 code review (see DECISIONS.md, 2026-12-14): keep the announcements and church settings in memory instead of reading them for each Next, redraw only the part of the studio that changed (the root of the "don't redraw while typing" guards in `schedule.ts` and `main.ts`), keep the church's font list in memory instead of reading every font file on each refresh, one "open" marker file per computer instead of one shared file, keep an old pack's folder while something from it is on the screen, and remove the unused Black screen toggle and the five copies of the `library()` helper in `src-tauri`.

Tested by an agent on Linux (the agent cannot use a Mac):

- `cargo test --workspace`: 176 engine tests and 13 app tests pass. `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --check` and `npx tsc --noEmit` are clean.
- The app was built (`npx tauri build --debug --no-bundle`) and run on a virtual screen with the three sample hymns, and each feature was tried by hand as it was built: schedules and templates, Live and Next, the keyboard shortcuts, backgrounds and the default slide with its own layout, the look of the words, song credits and the CCLI report, added songs, announcements as freeform pages with rich text, freeform slides with every kind of layer, pictures and PDF slides, readings with reference codes, the sync warnings with made-up iCloud placeholders and another computer's marker, Save problem report, and the crash report question (with a made-up DSN; nothing was sent).
- YouTube's player page: checked with a stand-in for YouTube; the sanctuary frame loaded the player page from 127.0.0.1 and the request for the video carried a `Referer`.
- Remote control, from a phone-sized web browser (WebKit's MiniBrowser) on the network address: the PIN page, wrong PINs and the lock-out after five, Next and Previous, Background only, Default slide and tapping parts of the order of service, with the phone's previews, the studio's Live panel and the order of service all following.

**Not tested yet:**

- Anything on a Mac: the layout on a laptop screen, the sanctuary output with real text on a second display, transitions, and the macOS firewall question for the remote.
- Text fitting with the real fonts on Mac and Windows (the width table is from Liberation Sans Bold; the renderer's shrink-to-fit is the safety net).
- A schedule made on one computer and opened on another through iCloud Drive, including the "also open on" warning between two real computers.
- Real iCloud Drive and OneDrive placeholders and Download now (`brctl download` on macOS). macOS dataless files and Windows online-only files are recognized by the flags the systems document, untested.
- **Video playback.** The Linux test computer's web view played no video, so video files, video backgrounds, their sound and the video controls were not seen working. Try an MP4 (H.264) on the Mac.
- Real YouTube videos on the sanctuary screen, and the remote on a real phone over church Wi-Fi.
- 0.4.0 was tried on a virtual screen: the new look in light and dark mode with the gold Live frame, the tab icons and the gear, slide pictures in the order of service, Pack… (the `.rspack` held only the schedule's files and `pack.json`), Open a pack… with the pack bar, a hymn edited inside a pack showing the pack's words, emptying it and putting the same hymn back bringing the library's version into the pack with the library unchanged, the Not saved badge, the question on Close pack (Cancel and Save), and the saved pack holding the change. Not tried there: the question on quitting (the virtual screen has no window manager), and a pack opened on a different computer.
- 0.3.0 was tried on a virtual screen: Back up library (the zip opened with another program and held every file), the Settings pages, the status bar with the remote's PIN, the schedule list with templates at the bottom and MM/DD/YYYY dates, deleting a picture, ⌘/Ctrl+B, I and U in an announcement (saved as marks), and color boxes showing red and green. The color box fix is for WebKit on the Mac and is not yet seen there.
- 0.2.0: the QR code scanned by a real phone (the code is made by a well-used library and checked in tests only for its shape), the Look up button opening a real browser on a Mac and on Windows, the update check against a real published release (there is none yet), and the new icon in the Dock.

See [TESTING-ON-MAC.md](TESTING-ON-MAC.md) for what to check on a Mac.

## Known issues and limits

- **Crash reports need a Sentry DSN.** Without a `SENTRY_DSN` Actions secret (the DSN of a Sentry project for the platform Rust), builds have no DSN, never ask, and send nothing. How to set it up is in [AGENTS.md](../AGENTS.md#crash-reports-and-the-sentry_dsn-secret). CI's "Say whether crash reports are built in" step shows yes or no for each build without printing the DSN. A report sends: the app version, the operating system and its version, the processor type, the crash message (left out if it names a file) and the stack of the app's code where it happened. It does not send the computer's name, the user, file names, or any song, schedule or announcement text.
- The church font is loaded in the browser only; text fitting measures with the standard slide font.
- The app doesn't reopen the last schedule when it starts; pick it from the list.
- Songs and media can't be deleted in the app yet (each needs an "Are you sure?" step); remove the file from the library folder for now.
- The remote control uses plain HTTP on the local network; anyone on the same Wi-Fi who knows the PIN can control the slides. Keep it off when not needed, and press New PIN if it was shared too widely. The QR code holds the PIN, so the same goes for it.
- The update check finds only published GitHub Releases. Update now opens the download page; installing is done by hand, as before.
- Readings are pasted by hand; the app doesn't fetch them (see DECISIONS.md).
- YouTube needs internet during the service, and YouTube may show its own controls or ads. A pack holds only a YouTube video's link.
- While a pack is open, the tabs still show and edit the library, not the pack: clicking the Announcements part opens the library's pages in the Announcements tab, though the sanctuary screen shows the pack's. New, open and close schedule, Save as template and choosing a library folder wait until the pack is closed.
- The app is not code-signed, so macOS asks to allow it the first time.

## Next steps

1. The maintainer tries a build on a Mac: see [TESTING-ON-MAC.md](TESTING-ON-MAC.md). Builds are on the repository's Actions page (the newest CI run for `main`).
2. Fix what they find, in a new pull request; merge only when the maintainer asks. Then answer the open questions below.
3. Update this file, the changelog, DECISIONS.md, FILE-FORMATS.md and ARCHITECTURE.md with each step.
4. Do not merge a pull request unless the maintainer asks.
5. Keep the README's Next steps section current when the roadmap moves.

## The wiki

The GitHub wiki has been filled: a Home page, a sidebar and copies of the install and setup guide, the volunteer guide and the shortcuts, made by the Wiki workflow from `docs/` each time they change on `main`. Change the guides in `docs/`, never on the wiki. The app opens the wiki from Settings → Help and updates → User guides (0.4.1).

## Open questions for the maintainer

- Should hymn slides also show which verse it is?
- The first church's actual order of service, for the starter template.
- **CI now that the repository is public.** Actions minutes for GitHub's standard runners are free here, so the limits in `ci.yml` (which date from the private repository) could be relaxed. Suggested: build the Mac, Windows and Linux apps for every pull request, and keep the rest (nothing for branch pushes or docs-only changes, a newer push cancels an older run). Not changed yet.
- **Releases.** 0.3.0 is the first GitHub Release; the README's Download link leads to the newest one. The first run of the Release workflow made a draft with no files (it attached folders); the workflow now finds the installers by name. The Release workflow (`.github/workflows/release.yml`, run by hand from the Actions page on `main`) builds the three apps and makes a draft release `vX.Y.Z` of the current version; the maintainer publishes it, and only then does the app's update check offer it. Code signing for Mac and Windows is part of phase 3 in the plan.
- **Updates that install themselves.** Tauri's updater can download and install an update after Update now, but every release must then be signed with a private key kept as the Actions secret `TAURI_SIGNING_PRIVATE_KEY` (with its password in `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`), and the public key goes in `src-tauri/tauri.conf.json`. The maintainer makes and keeps the key; an agent never makes, sees or stores it. Once it exists: add `tauri-plugin-updater`, the public key and `createUpdaterArtifacts` for release builds, have the Release workflow sign and attach `latest.json`, and test an update on an unsigned Mac build. Losing the key means every installed app has to be updated by hand once.

## How to resume

1. Read `AGENTS.md`, then this file.
2. `git fetch` and start a new branch from `main`.
3. Run `npm ci` and `cargo test --workspace` to confirm a clean start.
4. Pick the next step above, work on a new branch, and keep this file, the changelog and the decisions log current.
