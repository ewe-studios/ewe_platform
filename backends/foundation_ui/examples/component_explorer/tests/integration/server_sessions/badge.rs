//! Check Size changes on the signed desktop route.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_badge_changes_size_without_changing_the_examples() {
    let mut panel = Panel::open("Badge").await;
    assert_eq!(
        named(&panel.view, "badge-current-size")["text"],
        "Size: Medium"
    );
    for size in ["XSmall", "Small", "Large", "Medium"] {
        panel.tap("badge-current-size").await;
        panel
            .tap(&format!("badge-size-{}", size.to_lowercase()))
            .await;
        assert_eq!(
            named(&panel.view, "badge-current-size")["text"],
            format!("Size: {size}")
        );
        for (name, count) in [
            ("badge-bell-count", "3"),
            ("badge-inbox-count", "99+"),
            ("badge-nested-check-count", "99+"),
            ("badge-nested-star-count", "2"),
            ("badge-nested-asterisk-count", "3"),
        ] {
            assert_eq!(named(&panel.view, name)["text"], count, "{name} at {size}");
        }
    }
}
