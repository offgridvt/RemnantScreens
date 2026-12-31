# File formats

Every file RemnantScreens reads or writes, as of version 0.2.0. When a format changes, update this page in the same commit, and bump the format version if older files would read differently.

## Hymn and song files (`.txt`)

One hymn or song per plain-text file. The same format is used for the church's hymnal and for added songs.

**File name:** `NNN - Title.txt`, for example `073 - Holy, Holy, Holy.txt`.

- The number is the hymn number. Leading zeros are fine. A hyphen or an en dash separates number and title.
- Hymnal files must have a number. A file without one is reported and skipped.
- If the title inside the file differs from the file name (ignoring case and punctuation), the import keeps the title from the file and reports a warning.
- Since the version after 0.10.0, a hymn can be edited, added or deleted in Settings → Library → Hymnal. The app writes the file in `hymnal/` in the same format. A new hymn is named `NNN - Title.txt` with at least three digits; when an edit changes the title, the file is renamed to match, keeping the number as its old name wrote it. Importing the folder again replaces edited hymns by number and brings back deleted ones; it never deletes a hymn.

**Contents:**

```
Holy, Holy, Holy
Author: Reginald Heber
Music: John B. Dykes
Copyright: Public domain

Verse 1
Holy, holy, holy! Lord God Almighty!
Early in the morning our song shall rise to Thee;
...

Verse 2
...

Refrain
...
```

1. **First line:** the title.
2. **Credit lines (optional):** directly after the title, before the first blank line. Each is `Key: value`. Keys are not case-sensitive:
   - author: `Author`, `Authors`, `Words`, `Words by`, `Text`, `Lyrics`
   - music: `Music`, `Music by`, `Tune`, `Composer`
   - copyright: `Copyright`, `©`
   - CCLI song number: `CCLI`, `CCLI Song`, `CCLI Song Number`, `CCLI Number`, `CCLI No`, also written with `#` (`CCLI #: 12345`)
3. **Sections:** a heading line, then the lines of that section, then a blank line. Headings are `Verse`, `Stanza` (read as Verse), `Refrain`, `Chorus`, `Pre-Chorus`, `Bridge`, `Tag`, `Intro`, `Ending`, `Descant`, `Coda`, optionally followed by a number (`Verse 2`) and an optional colon.
4. **Order:** sections are shown in the order the file lists them. Hymn files write the refrain out again after every verse, so the file is already in sung order. Hymns with no refrain are fine.

Text before the first heading becomes `Verse 1` with a warning. Blank sections are an error.

**Encoding:** UTF-8 (with or without a byte-order mark) or Windows-1252, detected automatically. Line endings can be LF, CRLF or CR. Imported files are stored in the library as UTF-8 with LF endings.

## Library folder

The church chooses the folder (iCloud Drive, OneDrive, Dropbox, a USB drive or a local folder).

```
RemnantScreens Library/
  library.json        marks the folder as a library
  settings/
    church.json       church name, CCLI license number
    look.json         backgrounds, default slide, transitions, credit placement
    ccli-usage.json   songs with a CCLI number that were shown (written by the app)
    logo.png          the logo picked for the default slide
    sermon.rsfree     the freeform sermon template, when the church makes one (since 0.7.0)
    auto-fill.json    Auto fill from the bulletin sheet (Settings → Auto-compile, since 0.7.0)
    bible.json        the church's API.Bible key and versions (Settings → Bible, since 0.10.0)
    features.json     which opt-in features are on (since 0.10.0)
    fonts/            the church's fonts (.ttf, .otf, .woff, .woff2); only these show in the app's font lists
  hymnal/             imported hymn files, one per hymn (also edited or added in Settings)
  songs/              added songs, one .txt file per song (same format as hymn files)
  templates/          weekly order-of-service templates (.rstemplate)
  schedules/          one file per service (.rsched), and a .open marker while one is open
  announcements/
    list.json             the typed announcements (since 0.7.0)
    announcements.rsfree  the announcement pages (a freeform set)
    announcements.json    the typed slides from before, read once to make the pages
  backgrounds/        background pictures and videos
  media/              pictures, videos, YouTube links (.youtube), and a folder of page pictures for each guest's slides
  freeform/           freeform slide sets (.rsfree), and pictures/ for the pictures put on them
  writings/           readings, passages pasted from books (.rsegw)
  bible/              passages fetched from API.Bible, a folder per version (since 0.10.0)
  service-log/        the service log, one file a day (since 0.10.0)
```

When the operator picks a folder in Settings:

- a folder that already has `library.json` is opened;
- an empty folder (hidden files ignored) becomes a new library;
- any other folder gets a new `RemnantScreens Library` folder inside it.

All writes go to a temporary file first and are then renamed into place, so a sync service never sees a half-written file.

### `library.json`

```json
{
  "format": "remnantscreens-library",
  "formatVersion": 1,
  "createdWith": "RemnantScreens 0.1.0"
}
```

A library with a higher `formatVersion` than the app understands is refused with a message asking to update the app.

### `settings/church.json`

```json
{
  "churchName": "Example Church",
  "ccliLicenseNumber": "1234567",
  "readingsLookupUrl": "https://example.org/books"
}
```

All fields are optional. The CCLI license number is shown in the credit line of songs that have a CCLI song number. `readingsLookupUrl` (0.2.0) is the page the Readings tab's Look up button opens; it must start with `https://` or `http://` and is empty until the church sets one.

### `settings/ccli-usage.json`

The songs with a CCLI song number that went on the screen, for the CCLI usage report. Written by the app (atomically) each time such a song goes live; not meant to be edited by hand.

```json
{
  "format": "remnantscreens-ccli-usage",
  "formatVersion": 1,
  "entries": [
    { "date": "2026-12-19", "ccliSongNumber": "7654321", "title": "Morning Light", "hymnNumber": 901 }
  ]
}
```

- One entry per song per day (`date` is `YYYY-MM-DD` by the clock of the computer that showed it). Showing more slides of the same song, or the same song again that day, adds nothing.
- `hymnNumber` is left out for songs that aren't from the hymnal.
- A missing file is an empty log. If both computers show songs on the same day while offline, the cloud service may keep one copy of the file and drop the other's entries; the report is a help for filling in CCLI's form, not the record CCLI keeps.

The report saved from Settings is a CSV file with the columns `Title`, `CCLI Song Number`, `Hymn Number`, `Times Used` and `Dates` (the days, separated by spaces).

### `settings/look.json`

How the slides look. Every field is optional; a missing file or field uses the default.

```json
{
  "defaultSlide": {
    "background": "backgrounds/winter.jpg",
    "logo": "settings/logo.png",
    "heading": "",
    "wording": ["Welcome to worship", "Sabbath School 9:30 · Divine Service 11:00"],
    "font": "settings/fonts/Church.otf"
  },
  "backgrounds": {
    "songs": "backgrounds/clouds.mp4",
    "bible": "backgrounds/parchment.jpg",
    "announcements": "backgrounds/blue.png"
  },
  "transitions": {
    "defaultSlide": { "kind": "fade", "millis": 1000 },
    "announcements": { "kind": "fade", "millis": 500 },
    "songs": { "kind": "fade", "millis": 500 },
    "bible": { "kind": "fade", "millis": 500 },
    "media": { "kind": "fade", "millis": 500 }
  },
  "creditPlacement": "first"
}
```

- Paths are relative to the library and use `/`. Files the operator picks from outside the library are copied in first (backgrounds into `backgrounds/`, the logo into `settings/`, fonts into `settings/fonts/`).
- `heading` empty means the church name from `church.json`. `wording` is one entry per line.
- Backgrounds may be pictures (JPEG, PNG, WebP, GIF) or videos (MP4, M4V, MOV, WebM; played muted and looped). A missing background is black.
- Transition `kind` is `cut`, `fade` or `fadeThroughBlack`; `millis` is its length.
- `creditPlacement` (`first`, `last` or `off`) says which slide of a song carries the CCLI credit line.
- `bibleCreditPlacement` (since 0.10.0; `first`, `last` or `every`, `first` when left out or anything else, such as the `off` the first test builds could write; it can't be turned off) says which slide of a passage from API.Bible carries the version's copyright line. The built-in KJV has none.
- `screenShape` (since 0.10.0), written only when it isn't `16:9`: `16:10` or `4:3`. The stage stays 1080 pixels high and becomes 1728 or 1440 wide. Positions in the library stay in the 1920-wide stage: on a narrower stage the app moves boxes and changes their widths in proportion, and fits words to the narrower width. An older app ignores it and shows 16:9.
- `defaultSlide.color` is the color of the default slide's words (`#rrggbb`, white when left out). `defaultSlide.layout`, when present, places each part on the 1920 × 1080 stage instead of centering them: `{"logo": {"x": 610, "y": 110, "width": 700, "height": 340}, "heading": {"x": 120, "y": 500, "width": 1680, "size": 100, "align": "center"}, "wording": {"x": 120, "y": 650, "width": 1680, "size": 56, "align": "left"}}`. Positions and sizes are in stage pixels; the app keeps every part on the stage and every text size between 16 and 200 px (12 to 150 pt); the studio warns about a size under 30 pt.
- `textStyles` has one look of the words each for `songs`, `bible` and `announcements`: `{"font": {"kind": "standard" | "serif"} or {"kind": "file", "path": "settings/fonts/Church.otf"}, "color": "#ffffff", "bold": true, "italic": false, "align": "left" | "center" | "right", "vertical": "top" | "middle" | "bottom", "shadow": true, "maxSize": 96, "size": 64}`. Without `size`, the words get the largest size that fits, up to `maxSize`; with `size`, they are always that size, and a slide that doesn't fit is split. Sizes are stage pixels. `maxSize` is kept between 40 (30 pt) and 200; a fixed `size` may go down to 16 (12 pt), and the studio warns while it is under 40.
- `songTitle` (`true` when left out) puts a hymn's or song's name at the top of its first slide. `hymnNumber` (`topRight`, `topLeft`, `bottomLeft`, `bottomRight` or `off`) says where a hymn's number goes.
- `bibleReference` and `writingReference` say where a Bible passage's and a reading's reference goes: `topLeft`, `topCenter`, `topRight`, `bottomLeft`, `bottomCenter` (the default) or `bottomRight`.
- `redLetters`, written only when it isn't the default: `{"on": true, "color": "#ff5c5c"}` shows the words of Jesus in Bible passages in that color (marks from `content/kjv/kjv-red.tsv`). Off by default.
- `defaultSlide.shadow`, written only when it isn't the usual soft black shadow: `{"kind": "soft" | "strong" | "outline" | "glow" | "none", "color": "#000000"}`.
- `defaultSlide.fade` and `defaultSlide.behind` (since 0.6.0), written only when set: `"fade": 40` fades the season's photo (or video) from 0 (as it is) to 100 (only the color shows), and `"behind": "#ffffff"` is the color behind it, which shows through as it fades and fills the default slide when there is no photo. Left out, they are 0 and black, which look as before 0.6.0; an older app ignores them. Only the photo fades, never the logo or the words, and only the season's photo, not the other backgrounds.
- `backgrounds`, `transitions` and `textStyles` also take `writings`, for readings (a 0.5 s fade by default).
- `announcementLook` (since 0.7.0) is how typed announcements are laid out: `{"style": "list" | "pages", "area": {"x": 120, "y": 90, "width": 1680, "height": 900}, "font": {"kind": "standard"}, "color": "#ffffff", "align": "left", "vertical": "top", "shadow": true, "textSize": 52, "gap": 50}`. `style` `list` (the default) shows `announcements/list.json`; `pages` shows the freeform pages in `announcements/announcements.rsfree` as before 0.7.0. The area is kept on the stage and at least 400 × 200; `textSize` is in stage pixels kept between 16 and 200; `gap` is up to 400. A picture beside an announcement's words takes half the area's width. (The first 0.7.0 test build also wrote `titleColor`, `titleSize` and `pictureWidth`; they are ignored.)
- `sermonLook` (since 0.7.0) is the sermon slide's template: `{"style": "standard" | "freeform", "title": {"x": 120, "y": 500, "width": 1680, "size": 100, "align": "center"}, "speaker": {"x": 120, "y": 650, "width": 1680, "size": 56, "align": "center"}, "showLogo": true, "showHeading": false, "showWording": false, "font": {...}, "color": "#ffffff", "speakerColor": "#dddddd", "titleBold": true, "titleItalic": false, "speakerBold": false, "speakerItalic": false, "shadow": true, "background": "backgrounds/sermon.jpg"}`. `standard` draws the title and speaker on the default slide (its season's photo, and its logo, heading and wording when `showLogo`, `showHeading` and `showWording` are true, each where the default slide puts it; left out, the heading and wording are off); a title is made smaller, down to 30 pt (or its own size when that is smaller), to fit on three lines. `freeform` uses `settings/sermon.rsfree` when it has a page. Left out, `font`, `color` and `shadow` follow the default slide, `speakerColor` is the title's color, and `background` is the season's photo.
- `offeringLook` and `specialMusicLook` (since 0.8.0) lay out the offering and special music slides the same way as a `standard` `sermonLook`, with "Offering" or "Special Music" in `title`'s place and the part's line (what the offering is for, or the performer) in `speaker`'s; their `style` is not used and they have no freeform page. Left out, each is the standard sermon template's default (the logo, the heading where the default slide's heading goes, the line where its wording goes). An app older than 0.8.0 ignores them.
- `announcementLook` and `sermonLook` are always written. `transitions` also takes `sermon` (a 0.5 s fade by default). An app older than 0.7.0 ignores all of them.
- A text style's file font, and the default slide's `font`, are fonts in `settings/fonts/`. Settings → Slide template formats → Fonts lists that folder (each font by the full name inside the file) and copies picked fonts into it.

### `settings/bible.json` (since 0.10.0)

Settings → Bible, kept in the library so every computer of the church has it:

```json
{
  "apiKey": "…",
  "versions": [{ "id": "de4e12af7f28f599-02", "abbreviation": "KJV", "name": "King James (Authorised) Version", "language": "English" }],
  "offered": ["de4e12af7f28f599-02"],
  "defaultBible": "de4e12af7f28f599-02"
}
```

- `apiKey` is the church's own API.Bible key, left out when there is none. It never goes in a pack, a backup's name or a problem report, and the app never ships one.
- `versions` are the versions the key may use, as API.Bible listed them when the key was last saved (its own short name first). `offered` are the ids of the ones ticked to show in the Bible tab's version box. `defaultBible` is the version the app starts with; left out, or not offered, it is the built-in KJV.

### Passages from API.Bible (`bible/<version id>/<passage id>.json`, since 0.10.0)

A passage fetched from API.Bible, kept so the service runs without internet:

```json
{
  "bible": "de4e12af7f28f599-02",
  "abbreviation": "KJV",
  "passageId": "JHN.3.16-JHN.3.18",
  "verses": [{ "chapter": 3, "verse": 16, "text": "For God so loved the world…" }],
  "copyright": "…",
  "fumsToken": "…",
  "fetchedAt": 1798000000
}
```

- The passage id is API.Bible's (book code, chapter and verse, `-` between the first and last). `fetchedAt` is in seconds since 1970 (UTC). API.Bible's terms ask that text be fetched again at least every 30 days: the app fetches it again from 25 days, and a passage 30 days old or more that can't be fetched again isn't shown (the KJV is shown instead) and is deleted.
- `fumsToken` is the token API.Bible gave for reporting use (see `bible-usage.json` below).
- A pack takes the passages its schedule uses.

### `settings/features.json` (since 0.10.0)

`{"sabbathCheck": false, "serviceLog": false, "rehearsal": false}`: which of the opt-in features the church turned on (Settings → During the service and Settings → Service log). Left out, each is off. Words on phones and the speaker view are in the computer settings instead, because each computer serves its own.

### Service log (`service-log/YYYY-MM-DD.json`, since 0.10.0)

```json
{
  "format": "remnantscreens-service-log",
  "formatVersion": 1,
  "date": "2026-12-26",
  "entries": [
    { "kind": "live", "time": "11:02:15", "part": "Opening hymn", "what": "73 Holy, Holy, Holy", "slide": "Verse 1" },
    { "kind": "note", "time": "11:03:40", "part": "Opening hymn", "what": "73 Holy, Holy, Holy", "slide": "Verse 3", "note": "Verse 3 came up late" }
  ]
}
```

One file per day, in the computer's own time. `live` is something put on the sanctuary screen (not the default slide, and nothing during rehearsal mode); `note` is the operator's note on the slide that was live. `part`, `slide` and `note` are left out when empty; a note is at most 2,000 characters. Settings → Service log reads it and saves it as text. Since the version after 0.10.0, a day's file older than six months is deleted when the app opens; only files named `YYYY-MM-DD.json` are touched.

### Schedules (`schedules/*.rsched`) and templates (`templates/*.rstemplate`)

A schedule is the order of service for one service. A template is the usual order, copied into a new schedule each week. Both use the same JSON format; a template has an empty `date`.

```json
{
  "format": "remnantscreens-schedule",
  "formatVersion": 1,
  "title": "Sabbath",
  "date": "2026-12-19",
  "template": "Sabbath",
  "entries": [
    { "id": "b939678a94294bf0", "label": "Welcome", "item": { "kind": "defaultSlide" } },
    { "id": "eed5566c729dbd7e", "label": "Announcements", "item": { "kind": "announcements" } },
    { "id": "db9bea33b8d8b3fc", "label": "Opening hymn", "item": { "kind": "hymn", "number": 73 } },
    { "id": "b8d4fa6bb882f517", "label": "Scripture reading", "item": { "kind": "passage", "reference": "Ps 23" } }
  ]
}
```

- `title`, `date` (`YYYY-MM-DD`, empty in a template) and `template` (the name of the template it was made from, or empty) describe the service.
- Each entry has an `id` that stays the same when entries are moved (the app fills in a missing or repeated id when it reads the file), a `label` (what this part of the service is called) and an optional `item`. An entry with no `item` is a part still to be filled, or one with nothing to show such as Prayer; Next skips it.
- `item.kind` is one of `defaultSlide`, `hymn` (with `number`), `song` (with `file`, the song's file name in `songs/`, such as `"Light Upon the Water.txt"`), `passage` (with `reference`, any form the Bible lookup accepts, and since 0.10.0 `bible`, the id of an API.Bible version from `settings/bible.json`, left out for the built-in KJV: `{"kind": "passage", "reference": "John 3:16-18", "bible": "de4e12af7f28f599-02"}`; an older app ignores `bible` and shows the KJV), `announcements` (the pages in `announcements/announcements.rsfree`; Next skips it while there are none), `media` (with `path`, a picture or video such as `media/Baptism.mp4`), `freeform` (with `file`, the set's file name in `freeform/`, such as `"Baptism.rsfree"`) `deck` (with `path`, a folder of page pictures such as `media/Guest talk`), `writing` (with `file`, a passage's file name in `writings/`) or, since 0.7.0, `sermon` (with `title` and `speaker`, as typed on the part, either may be empty: `{"kind": "sermon", "title": "The Narrow Way", "speaker": "A. Example"}`) or, since 0.8.0, `offering` (with `designation`, what the offering is for: `{"kind": "offering", "designation": "Local Church Budget"}`) or `specialMusic` (with `performer`: `{"kind": "specialMusic", "performer": "The Example Trio"}`); either may be empty or missing, and each shows "Offering" or "Special Music" and the line on the default slide, laid out by `look.json`'s `offeringLook` or `specialMusicLook`. An app older than 0.7.0 can't open a schedule, template or pack with a `sermon` part, and one older than 0.8.0 can't open one with an `offering` or `specialMusic` part. A `media` path may be a `.youtube` link. Later stages add more kinds.
- An entry may have `options`, left out when they are the defaults: `transition` (`{"kind": "cut" | "fade" | "fadeThroughBlack", "millis": 500}`), `background` (a path relative to the library), `hideCredit` (`true` hides the song's credit line) and `textStyle` (this part's own look of the words, in the same form as one of `look.json`'s `textStyles`).
- File names are `<date> <title>.rsched` and `<title>.rstemplate`, with a number added when the name is taken.
- A new library with no templates gets a starter template, `Sabbath.rstemplate`, with the typical order from the plan. The app saves the open schedule after every change, atomically.

### Open markers (`<schedule file>.open`)

While a schedule or template is open, the app writes a marker next to it, such as `schedules/2026-12-19 Sabbath.rsched.open`:

```json
{ "computerId": "5071db374ed37129", "computerName": "Church Mac mini", "openedAt": "2026-12-19 09:02" }
```

- `computerId` is the random id from that computer's `computer-settings.json`; `computerName` is only for the warning; `openedAt` is that computer's local time.
- Another computer that opens the schedule sees the warning, then writes its own marker. Each computer removes only its own marker (on close, opening another schedule, choosing another library, or quitting). A marker left by a crash is harmless and can be deleted.

### Added songs (`songs/*.txt`)

Songs that are not in the hymnal are plain text files in the same format as hymn files (see above), without a hymn number. The file name is the song's handle: a schedule refers to the song by it, so it stays the same when the song is edited. A song typed in the app is named after its title (`Light Upon the Water.txt`, with a number added when the name is taken). Song files brought in with Add song files are copied in unchanged under their own names (UTF-8 or Windows-1252 both read, as for hymn files). Songs typed or edited in the app are written as UTF-8 with LF endings, atomically.

### `settings/auto-fill.json` (since 0.7.0)

Settings → Auto-compile: Auto fill from the church's bulletin sheet. In the library, so every computer that shares it uses the same.

```json
{
  "on": true,
  "sheet": "https://docs.google.com/spreadsheets/d/<the sheet's id>/edit?usp=sharing",
  "tab": "Enter Bulletin Info",
  "mappings": [
    { "row": "Opening Song #", "fill": "hymn", "part": "Opening hymn" },
    { "row": "Scripture Reading", "fill": "passage", "part": "Scripture reading" },
    { "row": "Sermon Title", "fill": "sermonTitle", "part": "Sermon" },
    { "row": "Sermon Speaker", "fill": "sermonSpeaker", "part": "Sermon" },
    { "row": "Offering designation", "fill": "offering", "part": "Offering" },
    { "row": "Special Music", "fill": "specialMusic", "part": "Special music" },
    { "row": "Announcement #1", "fill": "announcement" },
    { "row": "Scripture Reader", "fill": "nothing" }
  ],
  "suggested": 1
}
```

`on` shows the Auto fill button on each week's schedule. `sheet` is the link as pasted; a Google Sheets link is read as its CSV export (`/export?format=csv&gid=…`, or `/gviz/tq?tqx=out:csv&sheet=…` when `tab` names a tab), with no sign-in, so the sheet must be shared as anyone with the link can view; any other `https://` address is read as a CSV file. `tab` is missing for the tab the link opens on (the first tab if it names none). The link is never written to the log or a crash report.

The sheet's first row holds the weeks' dates, from the third column on ("Sat Dec 19, 2026", "December 19, 2026", "19 Dec 2026", "12/19/2026" or "2026-12-19"); its first column names each row. `mappings` says what each row fills, matched by name without minding case or spaces: `hymn` (a hymn number, at the start of the cell), `passage` (a Bible reference, kept as the app writes it), `sermonTitle` and `sermonSpeaker` (each fills its half of a sermon part), `offering` and `specialMusic` (since 0.8.0: the offering's designation or the special music's performer; an empty cell still fills the part, which then shows only its heading), each in the schedule part whose name is `part`; `announcement` (one announcement; "Label: words" becomes `**Label:** words`, in sheet order, replacing `announcements/list.json` when the operator says so); `nothing` (left out). Rows not listed are left out. A kind this version doesn't know reads as `nothing`.

When the schedule has no part named for an `offering` row, Auto fill adds one, after the part named *Response to Prayer*, else *Prayer*, else before the first part with *scripture* in its name, else before *Sermon*, else at the end; for a `specialMusic` row with a name in it, it adds one before the first *scripture* part, else after the offering, else before *Sermon*, else at the end. `part` empty means *Offering* or *Special music*.

`suggested` (since 0.8.0) says which newer suggestions the rows have had. A file without it (saved by 0.7) is read with its *Offering designation* and *Special Music* rows, if marked `nothing`, given their 0.8.0 suggestions; once saved with `"suggested": 1` they are left as the operator sets them.

### `announcements/list.json` (since 0.7.0)

The typed announcements, shown when `look.json`'s `announcementLook.style` is `list` (the default).

```json
{
  "format": "remnantscreens-announcement-list",
  "formatVersion": 1,
  "announcements": [
    { "id": "c0ffee12ab34cd56", "text": "**Potluck:** bring a dish to share.\n__After the service__" },
    { "id": "77aa00bb11cc22dd", "text": "", "picture": "media/Flyer.png" }
  ]
}
```

- `text` is rich text, as in a freeform text layer: `**bold**`, `*italic*`, `__underline__`, `\` before a mark character to show it as is, and lines starting `• ` for bullets. An announcement's name is usually bold at the start.
- `picture` (optional) is a picture relative to the library, from the Media tab or copied in like a freeform picture. It sits at the right of the words in a box half the area's width and of the picture's own shape (read from the file; 16:9 if it can't be read), no taller than the area, scaled to fit without cropping or changing shape. An announcement with a picture and no text fills a slide of its own, on the announcements background, as big as fits without changing shape.
- `title` is only in lists saved by the first 0.7.0 test build, which had a title box: the app puts it at the start of `text` in bold when it reads the list, and never writes it.
- The app lays the announcements out in order with `announcementLook`, as many on a slide as fit, with `gap` between them. One too tall for the area is split between its lines. The slides are named from each announcement's first line, up to a colon: "Announcements 1: Potluck, Prayer meeting".
- When the file doesn't exist yet, the list is made (and not saved until something changes) from `announcements.rsfree`: each page's words in order and its first picture.

### `settings/sermon.rsfree` (since 0.7.0)

The freeform sermon template: a freeform set (see Freeform slides below) with one page, titled "Sermon", used when `sermonLook.style` is `freeform`. In its text layers, `[Sermon title]` and `[Speaker]` are replaced by each sermon part's own words. A new one starts as the standard template drawn as a page built on the default slide.

### `announcements/announcements.rsfree`

The announcements, one freeform page each, in the same format as a freeform set (see Freeform slides below), with the title "Announcements". A page's background may be `{"kind": "usual"}`, which means the announcements background from `look.json` (or the schedule part's own); that is the background of a new announcement. Every page is one slide ("Announcement 1", "Announcement 2"…), and Next skips the Announcements part while there are no pages.

When this file doesn't exist yet, the app makes it once from `announcements.json` (below): each typed slide becomes a page with one text box, in the announcements look, on the usual background. `announcements.json` is then left alone.

### `announcements/announcements.json` (older libraries)

```json
{
  "format": "remnantscreens-announcements",
  "formatVersion": 1,
  "slides": [
    { "id": "5d0c1e0f6b3a2c71", "text": "Potluck lunch after the service today\n\nPrayer meeting Wednesday at 7 pm" }
  ]
}
```

- Each entry in `slides` is one slide as the operator typed it. A blank line separates short announcements that share the slide. Runs of blank lines count as one, and blank lines at the start and end are ignored. Slides with no text are skipped.
- `id` stays the same when slides are moved (the app fills in a missing id when it reads the file).
- A slide may have a `style`, its own look of the words in the same form as one of `look.json`'s `textStyles`; without one it uses the announcements look.
- Each slide gets the largest text size that fits. A slide too full for 30 pt is shown as parts ("Slide 2 (part 1 of 2)"), split between announcements first and inside one only when it has to be.
- The app no longer writes this file; it reads it once to make `announcements.rsfree`.

### Media (`media/`)

- **Pictures:** `.png`, `.jpg`, `.jpeg`, `.gif`, `.webp`, `.bmp`. **Videos:** `.mp4`, `.m4v`, `.mov`, `.webm`; MP4 with H.264 video plays on both Mac and Windows. Each file in `media/` is one item with one slide. Files picked in the app are copied in under their own names (a number is added if the name is taken).
- **Guest slides:** a folder in `media/` with one picture per page, read in page order by name (`page-2` before `page-10`). The app names them `page-001.png`, `page-002.png` and so on, at the size of the screen (1920 wide, or 1080 high for a taller page), and names the folder after the PDF. A folder of pictures made by hand works too.
- While a PDF is being brought in, its pages go into a hidden folder `media/.import-<hex>`, which is renamed when the last page is written, so a half-imported deck never shows. A hidden folder left by a crash can be deleted.
- **YouTube links:** a `<name>.youtube` file holding `{"url": "https://youtu.be/dQw4w9WgXcQ?t=30"}`, the link as pasted. It shows as one slide that plays the video on the sanctuary screen (with internet), like a YouTube layer on a freeform page.
- Hidden files and folders (names starting with `.`) are ignored.

### Freeform slides (`freeform/*.rsfree`)

A set of slides the operator laid out by hand. The file name is the set's handle: a schedule refers to the set by it, so renaming a set changes only its `title`.

```json
{
  "format": "remnantscreens-freeform",
  "formatVersion": 1,
  "title": "Baptism",
  "pages": [
    {
      "id": "cfd772173a66cf6e",
      "background": { "kind": "color", "color": "#000000" },
      "layers": [
        { "id": "57db78d65a05c162", "x": 0, "y": 760, "width": 1920, "height": 320, "opacity": 60,
          "kind": "shape", "shape": "rectangle", "color": "#000000" },
        { "id": "99f2459c6d3ad5cb", "x": 160, "y": 92, "width": 1600, "height": 369, "opacity": 100,
          "kind": "text", "text": "Baptism today at 3 pm", "font": { "kind": "standard" }, "color": "#ffffff",
          "bold": true, "italic": false, "align": "center", "vertical": "middle", "shadow": true, "size": 80 },
        { "id": "18b0f20e721c6849", "x": 560, "y": 240, "width": 800, "height": 600, "opacity": 100,
          "kind": "picture", "path": "freeform/pictures/sun.png" },
        { "id": "75978b2de179395d", "x": 160, "y": 90, "width": 1600, "height": 900, "opacity": 100,
          "kind": "youtube", "url": "https://youtu.be/dQw4w9WgXcQ?t=30" }
      ]
    }
  ]
}
```

- Every page has an `id`, a `background` (`{"kind": "color", "color": "#rrggbb"}`, `{"kind": "file", "path": ...}`, a picture or video relative to the library, `{"kind": "usual"}`, the background chosen in Settings, used by announcements and black elsewhere, or, since 0.6.0, `{"kind": "defaultSlide"}`, the default slide's season's photo, faded as `look.json` says, or its color behind when there is no photo) and `layers`, listed back to front.
- **Built on the default slide** (since 0.6.0): a page may have `base`, which draws the default slide's logo, heading and wording behind its layers. Each part is `{"kind": "follow"}` (where the default slide puts it), `{"kind": "hidden"}` (not on this page) or `{"kind": "moved", "place": …}`: for `logo` a box `{"x", "y", "width", "height"}`, for `heading` and `wording` a place `{"x", "y", "width", "size", "align"}`, the same shapes as `defaultSlide.layout` in `look.json` and kept to the same limits. What is in a part (the logo picture, or the words, font, color and shadow) always comes from `look.json`, so a change in Settings shows on every page built on it, moved parts included. A part left out is `follow`. For example: `"base": {"logo": {"kind": "moved", "place": {"x": 1500, "y": 40, "width": 360, "height": 180}}, "heading": {"kind": "follow"}, "wording": {"kind": "hidden"}}`.
- **Format version 2** (since 0.6.0): a set or the announcement pages are saved with `"formatVersion": 2` only when a page has a `base` or a `defaultSlide` background, so an older app says to update instead of showing them wrong. Everything else is still saved as version 1, exactly as before.
- Every layer has an `id`, a box on the 1920 × 1080 stage (`x`, `y`, `width`, `height` in stage pixels, each between 8 px and four screens, 7680 × 4320, so a picture can hang over the edges; the app keeps at least 8 px of it on the stage) and `opacity` (0 to 100, default 100), then its `kind`:
  - `text`: `text` (lines separated by `\n`, in rich text: see below), `font` (as in `look.json`), `color`, `bold`, `italic`, `align` (`left`, `center`, `right`), `vertical` (`top`, `middle`, `bottom`), `shadow` and `size` in stage pixels (16 to 200, so 12 pt to 150 pt; the studio warns under 30 pt).
  - `picture`: `path`, relative to the library. Pictures picked from the computer in the editor are copied into `freeform/pictures/`; since 0.6.0 a picture picked from the Media tab is used where it is (`media/Baptism.jpg`), with no copy. A page background picked from the Media tab works the same way.
  - `shape`: `shape` (`rectangle`, `rounded`, `ellipse`, `line`) and `color`.
  - `youtube`: `url`, the link as pasted. The app works out the video and start time when the page is shown; a link it can't read is left out.
- **Rich text** in a text layer is plain text with a few marks, so older files show the same: `**bold**`, `*italic*`, `__underline__` (since 0.3.0), `\*` for a real star, `\_` for a real underscore and `\\` for a real backslash; a single `_` is also a real underscore; a line starting with `• ` is a bullet point, and `\• ` at the start of a line is a real bullet; an empty line is a gap between paragraphs. The layer's own `bold` and `italic` apply to all of its words.
- The app fills in a missing `id`, drops a picture that can't be found and falls back to the standard font when a font file is missing. It writes the file atomically after every change.

### Readings (`writings/*.rsegw`)

A reading: a passage pasted from a book. The file name is its handle (a schedule refers to it by it); a new passage is named after its reference, such as `Acts of the Apostles, page 9, paragraph 1.rsegw`.

```json
{
  "format": "remnantscreens-writing",
  "formatVersion": 1,
  "paragraphs": [
    { "book": "The Acts of the Apostles", "page": 9, "paragraph": 1, "text": "The church is God's appointed agency for the salvation of men." },
    { "book": "The Acts of the Apostles", "page": 9, "paragraph": 2, "text": "From the beginning it has been God's plan…" },
    { "book": "Education", "page": 7, "paragraph": 3, "moreParagraphs": [4, 5], "text": "Three paragraphs pasted as one block…" }
  ]
}
```

- `moreParagraphs` (0.2.0, optional) lists more paragraph numbers that one block of words covers, after `paragraph`, so its reference reads "Education, page 7, paragraphs 3–5". It is left out when a block is one paragraph, so files without it read as before, and the format version stays 1.

- Each paragraph shows on its own slides, with its reference as the footer ("The Acts of the Apostles, page 9, paragraph 1"; a `page` or `paragraph` of 0 is left out). A long paragraph is split, and every slide of the passage uses one size.
- In the app, a passage is pasted as text. A reference code at the end of a paragraph (`{AA 9.1}`, or `{The Acts of the Apostles 9.1}`), gives that paragraph its book, page and paragraph, and the app knows the codes of the common books (`AA`, `DA`, `GC`, `1T` to `9T`, `1SM` to `3SM` and others; `writings::BOOKS`). A code's paragraph may be a list too (`{Education 7.3,4,5}`), for a block that covers several. Paragraphs without a code take the paragraph numbers typed in the form in turn: one number, a range (`1-5`) or a list (`1, 3, 5`); the last block takes any numbers left over, and blocks after the numbers run out count on from the last one. Change shows the passage as text with a code after each paragraph.
- At most 200,000 characters. The app writes the file atomically.

## Packs (`*.rspack`, since 0.4.0)

A pack is one schedule and every file it uses, made with **Pack…** and run with **Open a pack…**. It is a zip file named `.rspack`, laid out like a small library folder:

```
pack.json                      first in the zip
library.json
settings/look.json             if the library has one
settings/church.json           if the library has one
schedules/<the schedule>.rsched
hymnal/...                     only the hymns the schedule uses
songs/... writings/... freeform/... media/...    only what it uses
announcements/...              when the schedule shows the announcements (list.json, the pages and their files)
settings/sermon.rsfree         when the schedule has a sermon part and the library has one
bible/<version>/<passage>.json passages from API.Bible that the schedule uses (since 0.10.0), never settings/bible.json
```

`pack.json`:

```json
{ "kind": "RemnantScreens pack", "format": 1, "schedule": "2026-12-19.rsched", "appVersion": "0.4.0" }
```

- `kind` is always `RemnantScreens pack`, so that another zip file is not taken for a pack. `format` is 1; a pack with a higher number says it needs a newer version of the app. `schedule` is the schedule's file name inside `schedules/`. `appVersion` is the version that made it.
- The backgrounds, logo and fonts that the look and the schedule's slides use go in too. A guest-slide folder goes in page by page. Pictures, videos and sounds are stored as they are; other files are compressed.
- No computer settings, passwords, PINs, the remote's settings, the API.Bible key, the service log or the CCLI usage log go in. A YouTube item is only its link.
- Files a schedule uses but the library doesn't have are left out and named in the status bar.
- On opening, only plain relative paths are unpacked (no `..`, no absolute paths); anything else is skipped. Since the version after 0.10.0, a pack that would unpack more than 50,000 files or 16 GiB in all, or that lacks its `library.json` or its schedule, is refused, and what was unpacked is removed; a `pack.json` over 1 MiB is refused before anything is unpacked. The pack is unpacked into `open-packs/` in the app's local data folder and run from there. Save writes the pack file again from that folder (through `name.rspack.part`, renamed when complete); Save as writes a new one.

## Computer settings (`computer-settings.json`)

Kept on each computer, not in the library, because each computer has different screens. macOS: `~/Library/Application Support/org.remnantscreens.app/`. Windows: `%APPDATA%\org.remnantscreens.app\`. Linux: `~/.config/org.remnantscreens.app/`.

```json
{
  "libraryPath": "/Users/church/Library/Mobile Documents/com~apple~CloudDocs/RemnantScreens Library",
  "sanctuaryDisplay": { "name": "Projector", "x": 1920, "y": 0, "width": 1920, "height": 1080 },
  "computerId": "5071db374ed37129",
  "crashReports": false,
  "remote": { "on": true, "pin": "934973", "port": 8484 },
  "wordsOnPhones": false,
  "speaker": { "screenOn": false, "display": null, "showNext": true, "clock24h": false },
  "lastVersion": "0.10.0",
  "studioSize": { "width": 1440, "height": 900 }
}
```

`studioSize` (since 0.7.0) is the studio window's size, in screen points, when the app last quit on this computer; it opens at that size (made to fit the screen), in the middle. Only the size is kept, not where the window was.

`computerId` is made once, at random, and marks this computer's open markers (see above). `remote` is the remote control (Settings → Remote control): off until the operator turns it on, the six-digit PIN made at random the first time (New PIN makes another and signs every phone out), and the port of its web page (8484 unless changed; 1024 or above). It is kept on the computer, not in the library, so only the computer at church serves it. `crashReports` is the operator's answer to "Send crash reports?" on this computer; it is missing until they answer.

`wordsOnPhones` (since 0.10.0) serves the words page to phones on the church's network, with no PIN, on the remote control's port (Settings → During the service). `speaker` (since 0.10.0) is Settings → Speaker view: `screenOn` shows the speaker view on a third display (`display`, saved like `sanctuaryDisplay`, never the sanctuary display); `showNext` (the next slide) and `clock24h` (a 24-hour clock) apply to it and to the remote control's speaker layout. Both are kept on the computer, like the remote, so only the computer at church serves them. (The first 0.10.0 test build also wrote `tabletOn` and `key` for a separate tablet page, since folded into the remote; they are ignored.)

`sanctuaryDisplay` records the display's name, position and size in physical pixels. When the app starts, it looks for a connected display matching name, position and size; then name and size; then name; then position and size. The first unique match wins.

`lastVersion` (since 0.10.0) is the newest app version that has used the library on this computer. When a later version starts (`0.10.0` is later than `0.10.0-rc.2`, which is later than `0.10.0-rc.1`), it saves a backup of the library before anything else and then writes its own version here.

## Automatic backups (`library-backups/`, since 0.10.0)

In the app's data folder (macOS: `~/Library/Application Support/org.remnantscreens.app/library-backups/`; Windows: `%APPDATA%\org.remnantscreens.app\library-backups\`; Linux: `~/.local/share/org.remnantscreens.app/library-backups/`). Each is a zip laid out like a manual backup (one `RemnantScreens Library` folder), named `RemnantScreens Library before <version> (<YYYY-MM-DD>).zip`, holding every library file except hidden files, open markers, files still in the cloud, and pictures, videos, sounds, PDFs and fonts. The newest three are kept; other files in the folder are left alone.

## After a surprise close (`running.json`, since 0.10.0)

Beside `computer-settings.json`, while the app runs: `{"schedule": "2026-12-26.rsched", "item": {"kind": "hymn", "number": 73}, "entry": "b8d4fa6bb882f517", "slide": 1}`, or `"pack": "<path of the pack file>"` in place of `schedule`. `item`, `entry` and `slide` are what is on the sanctuary screen (left out for the default slide and during rehearsal mode). It is written on its own thread when something changes and deleted when the app quits normally. If it is there when the app starts, the app opens the schedule again (a pack is only named in the status bar), the studio picks `item` at `slide`, and the file is deleted at once, so a problem in it can't stop every start.

## Bible usage reports (`bible-usage.json`, since 0.10.0)

Kept beside `computer-settings.json`. API.Bible's terms ask apps to report each time a passage is shown (its Fair Use Management System, FUMS). When a passage from API.Bible goes live on the sanctuary screen (not a preview, and not in rehearsal mode), its `fumsToken` is added here, and sent to API.Bible's reporting address when there is internet, at most 20 at a time; at most 2,000 wait. `{"device": "9f3c…", "tokens": ["…"]}`: `device` is a random number made once on this computer; each run of the app also makes a random session number, which isn't kept. Nothing else is sent: no names, church details or words.

## App log (`remnantscreens.log`)

The app's own messages, one line each (`2026-12-19 09:02:11 warning: ...`): start-up with the version and system, warnings and crashes. No song words, schedules or names. Kept in the system's log folder (macOS: `~/Library/Logs/org.remnantscreens.app/`; Windows: `%LOCALAPPDATA%\org.remnantscreens.app\logs\`; Linux: `~/.local/share/org.remnantscreens.app/logs/`). Past about 1 MB it is renamed `remnantscreens.old.log` and a new one starts. Settings → Help and updates → Save problem report copies both into the report.

## Built-in KJV (`content/kjv/kjv.tsv`)

One verse per line, UTF-8, LF endings, tab-separated:

```
<book id>\t<chapter>\t<verse>\t<text>
```

Book ids are OSIS ids (`Gen`, `Exod`, … `Rev`) in canonical order; 31,102 verses. The file is compiled into the app. It is generated by `tools/kjv/build-kjv.mjs`; see [content/kjv/SOURCE.md](../content/kjv/SOURCE.md). Don't edit it by hand.
