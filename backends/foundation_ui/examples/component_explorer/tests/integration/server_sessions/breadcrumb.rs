//! Verify link actions on a signed Explorer session.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_breadcrumb_replaces_only_the_selection() {
    let mut panel = Panel::open("Breadcrumb").await;
    for id in [
        "default-home",
        "default-documents",
        "default-projects",
        "home",
    ] {
        assert!(named(&panel.view, &format!("breadcrumb-{id}"))["actions"]["TAP"].is_null());
    }
    for label in ["Documents", "Projects", "Current"] {
        panel
            .tap(&format!("breadcrumb-{}", label.to_lowercase()))
            .await;
        assert_eq!(
            named(&panel.view, "breadcrumb-result")["text"],
            format!("Selected: {label}")
        );
        assert_eq!(named(&panel.view, "breadcrumb-current")["text"], "Current");
        assert_eq!(
            named(&panel.view, "breadcrumb-default-projects")["text"],
            "Projects"
        );
    }
}
