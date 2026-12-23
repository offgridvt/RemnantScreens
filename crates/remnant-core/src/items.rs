//! Items: the things the operator can put on the sanctuary screen.
//!
//! An [`ItemRef`] names an item without holding its content, so it can be
//! saved in a schedule file and looked up again on another computer. Paths
//! inside an `ItemRef` are relative to the library folder.

use serde::{Deserialize, Serialize};

use crate::look::ContentKind;

/// What an item is. Saved in schedule files, so only add variants; never
/// rename one (see `docs/FILE-FORMATS.md`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ItemRef {
    /// The default slide: the seasonal photo with the church's overlay.
    DefaultSlide,
    /// A hymn from the church's imported hymnal, by number.
    Hymn { number: u32 },
    /// A Bible passage, e.g. "John 3:16-18". `bible` is the API.Bible id of
    /// the version (since 0.10.0); with none it is the built-in KJV, as in
    /// every schedule saved before.
    Passage {
        reference: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bible: Option<String>,
    },
    /// An added song, by its file name in the library's `songs/` folder.
    Song { file: String },
    /// The announcement pages (`announcements/announcements.rsfree`).
    Announcements,
    /// A picture or video in the library, e.g. `media/Baptism.mp4`.
    Media { path: String },
    /// A guest's slides: a folder of page pictures, e.g. `media/Guest talk`.
    Deck { path: String },
    /// The operator's own freeform slides, by file name in the library's
    /// `freeform/` folder, e.g. `Baptism.rsfree`.
    Freeform { file: String },
    /// A reading (a passage from a book), by file name in the
    /// library's `writings/` folder.
    Writing { file: String },
    /// The sermon title and speaker, on the sermon template from Settings
    /// (see [`crate::sermon`]). Typed into the schedule part.
    Sermon {
        #[serde(default)]
        title: String,
        #[serde(default)]
        speaker: String,
    },
    /// The offering (0.8.0): "Offering" and what the offering is for, on
    /// the default slide as Settings → Slide template formats → Offering
    /// places them (see [`ItemRef::titled_words`]). Typed into the schedule part, or filled
    /// from the bulletin sheet.
    Offering {
        #[serde(default)]
        designation: String,
    },
    /// Special music (0.8.0): "Special Music" and who is singing or
    /// playing, laid out as Settings → Slide template formats → Special
    /// music says.
    SpecialMusic {
        #[serde(default)]
        performer: String,
    },
}

/// The heading on an offering's slide.
pub const OFFERING_TITLE: &str = "Offering";
/// The heading on a special music slide.
pub const SPECIAL_MUSIC_TITLE: &str = "Special Music";

impl ItemRef {
    /// Which background and transition the item uses.
    pub fn content_kind(&self) -> ContentKind {
        match self {
            ItemRef::DefaultSlide => ContentKind::DefaultSlide,
            ItemRef::Hymn { .. } => ContentKind::Songs,
            ItemRef::Passage { .. } => ContentKind::Bible,
            ItemRef::Song { .. } => ContentKind::Songs,
            ItemRef::Announcements => ContentKind::Announcements,
            ItemRef::Media { .. } | ItemRef::Deck { .. } | ItemRef::Freeform { .. } => {
                ContentKind::Media
            }
            ItemRef::Writing { .. } => ContentKind::Writings,
            ItemRef::Sermon { .. } => ContentKind::Sermon,
            // The default slide with other words: its photo, fade and
            // transition.
            ItemRef::Offering { .. } | ItemRef::SpecialMusic { .. } => ContentKind::DefaultSlide,
        }
    }

    /// The format an offering or special music slide is laid out with, from
    /// Settings → Slide template formats.
    pub fn titled_look<'a>(
        &self,
        look: &'a crate::look::Look,
    ) -> Option<&'a crate::look::SermonLook> {
        match self {
            ItemRef::Offering { .. } => Some(&look.offering_look),
            ItemRef::SpecialMusic { .. } => Some(&look.special_music_look),
            _ => None,
        }
    }

    /// For an item shown as the default slide with its own words, the
    /// heading and the line under it (empty when there is none yet).
    pub fn titled_words(&self) -> Option<(&'static str, &str)> {
        match self {
            ItemRef::Offering { designation } => Some((OFFERING_TITLE, designation.trim())),
            ItemRef::SpecialMusic { performer } => Some((SPECIAL_MUSIC_TITLE, performer.trim())),
            _ => None,
        }
    }

    /// A short description for the operator, without loading anything.
    pub fn describe(&self) -> String {
        match self {
            ItemRef::DefaultSlide => "Default slide".to_string(),
            ItemRef::Hymn { number } => format!("Hymn {number}"),
            ItemRef::Passage { reference, .. } => reference.clone(),
            ItemRef::Song { file } => file.strip_suffix(".txt").unwrap_or(file).to_string(),
            ItemRef::Announcements => "Announcements".to_string(),
            ItemRef::Media { path } => {
                let name = path.rsplit('/').next().unwrap_or(path);
                name.rsplit_once('.')
                    .map_or(name, |(stem, _)| stem)
                    .to_string()
            }
            ItemRef::Deck { path } => path.rsplit('/').next().unwrap_or(path).to_string(),
            ItemRef::Freeform { file } => file
                .strip_suffix(&format!(".{}", crate::freeform::EXTENSION))
                .unwrap_or(file)
                .to_string(),
            ItemRef::Writing { file } => file
                .strip_suffix(&format!(".{}", crate::writings::EXTENSION))
                .unwrap_or(file)
                .to_string(),
            ItemRef::Sermon { title, .. } => {
                if title.trim().is_empty() {
                    "Sermon".to_string()
                } else {
                    title.trim().to_string()
                }
            }
            ItemRef::Offering { .. } | ItemRef::SpecialMusic { .. } => {
                let (title, line) = self.titled_words().unwrap_or_default();
                if line.is_empty() {
                    title.to_string()
                } else {
                    format!("{title}: {line}")
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sermon_is_saved_with_its_title_and_speaker() {
        let item = ItemRef::Sermon {
            title: "Living hope".into(),
            speaker: "Pastor Jones".into(),
        };
        let json = serde_json::to_string(&item).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"sermon","title":"Living hope","speaker":"Pastor Jones"}"#
        );
        assert_eq!(serde_json::from_str::<ItemRef>(&json).unwrap(), item);
        assert_eq!(item.describe(), "Living hope");
        let empty: ItemRef = serde_json::from_str(r#"{"kind":"sermon"}"#).unwrap();
        assert_eq!(empty.describe(), "Sermon");
        assert_eq!(empty.content_kind(), ContentKind::Sermon);
    }

    #[test]
    fn offering_and_special_music_are_saved_with_their_line() {
        let offering = ItemRef::Offering {
            designation: "Local Church Budget".into(),
        };
        let json = serde_json::to_string(&offering).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"offering","designation":"Local Church Budget"}"#
        );
        assert_eq!(serde_json::from_str::<ItemRef>(&json).unwrap(), offering);
        assert_eq!(offering.describe(), "Offering: Local Church Budget");
        assert_eq!(
            offering.titled_words(),
            Some(("Offering", "Local Church Budget"))
        );
        assert_eq!(offering.content_kind(), ContentKind::DefaultSlide);

        let music = ItemRef::SpecialMusic {
            performer: " The Example Trio ".into(),
        };
        let json = serde_json::to_string(&music).unwrap();
        assert_eq!(
            json,
            r#"{"kind":"specialMusic","performer":" The Example Trio "}"#
        );
        assert_eq!(music.describe(), "Special Music: The Example Trio");
        assert_eq!(music.content_kind(), ContentKind::DefaultSlide);

        // Empty ones, as an older or hand-edited file may have them.
        let empty: ItemRef = serde_json::from_str(r#"{"kind":"offering"}"#).unwrap();
        assert_eq!(empty.describe(), "Offering");
        assert_eq!(empty.titled_words(), Some(("Offering", "")));
        let empty: ItemRef = serde_json::from_str(r#"{"kind":"specialMusic"}"#).unwrap();
        assert_eq!(empty.describe(), "Special Music");
        assert_eq!(ItemRef::DefaultSlide.titled_words(), None);
    }

    #[test]
    fn saved_as_tagged_json() {
        let json = serde_json::to_string(&ItemRef::Hymn { number: 73 }).unwrap();
        assert_eq!(json, r#"{"kind":"hymn","number":73}"#);
        let back: ItemRef =
            serde_json::from_str(r#"{"kind":"passage","reference":"Ps 23"}"#).unwrap();
        assert_eq!(
            back,
            ItemRef::Passage {
                reference: "Ps 23".into(),
                bible: None,
            }
        );
        let json = serde_json::to_string(&ItemRef::Song {
            file: "Special.txt".into(),
        })
        .unwrap();
        assert_eq!(json, r#"{"kind":"song","file":"Special.txt"}"#);
        let json = serde_json::to_string(&ItemRef::Announcements).unwrap();
        assert_eq!(json, r#"{"kind":"announcements"}"#);
        let media = ItemRef::Media {
            path: "media/Baptism.mp4".into(),
        };
        assert_eq!(
            serde_json::to_string(&media).unwrap(),
            r#"{"kind":"media","path":"media/Baptism.mp4"}"#
        );
        assert_eq!(media.describe(), "Baptism");
        let deck = ItemRef::Deck {
            path: "media/Guest talk".into(),
        };
        assert_eq!(
            serde_json::to_string(&deck).unwrap(),
            r#"{"kind":"deck","path":"media/Guest talk"}"#
        );
        assert_eq!(deck.describe(), "Guest talk");
        let free = ItemRef::Freeform {
            file: "Baptism.rsfree".into(),
        };
        assert_eq!(
            serde_json::to_string(&free).unwrap(),
            r#"{"kind":"freeform","file":"Baptism.rsfree"}"#
        );
        assert_eq!(free.describe(), "Baptism");
    }
}
