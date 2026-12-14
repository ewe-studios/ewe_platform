use foundation_ui::shared::{
    attachment::{AttachmentRetry, AttachmentStatus},
    carousel::CarouselState,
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
