//! Check Avatar image data, accessibility roles and renderer bounds.

use crate::simulated_avatar::open;
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size};

#[valtron_test]
async fn portrait_image_source_and_accessibility_roles_survive_the_gallery_round_trip() {
    for server in [false, true] {
        let mut app = open(server).await;
        let tree: serde_json::Value =
            serde_json::from_str(&app.current_accessibility_tree().unwrap()).unwrap();
        for label in ["Jason Lee", "User", "Building"] {
            assert!(
                tree["nodes"].as_object().unwrap().values().any(|node| {
                    node["aria"]["role"] == "Image" && node["aria"]["label"] == label
                }),
                "{label}"
            );
        }
        let source = app.image_source("avatar-jason").unwrap();
        assert!(source.ends_with("avatar-jason.png"));
        let target = app.named_bounds("avatar-remove").unwrap().center();
        app.pointer_press(target);
        app.pointer_release(target);
        app.redraw();
        assert_eq!(app.image_source("avatar-jason"), None);
        assert!(app.resolved_image_path("avatar-anonymous").is_some());
        assert!(app.enter_named("panel-back"));
        app.redraw();
        assert!(app.enter_named("Avatar"));
        assert!(app.focus_named("avatar-remove"));
        app.press_key("enter");
        app.redraw();
        assert_eq!(app.image_source("avatar-jason"), Some(source.clone()));
        assert!(app.enter_named("avatar-remove"));
        assert!(app.enter_named("avatar-reset"));
        assert_eq!(app.image_source("avatar-jason"), Some(source));
    }
}

#[valtron_test]
async fn group_portraits_resolve_and_hidden_parts_have_no_bounds() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (group, limit) in [("default", 3), ("limited", 5)] {
            for index in 1..=limit {
                let name = format!("avatar-{group}-{index}");
                assert!(app.resolved_image_path(&name).is_some(), "{name}");
            }
            let hidden = format!("avatar-{group}-{}", limit + 1);
            assert!(app.named_bounds(&hidden).is_none());
        }
        assert!(app.named_bounds("avatar-overflow-count").is_none());
        assert!(app.named_bounds("avatar-default-ellipsis").is_none());
        assert!(app.enter_named("avatar-overflow"));
        assert!(app.enter_named("avatar-overflow"));
        app.redraw();
        assert!(app.named_bounds("avatar-overflow-count").is_none());
        assert!(app.named_bounds("avatar-default-ellipsis").is_none());
    }
}

#[valtron_test]
async fn standard_portraits_change_bounds_and_custom_portraits_stay_fixed() {
    for server in [false, true] {
        let mut app = open(server).await;
        for (choice, side) in [
            ("avatar-size-xsmall", 16.),
            ("avatar-size-small", 24.),
            ("avatar-size-medium", 48.),
            ("avatar-size-large", 80.),
        ] {
            assert!(app.enter_named(choice));
            app.redraw();
            for name in [
                "avatar-jason",
                "avatar-anonymous",
                "avatar-initials",
                "avatar-user",
                "avatar-building",
                "avatar-default-3",
                "avatar-limited-5",
                "avatar-ellipsis",
            ] {
                assert_eq!(
                    app.named_bounds(name).unwrap().size,
                    size(px(side), px(side)),
                    "{name}"
                );
            }
            for name in ["avatar-shape", "avatar-style"] {
                assert!(app.resolved_image_path(name).is_some());
                assert_eq!(
                    app.named_bounds(name).unwrap().size,
                    size(px(100.), px(100.)),
                    "{name}"
                );
            }
        }
    }
}
