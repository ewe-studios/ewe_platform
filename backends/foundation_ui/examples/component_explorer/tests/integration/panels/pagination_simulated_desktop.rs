//! Measure both rendered Next controls on the simulated desktop.

use crate::simulated_pagination::{open, resize, EDITABLE_NEXT, LOCKED_NEXT};
use foundation_core::valtron::valtron_test;

#[valtron_test]
async fn pagination_next_controls_fit_inside_the_panel() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            let panel = desktop
                .named_bounds("panel-content")
                .expect("Draw the panel");
            for name in [EDITABLE_NEXT, LOCKED_NEXT] {
                let control = desktop.named_bounds(name).expect("Draw the Next control");
                assert!(
                    control.left() >= panel.left() && control.right() <= panel.right(),
                    "{name}: {control:?} extends beyond {panel:?} at width {width}, server = {server}"
                );
            }
        }
    }
}

#[valtron_test]
async fn gaps_offer_only_hidden_pages_and_preserve_the_other_rows() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        assert!(desktop.enter_named("pagination-default-ellipsis-7-10"));
        for number in 6..=10 {
            assert_eq!(
                desktop
                    .named_value(&format!("pagination-default-hidden-{number}"))
                    .is_some(),
                (7..10).contains(&number)
            );
        }
        assert_eq!(
            desktop.named_text("pagination-changes").as_deref(),
            Some("Page changes: 0")
        );
        assert!(desktop.enter_named("pagination-default-hidden-7"));
        assert_eq!(
            desktop.named_text("pagination-default-current").as_deref(),
            Some("Page 7 of 10")
        );
        assert_eq!(
            desktop.named_text("pagination-current").as_deref(),
            Some("Page 1 of 50")
        );
        assert_eq!(
            desktop.named_text("pagination-changes").as_deref(),
            Some("Page changes: 1")
        );
        assert!(desktop.enter_named("pagination-ellipsis-6-50"));
        for number in 6..50 {
            assert!(desktop
                .named_value(&format!("pagination-hidden-{number}"))
                .is_some());
        }
        assert!(desktop.enter_named("pagination-hidden-10"));
        assert_eq!(
            desktop.named_text("pagination-current").as_deref(),
            Some("Page 10 of 50")
        );
        for number in 7..=13 {
            assert!(desktop
                .named_value(&format!("pagination-page-{number}"))
                .is_some());
        }
        assert!(desktop.enter_named("pagination-size"));
        assert!(desktop.enter_named("pagination-size-large"));
        assert_eq!(
            desktop.named_text("pagination-default-current").as_deref(),
            Some("Page 7 of 10")
        );
        assert_eq!(
            desktop.named_text("pagination-changes").as_deref(),
            Some("Page changes: 2")
        );
    }
}
