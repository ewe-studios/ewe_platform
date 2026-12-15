//! Check the unread count and the attached status indicators on desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::HeadlessDesktop;

use super::{explorer, type_into};

async fn open(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    assert!(app.enter_named("catalog-components"));
    type_into(&mut app, "component-search", "badge");
    assert!(app.enter_named("Badge"));
    app.redraw();
    app
}

fn accessible(app: &HeadlessDesktop, labels: &[&str]) {
    let tree: serde_json::Value =
        serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    for &label in labels {
        let count = nodes
            .values()
            .filter(|node| node["aria"]["label"] == label)
            .count();
        assert_eq!(count, 1, "Expose {label} once");
    }
}

fn inbox(app: &mut HeadlessDesktop, visible: &str, description: &str) {
    assert_eq!(app.named_text("badge-unread").as_deref(), Some(visible));
    assert_eq!(app.named_text("badge-available").as_deref(), Some("●"));
    accessible(app, &["Inbox", description, "Available", "Pinned"]);
}

#[valtron_test]
async fn inbox_keeps_the_actual_count_and_the_dot_stays_numberless() {
    for server in [false, true] {
        let mut app = open(server).await;
        inbox(&mut app, "3", "3 unread messages");
        assert!(app.focus_named("badge-count"));
        app.press_key("enter");
        app.redraw();
        assert_eq!(app.focused_name().as_deref(), Some("badge-count"));
        inbox(&mut app, "99+", "103 unread messages");
        let target = app.named_bounds("badge-count").unwrap().center();
        app.pointer_press(target);
        app.pointer_release(target);
        app.redraw();
        inbox(&mut app, "3", "3 unread messages");
        assert!(app.enter_named("badge-count"));
        inbox(&mut app, "99+", "103 unread messages");
        assert!(app.enter_named("badge-reset"));
        inbox(&mut app, "3", "3 unread messages");
    }
}

#[valtron_test]
async fn icons_and_portraits_compare_small_and_capped_counts_in_order() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (small, large) in [
            ("badge-bell-count", "badge-inbox-count"),
            ("badge-first-count", "badge-second-count"),
        ] {
            assert_eq!(app.named_text(small).as_deref(), Some("3"), "{small}");
            assert_eq!(app.named_text(large).as_deref(), Some("99+"), "{large}");
            let left = app.named_bounds(small).unwrap();
            let right = app.named_bounds(large).unwrap();
            assert!(left.right() <= right.left());
            assert_eq!(left.top(), right.top());
        }
        accessible(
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
async fn status_icons_and_nested_badges_keep_each_description() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (name, text) in [
            ("badge-blue-count", "3"),
            ("badge-green-dot", "●"),
            ("badge-nested-check-count", "99+"),
            ("badge-nested-star-count", "2"),
            ("badge-nested-asterisk-count", "3"),
            ("badge-nested-sun-dot", "●"),
        ] {
            assert_eq!(app.named_text(name).as_deref(), Some(text), "{name}");
        }
        for name in [
            "badge-check",
            "badge-star",
            "badge-nested-check",
            "badge-nested-star",
            "badge-nested-asterisk",
            "badge-nested-sun",
        ] {
            assert!(app.named_bounds(name).is_some(), "Show {name}");
        }
        accessible(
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
    use foundation_ui_native::desktop::{px, size};
    for server in [false, true] {
        let mut app = open(server).await;
        app.resize(size(px(1320.), px(1200.)));
        assert_eq!(app.selected_flag("badge-size-medium"), Some(true));
        for (choice, diameter, portrait, host) in [
            ("badge-size-xsmall", 10., 32., 24.),
            ("badge-size-small", 10., 36., 28.),
            ("badge-size-large", 24., 52., 40.),
            ("badge-size-medium", 16., 44., 32.),
        ] {
            assert!(app.enter_named(choice));
            app.redraw();
            assert_eq!(app.selected_flag(choice), Some(true));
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
async fn clearing_unread_messages_hides_only_the_count() {
    for server in [false, true] {
        let mut app = open(server).await;
        assert!(app.enter_named("badge-clear"));
        app.redraw();
        assert!(app.named_text("badge-unread").is_none());
        assert!(app.named_bounds("badge-unread").is_none());
        assert_eq!(app.named_text("badge-available").as_deref(), Some("●"));
        accessible(&app, &["Inbox", "Available", "Pinned"]);
        assert!(app.enter_named("badge-count"));
        app.redraw();
        inbox(&mut app, "3", "3 unread messages");
    }
}
