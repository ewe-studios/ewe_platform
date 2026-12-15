//! Check desktop portraits, placeholders and group limits in both delivery modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use super::{explorer, type_into};

async fn open(server: bool) -> HeadlessDesktop {
    let mut app = explorer(server).await;
    app.resize(size(px(1320.), px(1200.)));
    assert!(app.enter_named("catalog-components"));
    type_into(&mut app, "component-search", "avatar");
    assert!(app.enter_named("Avatar"));
    app.redraw();
    app
}

#[valtron_test]
async fn remove_and_restore_the_portrait_without_changing_the_other_examples() {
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
        assert_eq!(app.named_text("avatar-jason").as_deref(), Some("JL"));
        assert_eq!(app.named_text("avatar-initials").as_deref(), Some("JL"));
        assert!(app.resolved_image_path("avatar-anonymous").is_some());
        assert!(app.enter_named("panel-back"));
        app.redraw();
        assert_eq!(
            app.named_text("gallery-avatar-jason").as_deref(),
            Some("JL")
        );
        assert_eq!(app.focused_name().as_deref(), Some("Avatar"));
        assert!(app.enter_named("Avatar"));
        assert!(app.focus_named("avatar-remove"));
        app.press_key("enter");
        app.redraw();
        assert_eq!(app.focused_name().as_deref(), Some("avatar-remove"));
        assert_eq!(app.image_source("avatar-jason"), Some(source.clone()));
        assert!(app.enter_named("avatar-remove"));
        assert!(app.enter_named("avatar-reset"));
        assert_eq!(app.image_source("avatar-jason"), Some(source));
    }
}

#[valtron_test]
async fn groups_limit_members_and_keep_their_overflow_indicators_separate() {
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
        assert_eq!(app.named_text("avatar-ellipsis").as_deref(), Some("⋯"));
        assert!(app.enter_named("avatar-overflow"));
        assert_eq!(
            app.named_text("avatar-default-ellipsis").as_deref(),
            Some("⋯")
        );
        assert_eq!(
            app.named_text("avatar-overflow-count").as_deref(),
            Some("+3")
        );
        assert_eq!(app.named_text("avatar-ellipsis").as_deref(), Some("⋯"));
        assert!(app.enter_named("avatar-overflow"));
        app.redraw();
        assert!(app.named_bounds("avatar-overflow-count").is_none());
        assert!(app.named_bounds("avatar-default-ellipsis").is_none());
    }
}

#[valtron_test]
async fn toolbar_resizes_each_example_except_the_two_custom_portraits() {
    for server in [false, true] {
        let mut app = open(server).await;
        assert_eq!(app.selected_flag("avatar-size-medium"), Some(true));
        for (choice, side) in [
            ("avatar-size-xsmall", 16.),
            ("avatar-size-small", 24.),
            ("avatar-size-medium", 48.),
            ("avatar-size-large", 80.),
        ] {
            assert!(app.enter_named(choice));
            app.redraw();
            assert_eq!(app.selected_flag(choice), Some(true));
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
        assert!(app.enter_named("avatar-reset"));
        assert_eq!(app.selected_flag("avatar-size-medium"), Some(true));
    }
}
