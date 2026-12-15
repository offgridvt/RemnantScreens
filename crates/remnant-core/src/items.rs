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
    /// A Bible passage from the built-in KJV, e.g. "John 3:16-18".
    Passage { reference: String },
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
    /// The sermon's title and speaker, on the sermon template from Settings
    /// (see [`crate::sermon`]). Typed into the schedule part.
    Sermon {
        #[serde(default)]
        title: String,
        #[serde(default)]
        speaker: String,
    },
}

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
        }
    }

    /// A short description for the operator, without loading anything.
    pub fn describe(&self) -> String {
        match self {
            ItemRef::DefaultSlide => "Default slide".to_string(),
            ItemRef::Hymn { number } => format!("Hymn {number}"),
            ItemRef::Passage { reference } => reference.clone(),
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
    fn saved_as_tagged_json() {
        let json = serde_json::to_string(&ItemRef::Hymn { number: 73 }).unwrap();
        assert_eq!(json, r#"{"kind":"hymn","number":73}"#);
        let back: ItemRef =
            serde_json::from_str(r#"{"kind":"passage","reference":"Ps 23"}"#).unwrap();
        assert_eq!(
            back,
            ItemRef::Passage {
                reference: "Ps 23".into()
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
