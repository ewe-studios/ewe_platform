//! Verify the local vector example and the separate chart browser on desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::{explorer, type_into};

async fn open(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    type_into(&mut app, "component-search", "image");
    assert!(app.enter_named("Image"));
    app.redraw();
    app
}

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
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            app.resize(size(px(width), px(height)));
            assert_eq!(
                app.named_text("image-svg-title").as_deref(),
                Some("Remote SVG")
            );
            assert!(app.named_text("image-svg-help").unwrap().contains("local"));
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
            if width == 1320. {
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

fn click(app: &mut HeadlessDesktop, name: &str) {
    let viewport = app.named_bounds("panel-detail-scroll").unwrap();
    let item = app.named_bounds(name).unwrap();
    if item.top() < viewport.top() || item.bottom() > viewport.bottom() {
        app.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), viewport.center().y - item.center().y)),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        app.redraw();
    }
    let target = app.named_bounds(name).unwrap().center();
    assert!(viewport.contains(&target), "Reach {name}");
    app.pointer_press(target);
    app.pointer_release(target);
    app.redraw();
}

fn chart(app: &mut HeadlessDesktop, page: usize, failed: bool) {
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
        app.named_text("image-position"),
        Some(format!("Image {page} of 3"))
    );
    assert_eq!(
        app.image_source("image-sample"),
        Some(format!("/explorer-media/{file}"))
    );
    assert_eq!(app.resolved_image_path("image-sample").is_none(), failed);
    assert_eq!(
        app.named_text("image-description").as_deref(),
        Some(label.as_str())
    );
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
async fn failed_chart_retains_its_description_across_pointer_and_keyboard_navigation() {
    for server in [false, true] {
        let mut app = open(server).await;
        chart(&mut app, 1, false);
        assert!(!app.enter_named("image-previous"));
        click(&mut app, "image-previous");
        chart(&mut app, 1, false);
        click(&mut app, "image-next");
        chart(&mut app, 2, false);
        click(&mut app, "image-fail");
        chart(&mut app, 2, true);
        assert!(app.enter_named("image-next"));
        chart(&mut app, 3, false);
        assert!(!app.enter_named("image-next"));
        click(&mut app, "image-next");
        chart(&mut app, 3, false);
        click(&mut app, "image-previous");
        chart(&mut app, 2, true);
        assert!(app.enter_named("image-previous"));
        chart(&mut app, 1, false);
        assert!(app.enter_named("image-next"));
        chart(&mut app, 2, true);
        assert!(app.enter_named("panel-back"));
        assert_eq!(app.focused_name().as_deref(), Some("Image"));
        assert_eq!(
            app.named_value("component-search").as_deref(),
            Some("image")
        );
        assert_eq!(
            app.named_text("gallery-image-description").as_deref(),
            Some("Image unavailable. An upward trend across five days.")
        );
        assert!(app.enter_named("Image"));
        chart(&mut app, 2, true);
        assert!(app.enter_named("image-retry"));
        chart(&mut app, 2, false);
        assert!(app.enter_named("image-fail"));
        assert!(app.enter_named("image-reset"));
        chart(&mut app, 1, false);
        assert!(app.enter_named("image-next"));
        chart(&mut app, 2, false);
    }
}
