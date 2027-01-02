//! Verify `Pagination` state transitions, windows, commands, rendering, and directionality.

use std::num::NonZeroUsize;

use foundation_ui::components::collections::{
    Pagination, PaginationCommandResult, PaginationOptions, PaginationSize, PaginationWindow,
};
use foundation_ui_traits::Html;

fn attr<'a>(node: &'a Html, key: &str) -> Option<&'a str> {
    node.attributes
        .iter()
        .find(|(name, _)| name.name() == Some(key))
        .map(|(_, value)| value.as_ref())
}

fn has_class(node: &Html, expected: &str) -> bool {
    attr(node, "class").is_some_and(|classes| classes.split_whitespace().any(|c| c == expected))
}

fn find_by_id<'a>(node: &'a Html, id: &str) -> Option<&'a Html> {
    if attr(node, "id") == Some(id) {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_by_id(child, id) {
            return Some(found);
        }
    }
    None
}

fn nz(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).expect("Non-zero test span")
}

#[test]
fn pagination_new_and_request_enforce_bounds_and_deduplication() {
    assert!(Pagination::new(0, 0).is_none());
    assert!(Pagination::new(5, 5).is_none());

    let mut pager = Pagination::new(2, 5).expect("Valid page index");
    assert_eq!(pager.current(), 2);
    assert_eq!(pager.current_page(), 3);
    assert_eq!(pager.total(), 5);

    assert!(!pager.request(2));
    assert!(!pager.request(5));
    assert!(pager.request(4));
    assert_eq!(pager.current(), 4);
    assert_eq!(pager.current_page(), 5);
}

#[test]
fn pagination_visible_pages_and_ellipsis_gaps_for_fixed_and_adaptive_windows() {
    let fixed = PaginationWindow::Fixed(nz(3));
    let mid = Pagination::new(4, 10).expect("Page 5 of 10");
    assert_eq!(mid.visible_pages(fixed), vec![1, 4, 5, 6, 10]);
    assert_eq!(mid.ellipsis_gaps(fixed), vec![2..4, 7..10]);

    let adaptive = PaginationWindow::Adaptive {
        edge: nz(5),
        middle: nz(7),
    };
    let start = Pagination::new(0, 50).expect("Page 1 of 50");
    assert_eq!(start.visible_pages(adaptive), vec![1, 2, 3, 4, 5, 50]);
    assert_eq!(start.ellipsis_gaps(adaptive), vec![6..50]);

    let center = Pagination::new(24, 50).expect("Page 25 of 50");
    assert_eq!(
        center.visible_pages(adaptive),
        vec![1, 22, 23, 24, 25, 26, 27, 28, 50]
    );
    assert_eq!(center.ellipsis_gaps(adaptive), vec![2..22, 29..50]);

    let end = Pagination::new(49, 50).expect("Page 50 of 50");
    assert_eq!(end.visible_pages(adaptive), vec![1, 46, 47, 48, 49, 50]);
    assert_eq!(end.ellipsis_gaps(adaptive), vec![2..46]);
}

#[test]
fn pagination_apply_command_handles_navigation_pages_ellipsis_and_hidden_items() {
    let fixed = PaginationWindow::Fixed(nz(3));
    let mut pager = Pagination::new(4, 10).expect("Page 5 of 10");

    assert_eq!(
        pager.apply_command(fixed, false, "previous", None),
        Some(PaginationCommandResult::PageChanged(3))
    );
    assert_eq!(pager.current_page(), 4);

    assert_eq!(
        pager.apply_command(fixed, false, "ellipsis-2-3", None),
        Some(PaginationCommandResult::EllipsisToggled(2..3))
    );
    assert_eq!(
        pager.apply_command(fixed, false, "ellipsis-9-10", None),
        None
    );

    assert_eq!(pager.apply_command(fixed, false, "hidden-2", None), None);
    assert_eq!(
        pager.apply_command(fixed, false, "hidden-8", Some(2..3)),
        None
    );
    assert_eq!(
        pager.apply_command(fixed, false, "hidden-2", Some(2..3)),
        Some(PaginationCommandResult::PageChanged(1))
    );
    assert_eq!(pager.current_page(), 2);

    assert_eq!(
        pager.apply_command(fixed, false, "page-10", None),
        Some(PaginationCommandResult::PageChanged(9))
    );
    assert_eq!(pager.apply_command(fixed, false, "next", None), None);

    // Compact mode only accepts previous and next navigation.
    assert_eq!(pager.apply_command(fixed, true, "page-1", None), None);
    assert_eq!(pager.apply_command(fixed, true, "ellipsis-2-8", None), None);
    assert_eq!(
        pager.apply_command(fixed, true, "previous", None),
        Some(PaginationCommandResult::PageChanged(8))
    );
}

#[test]
fn pagination_render_controls_supports_sizes_compact_disabled_and_selected_state() {
    for (size, expected_label, expected_px) in [
        (PaginationSize::XSmall, "XSmall", "20"),
        (PaginationSize::Small, "Small", "24"),
        (PaginationSize::Medium, "Medium", "32"),
        (PaginationSize::Large, "Large", "32"),
    ] {
        assert_eq!(size.label(), expected_label);
        assert_eq!(size.button_size(), expected_px);

        let pager = Pagination::new(4, 10).expect("Page 5 of 10");
        let options = PaginationOptions {
            size,
            ..PaginationOptions::default()
        };
        let html = pager.render_controls("pg", "select_page", &options);
        assert_eq!(attr(&html, "id"), Some("pg"));
        assert_eq!(attr(&html, "axis"), Some("horizontal"));

        let prev = find_by_id(&html, "pg-previous").expect("previous button");
        assert!(has_class(prev, "kit-pagination-nav"));
        assert_eq!(attr(prev, "ewe:on:tap"), Some("select_page"));

        let current = find_by_id(&html, "pg-page-5").expect("current page button");
        assert!(has_class(current, "input-gallery-current"));
        assert!(has_class(current, "selected-face"));
        assert_eq!(attr(current, "width"), Some(expected_px));
        assert_eq!(attr(current, "height"), Some(expected_px));
        assert_eq!(attr(current, "enabled"), Some("false"));

        let ellipsis = find_by_id(&html, "pg-ellipsis-2-4").expect("left ellipsis");
        assert!(has_class(ellipsis, "kit-pagination-ellipsis-btn"));
    }

    let compact_opts = PaginationOptions {
        compact: true,
        ..PaginationOptions::default()
    };
    let compact = Pagination::new(2, 10)
        .expect("Page 3 of 10")
        .render_controls("pg-compact", "select_page", &compact_opts);
    assert_eq!(compact.children.len(), 2);
    let compact_prev = find_by_id(&compact, "pg-compact-previous").expect("compact prev");
    assert!(has_class(compact_prev, "kit-pagination-compact-btn"));
    assert!(find_by_id(&compact, "pg-compact-page-3").is_none());

    let disabled_opts = PaginationOptions {
        enabled: false,
        ..PaginationOptions::default()
    };
    let disabled = Pagination::new(3, 10)
        .expect("Page 4 of 10")
        .render_controls("pg-locked", "select_page", &disabled_opts);
    let locked_next = find_by_id(&disabled, "pg-locked-next").expect("locked next");
    assert!(has_class(locked_next, "kit-pagination-disabled"));
    assert_eq!(attr(locked_next, "enabled"), Some("false"));
    assert_eq!(attr(locked_next, "ewe:on:tap"), None);
}

#[test]
fn pagination_render_gap_menu_render_numbered_and_render_basic() {
    let menu = Pagination::render_gap_menu("pg", 6..50, "select_page");
    assert_eq!(attr(&menu, "height"), Some("240"));
    assert_eq!(menu.children.len(), 44);
    assert!(find_by_id(&menu, "pg-hidden-6").is_some());
    assert!(find_by_id(&menu, "pg-hidden-49").is_some());

    let first = Pagination::new(0, 5).expect("Page 1 of 5");
    let numbered = first.render_numbered("num", nz(3), "Prev", "Next", "go", true);
    let prev = find_by_id(&numbered, "num-previous").expect("numbered prev");
    assert_eq!(attr(prev, "enabled"), Some("false"));
    let page_1 = find_by_id(&numbered, "num-page-1").expect("page 1");
    assert_eq!(attr(page_1, "enabled"), Some("false"));
    let next = find_by_id(&numbered, "num-next").expect("numbered next");
    assert_eq!(attr(next, "enabled"), Some("true"));

    let basic = first.render("basic", "Prev", "Next", "go_prev", "go_next");
    assert_eq!(
        attr(
            find_by_id(&basic, "basic-previous").expect("basic prev"),
            "enabled"
        ),
        Some("false")
    );
    assert_eq!(
        attr(
            find_by_id(&basic, "basic-next").expect("basic next"),
            "enabled"
        ),
        Some("true")
    );
}

#[test]
fn pagination_preserves_direction_neutral_element_inside_ltr_and_rtl_containers() {
    for dir in ["ltr", "rtl"] {
        let rendered = Pagination::new(4, 10)
            .expect("Page 5 of 10")
            .render_controls("dir-pg", "select_page", &PaginationOptions::default());
        let mut container = Html::view_element(
            "Stack",
            vec![
                ("id".into(), format!("container-{dir}").into()),
                ("dir".into(), dir.into()),
            ],
            false,
        );
        container.children.push(rendered);

        assert_eq!(attr(&container, "dir"), Some(dir));
        let child = &container.children[0];
        assert_eq!(attr(child, "id"), Some("dir-pg"));
        assert_eq!(attr(child, "dir"), None);
    }
}
