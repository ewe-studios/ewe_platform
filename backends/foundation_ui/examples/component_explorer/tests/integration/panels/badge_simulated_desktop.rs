//! Check the Badge renderer geometry, paint and raw tree contracts.

use crate::simulated_badge::{accessible_names, open, preview};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

fn expose_once(app: &HeadlessDesktop, expected: &[&str]) {
    let names = accessible_names(app);
    for &name in expected {
        assert_eq!(
            names.iter().filter(|actual| *actual == name).count(),
            1,
            "Expose {name} once"
        );
    }
}

fn expose_inbox(app: &HeadlessDesktop, unread: &str) {
    expose_once(app, &["Inbox", unread, "Available", "Pinned"]);
}

#[valtron_test]
async fn inbox_updates_expose_each_label_once() {
    for server in [false, true] {
        let mut app = preview(server).await;
        expose_inbox(&app, "3 unread messages");
        assert!(app.focus_named("gallery-badge-count"));
        app.press_key("enter");
        app.redraw();
        expose_inbox(&app, "103 unread messages");
        let target = app.named_bounds("gallery-badge-count").unwrap().center();
        app.pointer_press(target);
        app.pointer_release(target);
        app.redraw();
        expose_inbox(&app, "3 unread messages");
        assert!(app.enter_named("gallery-badge-count"));
        app.redraw();
        expose_inbox(&app, "103 unread messages");
        assert!(app.enter_named("gallery-badge-reset"));
        app.redraw();
        expose_inbox(&app, "3 unread messages");
        assert!(app.enter_named("gallery-badge-clear"));
        app.redraw();
        assert!(app.named_bounds("gallery-badge-unread").is_none());
        expose_once(&app, &["Inbox", "Available", "Pinned"]);
        assert!(app.enter_named("gallery-badge-count"));
        app.redraw();
        expose_inbox(&app, "3 unread messages");
    }
}

#[valtron_test]
async fn paired_counts_align_and_each_description_appears_once() {
    for server in [false, true] {
        let app = open(server).await;
        for (small, large) in [
            ("badge-bell-count", "badge-inbox-count"),
            ("badge-first-count", "badge-second-count"),
        ] {
            let left = app.named_bounds(small).unwrap();
            let right = app.named_bounds(large).unwrap();
            assert!(left.right() <= right.left());
            assert_eq!(left.top(), right.top());
        }
        expose_once(
            &app,
            &[
                "3 notifications",
                "103 inbox messages",
                "3 messages for Sara Li",
                "103 messages for Alex Kim",
            ],
        );
    }
}

#[valtron_test]
async fn status_and_nested_indicators_expose_each_description_once() {
    for server in [false, true] {
        let app = open(server).await;
        for name in [
            "badge-check",
            "badge-star",
            "badge-nested-check",
            "badge-nested-star",
            "badge-nested-asterisk",
            "badge-nested-sun",
        ] {
            assert!(app.named_bounds(name).is_some(), "Draw {name}");
        }
        expose_once(
            &app,
            &[
                "Verified",
                "Favorite",
                "212 messages",
                "2 messages",
                "3 messages",
                "Online",
                "Verified account",
                "Favorite account",
                "Important account",
                "Daytime",
            ],
        );
    }
}

#[valtron_test]
async fn size_changes_keep_the_two_indicators_apart() {
    for server in [false, true] {
        let mut app = open(server).await;
        app.resize(size(px(1320.), px(1200.)));
        for (choice, diameter, portrait, host) in [
            ("badge-size-xsmall", 10., 16., 12.),
            ("badge-size-small", 10., 24., 14.),
            ("badge-size-large", 24., 80., 24.),
            ("badge-size-medium", 16., 48., 16.),
        ] {
            assert!(app.enter_named("badge-current-size"));
            app.redraw();
            assert!(app.enter_named(choice));
            app.redraw();
            assert_eq!(
                app.named_bounds("badge-check").unwrap().size,
                size(px(diameter), px(diameter))
            );
            assert_eq!(
                app.named_bounds("badge-green-dot").unwrap().size,
                size(px(6.), px(6.))
            );
            for (name, side) in [
                ("badge-first-avatar", portrait),
                ("badge-bell-glyph", host),
                ("badge-inbox-glyph", host),
                ("badge-favorite-avatar", 80.),
                ("badge-day-avatar", 24.),
            ] {
                assert_eq!(
                    app.named_bounds(name).unwrap().size,
                    size(px(side), px(side)),
                    "{name}"
                );
            }
            for (outer, inner) in [
                ("badge-nested-check-count", "badge-nested-check"),
                ("badge-nested-star-count", "badge-nested-star"),
                ("badge-nested-asterisk-count", "badge-nested-asterisk"),
                ("badge-nested-sun-dot", "badge-nested-sun"),
            ] {
                let top = app.named_bounds(outer).unwrap();
                let bottom = app.named_bounds(inner).unwrap();
                assert!(top.bottom() <= bottom.top(), "Separate {outer} and {inner}");
            }
        }
    }
}

// Each size starts with a fresh view. Geometry failures cannot skip the paint checks.
async fn inspect_paint(choice: &str, server: bool) {
    let mut app = open(server).await;

    assert!(app.enter_named("badge-current-size"));
    app.redraw();
    check_size_menu(&mut app, "badge-size-medium");
    assert!(app.enter_named(choice));
    app.redraw();
    assert!(app.named_bounds(choice).is_none());
    check_glyphs(&mut app, choice);
    let scale = app.scale_factor();
    let quads = app.painted_quads();
    for (name, rgb) in [
        ("badge-bell-count", 0x00dc_2626),
        ("badge-inbox-count", 0x00dc_2626),
        ("badge-first-count", 0x00dc_2626),
        ("badge-second-count", 0x00dc_2626),
        ("badge-nested-check-count", 0x00dc_2626),
        ("badge-check", 0x0008_91b2),
        ("badge-star", 0x00ca_8a04),
        ("badge-blue-count", 0x0025_63eb),
        ("badge-green-dot", 0x0016_a34a),
        ("badge-nested-sun", 0x00dc_2626),
        ("badge-nested-check", 0x0008_91b2),
        ("badge-nested-star", 0x00ca_8a04),
        ("badge-nested-asterisk", 0x0016_a34a),
        ("badge-nested-star-count", 0x0016_a34a),
        ("badge-nested-asterisk-count", 0x0016_a34a),
        ("badge-nested-sun-dot", 0x00dc_2626),
        ("badge-available", 0x00dc_2626),
    ] {
        let bounds = app
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Measure {name}"))
            .scale(scale);
        let point = bounds.center();
        let expected: gpui::Background = gpui::rgb(rgb).into();
        let front = quads
            .iter()
            .filter(|quad| {
                !quad.background.is_transparent()
                    && quad.bounds.contains(&point)
                    && quad.content_mask.bounds.contains(&point)
            })
            .max_by_key(|quad| quad.order)
            .unwrap_or_else(|| panic!("No visible paint for {name} at {choice}"));
        assert_eq!(
            front.bounds, bounds,
            "Another surface covers {name} at {choice}"
        );
        if app.named_bounds(&format!("{name}-glyph")).is_some() {
            // The renderer can paint an outline separately from its background.
            let outline = quads
                .iter()
                .filter(|quad| {
                    quad.bounds == bounds && quad.border_widths.left > px(0.).scale(scale)
                })
                .max_by_key(|quad| quad.order)
                .unwrap_or_else(|| panic!("Missing outline on {name}"));
            let edges = outline.border_widths;
            assert_eq!(
                [edges.top, edges.right, edges.bottom, edges.left],
                [px(1.).scale(scale); 4],
                "Outline {name}"
            );
            assert_eq!(
                outline.border_color,
                gpui::white(),
                "White outline around {name}"
            );
        }
        // The Large sun and its portrait have identical bounds. Measure only the front fill.
        assert_eq!(
            front.background, expected,
            "Paint {name} with {rgb:06x} at {choice}"
        );
        // A rounded fill uses separate nonoverlapping masks for the center and edges.
        let mut masks = Vec::new();
        let mut area = 0.;
        for fragment in quads
            .iter()
            .filter(|q| q.bounds == bounds && q.background == front.background)
        {
            let mask = bounds.intersect(&fragment.content_mask.bounds);
            assert!(!mask.is_empty(), "Empty mask on {name}");
            for other in &masks {
                assert!(mask.intersect(other).is_empty(), "Duplicate fill on {name}");
            }
            area += mask.size.width.0 * mask.size.height.0;
            masks.push(mask);
        }
        let total = bounds.size.width.0 * bounds.size.height.0;
        assert!(
            (area - total).abs() <= total * f32::EPSILON,
            "Clipped {name} at {choice}, covered {area} of {total}"
        );
    }
    assert!(app.enter_named("badge-current-size"));
    app.redraw();
    check_size_menu(&mut app, choice);
}

macro_rules! paint_case {
    ($case:ident,$size:literal,$server:literal) => {
        #[valtron_test]
        async fn $case() {
            inspect_paint($size, $server).await;
        }
    };
}

paint_case!(
    local_xsmall_indicator_backgrounds,
    "badge-size-xsmall",
    false
);
paint_case!(
    server_xsmall_indicator_backgrounds,
    "badge-size-xsmall",
    true
);
paint_case!(local_small_indicator_backgrounds, "badge-size-small", false);
paint_case!(server_small_indicator_backgrounds, "badge-size-small", true);
paint_case!(
    local_medium_indicator_backgrounds,
    "badge-size-medium",
    false
);
paint_case!(
    server_medium_indicator_backgrounds,
    "badge-size-medium",
    true
);
paint_case!(local_large_indicator_backgrounds, "badge-size-large", false);
paint_case!(server_large_indicator_backgrounds, "badge-size-large", true);

#[valtron_test]
async fn badge_pin_leaves_the_attached_text_readable() {
    for server in [false, true] {
        let mut desktop = preview(server).await;
        for rtl in [false, true] {
            if rtl {
                assert!(desktop.enter_named("catalog-stories"));
                assert!(desktop.enter_named("focused-command"));
                assert!(desktop.invoke_named("language-ar"));
                assert!(desktop.enter_named("show-catalog"));
                assert!(desktop.enter_named("catalog-components"));
                assert!(desktop.enter_named("gallery-category"));
                assert!(desktop.enter_named("category-visuals"));
            }
            for width in [1320., 640.] {
                desktop.resize(size(px(width), px(760.)));
                let pin = desktop.named_bounds("gallery-badge-pinned").unwrap();
                let document = desktop.named_bounds("gallery-badge-document").unwrap();
                let clear = if rtl {
                    pin.right() <= document.left()
                } else {
                    pin.left() >= document.right()
                };
                assert!(
                    clear,
                    "Pin {pin:?} overlaps the attached text {document:?}, rtl={rtl}, server={server}, width={width}"
                );
                let panel = desktop.named_bounds("gallery-card-Badge").unwrap();
                for (name, bounds) in [
                    ("gallery-badge-document", document),
                    ("gallery-badge-pinned", pin),
                ] {
                    assert!(
                        bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                        "{name}: {bounds:?} extends beyond {panel:?}, rtl={rtl}, server={server}, width={width}"
                    );
                }
            }
        }
    }
}

#[valtron_test]
async fn medium_gallery_places_six_examples_in_the_kit_column() {
    for server in [false, true] {
        let app = open(server).await;
        let button = app.named_bounds("badge-current-size").unwrap();
        assert!(
            (button.right() - px(1125.)).abs() <= px(2.),
            "Size {button:?}"
        );
        for (section, y, height) in [
            ("icon", 220., 50.),
            ("count", 338., 82.),
            ("badge-icon", 488., 82.),
            ("dot", 638., 82.),
            ("color", 788., 82.),
            ("nested", 938., 114.),
        ] {
            let heading = app
                .named_bounds(&format!("badge-{section}-heading"))
                .unwrap();
            let frame = app.named_bounds(&format!("badge-{section}-box")).unwrap();
            assert!(
                (frame.center().x - px(698.)).abs() <= px(1.),
                "{section} {frame:?}"
            );
            assert!(
                (frame.size.width - px(854.)).abs() <= px(2.),
                "{section} {frame:?}"
            );
            assert!(
                (frame.size.height - px(height)).abs() <= px(2.),
                "{section} {frame:?}"
            );
            assert!((frame.top() - px(y)).abs() <= px(3.), "{section} {frame:?}");
            assert!(
                (heading.left() - frame.left()).abs() <= px(1.),
                "{section} {heading:?}"
            );
            assert!(
                (heading.top() - px(y - 28.)).abs() <= px(7.),
                "{section} {heading:?}"
            );
        }
    }
}

fn check_size_menu(app: &mut HeadlessDesktop, selected: &str) {
    let tree: serde_json::Value =
        serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
    let choices = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .map(|node| &node["aria"])
        .filter(|aria| aria["role"] == "MenuItemRadio")
        .collect::<Vec<_>>();
    assert_eq!(choices.len(), 4);
    for label in ["XSmall", "Small", "Medium", "Large"] {
        let id = format!("badge-size-{}", label.to_lowercase());
        let active = id == selected;
        let aria = choices.iter().find(|aria| aria["label"] == label).unwrap();
        assert_eq!(aria["selected"], active);
        assert_eq!(aria["toggled"], if active { "True" } else { "False" });
        assert_eq!(
            app.named_menu_mark(&id).as_deref(),
            active.then_some("✓"),
            "{label}"
        );
        assert_eq!(app.selected_flag(&id), Some(active));
    }
}

fn check_glyphs(app: &mut HeadlessDesktop, choice: &str) {
    let (side, symbol) = match choice {
        "badge-size-xsmall" => (12., 8.),
        "badge-size-small" => (14., 8.),
        "badge-size-medium" => (16., 10.),
        "badge-size-large" => (24., 14.),
        _ => panic!("Unknown Size {choice}"),
    };
    let scale = app.scale_factor();
    let sprites = app.painted_monochrome_sprites();
    for (id, source, diameter, color) in [
        ("bell-art", "bell", side, 0x0017_1717),
        ("inbox-art", "inbox", side, 0x0017_1717),
        ("check-glyph", "check", symbol, 0x00ff_ffff),
        ("star-glyph", "star", symbol, 0x00ff_ffff),
        ("nested-check-glyph", "check", symbol, 0x00ff_ffff),
        ("nested-star-glyph", "star", symbol, 0x00ff_ffff),
        ("nested-asterisk-glyph", "asterisk", symbol, 0x00ff_ffff),
        ("nested-sun-glyph", "sun", symbol, 0x00ff_ffff),
    ] {
        let name = format!("badge-{id}");
        let bounds = app
            .named_bounds(&name)
            .unwrap_or_else(|| panic!("Draw {name}"));
        assert_eq!(
            bounds.size,
            size(px(diameter), px(diameter)),
            "{name} at {choice}"
        );
        assert_eq!(
            app.image_source(&name).unwrap(),
            format!("/explorer-media/{source}.svg")
        );
        let path = app.resolved_image_path(&name).expect("Resolve the icon");
        assert!(path.is_file(), "Missing {name} at {}", path.display());
        let area = bounds.scale(scale);
        let tint: gpui::Hsla = gpui::rgb(color).into();
        assert!(
            sprites.iter().any(|sprite| {
                let center = sprite.bounds.center();
                (center.x.0 - area.center().x.0).abs() <= 1.
                    && (center.y.0 - area.center().y.0).abs() <= 1.
                    && sprite.content_mask.bounds.contains(&center)
                    && sprite.color == tint
            }),
            "Paint {name} at {choice} in {area:?}"
        );
    }
}

#[valtron_test]
async fn narrow_gallery_keeps_each_row_and_the_size_menu_in_view() {
    for server in [false, true] {
        let mut app = open(server).await;
        app.resize(size(px(390.), px(1399.)));
        let mut selected = "badge-size-medium";
        for choice in [
            "badge-size-xsmall",
            "badge-size-small",
            "badge-size-large",
            "badge-size-medium",
        ] {
            assert!(app.enter_named("badge-current-size"));
            app.redraw();
            check_size_menu(&mut app, selected);
            let option = app.named_bounds(choice).expect("Open Size");
            assert!(
                option.left() >= px(0.) && option.right() <= px(390.),
                "{choice} {option:?}"
            );
            assert!(app.enter_named(choice));
            app.redraw();
            selected = choice;
            for (section, start, end) in [
                ("icon", "bell-glyph", "inbox-glyph"),
                ("count", "first-avatar", "second-avatar"),
                ("badge-icon", "check-avatar", "star-avatar"),
                ("dot", "portrait", "portrait"),
                ("color", "blue-avatar", "green-avatar"),
                ("nested", "verified-avatar", "day-avatar"),
            ] {
                let frame = app.named_bounds(&format!("badge-{section}-box")).unwrap();
                let first = app.named_bounds(&format!("badge-{start}")).unwrap();
                let last = app.named_bounds(&format!("badge-{end}")).unwrap();
                assert!(
                    frame.left() >= px(0.)
                        && frame.right() <= px(390.)
                        && first.left() >= frame.left()
                        && last.right() <= frame.right()
                        && (first.center().y - last.center().y).abs() <= px(1.)
                        && (first.left() + last.right() - frame.center().x * 2.).abs() <= px(2.),
                    "{choice} {section} at 390. Frame {frame:?}, first {first:?}, last {last:?}"
                );
            }
        }
    }
}
