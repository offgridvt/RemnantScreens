# Trying RemnantScreens on a Mac

There are two ways to run it: download the app that GitHub builds automatically (easiest), or build it yourself from the code.

## Option 1: download the built app

1. Open https://github.com/offgridvt/RemnantScreens/actions and sign in to GitHub.
2. Click the newest **CI** run for `main`, or for the pull request you want to try. It needs a green check mark.
3. Scroll to **Artifacts** at the bottom and click **RemnantScreens-macOS**. A zip file downloads.
4. Double-click the zip, then double-click the `.dmg` inside it, and drag **RemnantScreens** into **Applications**.
5. The app isn't signed with an Apple Developer ID yet, so the first time you open it macOS will refuse ("Apple could not verify…"). To allow it:
   - open **System Settings → Privacy & Security**, scroll down, and click **Open Anyway** next to the RemnantScreens message, then confirm; or
   - in Terminal, run `xattr -dr com.apple.quarantine /Applications/RemnantScreens.app` and open it again.

   You only do this once per downloaded version.

The download works on both Apple silicon and Intel Macs.

## Option 2: build it from the code

This installs developer tools on the Mac (about 3 GB).

```sh
xcode-select --install                                   # Apple's command line tools
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # Rust
# Install Node.js 22 from https://nodejs.org (or with Homebrew: brew install node)

git clone https://github.com/offgridvt/RemnantScreens.git
cd RemnantScreens
npm ci
npm run tauri dev        # runs the app; the first build takes several minutes
```

## What to check

With the Mac connected to its own monitor and the sanctuary screen:

1. **Studio window.** It opens as a normal window on the main screen. You can resize and move it. The green button zooms it but does not make it full screen.
2. **Library.** In **Settings → Library → Choose a different folder…**, pick a cloud folder that both computers share (an empty one, or one where RemnantScreens can make a `RemnantScreens Library` folder). Set it to keep all its files on the Mac (in Google Drive, **Available offline**), as the note above the button says, and check that every folder inside it came across. Type the church name and CCLI license number and click **Save**.
3. **Hymnal.** Click **Import hymnal folder…** and choose the folder with your hymn files. The message tells you how many were added and lists any files it couldn't read. To try with the samples instead, choose `samples/hymnal` from the code.
4. **Sanctuary display.** In **Settings → Sanctuary screen**, click **Use for sanctuary** next to the projector or TV, then **Turn output on**. The sanctuary screen shows the default slide. Check that there is no menu bar, Dock or mouse pointer on it, and that the studio window stays where it was and you can keep typing in it. **Show test picture** in the same place shows the test picture.
5. **Displays and Spaces.** While the output is on, unplug the sanctuary screen: the output hides and the studio window says so. Plug it back in: the output comes back by itself. Press F3 (Mission Control) or swipe between desktops: the sanctuary output should stay put.
6. **Hymns and Bible.** Show a hymn: its name is at the top of the first slide and its number is in a corner of every slide. Look up `John 3:16-18`, and try a mistake such as `John 30:1`; the message explains it.
7. **Background only.** Press Esc, or the Background only button: the sanctuary screen shows the default slide's background with no words or logo. Press Next: the item that was live carries on.
8. **Schedule.** Drag a hymn and a passage into the order of service, press Add default slide (or Default slide on a part), drag parts to new places, remove a part ("Are you sure?"), and delete an old schedule. Under Templates, use Copy, Rename and Delete on a template.
9. **Look of the words.** In Settings → Look of the slides → Words on the slides, change the font, color and line-up for hymns, Bible passages and announcements, and try a fixed size under 30 pt (a warning shows). Put the hymn number bottom left or bottom right, and the Bible reference in each of the six places. Turn on red letters and show Matthew 5:3-12.
10. **Fonts.** Settings → Look of the slides → Fonts → Load font files…: pick a `.ttf` or `.otf` file. It shows with a sample, and it is offered in every font list (Words on the slides, Default slide, freeform text). Remove takes it out.
11. **Default slide.** Settings → Look of the slides → Default slide → Layout → My own: drag the logo, heading and wording on the preview, drag a box near the middle (it snaps, with a line), and try Center across and Center up and down. Under Shadow, try strong, outline, glow and none over the real seasonal photo. Then press D.
12. **Freeform.** In the Freeform tab, make a set, add text (with some words bold and a bullet list), a picture, a shape and a second page, drag and resize them, and go live. Make a picture bigger than the screen and try Fill the screen and Fit on the screen with a tall phone photo. Put the set in the schedule with Put here.
13. **Announcements.** In the Announcements tab, make an announcement with some words bold, a bullet list, two paragraphs and a photo, and check the preview.
14. **Sample hymn file (0.2.0).** Settings → Library → Hymnal → Save sample hymn file…: save it and open it in TextEdit. It shows the title, the credit lines and each verse and refrain under its heading.
15. **YouTube.** Media → Add YouTube link…: paste a link, put it in the schedule and go live with the internet on. Also add a YouTube layer on a freeform page. The video should play on the sanctuary screen (the studio shows a placeholder). Check the sound, and whether YouTube shows ads or controls.
16. **Readings.** Copy a paragraph or two with a reference code at the end of each (such as `{AA 9.1}`), paste it in the Readings tab and save. Go live: each slide shows "The Acts of the Apostles, page 9, paragraph 1". Settings gives readings their own background and reference spot. Then paste three paragraphs without codes, type a book, page 7 and paragraphs `1, 3, 5`, and save: the slides show paragraphs 1, 3 and 5. Paste one block with paragraphs `1-5`: its reference shows "paragraphs 1–5".
17. **Remote control.** Settings → During the service → Remote control → Let a phone or tablet control the slides. If macOS asks whether RemnantScreens may accept incoming network connections, choose Allow. On a phone on the same Wi-Fi as the Mac, open the address shown and type the PIN. Try Next, Previous, Background only, Default slide and tapping a part of the order of service, and check that the studio and the sanctuary screen follow. New PIN should sign the phone out. Then click Show QR code, scan it with the phone's camera and open the link: the remote page opens and signs in without typing the PIN, and the address bar no longer shows the PIN. Save QR code picture… saves a PNG that scans the same way. Leaving Settings and coming back hides the code. Church Wi-Fi that keeps devices apart ("guest" or "client isolation") will stop the phone reaching the Mac; then the phone needs the same network as the Mac.
18. **Restart.** Quit and reopen. The library, church settings and sanctuary display are remembered.
19. **Look up (0.2.0).** Settings → During the service → Readings → Look-up page: type the address of the site you read the books on (starting with `https://`) and Save. In the Readings tab, Look up opens it in your web browser. Copy a paragraph there and paste it into Paste a passage. With the address empty, Look up says to set it in Settings.
20. **New icon (0.2.0).** The Dock, the Applications folder and Command-Tab show the new icon: a cloud with rays of light over the earth, and four people.
21. **Update check (0.2.0).** Only once a newer version than the one installed is published on GitHub (Releases). About ten seconds after the app opens, a box at the bottom right offers it. Later closes the box; Update now opens the download page in your browser. Settings → Help and updates → Check for updates does the same at any time.
22. **Delete media (0.3.0).** Media tab → Delete next to a picture that is in a schedule. The question names the schedule; Delete takes it out of the library and leaves that part of the schedule empty. Try it with something on the sanctuary screen: it says to show something else first.
23. **Templates and schedules (0.3.0).** With more schedules than fit, the templates stay at the bottom of the panel and the schedules scroll above them, newest date first. Dates show as MM/DD/YYYY.
24. **Bold, italic and underline keys (0.3.0).** In a freeform text box or an announcement, select words and press ⌘B, ⌘I and ⌘U. The slide shows them bold, italic and underlined, and they stay that way after quitting and reopening. The U button does the same.
25. **Remote in the status bar (0.3.0).** With the remote control on, the bar at the bottom of the window shows its address and PIN. Turn the remote off and they go away.
26. **Settings pages (0.3.0).** Settings has a menu on the left with Library, Sanctuary screen, Look of the slides, During the service, and Help and updates. Each setting is on its page, and Settings reopens on the page you last used while the app is open.
27. **Color boxes (0.3.0).** Pick a color for the words in Look of the slides, for the default slide, for red letters and for a freeform text box. Each color box shows the color picked, not white.
28. **Back up the library (0.3.0).** Settings → Library → Back up library…: save the zip on the Desktop. The message at the bottom says how many files went in. Unzip it: inside is a `RemnantScreens Library` folder. Choose that folder in Settings → Library → Choose a different folder… and check that the hymns, schedules and pictures are all there, then choose your real library folder again.
29. **New look (0.4.0).** In dark mode (System Settings → Appearance → Dark) the window is night blue with gold buttons; the Live screen and the part on the sanctuary screen have a gold frame. In light mode the window is light with the same gold. Text in every tab, box and menu is easy to read in both.
30. **Tab icons (0.4.0).** Each tab has a small picture beside its name. Settings is a gear alone at the right end; holding the pointer over it says Settings. Empty lists (a search with no results, a library with no media) show a picture and a hint.
31. **Slide pictures (0.4.0).** Each part of the order of service shows a small picture of its first slide. Make the window narrow: the pictures go away so the names have room.
32. **Pack a service (0.4.0).** Open a schedule with a hymn, a song, a picture and a video in it. Click Pack… and save the pack on the Desktop. The message at the bottom says how many files went in and how big the pack is.
33. **Open a pack (0.4.0).** Close the schedule, click Open a pack… and choose the pack. The order of service opens with a gold bar naming the pack, and the service runs as usual. Check in the Finder that nothing new appeared in the library folder. Close pack goes back to the library's schedules.
34. **Change a pack (0.4.0).** Open the pack, empty a part and Put here a different hymn. The bar says Not saved. Save, Close pack, Open a pack… again: the new hymn is there. Save as… makes a second pack and leaves the first as it was. Pack a song, then change its words in the Songs tab: the opened pack still shows the old words. Empty that part and Put here the same song: now it shows the library's words.
35. **The save question (0.4.0).** With unsaved changes in a pack, try Close pack, then the window's red button, then ⌘Q. Each asks Save, Save as…, Don't save or Cancel. Cancel keeps the app open with the pack; Don't save closes without changing the pack file.
36. **A pack on another computer (0.4.0).** Copy a pack to a Windows PC or another Mac that has RemnantScreens but no library (or a different one). Open a pack… there runs the whole service, with the pictures, videos and the church's look. YouTube needs the internet.
37. **Default slide in a pack (0.4.1).** Give the library's default slide one heading and pack a service; then change the library's heading to something else. Open the pack and press the Default slide button, then D, then Default slide on the remote: each shows the pack's heading, the same as Background only shows the pack's background. Close pack and press D: the library's heading.
38. **User guides (0.4.1).** Settings → Help and updates → User guides opens the RemnantScreens wiki in the web browser, with the install and setup guide, the volunteer guide and the shortcuts.
39. **Download now and Next (0.4.1).** With a schedule whose files are still in iCloud (Optimize Mac Storage on, files with the cloud icon), press Download now in the order of service and at once press Next a few times: the slides move without waiting.
40. **Songs search (0.4.1).** Type a song title letter by letter in the Songs tab: the list follows each letter. Add a song on the other computer, then click away from the Songs tab and back: the new song is listed.
41. **Bible browser (0.5.0).** In the Bible tab, the search bar is at the top and the books are listed under it, Genesis to Revelation, with Old Testament and New Testament headings. The books column is only as wide as "1 Thessalonians" needs, in light and dark mode, and scrolls on its own.
42. **Chapters and verses (0.5.0).** Click Psalms: its 150 chapter numbers show, and scroll if they don't fit. Click 23: Psalm 23's slides show, its 6 verse numbers show above them, and the search bar says Psalms 23. Go live with a slide as usual.
43. **Picking verses (0.5.0).** In John 3, click 16: only John 3:16 shows. Shift-click 18: John 3:16-18 shows, and 16, 17 and 18 are marked. Click Jude: it opens straight to its verses.
44. **Search opens the browser (0.5.0).** Type `1 Cor 13:4-7` and press Enter: 1 Corinthians is picked and scrolled into view, chapter 13 is picked, and verses 4 to 7 are marked. Click 14 to go to the next chapter. Pick a Bible passage in the order of service: the browser opens at it too.
45. **Room for the slides (0.5.0).** With the window at its smallest and at full screen, the chapter and verse numbers and the slides all fit beside the books column.
46. **Adding a big video (0.5.1).** With a song live, add a large video (1 GB or more) in the Media tab, and while it copies press Next and Previous in the studio and on the phone remote: the slides move without waiting. Add the same video again: it is used again rather than copied a second time.
47. **Search while typing (0.5.1).** With a song live, type quickly in the Hymns search box and then the Songs search box: the list follows each letter, the Live and Next previews stay still, and the results always match what is typed at the end.
48. **Editors (0.5.1).** In a freeform slide, type in a text box and drag the color picker around: the slide follows smoothly. In Settings, drag the default slide's logo, heading and words boxes: the boxes follow the pointer and the slide under them follows.
49. **Slides look the same (0.5.1).** Show a long hymn, a long reading pasted into Readings, a Bible chapter and the announcements: the slides and their text sizes look as they did in 0.5.0.
50. **Packs and songs (0.5.1).** With a pack open, add a hymn to its order of service and save: the hymn is in the pack. Edit and save an added song: the change shows at once in the Songs tab.
51. **Build on the default slide (0.6.0).** Make a new freeform set: it starts blank. Click the page's background and tick Build on the default slide: the season's photo, logo, heading and wording appear, the same as the Default slide, with amber dashed boxes over the three parts. Add a text box on top. Try it with the standard centered layout and with your own layout from Settings.
52. **Hide and move parts (0.6.0).** In the Layers list under Default slide, Hide the wording: the heading and logo stay exactly where they were. Drag the logo to a corner and make it smaller by its corner handle; drag the heading lower and make it smaller (a warning shows under 30 pt). Show the page on the sanctuary screen: it matches the editor. Put back returns one part, Put all back returns them all. + Page after this page makes a new page built on the default slide.
53. **The default slide changes (0.6.0).** With a page built on the default slide that has a moved logo, change the logo and the wording in Settings (Change the default slide… opens it). Back in the Freeform tab, the moved logo shows the new picture in its moved spot and the wording is new. Send the page again: the sanctuary screen shows the same. Press Clear text: the heading and wording go and the logo stays. Try an announcement page built on the default slide too.
54. **From the Media tab (0.6.0).** Add a picture in the Media tab. In a freeform page, + Picture ▾ → From the Media tab…: the grid shows the Media tab's pictures with a search box; pick one. Check in the Finder that no copy appeared in `freeform/pictures`. Set a page background From the Media tab… to a video: it plays muted behind the layers. Give a YouTube layer a link saved in the Media tab. Then delete that picture in the Media tab: the question names the freeform set; afterwards the layer shows "The picture … is missing" with Choose another….
55. **Fade the season's photo (0.6.0).** Settings → Look of the slides → Default slide: move Fade the photo to 50% with Black, then White, then a color. The small preview follows; the Default slide, Background only (Esc) and a freeform page with The default slide's background show the faded photo on the sanctuary screen, and the logo and words don't fade. Try it with a video as the season's photo. Set no photo: the color fills the default slide. Back to 0% and Black: it looks as it did in 0.5.1.
56. **Bold with a shadow (0.6.0).** In a freeform text box, pick a church font that has no bold of its own (a script font shows it best), tick Bold and Shadow, and show it on the sanctuary screen and the phone remote's live view: each letter is one clean, thicker letter with one soft shadow, with no faint copies or gray lines along the left edges. Do the same with a song whose text style has Bold and Shadow ticked, and with the default slide's heading in each shadow choice (Soft, Strong, Outline, Glow all round): the shadows look as before, and Outline still rings the letters.
