//! Verify `Diff` document model, `DiffView`, `DiffToolbar`, `DiffViewOptions`, and `DiffViewState`.

use foundation_ui::components::diff::{
    Annotation, Choice, DiffActionConfig, DiffChangeIndicator, DiffCustomSubmenu,
    DiffHunkSeparator, DiffInlineMode, DiffSubmenu, DiffToolbar, DiffView, DiffViewOptions,
    DiffViewState, DiffWarning, Document, File, Hunk, Pair, Side, Span,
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
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn attr_value<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(k, _)| k.name() == Some(name))
        .map(|(_, v)| v.as_ref())
}

fn collect_text(node: &Html, out: &mut String) {
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        collect_text(child, out);
    }
}

fn node_text(node: &Html) -> String {
    let mut out = String::new();
    collect_text(node, &mut out);
    out
}

fn sample_document() -> Document {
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
    let mut file = File::new("src/retry.rs", vec![hunk]);
    file.status = "Modified".to_owned();
    let mut doc = Document::new(vec![file]);
    doc.notes.push(Annotation {
        span: Span {
            file: 0,
            side: Side::New,
            anchor: 10,
            end: 10,
        },
        text: "Confirm the new retry cap.".to_owned(),
        resolved: false,
    });
    doc
}

#[test]
fn diff_file_totals_and_hunk_numbering_match_pairs() {
    let doc = sample_document();
    let file = &doc.files[0];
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

#[test]
fn diff_view_renders_unified_and_split_modes_with_toolbar_and_file_totals() {
    let actions = DiffActionConfig::new("diff_cmd", "diff_field");
    let view = DiffView::new("patch-viewer", actions).with_show_actions_bar(true);
    let mut state = DiffViewState::new(sample_document());

    let unified_tree = view.render(&state);
    assert!(find_by_id(&unified_tree, "patch-viewer").is_some());
    assert!(find_by_id(&unified_tree, "diff-toolbar").is_some());
    assert!(find_by_id(&unified_tree, "diff-mode-unified").is_some());
    assert!(find_by_id(&unified_tree, "diff-mode-split").is_some());
    assert!(find_by_id(&unified_tree, "diff-search").is_some());
    assert!(find_by_id(&unified_tree, "diff-options").is_some());
    assert_eq!(
        node_text(find_by_id(&unified_tree, "diff-file-0-path").expect("file path")),
        "src/retry.rs"
    );
    assert_eq!(
        node_text(find_by_id(&unified_tree, "diff-file-0-added").expect("added total")),
        "+2"
    );
    assert_eq!(
        node_text(find_by_id(&unified_tree, "diff-file-0-removed").expect("removed total")),
        "−2"
    );
    assert!(find_by_id(&unified_tree, "diff-row-0-0-1-old").is_some());
    assert!(find_by_id(&unified_tree, "diff-row-0-0-1-new").is_some());
    assert!(find_by_id(&unified_tree, "diff-split-0-0-1").is_none());
    assert!(find_by_id(&unified_tree, "diff-review-0").is_some());
    assert!(find_by_id(&unified_tree, "diff-actions-bar").is_some());

    state.apply_command("mode-split").expect("switch to split");
    assert!(state.doc.split);
    let split_tree = view.render(&state);
    assert!(find_by_id(&split_tree, "diff-split-0-0-1").is_some());
    assert!(find_by_id(&split_tree, "diff-split-left-0-0-1").is_some());
    assert!(find_by_id(&split_tree, "diff-split-right-0-0-1").is_some());
}

#[test]
fn diff_toolbar_renders_options_popover_submenus_and_switches() {
    let actions = DiffActionConfig::new("diff_cmd", "diff_field");
    let custom = DiffCustomSubmenu {
        command: "sub-example".into(),
        label: "Preset".into(),
        items: vec![actions.menu_command("ex-0", "Default", Some(true))],
    };
    let toolbar = DiffToolbar::new(actions).with_custom_submenu(custom);
    let mut state = DiffViewState::new(sample_document());

    let closed = toolbar.render(&state);
    assert!(find_by_id(&closed, "diff-options-menu").is_none());

    state.apply_command("options").expect("open options");
    state.toggle_submenu(DiffSubmenu::InlineChanges);
    let open = toolbar.render(&state);
    assert!(find_by_id(&open, "diff-options-menu").is_some());
    assert!(find_by_id(&open, "diff-sub-example").is_some());
    assert!(find_by_id(&open, "diff-sub-context").is_some());
    assert!(find_by_id(&open, "diff-sub-inline-menu").is_some());
    assert!(find_by_id(&open, "diff-switch-tint").is_some());
    assert!(find_by_id(&open, "diff-switch-hover").is_some());
    assert!(find_by_id(&open, "diff-switch-wrap").is_some());

    state.apply_command("inline-chars").expect("select chars");
    assert_eq!(state.options.inline_mode, DiffInlineMode::Characters);
    assert!(!state.options_open);
    assert!(state.submenu.is_none());

    state
        .apply_command("sep-count")
        .expect("select hidden count");
    assert_eq!(state.options.separator, DiffHunkSeparator::HiddenLineCount);
    state.apply_command("ind-bars").expect("select bars");
    assert_eq!(state.options.indicator, DiffChangeIndicator::Bars);
}

#[test]
fn diff_view_navigation_search_selection_reviews_and_conflicts() {
    let actions = DiffActionConfig::new("diff_cmd", "diff_field").with_id_prefix("review");
    let view = DiffView::new("review-root", actions).with_warning(DiffWarning {
        file: 0,
        side: Side::New,
        line: 10,
        command: "warn-10".into(),
        label: "Check cap".into(),
    });
    let mut state = DiffViewState::with_options(
        sample_document(),
        DiffViewOptions::default().with_inline_mode(DiffInlineMode::Words),
    );

    state.apply_command("next").expect("navigate next");
    let nav_tree = view.render(&state);
    let code = find_by_id(&nav_tree, "review-code-0-new-10").expect("line 10 code");
    assert!(attr_value(code, "class")
        .unwrap_or_default()
        .contains("diff-current"));
    assert!(find_by_id(&nav_tree, "review-warn-10").is_some());

    state.set_query("attempts");
    let search_tree = view.render(&state);
    assert!(find_by_id(&search_tree, "review-code-0-new-10-match-0").is_some());

    state
        .apply_command("select-0-new-10")
        .expect("select line 10");
    state
        .apply_command("extend-0-new-11")
        .expect("extend to line 11");
    assert_eq!(
        state.doc.selected_text().as_deref(),
        Some("        max_attempts: 5,\n        jitter: true,")
    );

    state
        .apply_command("review-resolve")
        .expect("resolve first review");
    assert!(state.doc.notes[0].resolved);
    let resolved_tree = view.render(&state);
    assert_eq!(
        node_text(find_by_id(&resolved_tree, "review-review-0-status").expect("review status")),
        "Resolved"
    );
    assert!(find_by_id(&resolved_tree, "review-review-0-body").is_none());

    let conflict_doc = Document::new(vec![File::new(
        "src/conflict.rs",
        vec![Hunk::new(
            1,
            1,
            "@@ -1,1 +1,1 @@",
            vec![Pair::conflict("let x = 1;", "let x = 2;")],
        )],
    )]);
    let mut conflict_state = DiffViewState::new(conflict_doc);
    let unresolved = view.render(&conflict_state);
    assert!(find_by_id(&unresolved, "review-conflict-current-bar").is_some());
    assert!(find_by_id(&unresolved, "review-conflict-incoming-bar").is_some());

    conflict_state
        .apply_command("conflict-both")
        .expect("accept both");
    let accepted = view.render(&conflict_state);
    assert_eq!(
        node_text(find_by_id(&accepted, "review-conflict-status").expect("conflict status")),
        "Accepted both changes"
    );
    assert_eq!(
        node_text(find_by_id(&accepted, "review-conflict-kept-1").expect("kept line 1")),
        "let x = 1;"
    );
    assert_eq!(
        node_text(find_by_id(&accepted, "review-conflict-kept-2").expect("kept line 2")),
        "let x = 2;"
    );
}

#[test]
fn diff_view_inline_comment_composer_cancel_and_submit() {
    let actions = DiffActionConfig::new("diff_cmd", "diff_field");
    let view = DiffView::new("composer-viewer", actions);
    let mut state = DiffViewState::new(sample_document());
    let initial_notes = state.doc.notes.len();

    // Unified mode: open -> empty/whitespace submit is ignored -> switch line -> cancel -> submit.
    state
        .apply_command("add-comment-0-new-10")
        .expect("open inline comment composer");
    assert_eq!(
        state.doc.notes.len(),
        initial_notes,
        "Opening composer must not add a comment immediately"
    );
    let open_tree = view.render(&state);
    assert!(find_by_id(&open_tree, "diff-comment-composer").is_some());
    assert!(find_by_id(&open_tree, "diff-comment-input").is_some());
    assert!(find_by_id(&open_tree, "diff-comment-cancel").is_some());
    assert!(find_by_id(&open_tree, "diff-comment-submit").is_some());
    assert_eq!(
        node_text(find_by_id(&open_tree, "diff-comment-composer-title").expect("composer title")),
        "Comment on line 10"
    );

    assert!(!state.submit_comment_composer());
    state.set_comment_draft("   \n\t  ");
    assert!(!state.submit_comment_composer());
    assert!(state.comment_composer.is_some());
    assert_eq!(state.doc.notes.len(), initial_notes);

    // Switching lines while composer is open moves the composer and clears the draft.
    state
        .apply_command("add-comment-0-new-11")
        .expect("switch composer to line 11");
    let moved_tree = view.render(&state);
    assert_eq!(
        node_text(find_by_id(&moved_tree, "diff-comment-composer-title").expect("moved title")),
        "Comment on line 11"
    );
    assert_eq!(
        state.comment_composer.as_ref().map(|c| c.draft.as_str()),
        Some("")
    );

    state
        .apply_command("comment-cancel")
        .expect("cancel inline comment composer");
    assert!(state.comment_composer.is_none());
    assert_eq!(state.doc.notes.len(), initial_notes);
    let canceled_tree = view.render(&state);
    assert!(find_by_id(&canceled_tree, "diff-comment-composer").is_none());

    state
        .apply_command("add-comment-0-new-10")
        .expect("reopen inline comment composer");
    state.set_comment_draft("Check retry limit.");
    state
        .apply_command("comment-submit")
        .expect("submit inline comment");
    assert!(state.comment_composer.is_none());
    assert_eq!(state.doc.notes.len(), initial_notes + 1);
    let submitted_tree = view.render(&state);
    assert!(find_by_id(&submitted_tree, "diff-comment-composer").is_none());
    assert_eq!(
        node_text(find_by_id(&submitted_tree, "diff-review-1-body").expect("submitted comment")),
        "Check retry limit."
    );

    // Split mode: open, cancel, reopen, and submit also work cleanly.
    state
        .apply_command("mode-split")
        .expect("switch to split mode");
    state
        .apply_command("add-comment-0-new-11")
        .expect("open split composer");
    let split_open = view.render(&state);
    assert!(find_by_id(&split_open, "diff-comment-composer").is_some());
    state
        .apply_command("comment-cancel")
        .expect("cancel split composer");
    assert!(state.comment_composer.is_none());

    state
        .apply_command("add-comment-0-new-11")
        .expect("reopen split composer");
    state.set_comment_draft("Split mode note.");
    state
        .apply_command("comment-submit")
        .expect("submit split comment");
    assert!(state.comment_composer.is_none());
    assert_eq!(state.doc.notes.len(), initial_notes + 2);
    let split_submitted = view.render(&state);
    assert_eq!(
        node_text(find_by_id(&split_submitted, "diff-review-2-body").expect("split comment")),
        "Split mode note."
    );
}
