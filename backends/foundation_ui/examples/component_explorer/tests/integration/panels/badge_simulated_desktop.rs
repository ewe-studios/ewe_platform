//! Check the Badge renderer geometry, paint and raw tree contracts.

use crate::simulated_badge::{accessible_names, open};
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
        let mut app = open(server).await;
        expose_inbox(&app, "3 unread messages");
        assert!(app.focus_named("badge-count"));
        app.press_key("enter");
        app.redraw();
        expose_inbox(&app, "103 unread messages");
        let target = app.named_bounds("badge-count").unwrap().center();
        app.pointer_press(target);
        app.pointer_release(target);
        app.redraw();
        expose_inbox(&app, "3 unread messages");
        assert!(app.enter_named("badge-count"));
        app.redraw();
        expose_inbox(&app, "103 unread messages");
        assert!(app.enter_named("badge-reset"));
        app.redraw();
        expose_inbox(&app, "3 unread messages");
        assert!(app.enter_named("badge-clear"));
        app.redraw();
        assert!(app.named_bounds("badge-unread").is_none());
        expose_once(&app, &["Inbox", "Available", "Pinned"]);
        assert!(app.enter_named("badge-count"));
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
async fn size_changes_keep_the_two_indicators_apart_and_preserve_colors() {
    for server in [false, true] {
        let mut app = open(server).await;
        app.resize(size(px(1320.), px(1200.)));
        for (choice, diameter, portrait, host) in [
            ("badge-size-xsmall", 10., 32., 24.),
            ("badge-size-small", 10., 36., 28.),
            ("badge-size-large", 24., 52., 40.),
            ("badge-size-medium", 16., 44., 32.),
        ] {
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
                ("badge-favorite-avatar", 52.),
                ("badge-day-avatar", 36.),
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
        let quads = app.painted_quads();
        for (name, rgb) in [
            ("badge-check", 0x0008_91b2),
            ("badge-star", 0x00fa_cc15),
            ("badge-blue-count", 0x0025_63eb),
            ("badge-green-dot", 0x0016_804c),
            ("badge-nested-sun", 0x00ce_3047),
            ("badge-nested-check", 0x0008_91b2),
            ("badge-nested-star", 0x00fa_cc15),
            ("badge-nested-asterisk", 0x0016_804c),
            ("badge-nested-star-count", 0x0016_804c),
            ("badge-nested-asterisk-count", 0x0016_804c),
            ("badge-nested-sun-dot", 0x00ce_3047),
            ("badge-available", 0x00ce_3047),
        ] {
            let point = app
                .named_bounds(name)
                .unwrap()
                .center()
                .scale(app.scale_factor());
            let expected: gpui::Background = gpui::rgb(rgb).into();
            assert!(
                quads
                    .iter()
                    .any(|quad| quad.bounds.contains(&point) && quad.background == expected),
                "Paint {name} with {rgb:06x}"
            );
        }
    }
}

#[valtron_test]
async fn badge_pin_leaves_the_attached_text_readable() {
    for server in [false, true] {
        let mut desktop = crate::explorer(server).await;
        assert!(desktop.enter_named("catalog-components"));
        assert!(
            desktop.enter_named("Badge"),
            "Open Badge, server = {server}"
        );
        desktop.redraw();
        for rtl in [false, true] {
            if rtl {
                assert!(desktop.enter_named("panel-back"));
                assert!(desktop.enter_named("catalog-stories"));
                assert!(desktop.enter_named("focused-command"));
                assert!(desktop.invoke_named("language-ar"));
                assert!(desktop.enter_named("show-catalog"));
                assert!(desktop.enter_named("catalog-components"));
                assert!(desktop.enter_named("Badge"));
            }
            for width in [1320., 640.] {
                desktop.resize(size(px(width), px(760.)));
                let pin = desktop.named_bounds("badge-pinned").unwrap();
                let document = desktop.named_bounds("badge-document").unwrap();
                let clear = if rtl {
                    pin.right() <= document.left()
                } else {
                    pin.left() >= document.right()
                };
                assert!(
                    clear,
                    "Pin {pin:?} overlaps the attached text {document:?}, rtl={rtl}, server={server}, width={width}"
                );
                let panel = desktop.named_bounds("panel-content").unwrap();
                for (name, bounds) in [("badge-document", document), ("badge-pinned", pin)] {
                    assert!(
                        bounds.left() >= panel.left() && bounds.right() <= panel.right(),
                        "{name}: {bounds:?} extends beyond {panel:?}, rtl={rtl}, server={server}, width={width}"
                    );
                }
            }
        }
    }
}
