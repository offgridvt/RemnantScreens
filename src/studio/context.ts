// State shared by every part of the studio window, and the actions that
// change what is live. Only these actions change the sanctuary screen, and
// only when the operator asks.

import {
  api,
  errorText,
  itemKey,
  type ItemRef,
  type LiveControl,
  type LiveView,
  type Overview,
  type Presentation,
  type Schedule,
  type ScheduleView,
} from "../shared/api";
import { noteProblem } from "./problems";

/** The item picked in the library (or schedule), not yet live. */
export interface Selection {
  item: ItemRef;
  presentation: Presentation;
  slide: number;
  /** Id of the schedule entry, when the item was picked in the order of service. */
  scheduleEntry: string | null;
}

type Listener = () => void;

class Context {
  overview: Overview | null = null;
  live: LiveView | null = null;
  /** `live` as JSON, to tell when a new view is the same as the one drawn. */
  private liveKey = "";
  selection: Selection | null = null;
  /** The open schedule or template, or null. */
  schedule: ScheduleView | null = null;
  private listeners: Listener[] = [];
  private messageEl: HTMLElement | null = null;

  /** Called whenever shared state changes, so views can redraw. */
  onChange(listener: Listener) {
    this.listeners.push(listener);
  }

  changed() {
    // One part that can't be drawn mustn't stop the others.
    for (const l of this.listeners) {
      try {
        l();
      } catch (e) {
        noteProblem("The studio", e);
      }
    }
  }

  setMessageElement(el: HTMLElement) {
    this.messageEl = el;
  }

  say(text: string, kind: "ok" | "error" = "ok") {
    if (!this.messageEl) return;
    this.messageEl.textContent = text;
    this.messageEl.className = `message ${kind}`;
  }

  fail(e: unknown) {
    this.say(errorText(e), "error");
  }

  async refresh() {
    try {
      this.overview = await api.getOverview();
      this.live = this.overview.live;
      this.liveKey = JSON.stringify(this.live);
    } catch (e) {
      this.fail(e);
    }
    this.changed();
  }

  /** Picks an item to look at (it does not go live). */
  async select(item: ItemRef, slide = 0, scheduleEntry: string | null = null) {
    try {
      // A passage in a version from API.Bible is fetched and kept first
      // (quick when it is kept already). If that fails, the slides show
      // the KJV and the notice says why.
      let fetchProblem: unknown = null;
      if (item.kind === "passage" && item.bible) {
        await api.fetchPassage(item.reference, item.bible).catch((e) => (fetchProblem = e));
      }
      const presentation = await api.getPresentation(item, scheduleEntry);
      this.selection = { item, presentation, slide, scheduleEntry };
      if (presentation.notice) this.say(fetchProblem ? `${presentation.notice} (${errorText(fetchProblem)})` : presentation.notice, "error");
    } catch (e) {
      this.selection = null;
      this.fail(e);
    }
    this.changed();
  }

  selectSlide(slide: number) {
    if (!this.selection) return;
    this.selection.slide = Math.max(0, Math.min(slide, this.selection.presentation.slides.length - 1));
    this.changed();
  }

  private afterLive(view: LiveView) {
    if (view.rehearsal) {
      this.say("Rehearsal mode: this shows in the studio only, not on the sanctuary screen.");
    } else if (!this.overview?.sanctuary.showing) {
      this.say("Sent. The sanctuary output is off, so only the preview shows it.");
    } else {
      this.say("");
    }
    this.setLive(view);
  }

  /**
   * Keeps what is live and redraws, unless it is the same as what is drawn
   * already. Each change reaches the window twice, as the command's answer
   * and as the "live-changed" event (which also brings changes made from
   * the remote), so this draws once per press of Next instead of twice.
   */
  private setLive(view: LiveView) {
    const key = JSON.stringify(view);
    if (this.live && key === this.liveKey) return;
    this.live = view;
    this.liveKey = key;
    this.changed();
  }

  /** Sends an item to the sanctuary screen. */
  async goLive(item: ItemRef, slide = 0, scheduleEntry: string | null = null) {
    try {
      this.afterLive(await api.goLive(item, slide, scheduleEntry));
    } catch (e) {
      this.fail(e);
    }
  }

  /** Sends the default slide (D, or the toolbar button). */
  async goDefaultSlide() {
    await this.goLive({ kind: "defaultSlide" });
  }

  /** Sends the selected item and slide (Enter). */
  async goLiveWithSelection() {
    const s = this.selection;
    if (!s) {
      this.say("Pick a hymn, passage or other item first.");
      return;
    }
    await this.goLive(s.item, s.slide, s.scheduleEntry);
  }

  async step(forward: boolean) {
    try {
      this.afterLive(await api.step(forward));
    } catch (e) {
      this.fail(e);
    }
  }

  /** Next or previous item in the schedule (Shift+Right, Shift+Left). */
  async stepItem(forward: boolean) {
    if (!this.schedule) {
      this.say("Open a schedule to move between items.");
      return;
    }
    try {
      this.afterLive(await api.stepItem(forward));
    } catch (e) {
      this.fail(e);
    }
  }

  setSchedule(view: ScheduleView | null) {
    this.schedule = view;
    this.changed();
  }

  /** Reads the open schedule's descriptions again (after a song or the
   * announcements changed). */
  async reloadSchedule() {
    if (!this.schedule) return;
    try {
      this.schedule = await api.getSchedule();
    } catch (e) {
      this.fail(e);
    }
    this.changed();
  }

  /** Saves an edited copy of the open schedule (every edit saves at once). */
  async saveSchedule(schedule: Schedule) {
    try {
      this.schedule = await api.saveSchedule(schedule);
    } catch (e) {
      this.fail(e);
    }
    this.changed();
  }

  async goToVerse(n: number) {
    try {
      this.afterLive(await api.goToVerse(n));
    } catch (e) {
      this.fail(e);
    }
  }

  async control(control: LiveControl) {
    try {
      this.afterLive(await api.liveControl(control));
    } catch (e) {
      this.fail(e);
    }
  }

  /** Called when the backend says live changed (e.g. from another window). */
  liveChanged(view: LiveView) {
    this.setLive(view);
  }
}

export const ctx = new Context();

/** True if `item` is the same item as the live one. */
export function isLiveItem(item: ItemRef | null | undefined): boolean {
  const live = ctx.live?.item;
  return !!item && !!live && itemKey(live) === itemKey(item);
}
