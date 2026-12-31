# Installing and setting up RemnantScreens

This guide takes a church from nothing to a computer that is ready for its first service. Do it once on each computer that will run RemnantScreens, a week or more before the first service, so there is time to try everything.

It is written for version 0.10.0. It is also on the [RemnantScreens wiki](https://github.com/offgridvt/RemnantScreens/wiki) with the volunteer guide and the shortcuts; in the app, **Settings → Help and updates → User guides** opens it. If a button in the app has a different name from the one here, the app is newer than the guide; please [report it](https://github.com/offgridvt/RemnantScreens/issues) so the guide can be fixed.

Once the computer is set up, the [volunteer guide](VOLUNTEER-GUIDE.md) has the step-by-step procedures for each week.

**Contents**

1. [What you need](#1-what-you-need)
2. [Download](#2-download)
3. [Install on a Mac](#3-install-on-a-mac)
4. [Install on Windows](#4-install-on-windows)
5. [Connect the sanctuary screen](#5-connect-the-sanctuary-screen)
6. [Open RemnantScreens for the first time](#6-open-remnantscreens-for-the-first-time)
7. [Choose the library folder](#7-choose-the-library-folder)
8. [Church name, CCLI number and hymnal](#8-church-name-ccli-number-and-hymnal)
   - [Making hymn files](#making-hymn-files)
9. [Choose the sanctuary screen](#9-choose-the-sanctuary-screen)
10. [The look of the slides](#10-the-look-of-the-slides)
11. [Readings look-up page](#11-readings-look-up-page)
12. [Remote control from a phone or tablet](#12-remote-control-from-a-phone-or-tablet)
13. [Auto fill from the church's bulletin sheet](#13-auto-fill-from-the-churchs-bulletin-sheet)
14. [Set up your order of service template](#14-set-up-your-order-of-service-template)
15. [Make your first backup](#15-make-your-first-backup)
16. [A second computer](#16-a-second-computer)
17. [A computer that only runs packs](#17-a-computer-that-only-runs-packs)
18. [Updating to a new version](#18-updating-to-a-new-version)
19. [Checklist](#19-checklist)
20. [Bible versions from API.Bible](#20-bible-versions-from-apibible) (optional)
21. [Sabbath morning check, rehearsal mode, service log and words on phones](#21-sabbath-morning-check-rehearsal-mode-service-log-and-words-on-phones) (optional)
22. [Speaker view](#22-speaker-view) (optional)
23. [A 16:10 or 4:3 screen](#23-a-1610-or-43-screen)

## 1. What you need

- **A computer** for the sound booth or front desk:
  - a Mac with macOS 11 (Big Sur) or newer, Apple silicon or Intel; or
  - a Windows 10 or Windows 11 PC.
- **The sanctuary screen**: a projector or TV, connected to the computer by HDMI or another cable, as a second screen. The computer keeps its own screen for the operator.
- **A library folder**: where RemnantScreens keeps the hymns, songs, schedules, pictures and settings. It can be a folder on the computer, or a folder in a cloud service such as Google Drive, OneDrive or Dropbox, so that a home computer and the church computer share it.
- **Your hymn files** (optional): a folder of text files, one per hymn, named like `024 - Title.txt` (see [Making hymn files](#making-hymn-files)). RemnantScreens doesn't come with a hymnal. See [Hymns and copyright](../README.md#hymns-and-copyright).
- **For the remote control** (optional): a phone or tablet on the same Wi-Fi as the computer.
- **Internet** for the download, for cloud folders and for YouTube videos. Everything else works offline.

## 2. Download

Open the [newest release](https://github.com/offgridvt/RemnantScreens/releases/latest) on the RemnantScreens page on GitHub. You don't need a GitHub account. Under **Assets** at the bottom of the release, download:

| Computer | File |
| --- | --- |
| Mac (Apple silicon or Intel) | the file ending in `.dmg` |
| Windows | the file ending in `-setup.exe` |

The `.msi` file installs the same Windows app for IT staff who prefer it, and the `.deb` file is for Linux.

Some web browsers warn about a download from a site they don't know well. If the browser asks, choose to keep the file (in Microsoft Edge: the **…** menu next to the download, then **Keep**, then **Show more** and **Keep anyway**).

## 3. Install on a Mac

1. Double-click the `.dmg` file in your Downloads folder. A window opens with the RemnantScreens icon.
2. Drag **RemnantScreens** onto the **Applications** folder in that window.
3. Close the window, then eject the disk image (the RemnantScreens item in the Finder sidebar).
4. Open **Applications** and double-click **RemnantScreens**.

### "Apple could not verify RemnantScreens"

RemnantScreens isn't signed with an Apple Developer ID yet, so the first time you open it, macOS stops it with a message such as *"RemnantScreens" Not Opened. Apple could not verify "RemnantScreens" is free of malware…* This is expected. To allow it:

1. Click **Done** (or **OK**) on the message.
2. Open the Apple menu → **System Settings** → **Privacy & Security**.
3. Scroll down to **Security**. Next to the message about RemnantScreens, click **Open Anyway**.
4. Confirm with **Open Anyway** again, and type the Mac's password or use Touch ID if asked.

RemnantScreens opens. You only do this once for each version you download.

If macOS instead says the app *is damaged and can't be opened*, open **Terminal** (in Applications → Utilities) and run this line, then open the app again:

```sh
xattr -dr com.apple.quarantine /Applications/RemnantScreens.app
```

## 4. Install on Windows

1. Double-click the `-setup.exe` file in your Downloads folder.
2. If a blue box says **Windows protected your PC**, click **More info**, then **Run anyway**. This shows because RemnantScreens isn't code-signed yet. You only see it once for each version.
3. Follow the installer's steps, then click **Finish**.
4. Open **RemnantScreens** from the Start menu.

Windows 11 has everything RemnantScreens needs. On an older Windows 10 PC, the installer may download Microsoft's WebView2 component first, so keep the PC online while it installs.

## 5. Connect the sanctuary screen

Connect the projector or TV and turn it on before you open RemnantScreens. The computer must treat it as a **second screen** (extended), not a copy of its own screen (mirrored).

**Mac:** Apple menu → **System Settings** → **Displays**. Click the projector or TV, and set **Use as** to **Extended display** (not *Mirror*). The arrangement of the screens doesn't matter.

**Windows:** press the Windows key and **P** together and choose **Extend**. Or open **Settings** → **System** → **Display** and choose **Extend these displays**.

Keep the RemnantScreens window on the computer's own screen. If it is dragged onto the sanctuary screen, the sanctuary output can't show there.

## 6. Open RemnantScreens for the first time

The RemnantScreens window has:

- a **toolbar** at the top: the state of the sanctuary screen, **Turn output on**, **Default slide**, **Background only** and **Clear text**;
- the **Order of service** panel on the left;
- the **library tabs** in the middle, each with a small picture beside its name: **Hymns**, **Songs**, **Bible**, **Readings**, **Announcements**, **Media**, **Freeform**, and **Settings**, which is the gear at the right end of the tabs (hold the pointer over it and it says *Settings*);
- the **Live** and **Next** previews on the right, with **◀ Previous** and **Next ▶**;
- a **status bar** at the bottom with the app's messages.

The window follows the computer's light or dark setting: night blue in dark mode, light in light mode, with gold buttons in both. Whatever is on the sanctuary screen is framed in gold, in the Live preview and in the order of service. Whatever you have clicked to look at is marked in blue, so it is never mistaken for what's live.

The first time it opens, the app may ask **Send crash reports?** If you choose **Send crash reports**, a report goes to the RemnantScreens developers when the app crashes: the app's version, the computer's system and where in the app it happened. No songs, schedules, announcements or names are sent. **Don't send** is fine too. You can change it later in **Settings → Help and updates**.

The tabs say *Choose a library folder in Settings to begin* until you do the next step. The Order of service panel also offers **Open a pack…**, for running a service someone packed on another computer (see [step 17](#17-a-computer-that-only-runs-packs)).

## 7. Choose the library folder

The library folder holds everything the church makes in RemnantScreens. Decide first whether it lives on this computer only, or in a cloud folder that two computers share (for example the operator's home computer and the church computer).

### A folder on this computer

1. Click the **Settings** tab (the gear at the right end of the tabs), then **Library** in the menu on the left.
2. Click **Choose library folder…**.
3. Choose an empty folder, for example a new folder named `RemnantScreens` in Documents, and click **Open** (on Windows, **Select Folder**).

The status bar says **Made a new library in…** and the path. If you chose a folder that already had other files in it, RemnantScreens makes a `RemnantScreens Library` folder inside it instead and says so. If you choose a folder that is already a RemnantScreens library, it says **Opened the library**.

### A cloud folder (Google Drive, OneDrive, Dropbox)

Install the cloud service's desktop app first (for example Google Drive for desktop), sign in, and make sure its folder shows in the Finder or File Explorer.

1. In the cloud folder, make a folder for the library, for example `RemnantScreens`.
2. **Keep the library folder on this computer.** Cloud services often leave files in the cloud until they are opened, and a song, picture or video that is still in the cloud may not be there during the service. So:
   - **Google Drive:** right-click the library folder and choose **Available offline** (under **Offline access** in some versions).
   - **OneDrive:** right-click the folder and choose **Always keep on this device**.
   - **Dropbox:** right-click the folder and choose **Make available offline** (or **Available offline**).
   - **Other services:** choose the option that downloads all files or keeps them on this device.
3. In RemnantScreens, click **Settings → Library → Choose library folder…** and choose that folder.

Do step 2 on every computer that uses the library.

**If you copy an existing library into a cloud folder**, check afterwards that every folder inside it came across. Cloud apps sometimes skip folders while copying; if any are missing, copy them in by hand.

**Two computers, one library.** Make changes on one computer at a time. If a schedule is open on both, RemnantScreens warns *This schedule is also open on…*, and the one saved last wins.

## 8. Church name, CCLI number and hymnal

Still on **Settings → Library**:

1. Under **Church**, type the **Church name** and the **CCLI license number** (if you have one), then click **Save**. The name is used on the default slide and the number in song credit lines.
2. Under **Hymnal**, click **Import hymnal folder…** and choose the folder of hymn text files. The status bar says how many hymns were added. Any file that couldn't be read is listed under **Files to check** with the reason.

To see how a hymn file is laid out, click **Save sample hymn file…**, save it, and open it in TextEdit or Notepad. It shows the title, the credit lines (Author:, Music:, Copyright:) and each verse and refrain under its own heading (Verse 1, Refrain). Use it as a pattern for your own files.

Importing the same folder again later updates the hymns that changed and adds new ones.

**Fixing a hymn in the app.** Under **Edit hymns**, type a hymn's number or title, then click **Edit** beside it. Change the title or the words and click **Save**; the hymn's number can't be changed. The Hymns tab and the order of service show the change at once, with no import. **Add a hymn** makes a new one under a number not in use (type the number, then the hymn in the same layout as a hymn file), and **Delete** takes one out after asking. A schedule that uses a deleted hymn keeps the part, which says the hymn isn't in the hymnal. These changes are made to the library's copy only, never to your hymnal folder.

**Starting over.** Importing the hymnal folder again sets the hymnal back to the folder: it first warns that any hymn edited in the app is replaced by the folder's version and that hymns deleted in the app come back if the folder has them. Hymns added in the app that aren't in the folder stay. Edits replaced this way can't be brought back.

### Making hymn files

Each hymn is one plain text file, and the hymnal is a folder of them. If the church already has its hymns as text, they usually need only small changes to fit this pattern.

**The file name** is the hymn number, a hyphen and the title, ending in `.txt`, for example `462 - Blessed Assurance.txt`. Zeros in front of the number are fine (`024 - …`). Every hymn file needs its number, because the Hymns tab and Auto fill find hymns by number. A file without one isn't imported, and if two files have the same number, only the first is imported.

**Inside the file**, the pattern is the same as the sample hymn file:

```text
Blessed Assurance
Author: Fanny J. Crosby
Music: Phoebe P. Knapp
Copyright: Public domain

Verse 1
Blessed assurance, Jesus is mine!
O what a foretaste of glory divine!
Heir of salvation, purchase of God,
Born of His Spirit, washed in His blood.

Refrain
This is my story, this is my song,
Praising my Savior all the day long;
This is my story, this is my song,
Praising my Savior all the day long.

Verse 2
Perfect submission, perfect delight,
…
```

1. **The title** goes on the first line. If it differs from the title in the file name, the one inside the file is used, and the file is listed under **Files to check** so you can look.
2. **The credit lines** go right under the title, one per line: **Author:** (or **Words:**), **Music:**, **Copyright:** and **CCLI:** with the song's CCLI number. Each one is optional, so leave out any you don't know. They make the small credit line on the slides.
3. **Each verse and refrain** has a heading on its own line, such as **Verse 1**, **Verse 2**, **Refrain** or **Chorus**, with its words under it and a blank line after it. **Stanza** works the same as **Verse**, and **Bridge**, **Pre-Chorus**, **Tag**, **Intro**, **Ending**, **Descant** and **Coda** work too.
4. **Write the refrain out again after each verse.** The parts go up on the screen in the order the file lists them, so the file should read the way the hymn is sung. A hymn with no refrain is fine.
5. **Break the lines** where they should break on the screen. Each part is one slide, and a part too long for one slide is split onto more slides by itself.

**Saving the files:**

- Only `.txt` files are read. Word documents, PDFs and RTF files aren't.
- **On a Mac**, in TextEdit, choose **Format → Make Plain Text** before saving. **On Windows**, Notepad already saves plain text.
- Accented letters and curly quotes are fine.
- Put all the hymn files in one folder. Files in folders inside it aren't read.

**After importing**, look under **Files to check** on **Settings → Library**. It lists each file that couldn't be imported and why, such as a missing number or a heading with no words under it. It also lists files that were imported but look odd, such as words before the first heading, which are read as Verse 1. Fix the file, then click **Import hymnal folder…** and choose the same folder again.

Songs that aren't in the hymnal use the same pattern without a number in the file name. See [Add a new song](VOLUNTEER-GUIDE.md#add-a-new-song) in the volunteer guide.

## 9. Choose the sanctuary screen

1. Click **Settings → Sanctuary screen**.
2. Under **Sanctuary display**, click **Use for sanctuary** next to the projector or TV. This is remembered on this computer only.
3. Click **Turn output on** in the toolbar. The sanctuary screen shows the default slide, and the toolbar says **Sanctuary:** and the screen's name.
4. Click **Show test picture**. The sanctuary screen shows color bars, a circle and the screen's edges. Check that the circle is round and the edges are all visible. If they aren't, change the projector's or TV's own picture settings (aspect ratio, zoom or "fit to screen").
5. Press **D** (or click **Default slide**) to take the test picture off.

If the toolbar says *Sanctuary display not connected*, check the cable and that the screen is extended (step 5). When the screen is unplugged during a service, the output comes back by itself when it is plugged in again.

## 10. The look of the slides

Click **Settings → Slide template formats** (called *Look of the slides* before 0.7.0). Each change is saved in the library straight away, so both computers use it. If something changes by accident, **↶ Undo** at the top of the page puts it back; **Ctrl+Z** (⌘Z on a Mac) does the same when no text box is clicked. Leaving the page empties the list.

1. **Default slide.** Shown before and after the service and between items, and whenever someone presses D.
   - **Season's photo:** click **Choose…** and pick a picture, such as a seasonal photo.
   - **Fade the photo** and **Color behind the photo:** if the photo is too bold behind the words, slide **Fade the photo** to the right. The photo fades toward the color behind it (**Black**, **White** or any color). The logo and words don't fade. With no photo, that color is the whole background.
   - **Logo:** click **Choose…** and pick the church's logo (a PNG with a clear background looks best).
   - **Heading** (left empty, it uses the church name) and **Wording**, one line per line, for example a welcome or a verse.
   - **Layout:** **Standard (everything centered)**, or **My own (move and size each part)** to drag the logo, heading and wording on the preview.
   - **Font**, **Color of the words**, **Shadow** and **Shadow color**, so the words stand out from the photo.
   - **Transition:** how the default slide comes on (cut or fade, and how many seconds).
2. **Slide styles.** One group for each kind of slide. Click a group to open it; everything for that kind of slide is inside:
   - **Hymns and songs:** **Background** (a picture or video; a video keeps playing through a whole hymn), **Text formatting** (font, color, lining up and size), the song's name on its first slide, where the hymn number goes, which slide the song credit line goes on, and **Transition**.
   - **Bible passages:** **Background**, **Text formatting**, where the passage reference goes, which slide a version's copyright line goes on (for versions from API.Bible, see [section 20](#20-bible-versions-from-apibible)), the words of Jesus in red (built-in KJV only), and **Transition**.
   - **Announcements:** **Background**, **Announcements are** (**Typed in, laid out for you**, or **Freeform pages, laid out by hand**), and **Transition**. For typed announcements, the **Announcement template** sets how they look, with a preview: drag the dashed box for the area they fill, then pick the font, the color, lining up, shadow, the size and the space between announcements. Each announcement's own bold, italic and underline are kept, and a picture or QR code beside the words takes half the width. The announcements themselves are typed in the Announcements tab.
   - **Sermon:** the slide with the sermon title and the speaker. **Template** is **Standard (on the default slide)**, with a dashed box for the title and one for the speaker to drag and resize on the preview, their size, lining up, bold and italic, the font, the colors, the shadow, and which of the default slide's **Logo**, **Heading** and **Wording** show (each where the default slide puts it, so move the title and speaker clear of them); or **Freeform (my own page)**: click **Edit the sermon page…** and lay out one page in the freeform editor, where *[Sermon title]* and *[Speaker]* in a text box mark where each sermon's words go, then click **Done**. **Background** (none uses the season's photo) and **Transition** are here too. Each week's title and speaker are typed on the *Sermon* part of the schedule.
   - **Offering** and **Special music:** the slides with **Offering** and what the offering is for, and **Special Music** and the performer. Each has its own **Background** (none uses the season's photo) and the same layout as the standard sermon template: a dashed box for the heading and one for its line to drag and resize on the preview, their size, lining up, bold and italic, the font, the colors, the shadow, and which of the default slide's **Logo**, **Heading** and **Wording** show. They use the default slide's transition. Each week's words are typed on the part or filled by Auto fill.
   - **Readings:** **Background**, **Text formatting**, where the reading's reference goes, and **Transition**.
   - **Pictures and videos:** **Transition**.
3. **Fonts.** **Load font files…** adds a `.ttf` or `.otf` font, which is then offered in every font list.

Look at each change on the sanctuary screen: pick a hymn and go live (see the [volunteer guide](VOLUNTEER-GUIDE.md#sop-4-hymns-and-songs)).

## 11. Readings look-up page

If the church shows readings from books (see [SOP 5](VOLUNTEER-GUIDE.md#sop-5-bible-passages-and-readings)), set the page the **Look up** button opens:

1. Click **Settings → During the service**.
2. Under **Readings**, type the address of the website you read the books on, starting with `https://`, in **Look-up page**.
3. Click **Save**.

## 12. Remote control from a phone or tablet

The remote control lets someone at the front, such as the speaker, move the slides from a phone or tablet. The phone must be on the same Wi-Fi as the computer.

1. Click **Settings → Remote control**.
2. Tick **Let a phone or tablet control the slides**.
3. The first time, the computer may ask whether RemnantScreens can accept incoming network connections:
   - **Mac:** click **Allow**.
   - **Windows:** in the **Windows Security** box, tick **Private networks** and click **Allow access**.
4. The address and PIN show under Remote control, and in the status bar at the bottom of the window (**Remote:** address, **PIN:** number). Clicking the address in the status bar pops up the QR code.
5. On the phone, open the camera and point it at the code from **Show QR code**, then open the link. The remote page opens and signs in, with no PIN to type. Or type the address into the phone's web browser and enter the PIN, then tap **Connect**.
6. Tap **Next ▶** on the phone. The sanctuary screen moves on.

On a phone, or a tablet held upright, the order of service is further down the page. On a tablet on its side, such as an iPad, it is on the left, as in the studio window, with the slides and buttons on the right.

Save the phone's page as a bookmark or to the home screen for next week. The address stays the same unless the computer's network address changes. **Save QR code picture…** saves the code as a picture to print or keep.

**Keep the address the same.** Most routers give a computer an address that can change now and then, without notice, and a bookmark or printed QR code then stops working. In the router's settings, give the church computer a fixed address: the setting is usually called *DHCP reservation*, *address reservation*, or a *fixed* or *static IP address*, and asks for the computer's name or its MAC address. Whoever looks after the church's network can do this once.

**For the person speaking** (0.10.0): tap **Hide order of service** at the top of the remote. The slide on the screen, Previous and Next, the next slide and a clock then fit an iPad on its side with no scrolling (see [section 22](#22-speaker-view)). **Show order of service** brings it back, and the phone remembers which it had. It still needs the PIN. Messages from the operator show in red at the top either way.

Keep the PIN within the team. **New PIN** makes a new one and signs out every phone. Phones that know the PIN can only move through the service; they can't change the library.

If the phone says *Can't reach the church computer*:

- check that the phone is on the same Wi-Fi as the computer, not on mobile data;
- church guest Wi-Fi often keeps devices apart ("client isolation"); use the same network the computer is on;
- on Windows, check that RemnantScreens is allowed through the firewall for private networks;
- if another program uses the same port, type a different **Port** (such as 8485), click **Use this port**, and use the new address.

Turn the remote control off when it isn't needed.

## 13. Auto fill from the church's bulletin sheet

This is optional. If the church keeps its bulletin in a Google Sheet, RemnantScreens can fill each week's schedule from it: the opening and closing hymns, the Bible reading, the sermon title and speaker, what the offering is for, who sings the special music, and the announcements.

**The sheet.** Its first tab has one row for each bulletin item and one column for each week. Column A names each row, such as *Opening Song #* or *Announcement #1*, and column B can hold help for whoever fills it in. Row 1 has each week's date, in the columns after that (a column can be left empty between them, and a new column on the right is added for each week). Rows that are only headings, such as *DIVINE SERVICE*, with nothing beside them, are skipped. A week's column can be half filled; empty cells are left alone.

If the church has no such sheet yet, start from the [blank bulletin template](bulletin-template.xlsx) (an Excel file with no names in it). In the app, **Settings → Auto-compile → Get the bulletin template** downloads it.

1. Download the template and open [Google Sheets](https://sheets.google.com).
2. Click **Blank spreadsheet**, then **File → Import → Upload**, and choose the template.
3. Choose **Replace spreadsheet**, then **Import data**. Name the sheet, for example *Church bulletin*.
4. Change the dates in row 1 to your coming Sabbaths, and fill in each week's column. The song title rows are for the bulletin only; Auto fill takes each hymn from its number. Keep the **Enter Bulletin Info** tab first.

**Share it so the app can read it.** In Google Sheets click **Share**, set **General access** to **Anyone with the link**, as **Viewer**, then click **Copy link**. Anyone with the link can see the sheet, so keep personal details such as phone numbers out of it.

**Set it up in RemnantScreens.**

1. Open **Settings → Auto-compile**.
2. Paste the link in **Sheet's link**. Leave **Tab** empty to read the first tab. To read another tab, open it and copy the address from the browser's address bar instead (it ends in *#gid=* and a number), or type the tab's name.
3. Click **Read the sheet's rows**. Each row of the sheet is listed with what it fills, suggested from its name.
4. Check each row. **Fills** says what the row holds, and **Schedule part** names the part of the order of service it goes in, by the part's name. With the template, these are suggested:

   | Row in the sheet | Fills | Schedule part |
   | --- | --- | --- |
   | Opening Song # | A hymn number | Opening hymn |
   | Scripture Reading | A Bible reading | Scripture reading |
   | Sermon Title | The sermon title | Sermon |
   | Sermon Speaker | The sermon speaker | Sermon |
   | Offering designation | What the offering is for | Offering |
   | Special Music | Special music performer | Special music |
   | Closing Song # | A hymn number | Closing hymn |
   | Announcement #1 to #9 | An announcement | |
   | Every other row | Not used | |

   Any row can be set to fill any of these, so a sheet laid out differently works too: pick what the row holds under **Fills** and type the part's name. An offering row fills the *Offering* part and a special music row the *Special music* part; if the schedule has no such part, Auto fill adds one (the offering after *Response to Prayer* or *Prayer*, special music just before the *Scripture reading*), so a template doesn't need them. To have them in every week's schedule anyway, open the template and add them with **Add offering** and **Add special music**, leaving their boxes empty. Special music is added only in a week whose row has a name in it. A library set up with 0.7 gets the *Offering designation* and *Special Music* rows filled in for it the first time, if they were left as Not used.
5. Tick **Show Auto fill on each week's schedule**.

The settings are kept in the library, so every computer that shares it uses the same. Each week, the volunteer guide's [SOP 2](VOLUNTEER-GUIDE.md#sop-2-prepare-the-schedule) uses **Auto fill**.

## 14. Set up your order of service template

A new library starts with one template, **Sabbath**, with these parts: Welcome (the default slide), Announcements, Opening hymn, Scripture reading, Prayer, Hymn, Children's story, Sermon, Closing hymn and Closing (the default slide). Change it to match your church's order of service:

1. In the **Order of service** panel, under **Templates**, click the template's name to open it.
2. Click a part, then use the buttons under it:
   - **Rename** to change its name (press Enter when done);
   - **↑** and **↓** to move it, or drag it to its new place;
   - **✕** to remove it.
3. **Add part** adds a part to fill in each week, such as *Prayer*. Type its name and press Enter.
4. **Add default slide** adds the default slide as a part.
5. **Add sermon**, **Add offering** and **Add special music** add those parts with their boxes empty, to be typed or filled by Auto fill each week.
6. Click **Close** when it looks right. Changes are saved as you go.

Templates can also be renamed and copied from the list: **Rename** and **Copy** next to each template. Make one for each kind of service (for example a communion service or a special program).

Keep a part named *Announcements* in your templates: that is where the slides from the Announcements tab show.

## 15. Make your first backup

1. Click **Settings → Library**, then **Back up library…** under **Back up**.
2. Save the zip file somewhere other than the library folder, such as a USB drive. The name already has today's date.
3. The status bar says how many files went in.

Back up again after big changes, and at least once a month. See [SOP 8](VOLUNTEER-GUIDE.md#sop-8-backing-up-the-library) for how to bring a backup back.

## 16. A second computer

To use the same library on a second computer (for example the operator's home computer):

1. Install RemnantScreens on it (steps 2 to 4).
2. Install the same cloud service and make the library folder available offline on it (step 7).
3. In **Settings → Library → Choose library folder…**, choose the same library folder. The status bar says **Opened the library**.

The church name, CCLI number, hymns, songs, schedules, templates, look of the slides and look-up page come with the library. These are set on each computer separately: the sanctuary screen (step 9), the remote control (step 12) and crash reports.

If a computer only needs to run one service now and then, it doesn't need the library at all: see the next step.

## 17. A computer that only runs packs

A pack is one file with one service in it: the order of service and every hymn, song, picture and video it uses, with the look of the slides. It is made with **Pack…** on a computer that has the library ([SOP 9](VOLUNTEER-GUIDE.md#sop-9-pack-a-service)). A guest speaker's laptop, a spare computer, or the church computer on a day the cloud folder hasn't synced can run the service from the pack alone.

To set up such a computer:

1. Install RemnantScreens (steps 2 to 4) and connect the sanctuary screen (step 5).
2. Choose the sanctuary screen in **Settings → Sanctuary screen** (step 9). No library folder is needed.
3. Copy the pack (the file ending in `.rspack`) to the computer, or plug in the USB stick that has it.
4. In the Order of service panel, click **Open a pack…** and choose the pack. The order of service opens with a gold bar that names the pack.

Nothing from the pack is copied into a library, and a library on that computer isn't changed. YouTube videos in a pack still need the internet. A pack holds no passwords, PINs or computer settings, so set up the remote control on that computer if it is needed (step 12).

## 18. Updating to a new version

A little after RemnantScreens opens, it checks whether a newer version is out. If there is one, a box at the bottom right offers **Update now** or **Later**. It never updates by itself. **Settings → Help and updates → Check for updates** checks at any time.

**Update now** opens the download page in your web browser. Install the new version when no service is running:

- **Mac:** download the new `.dmg`, drag RemnantScreens to Applications and choose **Replace**. Then allow it once with **Open Anyway**, as in step 3.
- **Windows:** download and run the new `-setup.exe`. Click **More info → Run anyway** if Windows asks.

The library and settings stay as they are. Even so, the first time the new version opens the library on a computer, it saves a backup of it first, by itself: the settings, schedules, hymns, songs and slides, without pictures, videos and fonts, which an update never changes. The last three are kept on that computer (Mac: `~/Library/Application Support/org.remnantscreens.app/library-backups`; Windows: `%APPDATA%\org.remnantscreens.app\library-backups`). **Settings → Library → Show backups folder** opens the folder. To bring one back, see [SOP 8 of the volunteer guide](VOLUNTEER-GUIDE.md#bring-a-backup-back); because it has no pictures or videos, copy back only the files you need, or ask on GitHub Discussions first.

## 19. Checklist

Before the first service, check that:

- [ ] RemnantScreens opens on every computer that will use it.
- [ ] The library folder is chosen, and in a cloud folder it is kept on each computer (available offline).
- [ ] The church name and CCLI number are saved.
- [ ] The hymns are imported, and a few hymns look right on the sanctuary screen.
- [ ] The sanctuary screen is chosen, and the test picture fits the screen.
- [ ] The default slide has the photo, logo and wording you want.
- [ ] The template matches your order of service.
- [ ] The remote control works from the phone that will be used (if you use one).
- [ ] Auto fill fills a test week's schedule from the bulletin sheet (if you use one).
- [ ] A backup is saved outside the library folder.
- [ ] If a computer will run packs, a test pack opens on it and shows on its sanctuary screen.
- [ ] If you use other Bible versions, the API.Bible key is saved and a passage in each version shows (see [section 20](#20-bible-versions-from-apibible)).
- [ ] A volunteer has practiced a whole service with the [volunteer guide](VOLUNTEER-GUIDE.md) (rehearsal mode, [section 21](#21-sabbath-morning-check-rehearsal-mode-service-log-and-words-on-phones), lets them practice without the sanctuary screen).

To read this guide, the volunteer guide or the shortcuts from the app: **Settings → Help and updates → User guides** opens them on the wiki in your web browser. **Licenses and credits** on the same page shows RemnantScreens' license and the notices of the software it is built with.

Something not working? **Settings → Help and updates → Save problem report…**, then **Open the report page** and describe what happened, with the report attached. If the church keeps a service log, you can tick **Add today's service log to the report** first: it adds what went live today, with the times and notes (no church name), which often shows what went wrong. GitHub issues are public, so read the file before you attach it.

## 20. Bible versions from API.Bible

The King James Version is built into RemnantScreens and needs nothing. To show other versions, such as the NKJV, NIV or NASB, each church uses its own free key from [API.Bible](https://api.bible), a service of the American Bible Society. The free **Starter** plan allows 5,000 look-ups a month, the public domain versions, and up to 3 copyrighted versions of your choice. A church needs one key, used on all of its computers. Read API.Bible's terms when you sign up; they are API.Bible's, not RemnantScreens'.

### Sign up and choose your versions

1. Open [api.bible](https://api.bible) in your web browser and sign up for a free account with the church's email address. Choose the free **Starter** plan.
2. API.Bible asks for a name for your app (the screenshots show *RemnantScreens*). Any name will do.
3. Your **Dashboard** opens. It shows the **API Endpoint** and your **API Key**, with a copy button beside it. The Usage part shows the **Starter** plan and how many of the 5,000 monthly look-ups have been used.

   ![The API.Bible dashboard, with the API key hidden](images/install-guide/api-bible-dashboard.png)

4. Click **Plan**. The Starter plan is **$0 / month**, with 5,000 API calls a month.

   ![The Plan tab: the Starter plan at $0 a month](images/install-guide/api-bible-plan.png)

5. Click **Edit Plan**. The **Edit Bible Licenses** page opens. Under **Additional Bibles** you can add up to 3 copyrighted versions at no cost. Search for a version, or look through the pages of the list, and click its **+** button to add it. The bar shows how many are chosen (**3 of 3 Bibles chosen** when you have all three). An added version's button turns into a red **×**, which takes it off again.

   ![Edit Bible Licenses: up to 3 additional free versions](images/install-guide/api-bible-edit-plan.png)

   ![The list of versions, with three added (red ×) and the rest to add (+)](images/install-guide/api-bible-add-versions.png)

6. Back on **Plan**, **Additional Bibles (3)** lists the versions you chose.

   ![The three versions chosen, on the Plan tab](images/install-guide/api-bible-versions.png)

7. On the **Dashboard**, click the copy button beside **API Key**. Keep the key private: anyone with it can use the church's 5,000 look-ups. If it gets out, **Options → Regenerate API Key…** makes a new one (then paste the new one into RemnantScreens, below).

   ![The API key's Options menu](images/install-guide/api-bible-key-options.png)

### Put the key into RemnantScreens

1. Click **Settings → Bible**.
2. Paste the key into **Key** and click **Save and test**. RemnantScreens asks API.Bible which versions the key may use, and says so when it is accepted. The key is saved in the library, so every computer that opens the library has it. It is never put in a pack.
3. Under **Versions in the Bible tab**, tick the versions to offer. A Starter key allows 250 or more (the public domain ones and your three), so type in the box to find one, such as *NKJV*. The ticked ones are listed first.
4. Choose the **Default version**. The Bible tab starts on it each time the app opens, and Auto fill uses it for the Scripture reading. **KJV** keeps the built-in King James Version as the default.
5. Click the **Bible** tab. A box to the right of the search shows the version. Look up a passage in each version you ticked and check it.

![Settings, Bible, with a key saved (its ending hidden here), Save and test, Test and Remove key, and the NASB 1995, NIV and NKJV ticked under Versions in the Bible tab](images/install-guide/settings-bible.png)

Each slide shows the version after the reference, such as *John 3:16 (NKJV)*. A version from API.Bible also carries its publisher's copyright line, on the first slide, the last slide or every slide, as **Settings → Slide template formats → Bible passages** says. Unlike a song's credit line, it can't be hidden on one part: the publisher asks for it on its text.

**Without internet.** A passage is saved in the library when it is looked up, and the app fetches the passages in an open schedule by itself when the computer is online, so they show with no internet during the service. API.Bible asks that saved text be fetched again at least every 30 days; the app does that by itself whenever the computer is online. If a passage's saved text is more than 30 days old and can't be fetched again (no internet), or was never saved on this computer, the slides show the KJV instead and the studio window says so. Open the schedule on an online computer during the week, or run the [Sabbath morning check](#21-sabbath-morning-check-rehearsal-mode-service-log-and-words-on-phones), to be sure.

**Usage reports.** API.Bible asks apps that show Scripture to report each time a passage is shown. RemnantScreens sends only a usage code from API.Bible and random numbers for the computer and the session: no names, church details or schedules. Reports wait on the computer while it is offline and go when the internet is back.

To stop using API.Bible, click **Remove key** in Settings → Bible. Parts of the schedule in other versions then show the KJV.

## 21. Sabbath morning check, rehearsal mode, service log and words on phones

These are off until you turn them on. The first three are in the library, so every computer of the church gets them; words on phones belongs to one computer.

- **Sabbath morning check** (Settings → During the service): a **Sabbath morning check** button above the order of service. It looks the open schedule over and lists parts with nothing in them (fine for a prayer or a heading), pictures and videos missing or still in the cloud, videos that won't play on this computer, Bible text not saved yet, and YouTube videos when there is no internet. Click a line to open that part.
- **Rehearsal mode** (Settings → During the service): a **Rehearsal** button at the far left of the toolbar. While it is on, a bar across the top says so, and Go live, Next and Previous show only in the studio window; the sanctuary screen keeps what it shows, and nothing goes in the service log. **Stop rehearsal** puts the default slide on the sanctuary screen. The app always opens with rehearsal mode off.
- **Service log** (Settings → Service log): each time something goes live (except the default slide) the log notes the time and what it was. The **Add service log note** button across the bottom of Live and Next (or the **N** key) opens a small box to note something about the slide that is live, such as *Verse 3 words were late*; press Enter to save it. With the service log off, that button isn't there and N does nothing. The log is kept in the library, one day each, so it can be read on another computer later in the week: choose the day under Settings → Service log, or **Save as text…**. Days older than six months are deleted when the app opens; save a day as text first to keep it longer.
- **Words on phones** (Settings → During the service): the words of the slide on the sanctuary screen, in large print, on any phone on the church's Wi-Fi, with no PIN. Tick it, then share the address, **Show QR code**, or **Save QR code picture…** to put the code on a slide, in the bulletin or on the pews. The code holds no PIN. The page only shows words; it can't change anything. It uses the remote control's port ([section 12](#12-remote-control-from-a-phone-or-tablet)), whether or not the remote is on, and the same network advice applies.

![Settings, During the service, with Sabbath morning check, Rehearsal mode and Words on phones ticked, and the words page's address with Show QR code and Save QR code picture](images/install-guide/settings-during-service.png)

![Settings, Service log, with Keep a service log ticked and today's log: the time and what went live, such as 2 Kings 20:19 in four versions and hymn 6](images/install-guide/settings-service-log.png)

![The words page on a phone: hymn 313 Just as I Am with its first verse in large print, and A− and A+ at the top](images/install-guide/words-on-phone.png)

## 22. Speaker view

The speaker view shows the person speaking the slide on the screen now, the next slide, a plain clock (no countdown) and a message that only they see. There are two ways to show it, and a church can use either or both:

- **On a phone or tablet:** turn on the remote control ([section 12](#12-remote-control-from-a-phone-or-tablet)), open it on the speaker's phone or tablet with the PIN or QR code, and tap **Hide order of service** at the top. The slide on the screen, the next slide, Previous and Next and the clock then fit the screen of a tablet on its side; the operator's messages show in red at the top, with the order of service shown or hidden.
- **On a third display:** in **Settings → Speaker view**, tick **Show the speaker view on a third display**, then click **Use for speaker** next to the display in front of the speaker. It needs a display of its own: not the sanctuary display, and not the one the studio window is on. Like the sanctuary output, it comes back by itself when its display is plugged in again.

![The remote on an iPad on its side with the order of service hidden: Show order of service and the clock at the top, a message for the speaker in white on red, the slide on the screen with Previous and Next under it, and Background only, Default slide and the next slide on the right](images/install-guide/ipad-remote-speaker.png)

Under **What it shows** in Settings → Speaker view: whether the next slide shows, and a 12-hour or 24-hour clock. These are kept on this computer.

While the remote control or the third display is on, a box at the bottom of the Live column takes a message: type it and press Enter or **Send**, and it shows in large white letters on red at the top of the remote, and in the speaker view on a third display, until you click **Clear**. It doesn't show on the sanctuary screen or the words page.

## 23. A 16:10 or 4:3 screen

Most screens are 16:9 and need nothing. For a 16:10 or 4:3 projector or TV, click **Settings → Sanctuary screen** and choose it under **Screen shape**. Slides then fill the screen with no black bars: words are fitted to the narrower screen, and freeform pages, templates and the default slide's own layout are moved in proportion. They are still laid out on a 16:9 page in the editors, so check them in the Next preview, and show the test picture to check the screen. The shape is saved in the library.
