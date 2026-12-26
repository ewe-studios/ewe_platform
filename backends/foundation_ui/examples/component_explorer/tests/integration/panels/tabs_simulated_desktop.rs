//! Check the desktop Tabs geometry and raw accessibility tree.

use crate::simulated_tabs::{click, drag, open, reveal};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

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
async fn tabs_rows_expose_tab_list_and_keyboard_selection() {
    for server in [false, true] {
        let mut host = open(server).await;
        for (row, first, next) in [
            ("standard", "account", "documents"),
            ("underline", "account", "profile"),
            ("pill", "account", "documents"),
            ("outline", "account", "documents"),
            ("segmented", "bot", "calendar"),
            ("folder", "account", "profile"),
            ("dynamic", "0", "1"),
            ("fill", "about", "profile"),
        ] {
            let id = |key: &str| format!("tabs-{row}-{key}");
            let first = id(first);
            let next = id(next);
            reveal(&mut host, &first);
            assert!(host.focus_named(&first));
            host.press_key("right");
            host.redraw();
            host.press_key("enter");
            host.redraw();
            let label = host.named_text(&next).unwrap();
            accessible_selection(&host, &label);
            click(&mut host, &first);
            assert_eq!(host.selected_flag(&first), Some(true), "Restore {first}");
        }
    }
}

#[valtron_test]
async fn tabs_more_restores_mail_in_the_accessibility_tree() {
    for server in [false, true] {
        let mut host = open(server).await;
        assert!(host.enter_named("tabs-options"));
        assert!(host.enter_named("tabs-show-more"));
        let license = "tabs-standard-license";
        click(&mut host, license);
        assert!(host.focus_named(license));
        host.resize(size(px(640.), px(760.)));
        assert!(host.enter_named("tabs-standard-more"));
        host.redraw();
        assert!(host.enter_named("tabs-standard-menu-mail"));
        host.redraw();
        host.resize(size(px(1320.), px(1000.)));
        accessible_selection(&host, "Mail");
    }
}

#[valtron_test]
async fn tabs_sizes_caps_and_flexible_widths_change_geometry() {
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
        assert!(host.enter_named("tabs-size"));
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
        assert!(host.enter_named("tabs-size"));
        assert!(host.enter_named("tabs-size-xsmall"));
        assert!(
            host.named_bounds("tabs-standard-account")
                .unwrap()
                .size
                .height
                < small
        );
        assert!(host.enter_named("tabs-size"));
        assert!(host.enter_named("tabs-size-large"));
        assert!(
            host.named_bounds("tabs-standard-account")
                .unwrap()
                .size
                .height
                > medium
        );
        assert!(host.enter_named("tabs-size"));
        assert!(host.enter_named("tabs-size-medium"));
        let icon = host.named_bounds("tabs-segmented-map").unwrap().size.width;
        let full = host.named_bounds("tabs-pill-documents").unwrap().size.width;
        for cap in [60u16, 90, 120, 160] {
            assert!(host.enter_named("tabs-max-width"));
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
        assert!(host.enter_named("tabs-max-width"));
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
async fn tabs_drag_uses_drawn_sibling_positions_in_both_directions() {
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

#[valtron_test]
async fn tabs_dynamic_scroll_keeps_each_tab_on_the_same_line() {
    for server in [false, true] {
        let mut host = open(server).await;
        host.resize(size(px(640.), px(760.)));
        reveal(&mut host, "tabs-dynamic-add");
        let first = host.named_bounds("tabs-dynamic-0").unwrap();
        for id in 3..=9 {
            assert!(host.enter_named("tabs-dynamic-add"));
            host.redraw();
            let tab = host.named_bounds(&format!("tabs-dynamic-{id}")).unwrap();
            assert_eq!(
                tab.top(),
                host.named_bounds("tabs-dynamic-0").unwrap().top(),
                "Keep Tab {id} on the first tab line"
            );
        }
        assert!(host.named_bounds("tabs-dynamic-0").unwrap().left() < first.left());
    }
}
