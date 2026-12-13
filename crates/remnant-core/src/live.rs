//! What is live on the sanctuary screen, and what Next and Previous do.
//!
//! The operator sends an item (a hymn, a passage…) to the screen, either
//! from the order of service or on the fly. [`LiveState`] remembers that
//! item, its slides and which slide is showing, so Next and Previous can step
//! through the slides and on into the next or previous item of the schedule.
//!
//! Black and Clear text are toggles on top of whatever is live: turning
//! them off shows the same slide again.

use serde::{Deserialize, Serialize};

use crate::items::ItemRef;
use crate::output::OutputContent;
use crate::schedule::ScheduleEntry;
use crate::slides::Presentation;

/// The item on the screen and where we are in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveItem {
    pub item: ItemRef,
    pub presentation: Presentation,
    pub slide: usize,
    /// The id of the schedule entry this came from, if it came from the
    /// schedule. Items shown on the fly have none, and Next stops at their
    /// last slide. An id (not a position) is kept, so the operator can
    /// reorder the schedule during the service.
    pub schedule_entry: Option<String>,
}

impl LiveItem {
    pub fn content(&self) -> Option<&OutputContent> {
        self.presentation.slides.get(self.slide).map(|s| &s.content)
    }
}

/// Where a step (Next or Previous) leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Another slide of the live item.
    Slide(usize),
    /// The first (Next) or last (Previous) slide of another schedule entry.
    ScheduleItem { index: usize, last_slide: bool },
    /// Nothing more in that direction.
    End,
}

/// What the sanctuary screen shows, and why.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveState {
    pub item: Option<LiveItem>,
    /// Something shown outside any item, such as the test picture.
    pub other: Option<OutputContent>,
    /// Black screen is on.
    pub black: bool,
    /// Clear text is on: the background stays, the words go.
    pub clear: bool,
}

impl LiveState {
    /// What the sanctuary screen should show now.
    pub fn content(&self) -> OutputContent {
        if self.black {
            return OutputContent::Black;
        }
        let base = match (&self.other, &self.item) {
            (Some(other), _) => other.clone(),
            (None, Some(item)) => item.content().cloned().unwrap_or_default(),
            (None, None) => OutputContent::Black,
        };
        if self.clear {
            base.without_text()
        } else {
            base
        }
    }

    /// Puts an item on the screen. Black and Clear are turned off, because
    /// the operator just asked for something to be seen.
    pub fn go(
        &mut self,
        item: ItemRef,
        presentation: Presentation,
        slide: usize,
        schedule_entry: Option<String>,
    ) {
        let slide = slide.min(presentation.slides.len().saturating_sub(1));
        self.item = Some(LiveItem {
            item,
            presentation,
            slide,
            schedule_entry,
        });
        self.other = None;
        self.black = false;
        self.clear = false;
    }

    /// Shows something that is not an item (the test picture).
    pub fn show_other(&mut self, content: OutputContent) {
        self.other = Some(content);
        self.black = false;
        self.clear = false;
    }

    /// Where the live item sits in `schedule`, if it came from it.
    pub fn schedule_index(&self, schedule: &[ScheduleEntry]) -> Option<usize> {
        let id = self.item.as_ref()?.schedule_entry.as_ref()?;
        schedule.iter().position(|e| &e.id == id)
    }

    /// Where Next (`forward`) or Previous leads. Entries with nothing to
    /// show (an empty slot from the template, or "Prayer") are skipped.
    pub fn step_target(&self, forward: bool, schedule: &[ScheduleEntry]) -> Step {
        let Some(live) = &self.item else {
            // Nothing live: Next starts the schedule.
            return if forward {
                first_entry(schedule, 0, true)
                    .map(|index| Step::ScheduleItem {
                        index,
                        last_slide: false,
                    })
                    .unwrap_or(Step::End)
            } else {
                Step::End
            };
        };
        let count = live.presentation.slides.len();
        if forward && live.slide + 1 < count {
            return Step::Slide(live.slide + 1);
        }
        if !forward && live.slide > 0 {
            return Step::Slide(live.slide - 1);
        }
        let Some(at) = self.schedule_index(schedule) else {
            return Step::End;
        };
        let found = if forward {
            first_entry(schedule, at + 1, true)
        } else {
            at.checked_sub(1)
                .and_then(|from| first_entry(schedule, from, false))
        };
        match found {
            Some(index) => Step::ScheduleItem {
                index,
                last_slide: !forward,
            },
            None => Step::End,
        }
    }

    /// Where "next item" (Shift+Right) or "previous item" (Shift+Left)
    /// leads: the first slide of the next or previous schedule entry that
    /// has something to show. With nothing from the schedule live, it starts
    /// at the top (or bottom).
    pub fn item_step_target(&self, forward: bool, schedule: &[ScheduleEntry]) -> Option<usize> {
        match self.schedule_index(schedule) {
            Some(at) if forward => first_entry(schedule, at + 1, true),
            Some(at) => at
                .checked_sub(1)
                .and_then(|f| first_entry(schedule, f, false)),
            None if forward => first_entry(schedule, 0, true),
            None => schedule
                .len()
                .checked_sub(1)
                .and_then(|f| first_entry(schedule, f, false)),
        }
    }
}

/// The first schedule entry with something to show, searching from `from`
/// forwards or backwards.
fn first_entry(schedule: &[ScheduleEntry], from: usize, forward: bool) -> Option<usize> {
    if forward {
        (from..schedule.len()).find(|&i| schedule[i].item.is_some())
    } else {
        (0..=from.min(schedule.len().checked_sub(1)?))
            .rev()
            .find(|&i| schedule[i].item.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::SlideLine;
    use crate::slides::Slide;

    fn pres(n: usize) -> Presentation {
        Presentation {
            title: "t".into(),
            slides: (0..n)
                .map(|i| Slide {
                    label: format!("s{i}"),
                    section: None,
                    verse_number: None,
                    content: OutputContent::Text {
                        lines: vec![SlideLine::plain(format!("line {i}"))],
                        size: 60,
                        corner: Some("7".into()),
                        footer: None,
                        credit: None,
                        heading: None,
                        style: Default::default(),
                        text_look: Default::default(),
                    },
                })
                .collect(),
        }
    }

    fn entry(id: &str, n: Option<u32>) -> ScheduleEntry {
        let mut e = ScheduleEntry::new("x", n.map(|number| ItemRef::Hymn { number }));
        e.id = id.into();
        e
    }

    #[test]
    fn starts_black() {
        assert_eq!(LiveState::default().content(), OutputContent::Black);
    }

    #[test]
    fn steps_through_slides_then_schedule() {
        let schedule = vec![entry("a", Some(1)), entry("b", None), entry("c", Some(2))];
        let mut live = LiveState::default();
        assert_eq!(
            live.step_target(true, &schedule),
            Step::ScheduleItem {
                index: 0,
                last_slide: false
            }
        );
        live.go(ItemRef::Hymn { number: 1 }, pres(2), 0, Some("a".into()));
        assert_eq!(live.step_target(true, &schedule), Step::Slide(1));
        assert_eq!(live.step_target(false, &schedule), Step::End);
        live.go(ItemRef::Hymn { number: 1 }, pres(2), 1, Some("a".into()));
        // The empty slot at 1 is skipped.
        assert_eq!(
            live.step_target(true, &schedule),
            Step::ScheduleItem {
                index: 2,
                last_slide: false
            }
        );
        live.go(ItemRef::Hymn { number: 2 }, pres(3), 0, Some("c".into()));
        assert_eq!(
            live.step_target(false, &schedule),
            Step::ScheduleItem {
                index: 0,
                last_slide: true
            }
        );
        live.go(ItemRef::Hymn { number: 2 }, pres(3), 2, Some("c".into()));
        assert_eq!(live.step_target(true, &schedule), Step::End);
    }

    #[test]
    fn follows_the_entry_when_the_schedule_is_reordered() {
        let mut schedule = vec![
            entry("a", Some(1)),
            entry("b", Some(2)),
            entry("c", Some(3)),
        ];
        let mut live = LiveState::default();
        live.go(ItemRef::Hymn { number: 1 }, pres(1), 0, Some("a".into()));
        // Move "a" to the end during the service: Next now ends.
        let a = schedule.remove(0);
        schedule.push(a);
        assert_eq!(live.schedule_index(&schedule), Some(2));
        assert_eq!(live.step_target(true, &schedule), Step::End);
        // Removing it entirely means it is no longer in the schedule.
        schedule.pop();
        assert_eq!(live.schedule_index(&schedule), None);
        assert_eq!(live.step_target(true, &schedule), Step::End);
    }

    #[test]
    fn next_and_previous_item() {
        let schedule = vec![entry("a", Some(1)), entry("b", None), entry("c", Some(2))];
        let mut live = LiveState::default();
        assert_eq!(live.item_step_target(true, &schedule), Some(0));
        assert_eq!(live.item_step_target(false, &schedule), Some(2));
        live.go(ItemRef::Hymn { number: 1 }, pres(3), 1, Some("a".into()));
        assert_eq!(live.item_step_target(true, &schedule), Some(2));
        assert_eq!(live.item_step_target(false, &schedule), None);
        live.go(ItemRef::Hymn { number: 2 }, pres(3), 1, Some("c".into()));
        assert_eq!(live.item_step_target(false, &schedule), Some(0));
        assert_eq!(live.item_step_target(true, &schedule), None);
    }

    #[test]
    fn on_the_fly_items_stop_at_their_ends() {
        let schedule = vec![entry("a", Some(1)), entry("b", Some(2))];
        let mut live = LiveState::default();
        live.go(ItemRef::Hymn { number: 9 }, pres(1), 0, None);
        assert_eq!(live.step_target(true, &schedule), Step::End);
        assert_eq!(live.step_target(false, &schedule), Step::End);
    }

    #[test]
    fn black_and_clear_sit_on_top() {
        let mut live = LiveState::default();
        live.go(ItemRef::Hymn { number: 1 }, pres(2), 1, None);
        let slide = live.content();
        live.black = true;
        assert_eq!(live.content(), OutputContent::Black);
        live.black = false;
        live.clear = true;
        let OutputContent::Text { lines, corner, .. } = live.content() else {
            panic!()
        };
        assert!(lines.is_empty());
        assert_eq!(corner, None);
        live.clear = false;
        assert_eq!(live.content(), slide);
        // Sending something new turns both off.
        live.black = true;
        live.clear = true;
        live.go(ItemRef::Hymn { number: 1 }, pres(2), 0, None);
        assert!(!live.black && !live.clear);
    }

    #[test]
    fn slide_index_is_kept_in_range() {
        let mut live = LiveState::default();
        live.go(ItemRef::Hymn { number: 1 }, pres(2), 99, None);
        assert_eq!(live.item.unwrap().slide, 1);
    }
}
