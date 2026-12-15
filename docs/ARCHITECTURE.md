# Architecture

RemnantScreens is a [Tauri 2](https://tauri.app) app: a Rust backend with two web pages as its windows. This page describes how it is built as of version 0.2.0. Update it when the structure changes.

## The pieces

```
+-------------------------- RemnantScreens process --------------------------+
|                                                                            |
|  Studio window (index.html)            Sanctuary window (output.html)      |
|  src/studio/main.ts                    src/output/main.ts                  |
|    | invoke("go_live", ...)               ^ event "output-show"            |
|    v                                      |                                |
|  src-tauri (the app crate)  ---------------+                               |
|    commands.rs      library, hymnal, Bible and display commands            |
|    live.rs          Go live, Next, Previous, Clear, Esc; publish()       |
|    schedules.rs     the open schedule and templates                        |
|    packs.rs         Pack…, Open a pack…, saving and closing a pack         |
|    appearance.rs    look.json, picked files, the asset protocol scope      |
|    reports.rs       the CCLI usage report and its CSV file                 |
|    output_window.rs creates, places, hides the sanctuary window;           |
|                     watches displays every 1.2 s                          |
|    state.rs         shared state behind one Mutex; computer settings       |
|    lib.rs           wiring: plugins, setup, window events                  |
|    |                                                                       |
|    v                                                                       |
|  crates/remnant-core (pure Rust, no Tauri)                                 |
|    song.rs      hymn/song text format        hymnal.rs  import, search     |
|    library.rs   library folder, church.json  displays.rs choosing a screen |
|    bible/       KJV text, book names, references, lookup                   |
|    output.rs    what the sanctuary shows (OutputContent)                   |
|    fit.rs       text measuring, largest size that fits, splitting         |
|    slides.rs    a hymn or passage as a list of slides (Presentation)      |
|    items.rs     ItemRef: names a thing that can be shown                  |
|    live.rs      what is live, and where Next and Previous go             |
|    schedule.rs  schedule and template files                              |
|    look.rs      backgrounds, default slide, transitions (look.json)       |
|    freeform.rs  freeform slide sets: pages and layers (.rsfree)         |
|    ccli.rs      song credit line, CCLI usage log and report              |
|    pack.rs      writing and opening a pack (.rspack)                     |
+----------------------------------------------------------------------------+
```

### `crates/remnant-core`

All the logic that doesn't need a window. It has no Tauri or UI dependency, so `cargo test -p remnant-core` runs anywhere, fast, with no system libraries.

- **`song`**: reads the hymn file format (see [FILE-FORMATS.md](FILE-FORMATS.md)). Decodes UTF-8 or Windows-1252, reads `NNN - Title.txt` file names, optional credit lines (author, music, copyright, CCLI song number) and the sections in sung order. Collects warnings rather than failing where it can.
- **`hymnal`**: imports a folder of hymn files into the library's `hymnal/` folder (adds, updates, never deletes), loads it, lists it and searches it by number or title.
- **`songbook`**: the added songs in the library's `songs/` folder: loads and searches them (title and first line), reads a song's text for editing, and saves a new or edited song (`save_song`, named after the title for a new song, same file name for an edit).
- **`announcements`**: the announcement pages, a freeform set in `announcements/announcements.rsfree` (`load_pages`, `save_pages`, `page_slides`, which puts in the usual announcements background). The first time, `load_pages` turns the typed slides of the old `announcements.json` into pages.
- **`writings`**: readings, the Readings tab's passages (`writings/*.rsegw`): reading pasted text and its reference codes (`from_pasted`, `split_code`, the book codes in `BOOKS`), writing it back as text for Change (`to_text`), the reference wording (`reference`, `Writing::title`), `writing_slides` (one common size, the reference as the footer), and list, save and delete.
- **`fonts`**: the fonts in `settings/fonts/` and each font's own name, read from its name table (`list_fonts`, `font_name`).
- **`backup`**: `backup_library` saves the library folder as one zip file (the `zip` crate, deflate only) inside a `RemnantScreens Library` folder, leaving out hidden files and open markers and naming files it couldn't read. It writes `name.zip.part` and renames it when complete, and refuses a zip inside the library.
- **`pack`**: a pack is one schedule and every file it uses in one zip file (`.rspack`, see FILE-FORMATS.md). `pack_files` lists what a schedule needs (the schedule, `library.json`, the look and church settings, each hymn's file through `Hymnal::file_of`, songs, readings, freeform and announcement pages, media and every page of a guest-slide folder). `write_pack` writes `name.rspack.part` with `pack.json` first and renames it when complete; files that are already compressed (pictures, videos, fonts) are stored, the rest deflated. `open_pack` checks the kind and format, then unpacks only safe relative paths into an empty folder, which must then hold `library.json` and the schedule. `bring_item_in` copies one item from the library into an open pack (for a hymn, the pack's own file for that number is removed first, so the library's version wins).
- **`media`**: lists the library's `media/` folder (pictures, videos, `.youtube` links and folders of page pictures for guest slides), makes their slides (`youtube_slides` too) (`media_slides`, `deck_slides`), writes an imported deck through a hidden `.import-` folder that is renamed into place when it is complete, and deletes one listed item (`delete_media`).
- **`library`**: creates and opens the library folder, its `library.json` marker and the church settings in `settings/church.json`. Writes are atomic.
- **`bible`**: the KJV text, compiled into the binary from `content/kjv/kjv.tsv`; the 66 book names and abbreviations; reference parsing (`John 3:16-18`, `Ps 23`, `1 Cor 13:4-7`, `Gen 1:31-2:3`, `Jude 24`); lookup with plain-language errors; `outline` (each book's verse count per chapter) and `locate` (a reference's book and first and last verse) for the Bible tab's browser.
- **`displays`**: a plain description of a monitor, how a chosen display is remembered (`SavedDisplay`) and found again after restarts or when it is plugged into a different port, and which display to suggest.
- **`output`**: `OutputContent`, the one value that says what the sanctuary screen shows: `black`, `testPattern`, `text`, `defaultSlide`, `media` (a picture, video or page of guest slides, shown whole) or `freeform` (one freeform page, its paths already full and its YouTube links already read). Text has its lines (each with an optional verse number, drawn as superscript), one font size in stage pixels, a corner label such as the hymn number, a footer such as the Bible reference, an optional credit line and a style (background and transition).
- **`fit`**: measures text with a width table taken from Liberation Sans Bold (the same widths as Helvetica Bold and Arial Bold), with 6% to spare, and wraps it the way the browser does. Finds the largest size from 96 px down to 40 px (30 pt) that fits the 1680 × 840 text box on the 1920 × 1080 stage, finds one size for a whole song, and splits a section or a long verse that won't fit at 40 px.
- **`slides`**: turns a hymn into slides (each section split until every piece fits at 40 px, then one common size for the song) and a passage into slides (verses grouped at 64 px, never splitting a verse unless it can't fit on its own).
- **`items`**: `ItemRef` names a thing that can be shown (`defaultSlide`, `hymn`, `song`, `passage`, `announcements`, `media`, `deck`, `freeform`, `writing`). It is what a schedule entry saves and what the studio window sends.
- **`live`**: `LiveState`, what is live: the item and its slides, the slide number, the schedule entry it came from, a test picture, the other content (such as the default slide's background from Esc), and the Black and Clear toggles (Black is no longer in the studio). `step_target` and `item_step_target` work out where Next and Previous go, moving into the next or previous schedule entry that has an item.
- **`look`**: `Look`, saved as `settings/look.json`: the default slide (photo, logo, heading, wording, font), a background per kind of content and a transition per kind of content (`ContentKind`: default slide, announcements, songs, Bible, readings, media), the look of the words per kind, where the hymn number and the Bible and reading references go (`NumberPlace`, `Spot`), the default slide's shadow and the red letters option.
- **`freeform`**: freeform slide sets (`freeform/*.rsfree`): pages with a background (a color, a file, the usual one for announcements, or the default slide's) and layers (text with rich text marks, picture, shape, YouTube; boxes up to four screens); load, save, list, create, copy, rename and delete; `for_screen`, which checks a page and turns its paths into full paths and its YouTube links into a video id and start time (`youtube_video`); and `freeform_slides`, one slide per page. A page can be built on the default slide (`base`, since 0.6.0): it stores only which of the logo, heading and wording it follows, hides or moved, and `use_default_slide` fills in what the default slide shows (`Look::default_slide_fill`, the same builder as the Default slide, `slides::default_slide_from`) each time slides are made, like `use_background` for the usual background. `version_needed` saves such sets at format version 2, `needed_files` adds the default slide's files for the sync check and packs, and `sets_using` finds the sets that use a library file.
- **`ccli`**: `credit_line` builds a song's credit line from its credits and the church's license number; `UsageLog` (`settings/ccli-usage.json`) notes each song with a CCLI song number once a day and makes the report for a range of dates; `report_csv` turns the report into a CSV file.
- **`sync`**: safety checks for a library shared between computers: `file_state` (present, missing, or still in the cloud as an iCloud placeholder, a macOS dataless file or a Windows online-only file), `needed_files` (every library file a schedule needs, with the entries that use it) and `check_files`, and the open marker next to a schedule (`OpenMarker`, `write_marker`, `other_marker`, `remove_marker`).
- **`schedule`**: reads and writes schedule and template files (see [FILE-FORMATS.md](FILE-FORMATS.md)), the starter template, and lists the files in a folder.

### `src-tauri`

The desktop app. It keeps one `AppState` (a `Mutex<Inner>`) with the computer settings, the open library, the loaded hymnal and added songs, what is live, whether the operator wants the output on, and where the output window is.

**Windows.** The studio window (label `studio`) is declared in `tauri.conf.json` and is a normal resizable window. The sanctuary window (label `sanctuary`) is created by `output_window::get_or_create` when the operator turns the output on: no decorations, no shadow, not focusable, not in the taskbar, black background. After it is placed, the studio window gets focus back, so the operator keeps typing where they were.

**Placing the sanctuary window.**

- *macOS:* a borderless window exactly covering the chosen display, raised above the menu bar (window level 25) and set to show on every Space. It does **not** use macOS full-screen mode, because that creates a new Space and can swap the operator's screen around, and it does not use "simple full screen", which hides the menu bar and Dock for the whole app (including the studio window). The studio window's green button is set to zoom rather than full screen. See `output_window::macos`.
- *Windows and Linux:* the window is moved to the display and made full screen on that monitor.

**The display watcher** (`output_window::start_watcher`) runs every 1.2 seconds on a background thread. If the chosen display disappears, only one display is left, or the studio window has been dragged onto the chosen display, it hides the sanctuary window. When the display comes back it places the window again. It tells the studio window with the `displays-changed` event so the status updates.

**Commands** (all `async` so none blocks the main thread; errors come back as plain sentences for the message bar):

- `commands.rs`: `get_overview`, `set_sanctuary_display`, `open_output`, `close_output`, `choose_library`, `save_church_settings` (checks the Readings look-up address), `save_sample_hymn` (writes `samples/hymnal/462 - Blessed Assurance.txt`, built into the app, where the operator chose; only `.txt`), `import_hymnal`, `search_hymns`, `get_hymn`, `lookup_bible`, `bible_outline` (the books in order with each chapter's verse count, for the Bible tab's browser) and `locate_bible` (where a reference lies, so the browser opens at it).
- `live.rs`: `get_presentation` (the slides of an item, to preview), `go_live`, `step` (Next or Previous slide), `step_item` (next or previous schedule entry), `go_to_verse`, `live_control` (Clear, Background only, test picture), `get_live_view`, `get_live`.
- `appearance.rs`: `get_look`, `save_look`, `bring_in_file` (copies a picked picture, video, logo or font into the library and returns its library path), `remove_font` (only a file directly in `settings/fonts/`).
- `youtube.rs`: the YouTube player page, served on 127.0.0.1 so that YouTube gets a `Referer` (see DECISIONS.md); `live.rs` puts its address in each YouTube layer (`player`).
- `freeform.rs`: `list_freeform`, `get_freeform`, `save_freeform`, `create_freeform`, `duplicate_freeform`, `rename_freeform`, `delete_freeform` (takes the set out of schedules and templates that use it), `default_slide_page` (the default slide as a page, for the editor) and `freeform_uses` (the sets and announcements that use a file, for the Media tab's Delete).
- `schedules.rs`: `list_schedules`, `new_schedule`, `open_schedule`, `save_schedule`, `save_as_template`, `close_schedule`, `get_schedule`, `delete_schedule`, `duplicate_template`, `rename_template`, `delete_template`, `item_uses` (the schedules and templates that use an item, for the warnings before a delete).
- `content.rs`: `search_songs` (reads the songs folder again only with `reload`, when the Songs tab opens), `get_song_text`, `save_song`, `add_song_files` (copies picked `.txt` song files into `songs/` after checking they read), `get_announcements` and `save_announcements` (the announcement pages).
- `writings.rs`: `list_writings`, `writing_books`, `get_writing_text`, `save_writing` (the paragraph box as typed, read by `writings::parse_paragraphs`), `delete_writing` (takes the passage out of schedules and templates that use it), `open_readings_lookup` (opens the church's look-up page from `settings/church.json` in the browser).
- `remote.rs`: the remote control's web server and `get_remote`, `set_remote`, `new_remote_pin`, `remote_qr` (the QR code for the remote page with `#pin=`, as an SVG, made with the `qrcode` crate) and `save_remote_qr` (the same as a PNG; only `.png`). See "The remote control" below.
- `media.rs`: `list_media`, `add_media_files`, `add_youtube_link`, `read_pdf` (the bytes of a picked `.pdf`, for pdf.js), `start_deck`, `add_deck_page` (a raw PNG body with `deck-folder` and `deck-page` headers), `finish_deck`, `cancel_deck`, `media_control` (play, pause, restart, volume; sends the `media-control` event to both windows), `get_media_volume`, and `delete_media` (refuses while the item is live, then takes it out of every schedule and template with `schedule::clear_item_everywhere`).
- `reports.rs`: `ccli_report` (the rows for a range of dates) and `save_ccli_report` (writes the CSV where the operator chose in the save dialog; only `.csv` files); `save_problem_report` (a `.txt` with the version, system and log), `open_problem_page` (opens a new GitHub issue in the browser) and `open_guides_page` (opens the user guides on the wiki). `open_in_browser` is the one place that opens a web address.
- `updates.rs`: `check_for_update` (asks GitHub's API for the newest published release with `ureq`; a newer one is offered by `src/studio/updates.ts`) and `open_update_page` (opens that release's page; only pages under this repository's releases). Nothing is downloaded or installed.
- `packs.rs`: `pack_schedule` (the open library schedule, not a template), `open_pack`, `save_pack` (to the same file or, for Save as, a new one), `close_pack` and `quit_app`. An open pack is unpacked into its own folder under the app's local data folder (`open-packs/`, cleared at start and when another pack opens) and opened there as a second `Library`, kept in `Inner.pack` with its own hymnal, songs and look, and a count of edits against the count last saved. Commands that show the schedule's items take their content through `Inner::schedule_src()` (the pack when one is open) and the tabs through `library_src()` (always the library); both are a `Src`. `save_schedule` in a pack saves into the pack's folder and then calls `packs::schedule_changed`, which copies in items new to the schedule from the library. While a pack has unsaved changes, closing the studio window or quitting (`RunEvent::ExitRequested`) is stopped and the studio is sent `pack-quit-asked`; `src/studio/pack.ts` asks Save, Save as…, Don't save or Cancel and calls `quit_app` when it may quit. New, open and close schedule, Save as template and choosing a library folder refuse while a pack is open; the CCLI usage log is still the library's.
- `sync.rs`: `download_files` (asks the system for the open schedule's files that are still in the cloud). It also writes and removes this computer's open marker when a schedule opens or closes, a library changes or the app quits, and adds `sync` (the other computer and the files not ready) to every `ScheduleView`.
- `crash.rs`: opt-in crash reports through Sentry (`set_enabled`, the DSN from `SENTRY_DSN` at build time, and `scrub`, which takes names and file names out of an event). The command `set_crash_reports` (in `commands.rs`) saves the answer and turns reports on or off; `get_overview` says whether reports are available and the answer.
- `log.rs`: the app's log file and the panic hook that notes crashes in it. Use `log::warn` instead of `eprintln!`.

**Song credits and usage.** `live::build_presentation` puts the credit line on a song's first or last slide (`look.creditPlacement`), unless the schedule entry hides it. `go_live` and moving into a schedule entry call `live::record_usage`, which adds the song to `settings/ccli-usage.json` if it has a CCLI song number and isn't there for today yet; a failure there is printed and never stops the song from showing.

**Showing something.** The studio window sends an `ItemRef` and a slide number to `go_live`. The backend builds the slides, stores them as live, and `publish` sends the content to the sanctuary window (`output-show`) and a `LiveView` (what is live, and what Next would show) to the studio window (`live-changed`). Every change to the sanctuary screen goes through `publish`, and only a command the operator triggered calls it. Editing the schedule only refreshes the studio window's Next preview. When the sanctuary window loads, it asks for the live content with `get_live`, so it is never out of step.

**Library files in the windows.** Pictures, videos and fonts are loaded through Tauri's asset protocol (`protocol-asset` feature, `assetProtocol` in `tauri.conf.json`). Its scope starts empty; when a library is opened, `appearance::allow_library_files` allows that folder and nothing else. The engine stores paths relative to the library; `live::build_presentation` turns them into full paths for the renderer, which loads them with `convertFileSrc`.

**Permissions.** `capabilities/studio.json` lets the studio window use core commands, the file and folder picker and the save dialog (for the CCLI report). `capabilities/sanctuary.json` lets the sanctuary window only listen for events. The content security policy in `tauri.conf.json` blocks remote content; pictures, videos and fonts may only come from the app or the asset protocol. The one exception is frames from `https://www.youtube-nocookie.com` and the app's own player page on `http://127.0.0.1:*`, for YouTube layers on freeform slides.

**The remote control.** When it is on (Settings → During the service → Remote control, kept in `computer-settings.json`), `remote.rs` listens on all network addresses on its port (8484 by default) with the standard library's `TcpListener`, one thread per request. It serves `remote.html` and its scripts from the app's own built pages, a small JSON interface (`/api/login`, `/api/state`, `/api/next`, `/api/previous`, `/api/background`, `/api/default`, `/api/entry`, `/api/logout`) and library pictures, videos and fonts (`/file`, with byte ranges). Everything but the page and `/api/login` needs the session cookie given for the right PIN. The actions call the same functions as the studio's commands (`live::step`, `live::live_control`, `live::go_live`, `live::go_to_schedule_entry`), so `publish` updates the studio and the sanctuary screen as usual. `/api/state` returns 204 until `live::version()` changes, which `publish` and `refresh_studio` bump. Turning it off or changing the port stops the old listener (`GENERATION`). See DECISIONS.md for the security choices.

### The web pages

- `src/shared/render.ts` draws a slide on a fixed 1920 × 1080 stage and scales it to fit the window, with black bars if the screen isn't 16:9. It has a background layer and a text layer, so a background that stays the same (such as a video behind a song) keeps playing while the words change, and it runs the transition (cut, fade, fade through black). As a safety net it shrinks text that still overflows, but never below 40 px. The studio's Live and Next previews and the sanctuary window use the same renderer, so the previews match the screen (previews are muted and change without a transition). `drawDefaultSlide` draws the default slide's logo, heading and wording, both for the Default slide and, with each part followed, hidden or moved, behind the layers of a freeform page built on it; it marks each part it draws so the freeform editor can put its dashed boxes over them. A background can carry a tone (the season's photo faded over a color, since 0.6.0): the color is painted behind and the picture or video drawn see-through.
- `src/shared/rich.ts` reads and writes the rich text marks of freeform text boxes and announcements (`**bold**`, `*italic*`, `__underline__`, bullets); `src/studio/rich-editor.ts` is the small editor for them, with B, I and U buttons and the Ctrl/⌘+B, I and U keys.
- `src/remote/` is the phone page (`remote.html`): the PIN form, then the large preview of the screen, Previous and Next, Background only, Default slide, the next slide and the order of service. It polls `/api/state` and draws with `render.ts`, whose `useRemoteFiles` loads library files through `/file` and shows videos as stills.
- `src/output/` hides the cursor and blocks right-click, text selection and dragging.
- `src/studio/` is the four-area studio window: toolbar (output status, Turn output on/off, Default slide, Background only, Clear text; the test picture is in Settings), order of service (`schedule.ts`, with a small picture of each entry's slide from `EntryView.thumbnail`, `pack.ts` for packs and the question about unsaved pack changes,  `entry-look.ts` for one entry's own background and transition, and the warnings for files not ready and the schedule being open on another computer), library tabs (`hymns.ts`, `songs.ts`, `bible.ts`, `writings.ts` for Readings, `announcements.ts` (the freeform editor on the announcement pages), `media.ts` with the PDF import and YouTube links, `freeform.ts` with the freeform editor (pages, layers, dragging and resizing on a preview), `settings.ts` (five pages with a menu on the left; with `fonts.ts` and `remote-settings.ts`, which also fills the remote's address and PIN in the status bar at the bottom of the window), with `slide-list.ts` for the slides of the picked item), and Live and Next with Previous and Next buttons (`main.ts`) and the video controls (`video-controls.ts`). `icons.ts` has the tab icons (Settings is the gear alone, with its name as tooltip and accessible name) and `emptyState`, the icon and hint an empty list shows. The colors are CSS variables in `studio.css`: night blue and dawn gold in dark mode, the same gold in light mode. `drag.ts` is drag and drop into and within the order of service (pointer events, not HTML drag and drop). `context.ts` holds the shared state and the only actions that change what is live; `shortcuts.ts` has the keyboard shortcuts ([SHORTCUTS.md](SHORTCUTS.md)).

## Settings: what lives where

| Setting | Where | Why |
| --- | --- | --- |
| Library folder path, sanctuary display, this computer's id, the crash report answer | `computer-settings.json` in the app's config folder (macOS: `~/Library/Application Support/org.remnantscreens.app/`; Windows: `%APPDATA%\org.remnantscreens.app\`) | Different on each computer. |
| Church name, CCLI license number | `settings/church.json` in the library | Shared by every computer that opens the library. |
| Hymnal | `hymnal/` in the library | Imported by the church; synced. |
| Added songs | `songs/` in the library | Typed or brought in on either computer. |
| Announcements | `announcements/announcements.json` in the library | Typed at home during the week, shown at church. |
| Schedules and templates | `schedules/` and `templates/` in the library | Made on one computer, used on another. |
| Slide template formats (the look of the slides, the announcement and sermon templates), song credit placement | `settings/look.json` in the library | Both computers show the same slides. |
| CCLI usage log | `settings/ccli-usage.json` in the library | The report covers songs shown on either computer. |
| Open markers | `<schedule file>.open` next to the schedule | Seen by the other computer through the sync service. |
| An open pack's files | `open-packs/` in the app's local data folder | Run from there while the pack is open; the library is not touched. Saved back into the `.rspack` file only with Save or Save as. |
| App log | `remnantscreens.log` in the system's log folder | Only for problem reports from this computer. |
| KJV | Inside the app | Always there. |

## Limits so far

- Videos are played by each computer's web view, so which formats play depends on it: MP4 (H.264) on Mac and Windows.
