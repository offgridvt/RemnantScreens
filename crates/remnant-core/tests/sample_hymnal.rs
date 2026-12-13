//! Imports the public-domain sample hymnal in `samples/hymnal` into a new
//! library, the same way the app does.

use std::path::PathBuf;

use remnant_core::hymnal::{import_folder, Hymnal};
use remnant_core::library::Library;
use remnant_core::song::SectionKind;

fn samples() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../samples/hymnal")
}

#[test]
fn sample_hymnal_imports_cleanly() {
    let tmp = tempfile::tempdir().unwrap();
    let (library, _) = Library::open_or_create(tmp.path(), "test").unwrap();

    let report = import_folder(&samples(), &library.hymnal_dir()).unwrap();
    assert_eq!(report.added, 3, "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(report.warnings.is_empty(), "{report:?}");

    let hymnal = Hymnal::load(&library.hymnal_dir()).unwrap();
    assert!(hymnal.problems.is_empty());
    let numbers: Vec<u32> = hymnal.list().iter().map(|h| h.number).collect();
    assert_eq!(numbers, [73, 108, 462]);

    // Numbers and titles match the file names.
    for h in hymnal.list() {
        let from_name = h.file.split_once(" - ").unwrap().1.trim_end_matches(".txt");
        assert_eq!(from_name, h.title);
    }

    // A hymn with a refrain comes out in sung order.
    let ba = hymnal.get(462).unwrap();
    let labels: Vec<&str> = ba.sections.iter().map(|s| s.label.as_str()).collect();
    assert_eq!(
        labels,
        ["Verse 1", "Refrain", "Verse 2", "Refrain", "Verse 3", "Refrain"]
    );
    assert_eq!(ba.credits.author.as_deref(), Some("Fanny J. Crosby"));

    // A hymn with no refrain and no credit lines.
    let ag = hymnal.get(108).unwrap();
    assert!(ag.sections.iter().all(|s| s.kind == SectionKind::Verse));
    assert!(ag.credits.is_empty());

    // Search by number and by title.
    assert_eq!(hymnal.search("73", 5)[0].title, "Holy, Holy, Holy");
    assert_eq!(hymnal.search("amazing", 5)[0].number, 108);
}
