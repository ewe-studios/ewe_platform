//! Verify Image assets, renderer bounds and accessibility on the simulated desktop.

use crate::simulated_image::{click, open, open_gallery};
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

// The reference loads a remote file. Explorer uses its bundled search image in both modes.
#[valtron_test]
async fn vector_example_centers_the_bundled_image_inside_the_detail() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (width, height) in [(1320_u16, 1000.), (640, 760.)] {
            app.resize(size(px(f32::from(width)), px(height)));
            let path = app
                .resolved_image_path("image-svg")
                .expect("Resolve the bundled vector");
            assert!(path.ends_with("desktop-media/search.svg"));
            assert!(path.is_file());
            let frame = app.named_bounds("image-svg-frame").unwrap();
            let picture = app.named_bounds("image-svg").unwrap();
            let viewport = app.named_bounds("panel-detail-scroll").unwrap();
            assert!(frame.left() >= viewport.left() && frame.right() <= viewport.right());
            assert!(frame.size.width <= px(480.) && frame.size.width >= picture.size.width);
            if width == 1320 {
                assert_eq!(frame.size.width, px(480.));
            }
            assert_eq!(frame.size.height, px(180.));
            assert_eq!(picture.size, size(px(96.), px(96.)));
            assert_eq!(picture.center(), frame.center());
            assert!(
                app.named_bounds("image-svg-title").unwrap().bottom()
                    <= app.named_bounds("image-svg-help").unwrap().top()
            );
            assert!(app.named_bounds("image-svg-help").unwrap().bottom() <= frame.top());
            assert!(frame.bottom() <= app.named_bounds("image-sample").unwrap().top());
            accessible(&app, &[("Image", "Blue magnifying glass")]);
        }
    }
}

fn chart(app: &HeadlessDesktop, page: usize, failed: bool) {
    let (file, description) = match page {
        1 => (
            "visits.png",
            "Visits by day. Monday 4, Tuesday 7, Wednesday 5.",
        ),
        2 => ("trend.png", "An upward trend across five days."),
        3 => (
            "shares.png",
            "Three stacked bars compare the two traffic sources.",
        ),
        _ => panic!("Unexpected chart {page}"),
    };
    let (file, label) = if failed {
        (
            "unavailable.png",
            format!("Image unavailable. {description}"),
        )
    } else {
        (file, description.to_owned())
    };
    assert_eq!(
        app.image_source("image-sample"),
        Some(format!("/explorer-media/{file}"))
    );
    assert_eq!(app.resolved_image_path("image-sample").is_none(), failed);
    accessible(
        app,
        &[
            ("Image", &label),
            ("Button", "Previous"),
            ("Button", "Next"),
        ],
    );
}

// A failure belongs to one chart. Each input moves one place and stops at either end.
#[valtron_test]
async fn chart_source_path_and_accessibility_follow_pointer_and_keyboard_navigation() {
    for server in [false, true] {
        let mut app = open(server).await;
        chart(&app, 1, false);
        assert!(!app.enter_named("image-previous"));
        click(&mut app, "image-previous");
        chart(&app, 1, false);
        click(&mut app, "image-next");
        chart(&app, 2, false);
        click(&mut app, "image-fail");
        chart(&app, 2, true);
        assert!(app.enter_named("image-next"));
        chart(&app, 3, false);
        assert!(!app.enter_named("image-next"));
        click(&mut app, "image-next");
        chart(&app, 3, false);
        click(&mut app, "image-previous");
        chart(&app, 2, true);
        assert!(app.enter_named("image-previous"));
        chart(&app, 1, false);
        assert!(app.enter_named("image-next"));
        chart(&app, 2, true);
        assert!(app.enter_named("panel-back"));
        assert!(app.enter_named("Image"));
        chart(&app, 2, true);
        assert!(app.enter_named("image-retry"));
        chart(&app, 2, false);
        assert!(app.enter_named("image-fail"));
        assert!(app.enter_named("image-reset"));
        chart(&app, 1, false);
        assert!(app.enter_named("image-next"));
        chart(&app, 2, false);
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
        assert!(path.ends_with("desktop-media/visits.png"));
        assert!(app.enter_named("gallery-image-fail"));
        assert!(app.resolved_image_path("gallery-image-sample").is_none());
        assert_eq!(
            app.image_source("gallery-image-sample").as_deref(),
            Some("/explorer-media/unavailable.png")
        );
        let chevron = app.named_bounds("Image").expect("Draw Image chevron");
        let point = chevron.center();
        app.pointer_press(point);
        app.pointer_release(point);
        assert_eq!(
            app.image_source("image-sample").as_deref(),
            Some("/explorer-media/unavailable.png")
        );
        assert!(app.enter_named("image-retry"));
        assert_eq!(
            app.image_source("image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
        assert!(app.enter_named("image-fail"));
        assert!(app.enter_named("image-reset"));
        assert_eq!(
            app.image_source("image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
        assert!(app.enter_named("panel-back"));
        assert_eq!(
            app.image_source("gallery-image-sample").as_deref(),
            Some("/explorer-media/visits.png")
        );
    }
}
