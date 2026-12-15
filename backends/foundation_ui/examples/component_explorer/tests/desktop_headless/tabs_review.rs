//! Check desktop tab selection, editing, overflow and focus in both delivery modes.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::explorer;

async fn open(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Tabs"));
    host.resize(size(px(1320.), px(1000.)));
    host.redraw();
    host
}

fn reveal(host: &mut HeadlessDesktop, name: &str) {
    let viewport = host.named_bounds("panel-detail-scroll").unwrap();
    for _ in 0..16 {
        let bounds = host
            .named_bounds(name)
            .unwrap_or_else(|| panic!("Find {name}"));
        if viewport.contains(&bounds.center()) {
            return;
        }
        let step = if bounds.top() < viewport.top() {
            260.
        } else {
            -260.
        };
        host.scroll_event(ScrollEvent {
            position: viewport.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(step))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: ScrollSource::Pointer,
        });
        host.redraw();
    }
    panic!("Scroll {name} into view");
}

fn click(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let target = host.named_bounds(name).unwrap().center();
    host.pointer_press(target);
    host.pointer_release(target);
    host.redraw();
}

fn accessible_selection(host: &HeadlessDesktop, label: &str) {
    let tree: serde_json::Value =
        serde_json::from_str(&host.current_accessibility_tree().unwrap()).unwrap();
    let nodes = tree["nodes"].as_object().unwrap();
    assert!(nodes.values().any(|node| node["aria"]["role"] == "TabList"));
    assert!(
        nodes.values().any(|node| {
            let aria = &node["aria"];
            aria["role"] == "Tab" && aria["label"] == label && aria["selected"] == true
        }),
        "Announce the selected {label} tab"
    );
}

#[valtron_test]
async fn tabs_rows_support_pointer_keyboard_and_disabled_choices() {
    for server in [false, true] {
        let mut host = open(server).await;
        for (row, title, first, next, disabled) in [
            ("standard", "Tabs", "account", "documents", true),
            ("underline", "Underline Tabs", "account", "profile", false),
            ("pill", "Pill Tabs", "account", "documents", true),
            ("outline", "Outline Tabs", "account", "documents", true),
            ("segmented", "Segmented Tabs", "bot", "calendar", false),
            ("folder", "Folder Tabs", "account", "profile", false),
            ("dynamic", "Dynamic Tabs", "0", "1", false),
            ("fill", "Filling Space", "about", "profile", false),
        ] {
            assert_eq!(
                host.named_text(&format!("tabs-{row}-title")).as_deref(),
                Some(title)
            );
            let id = |key: &str| format!("tabs-{row}-{key}");
            let first = id(first);
            let next = id(next);
            assert_eq!(host.selected_flag(&first), Some(true), "{row}");
            if disabled {
                let profile = id("profile");
                click(&mut host, &profile);
                assert!(!host.focus_named(&profile));
                assert!(!host.invoke_named(&profile));
                assert_eq!(host.selected_flag(&first), Some(true));
            }
            reveal(&mut host, &first);
            assert!(host.focus_named(&first));
            host.press_key("right");
            host.redraw();
            assert_eq!(host.focused_name().as_deref(), Some(next.as_str()), "{row}");
            host.press_key("enter");
            host.redraw();
            assert_eq!(host.selected_flag(&next), Some(true), "{row}");
            assert_eq!(host.selected_flag(&first), Some(false), "{row}");
            let label = host.named_text(&next).unwrap();
            accessible_selection(&host, &label);
            click(&mut host, &first);
            assert_eq!(host.selected_flag(&first), Some(true), "{row}");
            assert_eq!(host.selected_flag(&next), Some(false), "{row}");
        }
    }
}

#[valtron_test]
async fn tabs_more_keeps_one_selection_and_restores_focus() {
    for server in [false, true] {
        let mut host = open(server).await;
        assert!(host.enter_named("tabs-show-more"));
        let license = "tabs-standard-license";
        click(&mut host, license);
        assert!(host.focus_named(license));
        host.resize(size(px(640.), px(760.)));
        assert!(host.named_bounds(license).is_none());
        assert_eq!(host.focused_name().as_deref(), Some("tabs-standard-more"));
        assert!(host.enter_named("tabs-standard-more"));
        host.redraw();
        assert_eq!(host.selected_flag(license), Some(true));
        assert_eq!(host.selected_flag("tabs-standard-menu-license"), Some(true));
        assert!(host.enter_named("tabs-standard-menu-mail"));
        host.redraw();
        assert!(host.named_bounds(license).is_none());
        assert_eq!(host.focused_name().as_deref(), Some("tabs-standard-more"));
        host.resize(size(px(1320.), px(1000.)));
        for key in [
            "account",
            "profile",
            "documents",
            "mail",
            "appearance",
            "settings",
            "about",
            "license",
        ] {
            assert_eq!(
                host.selected_flag(&format!("tabs-standard-{key}")),
                Some(key == "mail"),
                "{key}"
            );
        }
        assert_eq!(host.focused_name().as_deref(), Some("tabs-standard-mail"));
        accessible_selection(&host, "Mail");
        assert!(host.enter_named("tabs-reset"));
        assert_eq!(host.selected_flag("tabs-standard-account"), Some(true));
    }
}

#[valtron_test]
async fn tabs_editing_preserves_identity_and_handles_the_last_tab() {
    for server in [false, true] {
        let mut host = open(server).await;
        click(&mut host, "tabs-dynamic-add");
        assert_eq!(host.named_text("tabs-dynamic-3").as_deref(), Some("Tab 3"));
        assert_eq!(host.selected_flag("tabs-dynamic-3"), Some(true));
        click(&mut host, "tabs-dynamic-close-1");
        assert_eq!(host.selected_flag("tabs-dynamic-1"), Some(true));
        assert!(!host.focus_named("tabs-dynamic-close-1"));
        context(&mut host, "tabs-dynamic-0");
        assert!(host.enter_named("tabs-dynamic-close"));
        assert!(host.named_bounds("tabs-dynamic-0").is_none());
        assert_eq!(host.selected_flag("tabs-dynamic-2"), Some(true));
        for previous in ["2", "1"] {
            assert!(host.enter_named("tabs-dynamic-remove"));
            assert_eq!(
                host.selected_flag(&format!("tabs-dynamic-{previous}")),
                Some(true)
            );
        }
        assert!(!host.invoke_named("tabs-dynamic-remove"));
        context(&mut host, "tabs-dynamic-1");
        assert!(!host.invoke_named("tabs-dynamic-close"));
        assert_eq!(host.selected_flag("tabs-dynamic-1"), Some(true));
        assert!(host.enter_named("tabs-dynamic-add"));
        assert_eq!(host.selected_flag("tabs-dynamic-4"), Some(true));
        assert!(host.enter_named("tabs-reset"));
        assert!(host.named_bounds("tabs-dynamic-4").is_none());
        assert_eq!(host.selected_flag("tabs-dynamic-0"), Some(true));
    }
}

#[valtron_test]
async fn tabs_size_and_width_change_layout_without_losing_selection() {
    for server in [false, true] {
        let mut host = open(server).await;
        assert_eq!(
            host.named_text("tabs-pill-documents").as_deref(),
            Some("Documents & Files")
        );
        assert_eq!(
            host.named_text("tabs-outline-documents").as_deref(),
            Some("Documents & Files")
        );
        assert!(host.enter_named("tabs-fill-profile"));
        let medium = host
            .named_bounds("tabs-standard-account")
            .unwrap()
            .size
            .height;
        assert!(host.enter_named("tabs-size-small"));
        assert!(
            host.named_bounds("tabs-standard-account")
                .unwrap()
                .size
                .height
                < medium
        );
        let small = host
            .named_bounds("tabs-standard-account")
            .unwrap()
            .size
            .height;
        assert!(host.enter_named("tabs-size-xsmall"));
        assert!(
            host.named_bounds("tabs-standard-account")
                .unwrap()
                .size
                .height
                < small
        );
        assert!(host.enter_named("tabs-size-large"));
        assert!(
            host.named_bounds("tabs-standard-account")
                .unwrap()
                .size
                .height
                > medium
        );
        assert!(host.enter_named("tabs-size-medium"));
        let icon = host.named_bounds("tabs-segmented-map").unwrap().size.width;
        let full = host.named_bounds("tabs-pill-documents").unwrap().size.width;
        for cap in [60u16, 90, 120, 160] {
            assert!(host.enter_named(&format!("tabs-width-{cap}")));
            for name in [
                "standard-documents",
                "underline-appearance",
                "pill-documents",
                "outline-documents",
                "segmented-appearance",
                "folder-documents",
                "dynamic-1",
                "fill-profile",
            ] {
                let bounds = host.named_bounds(&format!("tabs-{name}")).unwrap();
                assert!(
                    bounds.size.width <= px(f32::from(cap) + 1.),
                    "{name} {cap} {bounds:?}"
                );
            }
            let width = host.named_bounds("tabs-pill-documents").unwrap().size.width;
            assert!((width - full.min(px(f32::from(cap)))).abs() <= px(1.));
            assert_eq!(
                host.named_bounds("tabs-segmented-map").unwrap().size.width,
                icon
            );
            assert_eq!(
                host.named_text("tabs-pill-documents").as_deref(),
                Some("Documents & Files")
            );
        }
        assert!(host.enter_named("tabs-width-unlimited"));
        assert_eq!(
            host.named_bounds("tabs-pill-documents").unwrap().size.width,
            full
        );
        for (width, height) in [(1320., 1000.), (640., 760.)] {
            host.resize(size(px(width), px(height)));
            let left = host.named_bounds("tabs-fill-about").unwrap();
            let right = host.named_bounds("tabs-fill-profile").unwrap();
            let strip = host.named_bounds("tabs-fill-strip").unwrap();
            assert!((left.size.width - right.size.width).abs() <= px(1.));
            assert!(left.right() <= right.left());
            assert!(left.size.width + right.size.width >= strip.size.width - px(16.));
            assert_eq!(host.selected_flag("tabs-fill-profile"), Some(true));
        }
    }
}

fn drag(host: &mut HeadlessDesktop, from: &str, to: &str, right: bool) {
    reveal(host, from);
    let start = host.named_bounds(from).unwrap().center();
    let target = host.named_bounds(to).unwrap();
    let offset = target.size.width * 0.25;
    let end = point(
        if right {
            target.right() - offset
        } else {
            target.left() + offset
        },
        target.center().y,
    );
    assert!(host
        .named_bounds("panel-detail-scroll")
        .unwrap()
        .contains(&end));
    host.pointer_press(start);
    host.pointer_drag(point(start.x + px(6.), start.y));
    host.pointer_drag(end);
    host.pointer_release(end);
    host.redraw();
}

fn order(host: &HeadlessDesktop, rtl: bool, keys: [u8; 3]) {
    let positions = keys.map(|key| {
        host.named_bounds(&format!("tabs-dynamic-{key}"))
            .unwrap()
            .center()
            .x
    });
    assert!(
        positions.windows(2).all(|pair| if rtl {
            pair[0] > pair[1]
        } else {
            pair[0] < pair[1]
        }),
        "{keys:?} {positions:?}, rtl={rtl}"
    );
    assert_eq!(host.selected_flag("tabs-dynamic-0"), Some(true));
}

#[valtron_test]
async fn tabs_drag_reorders_only_siblings_and_keeps_the_selected_document() {
    for server in [false, true] {
        let mut host = open(server).await;
        for rtl in [false, true] {
            if rtl {
                for name in ["panel-back", "catalog-stories", "focused-command"] {
                    assert!(host.enter_named(name));
                }
                assert!(host.invoke_named("language-ar"));
                for name in ["show-catalog", "catalog-components", "Tabs"] {
                    assert!(host.enter_named(name));
                }
            }
            let first = "tabs-dynamic-0";
            let last = "tabs-dynamic-2";
            reveal(&mut host, "tabs-fill-about");
            drag(&mut host, first, first, false);
            drag(&mut host, first, "tabs-fill-profile", false);
            assert_eq!(host.selected_flag("tabs-fill-about"), Some(true));
            order(&host, rtl, [0, 1, 2]);
            drag(&mut host, first, last, rtl);
            order(&host, rtl, [1, 0, 2]);
            drag(&mut host, first, last, !rtl);
            order(&host, rtl, [1, 2, 0]);
            drag(&mut host, first, "tabs-dynamic-1", !rtl);
            order(&host, rtl, [1, 0, 2]);
            drag(&mut host, first, "tabs-dynamic-1", rtl);
            order(&host, rtl, [0, 1, 2]);
            assert!(host.surface_error().is_none());
        }
    }
}

fn context(host: &mut HeadlessDesktop, name: &str) {
    reveal(host, name);
    let position = host.named_bounds(name).unwrap().center();
    host.pointer_secondary_click(position);
    host.redraw();
    assert!(host.named_bounds("tabs-dynamic-close").is_some());
}

#[valtron_test]
async fn tabs_context_commands_use_the_invoked_tab() {
    for server in [false, true] {
        let mut host = open(server).await;
        let middle = "tabs-dynamic-1";
        reveal(&mut host, middle);
        assert!(host.focus_named(middle));
        host.press_key("alt-left");
        order(&host, false, [1, 0, 2]);
        host.press_key("alt-right");
        order(&host, false, [0, 1, 2]);
        context(&mut host, middle);
        assert!(host.named_bounds("tabs-dynamic-move-left").is_none());
        assert_eq!(host.selected_flag("tabs-dynamic-0"), Some(true));
        assert!(host.enter_named("tabs-dynamic-close-right"));
        assert!(host.named_bounds("tabs-dynamic-2").is_none());
        assert_eq!(host.selected_flag("tabs-dynamic-0"), Some(true));
        assert!(host.focus_named(middle));
        host.press_key("shift-f10");
        host.redraw();
        assert!(!host.invoke_named("tabs-dynamic-close-right"));
        assert!(host.enter_named("tabs-dynamic-close-others"));
        assert!(host.named_bounds("tabs-dynamic-0").is_none());
        assert_eq!(host.selected_flag(middle), Some(true));
    }
}

#[valtron_test]
async fn tabs_strip_icons_do_not_create_independent_actions() {
    for server in [false, true] {
        let mut host = open(server).await;
        for name in [
            "tabs-standard-previous",
            "tabs-standard-next",
            "tabs-standard-inbox",
            "tabs-standard-ellipsis",
            "tabs-folder-add",
        ] {
            click(&mut host, name);
            assert!(!host.focus_named(name));
            assert!(!host.invoke_named(name));
            assert_eq!(host.selected_flag("tabs-standard-account"), Some(true));
            assert!(host.named_bounds("tabs-folder-8").is_none());
        }
        click(&mut host, "tabs-folder-close-mail");
        assert_eq!(host.selected_flag("tabs-folder-mail"), Some(true));
        assert!(!host.invoke_named("tabs-folder-close-mail"));
        assert!(host.focus_named("tabs-standard-account"));
        host.press_key("right");
        assert_eq!(
            host.focused_name().as_deref(),
            Some("tabs-standard-documents")
        );
        assert_eq!(host.selected_flag("tabs-standard-mail"), Some(true));
        host.press_key("space");
        assert_eq!(host.selected_flag("tabs-standard-documents"), Some(true));
    }
}

#[valtron_test]
async fn tabs_static_examples_share_an_index_but_dynamic_choices_stay_independent() {
    for server in [false, true] {
        let mut host = open(server).await;
        assert!(host.enter_named("tabs-dynamic-2"));
        click(&mut host, "tabs-standard-documents");
        for name in [
            "underline-documents",
            "pill-documents",
            "outline-documents",
            "segmented-map",
            "folder-documents",
            "dynamic-2",
        ] {
            assert_eq!(
                host.selected_flag(&format!("tabs-{name}")),
                Some(true),
                "{name}"
            );
        }
        for name in ["about", "profile"] {
            assert_eq!(
                host.selected_flag(&format!("tabs-fill-{name}")),
                Some(false)
            );
        }
        assert!(host.enter_named("tabs-fill-profile"));
        assert_eq!(host.selected_flag("tabs-underline-profile"), Some(true));
        assert_eq!(host.selected_flag("tabs-standard-profile"), Some(true));
        assert!(!host.invoke_named("tabs-standard-profile"));
        assert_eq!(host.selected_flag("tabs-dynamic-2"), Some(true));
    }
}

#[valtron_test]
async fn tabs_more_menu_lists_every_choice_for_six_strips_only() {
    for server in [false, true] {
        let mut host = open(server).await;
        let rows = [
            "standard",
            "underline",
            "pill",
            "outline",
            "segmented",
            "folder",
        ];
        for row in rows {
            assert!(host.named_bounds(&format!("tabs-{row}-more")).is_none());
        }
        assert!(host.enter_named("tabs-show-more"));
        assert!(host.enter_named("tabs-width-60"));
        for row in rows {
            let name = |key: &str| format!("tabs-{row}-{key}");
            assert!(host.enter_named(&name("more")), "{row}");
            let keys = if row == "segmented" {
                vec![
                    "bot",
                    "calendar",
                    "map",
                    "appearance",
                    "settings",
                    "about",
                    "license",
                ]
            } else {
                vec![
                    "account",
                    "profile",
                    "documents",
                    "mail",
                    "appearance",
                    "settings",
                    "about",
                    "license",
                ]
            };
            for key in keys {
                assert!(
                    host.named_bounds(&name(&format!("menu-{key}"))).is_some(),
                    "{row} {key}"
                );
            }
            if matches!(row, "standard" | "pill" | "outline") {
                assert!(!host.invoke_named(&name("menu-profile")));
            }
            if matches!(row, "pill" | "outline") {
                assert_eq!(
                    host.named_text(&name("menu-documents")).as_deref(),
                    Some("Documents & Files")
                );
            }
            assert!(host.enter_named(&name("menu-license")));
            assert_eq!(host.selected_flag(&name("license")), Some(true));
            assert!(host.named_bounds(&name("menu-license")).is_none());
        }
        for row in ["dynamic", "fill"] {
            assert!(host.named_bounds(&format!("tabs-{row}-more")).is_none());
        }
    }
}

#[valtron_test]
async fn tabs_dynamic_add_scrolls_the_segmented_strip_to_the_new_tab() {
    for server in [false, true] {
        let mut host = open(server).await;
        host.resize(size(px(640.), px(760.)));
        reveal(&mut host, "tabs-dynamic-add");
        let first = host.named_bounds("tabs-dynamic-0").unwrap();
        for id in 3..=9 {
            assert!(host.enter_named("tabs-dynamic-add"));
            host.redraw();
            let tab = host.named_bounds(&format!("tabs-dynamic-{id}")).unwrap();
            let viewport = host.named_bounds("tabs-dynamic-strip").unwrap();
            assert!(
                viewport.contains(&tab.center()),
                "{tab:?} outside {viewport:?}"
            );
            assert_eq!(
                tab.top(),
                host.named_bounds("tabs-dynamic-0").unwrap().top()
            );
            assert_eq!(
                host.selected_flag(&format!("tabs-dynamic-{id}")),
                Some(true)
            );
        }
        assert!(host.named_bounds("tabs-dynamic-0").unwrap().left() < first.left());
    }
}
