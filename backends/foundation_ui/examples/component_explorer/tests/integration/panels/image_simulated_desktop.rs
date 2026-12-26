//! Verify Image assets, renderer bounds and accessibility on the simulated desktop.

use crate::simulated_image::{open, open_gallery};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

fn accessible(app: &HeadlessDesktop, expected: &[(&str, &str)]) {
    let tree: serde_json::Value =
        serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
    for &(role, label) in expected {
        let count = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .map(|node| &node["aria"])
            .filter(|aria| aria["role"] == role && aria["label"] == label)
            .count();
        assert_eq!(count, 1, "Expose one {role} named {label}");
    }
}

#[valtron_test]
async fn vector_example_centers_the_bundled_image_inside_the_detail() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (width, height) in [(1320_u16, 1000.), (640, 760.)] {
            app.resize(size(px(f32::from(width)), px(height)));
            let path = app
                .resolved_image_path("image-svg")
                .expect("Resolve the bundled vector");
            assert!(path.ends_with("desktop-media/sdk.svg"));
            assert!(path.is_file());
            assert_eq!(
                app.image_source("image-svg").as_deref(),
                Some("/explorer-media/sdk.svg")
            );
            let frame = app.named_bounds("image-svg-frame").unwrap();
            let picture = app.named_bounds("image-svg").unwrap();
            let viewport = app.named_bounds("panel-detail-scroll").unwrap();
            assert!(frame.left() >= viewport.left() && frame.right() <= viewport.right());
            assert!(frame.size.width <= px(480.) && frame.size.width >= picture.size.width);
            if width == 1320 {
                assert_eq!(frame.size.width, px(480.));
            }
            assert_eq!(frame.size.height, px(180.));
            assert_eq!(picture.size, size(px(158.), px(96.)));
            assert!((picture.center().x - frame.center().x).abs() <= px(1.));
            assert!((picture.center().y - frame.center().y).abs() <= px(1.));
            assert_eq!(
                app.named_text("image-svg-title").as_deref(),
                Some("Remote SVG")
            );
            assert_eq!(
                app.named_text("image-svg-help").as_deref(),
                Some("Loads and renders an SVG from a remote URL.")
            );
            assert!(
                app.named_bounds("image-svg-title").unwrap().bottom()
                    <= app.named_bounds("image-svg-help").unwrap().top()
            );
            assert!(app.named_bounds("image-svg-help").unwrap().bottom() <= frame.top());
            for legacy in [
                "image-sample",
                "image-previous",
                "image-next",
                "image-fail",
                "image-retry",
                "image-reset",
            ] {
                assert!(app.named_bounds(legacy).is_none(), "Omit legacy {legacy}");
            }
            accessible(&app, &[("Image", "Python and Rust artwork")]);
        }
    }
}

#[valtron_test]
async fn preview_image_path_and_source_follow_the_detail_round_trip() {
    for server in [false, true] {
        let mut app = open_gallery(server).await;
        crate::type_into(&mut app, "component-search", "image");
        let path = app
            .resolved_image_path("gallery-image-sample")
            .expect("Resolve the exact registered image key in either mode");
        assert!(path.ends_with("desktop-media/sdk.svg"));
        assert_eq!(
            app.image_source("gallery-image-sample").as_deref(),
            Some("/explorer-media/sdk.svg")
        );
        let chevron = app.named_bounds("Image").expect("Draw Image chevron");
        let point = chevron.center();
        app.pointer_press(point);
        app.pointer_release(point);
        assert_eq!(
            app.image_source("image-svg").as_deref(),
            Some("/explorer-media/sdk.svg")
        );
        assert_eq!(
            app.named_text("image-svg-title").as_deref(),
            Some("Remote SVG")
        );
        assert!(app.enter_named("panel-back"));
        assert_eq!(
            app.image_source("gallery-image-sample").as_deref(),
            Some("/explorer-media/sdk.svg")
        );
    }
}
