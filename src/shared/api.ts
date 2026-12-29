// Typed wrappers around the Rust commands in src-tauri/src/commands.rs.
// Keep the types here in step with the Rust structs (they use camelCase).

import { invoke } from "@tauri-apps/api/core";

export type OutputContent =
  | { kind: "black" }
  | { kind: "testPattern" }
  | {
      kind: "text";
      lines: SlideLine[];
      /** Font size in px on the 1920 × 1080 stage, never below 40 (30 pt). */
      size: number;
      corner: string | null;
      footer: string | null;
      credit?: string;
      /** The hymn or song's name, at the top of its first slide. */
      heading?: SlideHeading;
      style: SlideStyle;
      textLook?: TextLook;
    }
  | {
      kind: "defaultSlide";
      heading: string;
      wording: string[];
      /** Full path of the logo on this computer. */
      logo?: string;
      /** Full path of the church's font file on this computer. */
      font?: string;
      /** #rrggbb */
      color?: string;
      /** The church's own layout; missing for the standard centered column. */
      layout?: DefaultLayout;
      shadow?: TextShadow;
      style: SlideStyle;
    }
  | {
      /** A picture, video or page of a guest's slides, filling the screen. */
      kind: "media";
      /** Full path of the file on this computer. */
      path: string;
      video: boolean;
      style: SlideStyle;
    }
  | {
      /** A page of the operator's own freeform slides, with full paths. */
      kind: "freeform";
      page: FreeformPage;
      style: SlideStyle;
    };

/** What fills a freeform page behind its layers. */
/** "usual" (announcement pages only) uses the announcements background
 * from Settings, or the schedule part's own. "defaultSlide" uses the
 * default slide's background (the season's photo) from Settings. */
export type PageBackground =
  | { kind: "color"; color: string }
  | { kind: "file"; path: string; tone?: BackgroundTone }
  | { kind: "usual" }
  | { kind: "defaultSlide" };

/** How much the season's photo is faded, and the color it fades to. */
export interface BackgroundTone {
  /** 0 to 100; 100 shows only the color. */
  fade: number;
  /** #rrggbb */
  behind: string;
}

/** One part of the default slide on a freeform page. */
export type BasePart<P> = { kind: "follow" } | { kind: "hidden" } | { kind: "moved"; place: P };

/** What the default slide shows, filled in when slides are made (full paths). */
export interface DefaultSlideBase {
  heading: string;
  wording: string[];
  logo?: string;
  font?: string;
  color: string;
  layout?: DefaultLayout;
  shadow: TextShadow;
}

/** A freeform page built on the default slide. */
export interface SlideBase {
  logo: BasePart<BoxPlace>;
  heading: BasePart<TextPlace>;
  wording: BasePart<TextPlace>;
  /** Filled in when slides are made; never saved. */
  shown?: DefaultSlideBase;
}

export type ShapeKind = "rectangle" | "rounded" | "ellipse" | "line";

export type LayerContent =
  | {
      kind: "text";
      text: string;
      font: FontChoice;
      color: string;
      bold: boolean;
      italic: boolean;
      align: Align;
      vertical: Vertical;
      shadow: boolean;
      /** px on the stage; under 40 (30 pt) the studio warns. */
      size: number;
    }
  | { kind: "picture"; path: string }
  | { kind: "shape"; shape: ShapeKind; color: string }
  /** `videoId`, `start` and `player` (the app's own player page on 127.0.0.1) are filled in for the screen only. */
  | { kind: "youtube"; url: string; videoId?: string; start?: number; player?: string };

/** One layer of a freeform page: a box on the 1920 × 1080 stage. */
export type Layer = {
  id: string;
  x: number;
  y: number;
  width: number;
  height: number;
  /** 0 to 100. */
  opacity: number;
} & LayerContent;

export interface FreeformPage {
  id: string;
  background: PageBackground;
  /** First is at the back. */
  layers: Layer[];
  /** Built on the default slide: its parts are drawn behind the layers. */
  base?: SlideBase;
}

export interface FreeformSet {
  format?: string;
  formatVersion?: number;
  title: string;
  pages: FreeformPage[];
}

export interface FreeformSummary {
  file: string;
  title: string;
  pages: number;
}

/** The remote control page for a phone or tablet, as Settings shows it. */
export interface RemoteInfo {
  on: boolean;
  pin: string;
  port: number;
  running: boolean;
  /** What to type on the phone, e.g. "http://192.168.1.20:8484". */
  address: string | null;
  error: string | null;
}

/** A reading: a passage from a book, in the writings/ folder. */
export interface WritingSummary {
  file: string;
  /** Its reference, e.g. "Acts of the Apostles, page 9, paragraphs 1–2". */
  title: string;
  paragraphs: number;
  /** Its first few words. */
  start: string;
}

/** One line of slide text. `verse` is a Bible verse number, drawn as superscript. */
export interface SlideLine {
  verse?: string;
  text: string;
}

export interface SlideHeading {
  text: string;
  /** px, never below 40 (30 pt). */
  size: number;
  /** Height in px the heading takes at the top of the text area. */
  space: number;
}

export type Align = "left" | "center" | "right";

/** A box on the 1920 × 1080 stage, in px. */
export interface BoxPlace {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** A block of text on the stage: top left corner, width, size in px, lining up. */
export interface TextPlace {
  x: number;
  y: number;
  width: number;
  size: number;
  align: Align;
}

export interface DefaultLayout {
  logo: BoxPlace;
  heading: TextPlace;
  wording: TextPlace;
}
export type Vertical = "top" | "middle" | "bottom";

/** How slide words look, ready to draw (font file as a full path). */
export interface TextLook {
  /** "serif" for the serif font; missing for the standard font. */
  family?: string;
  fontFile?: string;
  color: string;
  bold: boolean;
  italic: boolean;
  align: Align;
  vertical: Vertical;
  shadow: boolean;
  cornerSpot: Spot;
  footerSpot: Spot;
  /** #rrggbb for words marked with RED_MARK; missing when there are none. */
  redColor?: string;
}

/** Put in front of each word Jesus spoke when the red letters option is on. */
export const RED_MARK = "\uE000";

/** The red letters option for Bible passages. */
export interface RedLetters {
  on: boolean;
  /** #rrggbb. */
  color: string;
}

export type ShadowKind = "soft" | "strong" | "outline" | "glow" | "none";
/** The shadow behind the default slide's words. */
export interface TextShadow {
  kind: ShadowKind;
  /** #rrggbb */
  color: string;
}

/** One of six places along the top or bottom edge of a slide. */
export type Spot = "topLeft" | "topCenter" | "topRight" | "bottomLeft" | "bottomCenter" | "bottomRight";

export type FontChoice = { kind: "standard" } | { kind: "serif" } | { kind: "file"; path: string };

/** How the words of one kind of slide look (paths relative to the library). */
export interface TextStyle {
  font: FontChoice;
  /** #rrggbb */
  color: string;
  bold: boolean;
  italic: boolean;
  align: Align;
  vertical: Vertical;
  shadow: boolean;
  /** Automatic sizing grows words up to this, in px. */
  maxSize: number;
  /** A fixed size in px instead of automatic sizing (never below 40). */
  size?: number;
}

export type NumberPlace = "topRight" | "topLeft" | "bottomLeft" | "bottomRight" | "off";

export type TransitionKind = "cut" | "fade" | "fadeThroughBlack";

export interface Transition {
  kind: TransitionKind;
  millis: number;
}

export interface SlideStyle {
  /** Full path of a background picture or video on this computer. */
  background?: string;
  /** How much the season's photo is faded (default slide only). */
  tone?: BackgroundTone;
  transition: Transition;
}

export interface SavedDisplay {
  name: string | null;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface DisplayView {
  label: string;
  display: SavedDisplay;
  isPrimary: boolean;
  isSanctuary: boolean;
  isSuggested: boolean;
}

export interface SanctuaryStatus {
  chosen: boolean;
  connected: boolean;
  showing: boolean;
  wanted: boolean;
  label: string | null;
}

/** A newer version of the app, found on GitHub. */
export interface NewVersion {
  version: string;
}

export interface ChurchSettings {
  churchName: string;
  ccliLicenseNumber: string;
  /** The page the Readings tab's Look up button opens; "" when not set. */
  readingsLookupUrl: string;
}

export interface FileProblem {
  file: string;
  problem: string;
}

export interface LibraryView {
  path: string;
  church: ChurchSettings;
  hymnCount: number;
  hymnalProblems: FileProblem[];
  /** The church's fonts, the only ones offered in font lists. */
  fonts: LibraryFont[];
}

/** A font file in the library's settings/fonts folder. */
export interface LibraryFont {
  /** Relative to the library. */
  path: string;
  /** The font's own name, e.g. "Lora Bold". */
  name: string;
}

export interface Overview {
  appVersion: string;
  library: LibraryView | null;
  displays: DisplayView[];
  sanctuary: SanctuaryStatus;
  live: LiveView;
  crashReports: {
    /** False in a build made without a Sentry DSN. */
    available: boolean;
    /** null until the operator has been asked on this computer. */
    enabled: boolean | null;
  };
  /** The church's switches for the features of 0.10.0. */
  features: Features;
  /** The versions the church's API.Bible key allows (the KJV is built in and not listed). */
  bibleVersions: BibleVersion[];
  /** The default version's id; null for the built-in KJV. */
  defaultBible: string | null;
}

/** Church-wide switches, off until turned on (settings/features.json). */
export interface Features {
  sabbathCheck: boolean;
  serviceLog: boolean;
  rehearsal: boolean;
}

/** A Bible version from API.Bible. */
export interface BibleVersion {
  id: string;
  /** e.g. "NKJV" */
  abbreviation: string;
  name: string;
  /** e.g. "English" */
  language?: string;
}

/** Settings → Bible. The key never comes back, only its last characters. */
export interface BibleView {
  hasKey: boolean;
  keyEnd: string;
  /** Every version the key allows (often 250 or more). */
  versions: BibleVersion[];
  /** The ids the Bible tab offers beside the KJV. */
  offered: string[];
  defaultBible: string | null;
}

/** The screen's shape (0.10.0). */
export type ScreenShape = "16:9" | "16:10" | "4:3";

export interface LogEntry {
  kind: "live" | "note";
  /** HH:MM:SS, 24-hour. */
  time: string;
  part?: string;
  what: string;
  slide?: string;
  note?: string;
}

export interface DayLog {
  date: string;
  entries: LogEntry[];
}

export interface CheckFinding {
  /** The schedule part, to open it. */
  entry: string | null;
  part: string;
  problem: string;
}

export interface CheckReport {
  findings: CheckFinding[];
  videos: { entry: string; part: string; path: string }[];
}

export interface SpeakerSettings {
  screenOn: boolean;
  display: SavedDisplay | null;
  showNext: boolean;
  clock24h: boolean;
}

export interface SpeakerInfo {
  settings: SpeakerSettings;
  showing: boolean;
  /** The remote control is on, so its order of service can be hidden for the speaker. */
  remoteOn: boolean;
}

/** What the speaker window shows. */
export interface SpeakerView {
  live: LiveView;
  message: string;
  showNext: boolean;
  clock24h: boolean;
  shape: ScreenShape;
}

export interface WordsInfo {
  on: boolean;
  address: string | null;
  error: string | null;
}

/** Names something that can be shown. Saved in schedule files. */
export type ItemRef =
  | { kind: "defaultSlide" }
  | { kind: "hymn"; number: number }
  /** `bible` is the API.Bible version's id; none is the built-in KJV. */
  | { kind: "passage"; reference: string; bible?: string }
  | { kind: "song"; file: string }
  | { kind: "announcements" }
  | { kind: "media"; path: string }
  | { kind: "deck"; path: string }
  | { kind: "freeform"; file: string }
  | { kind: "writing"; file: string }
  | { kind: "sermon"; title: string; speaker: string }
  /** The default slide with "Offering" and what it is for (0.8.0). */
  | { kind: "offering"; designation: string }
  /** The default slide with "Special Music" and who sings or plays (0.8.0). */
  | { kind: "specialMusic"; performer: string };

/** A string that is the same for two ItemRefs that name the same item. */
export function itemKey(item: ItemRef): string {
  switch (item.kind) {
    case "hymn":
      return `hymn:${item.number}`;
    case "passage":
      return `passage:${item.reference}|${item.bible ?? ""}`;
    case "song":
      return `song:${item.file}`;
    case "freeform":
      return `freeform:${item.file}`;
    case "writing":
      return `writing:${item.file}`;
    case "media":
    case "deck":
      return `${item.kind}:${item.path}`;
    case "sermon":
      return `sermon:${item.title}\n${item.speaker}`;
    case "offering":
      return `offering:${item.designation}`;
    case "specialMusic":
      return `specialMusic:${item.performer}`;
    case "defaultSlide":
    case "announcements":
      return item.kind;
  }
}

export interface Slide {
  label: string;
  section?: number;
  verseNumber?: number;
  content: OutputContent;
}

export interface Presentation {
  title: string;
  slides: Slide[];
  /** Why a Bible version's text isn't used and the KJV is shown instead. */
  notice?: string;
}

export interface NextView {
  label: string;
  content: OutputContent;
}

export interface LiveView {
  content: OutputContent;
  item: ItemRef | null;
  title: string | null;
  slide: number;
  slideCount: number;
  slideLabel: string | null;
  /** Id of the schedule entry the live item came from. */
  scheduleEntry: string | null;
  black: boolean;
  clear: boolean;
  next: NextView | null;
  /** Rehearsal mode: nothing goes to the sanctuary screen. */
  rehearsal: boolean;
  /** The message the speaker sees now. */
  speakerMessage: string;
  /** The screen's shape, for drawing the previews. */
  shape: ScreenShape;
}

export type LiveControl =
  | { kind: "black"; on: boolean }
  | { kind: "clear"; on: boolean }
  | { kind: "testPattern" }
  | { kind: "defaultBackground" };

export interface EntryOptions {
  transition?: Transition;
  background?: string;
  hideCredit?: boolean;
  /** Its own font, color, alignment and size. */
  textStyle?: TextStyle;
}

export interface ScheduleEntry {
  /** Empty for a new entry; the app gives it an id when saved. */
  id: string;
  label: string;
  item?: ItemRef;
  options?: EntryOptions;
}

export interface Schedule {
  format: string;
  formatVersion: number;
  title: string;
  date: string;
  template: string;
  entries: ScheduleEntry[];
}

export interface EntryView {
  id: string;
  description: string | null;
  problem: string | null;
  /** Its first slide, for the small picture beside it. */
  thumbnail: OutputContent | null;
}

/** Another computer that has the schedule open (its marker file). */
export interface OpenMarker {
  computerId: string;
  computerName: string;
  /** Local time on that computer, YYYY-MM-DD HH:MM. */
  openedAt: string;
}

export interface FileCheck {
  /** Path inside the library. */
  path: string;
  state: "present" | "notDownloaded" | "missing";
  /** Labels of the schedule entries that use it. */
  usedBy: string[];
}

export interface SyncCheck {
  alsoOpen: OpenMarker | null;
  files: FileCheck[];
}

export interface ScheduleView {
  file: string;
  template: boolean;
  schedule: Schedule;
  entries: EntryView[];
  sync: SyncCheck;
  /** The pack it came from, when a pack is open. */
  pack: PackView | null;
}

/** The pack open in the studio window. */
export interface PackView {
  /** The pack file's name, e.g. "2026-12-19 Sabbath.rspack". */
  name: string;
  /** Where the pack file is. */
  file: string;
  /** It has changes not saved in the pack file yet. */
  dirty: boolean;
}

/** What went into a pack. */
export interface PackReport {
  files: number;
  bytes: number;
  /** Files the schedule uses that could not be found, so are not in the pack. */
  missing: string[];
}

export interface ScheduleSummary {
  file: string;
  title: string;
  date: string;
}

export interface ScheduleList {
  schedules: ScheduleSummary[];
  templates: ScheduleSummary[];
  open: ScheduleView | null;
}

export type ContentKind = "defaultSlide" | "announcements" | "songs" | "bible" | "media" | "writings" | "sermon";

/** The announcements template (Settings → Slide template formats → Announcements). */
export interface AnnouncementLook {
  /** "list": typed announcements laid out by the app; "pages": freeform pages. */
  style: "list" | "pages";
  /** Where the announcements are laid out on the stage. */
  area: BoxPlace;
  font: FontChoice;
  /** #rrggbb */
  color: string;
  align: Align;
  vertical: Vertical;
  shadow: boolean;
  /** In px. A picture or QR code takes half the area's width. */
  textSize: number;
  /** Space between announcements, in px. */
  gap: number;
}

/** The sermon template (Settings → Slide template formats → Sermon). */
export interface SermonLook {
  style: "standard" | "freeform";
  title: TextPlace;
  speaker: TextPlace;
  showLogo: boolean;
  /** Show the default slide's heading where it puts it. Missing is off. */
  showHeading?: boolean;
  /** Show the default slide's wording where it puts it. Missing is off. */
  showWording?: boolean;
  /** Missing: the default slide's font. */
  font?: FontChoice;
  /** #rrggbb; empty or missing is the default slide's color. */
  color?: string;
  /** #rrggbb; empty or missing is the same as the title. */
  speakerColor?: string;
  titleBold: boolean;
  titleItalic: boolean;
  speakerBold: boolean;
  speakerItalic: boolean;
  /** Missing: follows the default slide. */
  shadow?: boolean;
  /** Missing: the season's photo. */
  background?: string;
}

/** One new-style announcement. */
export interface Announcement {
  id: string;
  /** Only in lists saved by the first 0.7.0 test build; the app moves it
   * into the text, in bold, when it reads the list. */
  title?: string;
  /** Rich text, usually starting with the announcement's name in bold. */
  text: string;
  /** A picture or QR code, relative to the library. */
  picture?: string;
}

export interface AnnouncementList {
  format?: string;
  formatVersion?: number;
  announcements: Announcement[];
}

/** What a row of the bulletin sheet fills (settings/auto-fill.json). */
export type FillKind =
  | "nothing"
  | "announcement"
  | "hymn"
  | "passage"
  | "sermonTitle"
  | "sermonSpeaker"
  | "offering"
  | "specialMusic";

export interface RowMapping {
  /** The row's name in the sheet's first column. */
  row: string;
  fill: FillKind;
  /** The schedule part it fills ("Opening hymn"); not for announcements. */
  part?: string;
}

/** Settings → Auto-compile, kept in the library: settings/auto-fill.json. */
export interface AutoFillSettings {
  on: boolean;
  /** The bulletin sheet's link. */
  sheet: string;
  /** A tab's name; empty for the tab the link opens on. */
  tab?: string;
  mappings: RowMapping[];
  /** Which newer suggestions the rows have had; kept as read. */
  suggested?: number;
}

export interface SheetRows {
  rows: RowMapping[];
  /** The weeks found in the sheet's first row, YYYY-MM-DD. */
  dates: string[];
}

export interface PartChange {
  entry: string;
  label: string;
  current?: ItemRef;
  /** Missing empties the part (a hymn number not in the hymnal). */
  item?: ItemRef;
  /** A part to add (an offering or special music the schedule lacks), at
   * this place once all added parts are in; `entry` is then empty. */
  insertAt?: number;
}

export interface FillPlan {
  parts: PartChange[];
  /** The week's announcements from the sheet; missing leaves them as they are. */
  announcements?: Announcement[];
  notes: string[];
}

/** How slides look: settings/look.json in the library. Paths are relative to the library. */
export interface Look {
  defaultSlide: {
    background?: string;
    logo?: string;
    /** Empty means the church name. */
    heading: string;
    wording: string[];
    font?: string;
    /** #rrggbb; empty or missing is white. */
    color?: string;
    layout?: DefaultLayout;
    shadow?: TextShadow;
    /** 0 to 100: how much the season's photo fades toward `behind`. */
    fade?: number;
    /** #rrggbb behind the photo; empty or missing is black. */
    behind?: string;
  };
  backgrounds: { songs?: string; bible?: string; announcements?: string; writings?: string };
  transitions: Record<ContentKind, Transition>;
  creditPlacement: CreditPlacement;
  textStyles: { songs: TextStyle; bible: TextStyle; announcements: TextStyle; writings: TextStyle };
  /** Show the hymn or song's name on its first slide. */
  songTitle: boolean;
  hymnNumber: NumberPlace;
  bibleReference: Spot;
  /** Where a reading's reference goes. */
  writingReference: Spot;
  /** Missing until changed: off, in #ff5c5c. */
  redLetters?: RedLetters;
  /** Filled in by the app when the look is read. */
  announcementLook: AnnouncementLook;
  sermonLook: SermonLook;
  /** The offering slide's format (0.8.0): "Offering" in the title's place
   * and what it is for in the speaker's. Its style is not used. */
  offeringLook: SermonLook;
  /** The special music slide's format (0.8.0), laid out the same way. */
  specialMusicLook: SermonLook;
  /** Where a Bible version's copyright line goes (0.10.0). */
  bibleCreditPlacement?: BibleCreditPlacement;
  /** The screen's shape (0.10.0); missing is 16:9. */
  screenShape?: ScreenShape;
}

/** An added song in the library's songs folder. */
export interface SongSummary {
  file: string;
  title: string;
}

export interface SongImport {
  added: string[];
  failed: { file: string; problem: string }[];
}

/** Where a Bible version's copyright line goes; it can't be turned off (0.10.0). */
export type BibleCreditPlacement = "first" | "last" | "every";
export type CreditPlacement = "first" | "last" | "off";

/** One song in the CCLI usage report. */
export interface CcliReportRow {
  title: string;
  ccliSongNumber: string;
  hymnNumber: number | null;
  timesUsed: number;
  dates: string[];
}

export type FilePurpose = "background" | "logo" | "font" | "picture";

/** What a library backup holds (Settings → Library → Back up library). */
/** What the studio picks after the app closed by surprise (0.10.0). */
export interface PickUp {
  item: ItemRef | null;
  entry: string | null;
  slide: number;
  message: string;
}

/** The automatic backups made before an update (0.10.0). */
export interface AutoBackups {
  folder: string;
  backups: string[];
}

export interface BackupReport {
  files: number;
  bytes: number;
  /** Library files that could not be read, so are not in the backup. */
  skipped: string[];
}

export interface ImportReport {
  added: number;
  updated: number;
  unchanged: number;
  failed: FileProblem[];
  warnings: FileProblem[];
}

export interface HymnSummary {
  number: number;
  title: string;
  file: string;
}

export interface Section {
  kind: string;
  number: number | null;
  label: string;
  lines: string[];
}

export interface Song {
  number: number | null;
  title: string;
  credits: {
    author: string | null;
    music: string | null;
    copyright: string | null;
    ccliSongNumber: string | null;
  };
  sections: Section[];
  warnings: string[];
}

export interface Verse {
  chapter: number;
  verse: number;
  text: string;
}

export interface Passage {
  reference: string;
  version: string;
  book: string;
  verses: Verse[];
}

/** One book in the Bible tab's browser; `verses[c - 1]` is chapter c's verse count. */
export interface BookOutline {
  name: string;
  verses: number[];
}

/** Where a passage lies: its book (0 is Genesis) and first and last verse. */
export interface BibleSpan {
  book: number;
  startChapter: number;
  startVerse: number;
  endChapter: number;
  endVerse: number;
}

export type MediaKind = "picture" | "video" | "deck" | "youtube";

/** A picture, video or guest's slides in the library's media folder. */
export interface MediaEntry {
  /** Path inside the library, e.g. "media/Baptism.mp4". */
  path: string;
  name: string;
  kind: MediaKind;
  pages?: number;
}

export interface MediaImport {
  added: string[];
  failed: { file: string; problem: string }[];
}

export type MediaControl =
  | { action: "play" }
  | { action: "pause" }
  | { action: "restart" }
  | { action: "volume"; percent: number }
  /** A YouTube video's captions. */
  | { action: "captions"; on: boolean }
  /** Go to this many seconds into the video. */
  | { action: "seek"; seconds: number };

/** How far a YouTube video on the sanctuary screen has got (from its player). */
export interface YoutubeState {
  time: number;
  duration: number;
  playing: boolean;
  ended: boolean;
  /** The operator's last press, which the player keeps to until the next
   * one, even while YouTube is still catching up (an ad, loading). */
  wanted: "play" | "pause" | null;
}

/** A YouTube player page's report, read from a window message; null if the
 * message isn't one. */
export function youtubeStateOf(data: unknown): YoutubeState | null {
  const d = data as Partial<YoutubeState> & { remnant?: string };
  if (!d || typeof d !== "object" || d.remnant !== "youtube-state") return null;
  const num = (v: unknown) => (typeof v === "number" && Number.isFinite(v) ? v : 0);
  return {
    time: num(d.time),
    duration: num(d.duration),
    playing: d.playing === true,
    ended: d.ended === true,
    wanted: d.wanted === "play" || d.wanted === "pause" ? d.wanted : null,
  };
}

/** Sent to both windows when the operator uses the video controls. */
export interface MediaEvent {
  control: MediaControl;
  volume: number;
}

export const api = {
  getOverview: () => invoke<Overview>("get_overview"),
  setSanctuaryDisplay: (display: SavedDisplay) => invoke<void>("set_sanctuary_display", { display }),
  openOutput: () => invoke<void>("open_output"),
  closeOutput: () => invoke<void>("close_output"),
  chooseLibrary: (path: string) =>
    invoke<{ outcome: "opened" | "createdHere" | "createdInside"; path: string }>("choose_library", { path }),
  saveChurchSettings: (settings: ChurchSettings) => invoke<void>("save_church_settings", { settings }),
  setCrashReports: (enabled: boolean) => invoke<void>("set_crash_reports", { enabled }),
  importHymnal: (path: string) => invoke<ImportReport>("import_hymnal", { path }),
  searchHymns: (query: string) => invoke<HymnSummary[]>("search_hymns", { query }),
  getHymn: (number: number) => invoke<Song>("get_hymn", { number }),
  /** The text of a hymn's file, for the hymn editor in Settings. */
  getHymnText: (number: number) => invoke<string>("get_hymn_text", { number }),
  /** Saves an edited hymn, or adds one with `isNew`; returns its file name. */
  saveHymn: (number: number, text: string, isNew: boolean) =>
    invoke<string>("save_hymn", { number, text, new: isNew }),
  deleteHymn: (number: number) => invoke<void>("delete_hymn", { number }),
  lookupBible: (reference: string) => invoke<Passage>("lookup_bible", { reference }),
  bibleOutline: () => invoke<BookOutline[]>("bible_outline"),
  locateBible: (reference: string) => invoke<BibleSpan>("locate_bible", { reference }),
  getPresentation: (item: ItemRef, scheduleEntry: string | null = null) =>
    invoke<Presentation>("get_presentation", { item, scheduleEntry }),
  goLive: (item: ItemRef, slide: number, scheduleEntry: string | null = null) =>
    invoke<LiveView>("go_live", { item, slide, scheduleEntry }),
  step: (forward: boolean) => invoke<LiveView>("step", { forward }),
  stepItem: (forward: boolean) => invoke<LiveView>("step_item", { forward }),
  goToVerse: (n: number) => invoke<LiveView>("go_to_verse", { n }),
  liveControl: (control: LiveControl) => invoke<LiveView>("live_control", { control }),
  getLiveView: () => invoke<LiveView>("get_live_view"),
  getLive: () => invoke<OutputContent>("get_live"),
  setRehearsal: (on: boolean) => invoke<LiveView>("set_rehearsal", { on }),
  getBibleSettings: () => invoke<BibleView>("get_bible_settings"),
  saveBibleKey: (key: string) => invoke<BibleView>("save_bible_key", { key }),
  testBibleKey: () => invoke<BibleView>("test_bible_key"),
  setDefaultBible: (bible: string | null) => invoke<BibleView>("set_default_bible", { bible }),
  setOfferedBibles: (offered: string[]) => invoke<BibleView>("set_offered_bibles", { offered }),
  /** Fetches a passage in a version and keeps it in the library (quick when already kept). */
  fetchPassage: (reference: string, bible: string) => invoke<void>("fetch_passage", { reference, bible }),
  getFeatures: () => invoke<Features>("get_features"),
  saveFeatures: (features: Features) => invoke<Features>("save_features", { features }),
  addLogNote: (note: string) => invoke<void>("add_log_note", { note }),
  serviceLogDays: () => invoke<string[]>("service_log_days"),
  getServiceLog: (date: string) => invoke<DayLog>("get_service_log", { date }),
  saveServiceLog: (date: string, path: string) => invoke<void>("save_service_log", { date, path }),
  sabbathCheck: () => invoke<CheckReport>("sabbath_check"),
  getSpeakerView: () => invoke<SpeakerView>("get_speaker_view"),
  getSpeaker: () => invoke<SpeakerInfo>("get_speaker"),
  setSpeaker: (settings: SpeakerSettings) => invoke<SpeakerInfo>("set_speaker", { settings }),
  setSpeakerMessage: (message: string) => invoke<void>("set_speaker_message", { message }),
  setWordsOnPhones: (on: boolean) => invoke<string | null>("set_words_on_phones", { on }),
  getWordsOnPhones: () => invoke<WordsInfo>("get_words_on_phones"),
  saveWordsQr: (path: string) => invoke<void>("save_words_qr", { path }),
  wordsQr: () => invoke<string>("words_qr"),
  getLook: () => invoke<Look>("get_look"),
  saveLook: (look: Look) => invoke<Look>("save_look", { look }),
  bringInFile: (path: string, purpose: FilePurpose) => invoke<string>("bring_in_file", { path, purpose }),
  removeFont: (path: string) => invoke<void>("remove_font", { path }),
  listSchedules: () => invoke<ScheduleList>("list_schedules"),
  newSchedule: (template: string | null, date: string, title: string | null = null) =>
    invoke<ScheduleView>("new_schedule", { template, date, title }),
  openSchedule: (file: string, template: boolean) => invoke<ScheduleView>("open_schedule", { file, template }),
  saveSchedule: (schedule: Schedule) => invoke<ScheduleView>("save_schedule", { schedule }),
  saveAsTemplate: (title: string) => invoke<ScheduleSummary>("save_as_template", { title }),
  duplicateTemplate: (file: string, title: string) => invoke<ScheduleSummary>("duplicate_template", { file, title }),
  renameTemplate: (file: string, title: string) => invoke<ScheduleSummary>("rename_template", { file, title }),
  renameSchedule: (file: string, title: string) => invoke<ScheduleSummary>("rename_schedule", { file, title }),
  deleteTemplate: (file: string) => invoke<void>("delete_template", { file }),
  deleteSchedule: (file: string) => invoke<void>("delete_schedule", { file }),
  /** The schedules and templates that use an item, by name. */
  itemUses: (item: ItemRef) => invoke<string[]>("item_uses", { item }),
  closeSchedule: () => invoke<void>("close_schedule"),
  getSchedule: () => invoke<ScheduleView | null>("get_schedule"),
  downloadFiles: () => invoke<number>("download_files"),
  /** Saves the open schedule and every file it uses as one pack file. */
  packSchedule: (dest: string) => invoke<PackReport>("pack_schedule", { dest }),
  /** Opens a pack and shows its schedule; the library is not touched. */
  openPack: (path: string) => invoke<ScheduleView>("open_pack", { path }),
  /** Saves the open pack to its own file, or to `dest` (Save as). */
  savePack: (dest: string | null = null) => invoke<PackView>("save_pack", { dest }),
  closePack: () => invoke<void>("close_pack"),
  /** Quits after the question about the pack's changes was answered. */
  quitApp: () => invoke<void>("quit_app"),
  /** `serviceLog` adds today's service log at the end (the operator ticks it). */
  saveProblemReport: (path: string, serviceLog = false) => invoke<void>("save_problem_report", { path, serviceLog }),
  /** Asks GitHub for a newer version; null when this is the newest or GitHub can't be reached. */
  checkForUpdate: () => invoke<NewVersion | null>("check_for_update"),
  /** Opens the download page of the newer version found by the last check. */
  openUpdatePage: () => invoke<void>("open_update_page"),
  /** Saves a sample hymn file, to show the hymn file format. */
  saveSampleHymn: (path: string) => invoke<void>("save_sample_hymn", { path }),
  backupLibrary: (path: string) => invoke<BackupReport>("backup_library", { path }),
  /** After a surprise close: what to pick again; given once, then null. */
  takePickUp: () => invoke<PickUp | null>("take_pick_up"),
  getAutoBackups: () => invoke<AutoBackups>("get_auto_backups"),
  /** Opens the folder of automatic backups in Finder or File Explorer. */
  showAutoBackups: () => invoke<void>("show_auto_backups"),
  openProblemPage: () => invoke<void>("open_problem_page"),
  openGuidesPage: () => invoke<void>("open_guides_page"),
  openBulletinTemplate: () => invoke<void>("open_bulletin_template"),
  noteStudioProblem: (part: string, problem: string) => invoke<void>("note_studio_problem", { part, problem }),
  /** `reload` reads the songs folder again first (when the Songs tab opens). */
  searchSongs: (query: string, reload = false) => invoke<SongSummary[]>("search_songs", { query, reload }),
  getSongText: (file: string) => invoke<string>("get_song_text", { file }),
  saveSong: (file: string | null, text: string) => invoke<string>("save_song", { file, text }),
  addSongFiles: (paths: string[]) => invoke<SongImport>("add_song_files", { paths }),
  /** The announcement pages: a freeform set kept in the announcements folder. */
  getAnnouncements: () => invoke<FreeformSet>("get_announcements"),
  saveAnnouncements: (pages: FreeformSet) => invoke<void>("save_announcements", { pages }),
  /** The new-style announcements (they start from the pages when none are saved yet). */
  getAnnouncementList: () => invoke<AnnouncementList>("get_announcement_list"),
  saveAnnouncementList: (list: AnnouncementList) => invoke<void>("save_announcement_list", { list }),
  getAutoFill: () => invoke<AutoFillSettings>("get_auto_fill"),
  saveAutoFill: (settings: AutoFillSettings) => invoke<void>("save_auto_fill", { settings }),
  readAutoFillSheet: (settings: AutoFillSettings) => invoke<SheetRows>("read_auto_fill_sheet", { settings }),
  autoFillPlan: (schedule: Schedule) => invoke<FillPlan>("auto_fill_plan", { schedule }),
  /** The freeform sermon template, or one to start from. */
  getSermonTemplate: () => invoke<FreeformSet>("get_sermon_template"),
  saveSermonTemplate: (set: FreeformSet) => invoke<void>("save_sermon_template", { set }),
  /** The sermon slide as `look` would make it, ready to draw. */
  sermonPreview: (look: Look, title: string, speaker: string) => invoke<OutputContent>("sermon_preview", { look, title, speaker }),
  /** An offering or special music slide as `look` would lay it out (0.8.0). */
  titledPreview: (look: Look, item: ItemRef) => invoke<OutputContent>("titled_preview", { look, item }),
  /** The first typed-announcement slide as `look` would lay it out (made-up announcements while there are none). */
  announcementPreview: (look: Look) => invoke<OutputContent>("announcement_preview", { look }),
  listMedia: () => invoke<MediaEntry[]>("list_media"),
  /** Deletes a picture, video, YouTube link or slides, and takes it out of schedules and templates. */
  deleteMedia: (path: string) => invoke<void>("delete_media", { path }),
  listFreeform: () => invoke<FreeformSummary[]>("list_freeform"),
  getFreeform: (file: string) => invoke<FreeformSet>("get_freeform", { file }),
  /** A page showing just the default slide, with full paths, for the editor. */
  defaultSlidePage: () => invoke<FreeformPage>("default_slide_page"),
  /** Titles of freeform sets (and "Announcements") that use this library file. */
  freeformUses: (path: string) => invoke<string[]>("freeform_uses", { path }),
  saveFreeform: (file: string, set: FreeformSet) => invoke<void>("save_freeform", { file, set }),
  createFreeform: (title: string) => invoke<FreeformSummary>("create_freeform", { title }),
  duplicateFreeform: (file: string, title: string) => invoke<FreeformSummary>("duplicate_freeform", { file, title }),
  renameFreeform: (file: string, title: string) => invoke<FreeformSummary>("rename_freeform", { file, title }),
  deleteFreeform: (file: string) => invoke<void>("delete_freeform", { file }),
  getRemote: () => invoke<RemoteInfo>("get_remote"),
  setRemote: (on: boolean, port: number) => invoke<RemoteInfo>("set_remote", { on, port }),
  newRemotePin: () => invoke<RemoteInfo>("new_remote_pin"),
  /** The QR code that opens the remote page with the PIN, as an SVG picture. */
  remoteQr: () => invoke<string>("remote_qr"),
  /** Saves that QR code as a PNG picture. */
  saveRemoteQr: (path: string) => invoke<void>("save_remote_qr", { path }),
  listWritings: () => invoke<WritingSummary[]>("list_writings"),
  writingBooks: () => invoke<string[]>("writing_books"),
  /** A passage as text, each paragraph ending with {Book page.paragraph}. */
  getWritingText: (file: string) => invoke<string>("get_writing_text", { file }),
  /** Saves pasted text as a new passage (file null) or over `file`. */
  /** Opens the look-up page set in Settings in the web browser. */
  openReadingsLookup: () => invoke<void>("open_readings_lookup"),
  /** `paragraphs` is the paragraph box as typed: "3", "1-5" or "1, 3, 5". */
  saveWriting: (file: string | null, text: string, book: string, page: number, paragraphs: string) =>
    invoke<WritingSummary>("save_writing", { file, text, book, page, paragraphs }),
  deleteWriting: (file: string) => invoke<void>("delete_writing", { file }),
  addMediaFiles: (paths: string[]) => invoke<MediaImport>("add_media_files", { paths }),
  /** Saves a YouTube link in media/; returns its path in the library. */
  addYoutubeLink: (name: string, url: string) => invoke<string>("add_youtube_link", { name, url }),
  /** The link in a saved YouTube link (media/<name>.youtube). */
  readYoutubeLink: (path: string) => invoke<string>("read_youtube_link", { path }),
  readPdf: (path: string) => invoke<ArrayBuffer>("read_pdf", { path }),
  startDeck: () => invoke<string>("start_deck"),
  addDeckPage: (folder: string, page: number, png: Uint8Array) =>
    invoke<void>("add_deck_page", png, { headers: { "deck-folder": folder, "deck-page": String(page) } }),
  finishDeck: (folder: string, name: string) => invoke<string>("finish_deck", { folder, name }),
  cancelDeck: (folder: string) => invoke<void>("cancel_deck", { folder }),
  mediaControl: (control: MediaControl) => invoke<number>("media_control", { control }),
  getMediaVolume: () => invoke<number>("get_media_volume"),
  ccliReport: (from: string, to: string) => invoke<CcliReportRow[]>("ccli_report", { from, to }),
  saveCcliReport: (from: string, to: string, path: string) =>
    invoke<void>("save_ccli_report", { from, to, path }),
};

/** Turns an error from invoke into a sentence to show. */
export function errorText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
}
