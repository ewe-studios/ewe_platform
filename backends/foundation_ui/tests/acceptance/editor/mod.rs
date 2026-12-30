//! Verify `Editor` syntax tokenization, folding, completion matching, and `EditorDiff` gutter layouts.

use foundation_ui::components::{
    editor::{
        completion_query, decoration_mark_class, filter_completions, folded_line_class, rust_folds,
        rust_syntax, track_range, CompletionMatchMode, CompletionState, Syntax,
    },
    editor_diff::{render_source_comparison, GutterLayout},
};
use foundation_ui_traits::Html;

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if node
        .attributes
        .iter()
        .any(|(k, v)| k.name() == Some("id") && v.as_ref() == id)
    {
        return Some(node);
    }
    node.children.iter().find_map(|c| find_by_id(c, id))
}

#[test]
fn editor_rust_syntax_tokenizes_keywords_types_functions_strings_numbers_and_comments() {
    let source =
        "pub fn retry(count: u32) -> RetryPolicy {\n    // cap\n    let msg = \"ok\";\n    42\n}";
    let tokens = rust_syntax(source);

    let has = |expected_text: &str, expected_kind: Syntax| {
        tokens
            .iter()
            .any(|(range, kind)| &source[range.clone()] == expected_text && *kind == expected_kind)
    };
    assert!(has("pub", Syntax::Keyword));
    assert!(has("fn", Syntax::Keyword));
    assert!(has("retry", Syntax::Function));
    assert!(has("RetryPolicy", Syntax::Type));
    assert!(has("// cap", Syntax::Comment));
    assert!(has("\"ok\"", Syntax::String));
    assert!(has("42", Syntax::Number));

    let folds = rust_folds(source);
    assert_eq!(folds.len(), 1);
    assert_eq!(folded_line_class(0), "editor-folded-line-0");
    assert_eq!(
        decoration_mark_class("color", &(0..5)).as_deref(),
        Some("editor-mark-color-0-5")
    );
}

#[test]
fn editor_completion_state_tracks_modes_navigation_and_acceptance() {
    let candidates = [
        "flag",
        "profile",
        "file_loader",
        "fallback",
        "dialog_log",
        "catalog",
    ];
    assert_eq!(completion_query("let x = fl"), "fl");
    assert_eq!(
        filter_completions(&candidates, "fl", CompletionMatchMode::Prefix).len(),
        1
    );
    assert_eq!(
        filter_completions(&candidates, "log", CompletionMatchMode::Contains).len(),
        2
    );
    assert_eq!(
        filter_completions(&candidates, "fl", CompletionMatchMode::Characters).len(),
        4
    );

    let mut state = CompletionState::new();
    state.set_mode(CompletionMatchMode::Contains);
    let mut buffer = "let item = log".to_owned();
    assert!(state.move_down(2));
    assert_eq!(state.highlighted(), 1);
    assert!(state.accept(&mut buffer, &candidates, "catalog", true));
    assert_eq!(buffer, "let item = catalog");
    assert!(state.is_dismissed());

    let tracked = track_range("hello world", "hello brave world", 6..11);
    assert_eq!(tracked, 12..17);
}

#[test]
fn editor_diff_renders_mirrored_and_left_gutter_layouts_with_markers() {
    let original = "fn main() {\n    let x = 72;\n}\n";
    let modified = "fn main() {\n    let x = 84;\n}\n";

    let mirrored = render_source_comparison(
        "cmp",
        original,
        modified,
        "Original",
        "Modified",
        GutterLayout {
            mirrored: true,
            icons_before_numbers: false,
        },
    );
    let before_cell = find_by_id(&mirrored, "cmp-before-cell-1").expect("before cell");
    // Mirrored original cell puts code first, then gutter/marker toward center divider.
    assert!(before_cell.children[0]
        .attributes
        .iter()
        .any(|(k, v)| k.name() == Some("id") && v.as_ref() == "cmp-before-1"));

    let left = render_source_comparison(
        "cmp",
        original,
        modified,
        "Original",
        "Modified",
        GutterLayout {
            mirrored: false,
            icons_before_numbers: true,
        },
    );
    let left_before_cell = find_by_id(&left, "cmp-before-cell-1").expect("left before cell");
    // Both-left puts gutter elements before the source text node.
    assert!(left_before_cell.children[2]
        .attributes
        .iter()
        .any(|(k, v)| k.name() == Some("id") && v.as_ref() == "cmp-before-1"));
}
