//! Verify independent disclosure and error states in a signed server session.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_bubble_keeps_the_disclosure_open_when_showing_error_details() {
    let mut panel = Panel::open("Bubble").await;
    panel.tap("bubble-toggle-details").await;
    assert_eq!(
        named(&panel.view, "bubble-toggle-details")["text"],
        "Show less"
    );
    panel.tap("bubble-show-error").await;
    assert_eq!(
        named(&panel.view, "bubble-error-title")["text"],
        "Build command failed"
    );
    assert_eq!(
        named(&panel.view, "bubble-error-reason")["text"],
        "The workspace lockfile could not be found."
    );
    assert_eq!(
        named(&panel.view, "bubble-toggle-details")["text"],
        "Show less"
    );
    assert_eq!(
        named(&panel.view, "bubble-menu-advice")["text"],
        "Update the menu focus token separately from its pointer hover state."
    );

    panel.tap("bubble-show-error").await;
    assert_eq!(
        named(&panel.view, "bubble-toggle-details")["text"],
        "Show less"
    );
    assert!(!panel.view.snapshot_json().contains("bubble-error-title"));
    panel.tap("bubble-toggle-details").await;
    assert_eq!(
        named(&panel.view, "bubble-toggle-details")["text"],
        "Show more"
    );
}
