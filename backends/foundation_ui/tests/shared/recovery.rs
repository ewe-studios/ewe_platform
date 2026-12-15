use foundation_ui::shared::{
    attachment::{AttachmentRetry, AttachmentStatus},
    carousel::{CarouselDirection, CarouselState},
};

#[test]
fn a_retry_ignores_old_or_removed_attempts() {
    let mut attachment = AttachmentRetry::default();
    let old = attachment.retry().unwrap();
    assert!(attachment.complete(old, false));
    let current = attachment.retry().unwrap();
    assert_ne!(old, current);
    assert!(!attachment.complete(old, true));
    assert_eq!(attachment.status(), AttachmentStatus::Retrying(current));
    attachment.remove();
    assert!(!attachment.complete(current, true));
    assert_eq!(attachment.status(), AttachmentStatus::Removed);
    assert_eq!(attachment.retry(), None);
}

#[test]
fn a_carousel_keeps_its_position_at_both_edges() {
    let mut carousel = CarouselState::default();
    assert_eq!(carousel.current(0), None);
    assert_eq!(carousel.current(3), Some(0));
    assert!(!carousel.previous());
    assert!(carousel.next(3));
    assert_eq!(carousel.current(3), Some(1));
    assert!(carousel.next(3));
    assert!(!carousel.next(3));
    assert_eq!(carousel.current(3), Some(2));
    assert!(carousel.previous());
    assert_eq!(carousel.current(3), Some(1));
}

// WHY: Pagination selects an item directly and reports one change per new item.
// WHAT: Select a valid index once and retain it after a duplicate or invalid request.
#[test]
fn carousel_pagination_accepts_each_valid_selection_once() {
    let mut carousel = CarouselState::default();
    assert!(carousel.select(2, 3));
    assert!(!carousel.select(2, 3));
    assert!(!carousel.select(3, 3));
    assert_eq!(carousel.current(3), Some(2));
}

// WHY: A loop can navigate at either end but needs two available items.
// WHAT: Resolve the destination for the first and last items in both modes.
#[test]
fn carousel_navigation_wraps_only_in_looping_mode() {
    use CarouselDirection::{Next, Previous};

    let mut carousel = CarouselState::default();
    assert_eq!(carousel.destination(3, Previous, false), None);
    assert_eq!(carousel.destination(3, Previous, true), Some(2));
    assert_eq!(carousel.destination(1, Previous, true), None);
    assert_eq!(carousel.destination(0, Next, true), None);
    assert!(carousel.select(2, 3));
    assert_eq!(carousel.destination(3, Next, false), None);
    assert_eq!(carousel.destination(3, Next, true), Some(0));
}
