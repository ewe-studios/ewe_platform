//! Verify `LiveRegion` announcement priorities, state updates, silent clears, and rendering.

use foundation_ui::components::language::{AnnouncementPriority, LiveRegion};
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

fn text_content(node: &Html) -> String {
    let mut out = String::new();
    if let Some(text) = &node.text {
        out.push_str(text.as_ref());
    }
    for child in &node.children {
        out.push_str(&text_content(child));
    }
    out
}

#[test]
fn live_region_initial_message_does_not_queue_spoken_announcement() {
    let region = LiveRegion::new("live-region-save-status", AnnouncementPriority::Polite)
        .with_initial_message("Not saved")
        .with_utility_classes("kit-live-status kit-live-status-gap");

    assert_eq!(region.priority(), AnnouncementPriority::Polite);
    assert_eq!(region.message(), "Not saved");
    assert_eq!(region.announcement_count(), 0);
    assert_eq!(region.announcements().len(), 0);

    let html = region.render();
    assert_eq!(attr(&html, "id"), Some("live-region-save-status"));
    assert!(has_class(&html, "live-region-polite"));
    assert!(has_class(&html, "kit-live-status"));
    assert!(has_class(&html, "kit-live-status-gap"));
    assert_eq!(text_content(&html), "Not saved");
}

#[test]
fn live_region_updates_deduplicate_and_clear_silently_without_announcing() {
    let mut region = LiveRegion::new("live-region-error-status", AnnouncementPriority::Assertive);
    assert_eq!(region.priority(), AnnouncementPriority::Assertive);
    assert_eq!(region.message(), "");
    assert_eq!(region.announcement_count(), 0);

    assert!(region.update("Could not save: disk full"));
    assert!(!region.update("Could not save: disk full"));
    assert_eq!(region.message(), "Could not save: disk full");
    assert_eq!(region.announcement_count(), 1);
    assert_eq!(
        region.announcements()[0].as_ref(),
        "Could not save: disk full"
    );

    assert!(region.clear_silently());
    assert!(!region.clear_silently());
    assert_eq!(region.message(), "");
    assert_eq!(region.announcement_count(), 1);

    assert!(region.update("Saved 1 time"));
    assert!(region.update("Saved 2 times"));
    assert_eq!(region.announcement_count(), 3);
    assert_eq!(region.announcements()[1].as_ref(), "Saved 1 time");
    assert_eq!(region.announcements()[2].as_ref(), "Saved 2 times");
}

#[test]
fn live_region_set_utility_classes_preserves_priority_class_and_direction_neutrality() {
    let mut region = LiveRegion::new("live-region-assertive", AnnouncementPriority::Assertive)
        .with_utility_classes("kit-live-status kit-live-error kit-live-status-empty");
    let empty_html = region.render();
    assert!(has_class(&empty_html, "live-region-assertive"));
    assert!(has_class(&empty_html, "kit-live-status-empty"));
    assert_eq!(attr(&empty_html, "dir"), None);

    region.update("Could not save: disk full");
    region.set_utility_classes("kit-live-status kit-live-error kit-live-status-gap");
    let active_html = region.render();
    assert_eq!(attr(&active_html, "id"), Some("live-region-assertive"));
    assert!(has_class(&active_html, "live-region-assertive"));
    assert!(has_class(&active_html, "kit-live-status-gap"));
    assert!(!has_class(&active_html, "kit-live-status-empty"));
    assert_eq!(text_content(&active_html), "Could not save: disk full");
    assert_eq!(attr(&active_html, "dir"), None);
}
