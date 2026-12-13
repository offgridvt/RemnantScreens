//! Opt-in crash reports through Sentry (plan, "Crash and bug reports").
//!
//! - Nothing is sent unless this copy of the app was built with a Sentry
//!   DSN (the `SENTRY_DSN` setting at build time; CI takes it from a GitHub
//!   secret) **and** the operator said yes on this computer.
//! - Only crashes (Rust panics) are reported, with the app version, the
//!   system (macOS, Windows or Linux, its version and the processor) and
//!   where in the app's code it happened. Never church content: the
//!   computer's name is removed, nothing about the person is sent, and any
//!   crash message that names a file is left out, because file names can
//!   hold song or schedule names.

use std::sync::{Mutex, OnceLock};

use sentry::protocol::Event;

/// The project's DSN, given when the app was built. `None` (or empty) in a
/// build without crash reporting, such as a developer's own build.
fn dsn() -> Option<&'static str> {
    option_env!("SENTRY_DSN").filter(|d| !d.trim().is_empty())
}

/// Whether this copy of the app can send crash reports at all.
pub fn available() -> bool {
    dsn().is_some()
}

static GUARD: OnceLock<Mutex<Option<sentry::ClientInitGuard>>> = OnceLock::new();

fn guard() -> &'static Mutex<Option<sentry::ClientInitGuard>> {
    GUARD.get_or_init(|| Mutex::new(None))
}

/// Turns crash reports on or off for the rest of this run. Called at start
/// with the saved answer, and when the operator changes it.
pub fn set_enabled(enabled: bool) {
    let mut slot = guard().lock().unwrap_or_else(|e| e.into_inner());
    if !enabled {
        if slot.take().is_some() {
            sentry::Hub::main().bind_client(None);
        }
        return;
    }
    let Some(dsn) = dsn() else { return };
    if slot.is_some() {
        return;
    }
    let dsn = match dsn.parse() {
        Ok(dsn) => dsn,
        Err(e) => {
            crate::log::warn(&format!("the crash report setting is not valid: {e}"));
            return;
        }
    };
    let mut options = sentry::ClientOptions::default();
    options.dsn = Some(dsn);
    options.release = sentry::release_name!();
    options.send_default_pii = false;
    options.attach_stacktrace = true;
    options.before_send = Some(std::sync::Arc::new(|event| Some(scrub(event))));
    *slot = Some(sentry::init(options));
}

/// Takes anything personal or church-related out of an event.
fn scrub(mut event: Event<'static>) -> Event<'static> {
    event.server_name = None;
    event.user = None;
    event.request = None;
    event.breadcrumbs = Default::default();
    event.extra.clear();
    event.message = event.message.map(|m| hide_paths(&m));
    if let Some(entry) = event.logentry.as_mut() {
        entry.message = hide_paths(&entry.message);
        entry.params.clear();
    }
    for exception in event.exception.values.iter_mut() {
        exception.value = exception.value.as_deref().map(hide_paths);
    }
    event
}

/// File endings that mark a word as a file name.
const FILE_ENDINGS: &[&str] = &[
    ".txt",
    ".rsched",
    ".rstemplate",
    ".json",
    ".png",
    ".jpg",
    ".jpeg",
    ".gif",
    ".webp",
    ".bmp",
    ".mp4",
    ".m4v",
    ".mov",
    ".webm",
    ".pdf",
    ".ttf",
    ".otf",
    ".woff",
    ".woff2",
];

fn looks_like_a_path(word: &str) -> bool {
    let word = word.trim_end_matches([':', ',', ';', ')', '"', '\'']);
    let lower = word.to_ascii_lowercase();
    word.contains('/') || word.contains('\\') || FILE_ENDINGS.iter().any(|e| lower.ends_with(e))
}

/// What is sent in place of a message that names a file.
const HIDDEN: &str = "(message left out: it named a file)";

/// The message as it is, or [`HIDDEN`] when any word in it looks like a
/// file path or file name. File names can have spaces and can hold song or
/// schedule names, so no part of such a message is kept.
fn hide_paths(text: &str) -> String {
    if text.split_whitespace().any(looks_like_a_path) {
        HIDDEN.to_string()
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentry::protocol::{Exception, User};

    #[test]
    fn paths_are_hidden() {
        assert_eq!(
            hide_paths("could not read /Users/operator/Library/Easter.rsched: gone"),
            HIDDEN
        );
        assert_eq!(hide_paths(r"C:\Songs\x.txt missing"), HIDDEN);
        assert_eq!(hide_paths("no file called Easter Sunday.rsched"), HIDDEN);
        assert_eq!(hide_paths("index out of bounds"), "index out of bounds");
    }

    #[test]
    fn scrub_removes_names_and_paths() {
        let mut event = Event {
            server_name: Some("Church Mac mini".into()),
            user: Some(User {
                username: Some("operator".into()),
                ..Default::default()
            }),
            message: Some("failed on /tmp/a/Hymn.txt".into()),
            ..Default::default()
        };
        event.exception.values.push(Exception {
            ty: "panic".into(),
            value: Some("no file media/Guest talk".into()),
            ..Default::default()
        });
        let event = scrub(event);
        assert_eq!(event.server_name, None);
        assert_eq!(event.user, None);
        assert_eq!(event.message.as_deref(), Some(HIDDEN));
        assert_eq!(event.exception.values[0].value.as_deref(), Some(HIDDEN));
    }
}
