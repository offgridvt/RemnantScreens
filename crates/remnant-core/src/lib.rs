//! # remnant-core
//!
//! The RemnantScreens engine, kept free of any user-interface or Tauri code
//! so it can be tested on any computer with `cargo test -p remnant-core`.
//!
//! - [`song`]: reading hymn and song text files.
//! - [`hymnal`]: importing a church's hymnal folder and searching it.
//! - [`bible`]: the built-in KJV and lookup by reference.
//! - [`library`]: the church's library folder and church-wide settings.
//! - [`displays`]: choosing and re-finding the sanctuary display.
//! - [`output`]: what the sanctuary screen is showing.
//! - [`fit`]: fitting text to the screen (the 30 pt rule, one size per song).
//! - [`items`]: naming the things that can be shown (hymn, passage…).
//! - [`live`]: what is live, and what Next and Previous do.
//! - [`schedule`]: weekly templates and each week's order of service.
//! - [`slides`]: turning hymns, songs and passages into fitted slides.
//! - [`look`]: backgrounds, the default slide and transitions.
//! - [`writings`]: readings, passages pasted from books.
//! - [`backup`]: the whole library as one `.zip` file.

pub mod announcement_list;
pub mod announcements;
pub mod auto_fill;
pub mod backup;
pub mod bible;
pub mod ccli;
pub mod displays;
pub mod features;
pub mod file_cache;
pub mod fit;
pub mod fonts;
pub mod freeform;
pub mod hymnal;
pub mod items;
pub mod library;
pub mod live;
pub mod look;
pub mod media;
pub mod output;
pub mod pack;
pub mod picture_size;
pub mod recovery;
pub mod schedule;
pub mod sermon;
pub mod service_log;
pub mod slides;
pub mod song;
pub mod songbook;
pub mod sync;
pub mod writings;
