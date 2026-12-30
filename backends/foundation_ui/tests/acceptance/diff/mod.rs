//! Verify `Diff` document model, hunk numbering, conflict resolution, search, and selection.

use foundation_ui::components::diff::{Annotation, Choice, Document, File, Hunk, Pair, Side, Span};

#[test]
fn diff_file_totals_and_hunk_numbering_match_pairs() {
    let hunk = Hunk::new(
        9,
        9,
        "@@ -9,5 +9,5 @@ impl Default for RetryPolicy {",
        vec![
            Pair::same("    fn default() -> Self {"),
            Pair::edit("        max_attempts: 3,", "        max_attempts: 5,"),
            Pair::added("        jitter: true,"),
            Pair::Removed("        legacy: false,".to_owned()),
            Pair::same("    }"),
        ],
    );
    let file = File::new("src/retry.rs", vec![hunk]);
    assert_eq!(file.totals(), (2, 2));

    let numbered: Vec<_> = file.hunks[0].numbered().collect();
    assert_eq!(numbered.len(), 5);
    assert_eq!((numbered[0].0, numbered[0].1), (Some(9), Some(9)));
    assert_eq!((numbered[1].0, numbered[1].1), (Some(10), Some(10)));
    assert_eq!((numbered[2].0, numbered[2].1), (None, Some(11)));
    assert_eq!((numbered[3].0, numbered[3].1), (Some(11), None));
    assert_eq!((numbered[4].0, numbered[4].1), (Some(12), Some(12)));
}

#[test]
fn diff_document_disclosure_selection_and_case_insensitive_search() {
    let hunk = Hunk::new(
        1,
        1,
        "@@ -1,3 +1,3 @@",
        vec![
            Pair::same("let alpha = 1;"),
            Pair::edit("let beta = 2;", "let Beta = 3;"),
            Pair::same("let gamma = 4;"),
        ],
    );
    let mut doc = Document::new(vec![File::new("src/lib.rs", vec![hunk])]);
    assert!(doc.open(&doc.files[0]));
    doc.toggle_file(0);
    assert!(!doc.open(&doc.files[0]));
    doc.toggle_file(0);
    assert!(doc.open(&doc.files[0]));

    doc.selection = Some(Span {
        file: 0,
        side: Side::New,
        anchor: 1,
        end: 2,
    });
    assert_eq!(
        doc.selected_text().as_deref(),
        Some("let alpha = 1;\nlet Beta = 3;")
    );

    let hits = Document::matches("let Beta = 3; // beta", "BETA");
    assert_eq!(hits.len(), 2);
    assert_eq!(&"let Beta = 3; // beta"[hits[0].clone()], "Beta");
    assert_eq!(&"let Beta = 3; // beta"[hits[1].clone()], "beta");
}

#[test]
fn diff_conflict_choices_and_annotations_preserve_source() {
    let pair = Pair::conflict("max_attempts: 3,", "max_attempts: 5,");
    assert_eq!(pair.resolved(Choice::Current), vec!["max_attempts: 3,"]);
    assert_eq!(pair.resolved(Choice::Incoming), vec!["max_attempts: 5,"]);
    assert_eq!(
        pair.resolved(Choice::Both),
        vec!["max_attempts: 3,", "max_attempts: 5,"]
    );
    assert_eq!(
        pair.resolved(Choice::Unresolved),
        vec!["max_attempts: 3,", "max_attempts: 5,"]
    );

    let note = Annotation {
        span: Span {
            file: 0,
            side: Side::New,
            anchor: 21,
            end: 21,
        },
        text: "Should callers configure the cap?".to_owned(),
        resolved: false,
    };
    assert!(!note.resolved);
    assert_eq!(note.span.end, 21);
}
