//! Check selection, disclosure and context independently of layout.
use foundation_ui::components::diff::{Choice, Document, File, Hunk, Pair, Position, Side, Span};

#[test]
fn copying_source_keeps_the_supplied_side_and_spaces() {
    let file = File::new(
        "retry.rs",
        vec![Hunk::new(
            21,
            21,
            "",
            vec![
                Pair::edit("old", "        calculate()"),
                Pair::same("    }"),
            ],
        )],
    );
    let mut doc = Document::new(vec![file]);
    doc.selection = Some(Span {
        file: 0,
        side: Side::New,
        anchor: 22,
        end: 21,
    });
    assert_eq!(
        doc.selected_text().as_deref(),
        Some("        calculate()\n    }")
    );
    doc.split = true;
    assert_eq!(
        doc.selected_text().as_deref(),
        Some("        calculate()\n    }")
    );
    assert_eq!(Document::matches("Calculate()", "CALCULATE"), vec![0..9]);
}

#[test]
fn files_share_disclosure_by_path_but_keep_distinct_source_positions() {
    let a = File::new(
        "retry.rs",
        vec![Hunk::new(12, 12, "", vec![Pair::edit("3", "5")])],
    );
    let b = File::new(
        "retry.rs",
        vec![Hunk::new(0, 1, "", vec![Pair::added("new")])],
    );
    let mut doc = Document::new(vec![a, b]);
    assert_eq!(doc.next(None, true), Some(Position { file: 0, line: 12 }));
    assert_eq!(
        doc.next(Some(Position { file: 0, line: 12 }), true),
        Some(Position { file: 1, line: 1 })
    );
    assert_eq!(
        doc.next(Some(Position { file: 1, line: 1 }), true),
        Some(Position { file: 0, line: 12 })
    );
    doc.toggle_file(1);
    assert_eq!(doc.next(None, true), None);
}

#[test]
fn expanding_a_gap_never_invents_unsupplied_source() {
    let mut rows = vec![Pair::same("same"); 100];
    rows[39] = Pair::edit("before", "after");
    let mut doc = Document::new(vec![File::new("config", vec![Hunk::new(1, 1, "", rows)])]);
    assert_eq!(doc.visible(0, 0), vec![36..43]);
    doc.expand(0, 0, 16..36);
    assert_eq!(doc.visible(0, 0), vec![16..43]);
    doc.collapse();
    assert_eq!(doc.visible(0, 0), vec![36..43]);
}

#[test]
fn each_choice_maps_to_the_supplied_alternatives() {
    let conflict = Pair::conflict("ours", "theirs");
    assert_eq!(conflict.resolved(Choice::Both), vec!["ours", "theirs"]);
    assert_eq!(conflict.resolved(Choice::Current), vec!["ours"]);
    assert_eq!(conflict.resolved(Choice::Incoming), vec!["theirs"]);
    assert_eq!(
        conflict.resolved(Choice::Unresolved),
        vec!["ours", "theirs"]
    );
}

#[test]
fn selection_requires_every_source_number_once_in_order() {
    for (numbers, expected) in [
        (vec![1, 2, 3], Some("1\n2\n3")),
        (vec![1, 3], None),
        (vec![1, 2, 2, 3], None),
        (vec![1, 1, 3], None),
        (vec![1, 3, 2], None),
    ] {
        let hunks = numbers
            .into_iter()
            .map(|n| Hunk::new(n, n, "", vec![Pair::same(n.to_string())]))
            .collect();
        let mut doc = Document::new(vec![File::new("file", hunks)]);
        for side in [Side::New, Side::Old] {
            doc.selection = Some(Span {
                file: 0,
                side,
                anchor: 3,
                end: 1,
            });
            assert_eq!(doc.selected_text().as_deref(), expected);
        }
    }
}

#[test]
fn unicode_search_returns_original_byte_boundaries_after_lowercase_expansion() {
    let source = "📍İé É";
    assert_eq!(Document::matches(source, "i"), vec![4..6]);
    assert_eq!(Document::matches(source, "É"), vec![6..8, 9..11]);
    assert_eq!(Document::matches(source, "i\u{307}É"), vec![4..8]);
    assert_eq!(
        Document::matches(source, ""),
        Vec::<core::ops::Range<usize>>::new()
    );
}
