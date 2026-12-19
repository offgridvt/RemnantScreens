# Keyboard shortcuts

The shortcuts work only while the studio window is in front, so typing in another app never changes the sanctuary screen. They are also ignored while typing in a text box (for example the hymn search), except Esc, Ctrl/Cmd+F and Ctrl/Cmd+L. Esc is ignored only while renaming something (where it cancels the rename) and in the announcement boxes.

There is no black screen button or key (the maintainer's choice, 2026-12-13); B shows the default slide's background instead. Since 0.8.0 Esc goes back to the default slide, like D, and Background only moved to B (the maintainer's choice, 2026-12-19).

The table is also in `src/studio/shortcuts.ts`. Keep the two the same.

| Action | Keys |
| --- | --- |
| Next slide (moves on to the next schedule item at the end of one) | Right, Down, Space, Page Down |
| Previous slide | Left, Up, Page Up |
| Next item in the schedule | Shift+Right |
| Previous item in the schedule | Shift+Left |
| Go live with the picked item and slide | Enter |
| Default slide | Esc or D |
| Default slide's background only, with no words or logo | B |
| Clear text on or off (keeps the background) | C |
| Jump to verse 1 to 9 of the live song | 1 to 9 |
| Find a hymn | Ctrl+F (Cmd+F on a Mac) |
| Look up a Bible passage | Ctrl+L (Cmd+L on a Mac) |

While the question about saving a pack's changes is showing, no shortcut moves the slides, and Esc is the same as Cancel.

Page Down and Page Up are what most presentation clickers send, so a clicker works as Next and Previous.

Mouse: click an entry in the order of service, a hymn or a slide to look at it (nothing goes live). Double-click it to send it to the sanctuary screen. Each entry in the order of service also has a **Go live** button that sends it with one click; the entry that is live shows **Live** instead.
