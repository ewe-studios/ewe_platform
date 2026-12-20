//! Check the width of the rendered Rating panel at three desktop sizes.

use crate::simulated_rating::{open, resize};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::px;

#[valtron_test]
async fn both_final_stars_stay_inside_the_panel() {
    for server in [false, true] {
        let mut desktop = open(server).await;
        for (prefix, score) in [
            ("rating-stars", 3),
            ("rating-green", 3),
            ("rating-disabled", 2),
        ] {
            for index in 1..=5 {
                let name = format!("{prefix}-{index}");
                assert_eq!(desktop.checked_flag(&name), Some(index <= score));
                let shape = if index <= score { "star-fill" } else { "star" };
                assert_eq!(
                    desktop.image_source(&format!("{name}-icon")),
                    Some(format!("/explorer-media/{shape}.svg"))
                );
            }
        }
        let fourth = desktop
            .named_bounds("rating-stars-4")
            .expect("Find star four")
            .center();
        desktop.pointer_hover(fourth);
        desktop.redraw();
        assert_eq!(
            desktop.named_text_color("rating-stars-4-icon").as_deref(),
            Some("#ca8a04")
        );
        assert_eq!(desktop.checked_flag("rating-stars-4"), Some(false));
        assert_eq!(
            desktop.named_text_color("rating-stars-5-icon").as_deref(),
            Some("#0a0a0a")
        );
        let away = desktop
            .named_bounds("panel-title")
            .expect("Find the title")
            .center();
        desktop.pointer_hover(away);
        desktop.redraw();
        assert_eq!(
            desktop.named_text_color("rating-stars-4-icon").as_deref(),
            Some("#0a0a0a")
        );
        resize(&mut desktop, 1141.);
        for name in [
            "rating-stars-frame",
            "rating-disabled-frame",
            "rating-green-frame",
        ] {
            let frame = desktop.named_bounds(name).expect("Draw the sample frame");
            assert_eq!(frame.left(), px(271.));
            assert_eq!(frame.size.width, px(854.));
        }
        for width in [1320., 640.] {
            resize(&mut desktop, width);
            let panel = desktop
                .named_bounds("panel-content")
                .expect("Draw the panel");
            for name in ["rating-stars-5", "rating-disabled-5"] {
                let star = desktop.named_bounds(name).expect("Draw the final star");
                desktop
                    .named_bounds(&format!("{name}-icon"))
                    .expect("Draw the star icon inside the radio button");
                assert!(
                    star.left() >= panel.left() && star.right() <= panel.right(),
                    "{name} {star:?} extends beyond {panel:?} at width {width}, server = {server}"
                );
            }
        }
    }
}
