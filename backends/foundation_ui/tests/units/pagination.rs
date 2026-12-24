//! Verify Pagination visible windows, ellipsis gaps, commands, and styled control rendering.

use std::num::NonZeroUsize;

use foundation_ui::components::collections::{
    Pagination, PaginationCommandResult, PaginationOptions, PaginationSize, PaginationWindow,
};
use foundation_ui_traits::Html;

fn attribute<'a>(node: &'a Html, name: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(key, _)| key.name() == Some(name))
        .map(|(_, value)| &**value)
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attribute(node, "id") == Some(id) {
        return Some(node);
    }
    node.children
        .iter()
        .find_map(|child| find_by_id(child, id))
}

#[test]
fn visible_pages_and_ellipsis_gaps_match_fixed_and_adaptive_windows() {
    let fixed = PaginationWindow::Fixed(NonZeroUsize::new(3).expect("Non-zero"));
    let pager = Pagination::new(4, 10).expect("Page 5 of 10");
    assert_eq!(pager.current_page(), 5);
    assert_eq!(pager.total(), 10);
    assert_eq!(pager.visible_pages(fixed), vec![1, 4, 5, 6, 10]);
    assert_eq!(pager.ellipsis_gaps(fixed), vec![2..4, 7..10]);

    let adaptive = PaginationWindow::Adaptive {
        edge: NonZeroUsize::new(5).expect("Non-zero"),
        middle: NonZeroUsize::new(7).expect("Non-zero"),
    };
    let start = Pagination::new(0, 50).expect("Page 1 of 50");
    assert_eq!(start.visible_pages(adaptive), vec![1, 2, 3, 4, 5, 50]);
    assert_eq!(start.ellipsis_gaps(adaptive), vec![6..50]);

    let middle = Pagination::new(9, 50).expect("Page 10 of 50");
    assert_eq!(
        middle.visible_pages(adaptive),
        vec![1, 7, 8, 9, 10, 11, 12, 13, 50]
    );
    assert_eq!(middle.ellipsis_gaps(adaptive), vec![2..7, 14..50]);
}

#[test]
fn apply_command_handles_navigation_ellipsis_and_hidden_pages() {
    let fixed = PaginationWindow::Fixed(NonZeroUsize::new(3).expect("Non-zero"));
    let mut pager = Pagination::new(4, 10).expect("Page 5 of 10");

    assert_eq!(
        pager.apply_command(fixed, false, "ellipsis-2-4", None),
        Some(PaginationCommandResult::EllipsisToggled(2..4))
    );
    assert_eq!(
        pager.apply_command(fixed, false, "hidden-3", Some(2..4)),
        Some(PaginationCommandResult::PageChanged(2))
    );
    assert_eq!(pager.current_page(), 3);

    assert_eq!(
        pager.apply_command(fixed, false, "previous", None),
        Some(PaginationCommandResult::PageChanged(1))
    );
    assert_eq!(
        pager.apply_command(fixed, false, "next", None),
        Some(PaginationCommandResult::PageChanged(2))
    );
    // Out-of-window page command is rejected.
    assert_eq!(pager.apply_command(fixed, false, "page-9", None), None);
}

#[test]
fn render_controls_and_gap_menu_emit_expected_ids_and_dimensions() {
    let pager = Pagination::new(4, 10).expect("Page 5 of 10");
    let options = PaginationOptions {
        size: PaginationSize::Small,
        ..PaginationOptions::default()
    };
    let tree = pager.render_controls("pager", "act", &options);
    assert_eq!(attribute(&tree, "id"), Some("pager"));
    assert!(find_by_id(&tree, "pager-previous-icon").is_some());
    assert!(find_by_id(&tree, "pager-next-icon").is_some());
    assert!(find_by_id(&tree, "pager-ellipsis-2-4").is_some());
    assert!(find_by_id(&tree, "pager-ellipsis-7-10").is_some());

    let current = find_by_id(&tree, "pager-page-5").expect("Current page button");
    assert_eq!(attribute(current, "checked"), Some("true"));
    assert_eq!(attribute(current, "enabled"), Some("false"));
    assert_eq!(attribute(current, "width"), Some("24"));
    assert_eq!(attribute(current, "height"), Some("24"));

    let compact = pager.render_controls(
        "compact",
        "act",
        &PaginationOptions {
            compact: true,
            ..options
        },
    );
    assert_eq!(compact.children.len(), 2);
    assert!(find_by_id(&compact, "compact-page-5").is_none());

    let gap = Pagination::render_gap_menu("pager", 2..4, "act");
    assert_eq!(attribute(&gap, "height"), Some("72"));
    assert!(find_by_id(&gap, "pager-hidden-2").is_some());
    assert!(find_by_id(&gap, "pager-hidden-3").is_some());
}
