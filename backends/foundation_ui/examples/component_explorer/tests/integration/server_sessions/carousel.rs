//! Check application selection through signed actions.
use super::{named, Panel};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn signed_carousel_commands_and_arrows_share_the_report() {
    let mut panel = Panel::open("Carousel").await;
    for (id, index) in [
        ("controlled-last", 3),
        ("carousel-controlled-previous", 2),
        ("controlled-first", 1),
        ("carousel-horizontal-next", 1),
    ] {
        panel.tap(id).await;
        assert_eq!(
            named(&panel.view, "carousel-controlled-report")["text"],
            format!("Selected slide: {index}")
        );
    }
}
