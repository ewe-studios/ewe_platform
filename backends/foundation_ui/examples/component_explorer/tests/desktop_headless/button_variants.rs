//! Verify the independent variants and shared options in the desktop Button detail.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};
use gpui::{point, Modifiers, ScrollDelta, ScrollEvent, ScrollSource, TouchPhase};

use super::explorer;

const VARIANTS: &[(&str, &str)] = &[
    ("button-0", "Default"),
    ("button-1", "Primary"),
    ("button-2", "Secondary"),
    ("button-4", "Danger"),
    ("button-4-warning", "Warning"),
    ("button-4-success", "Success"),
    ("button-5-info", "Info"),
    ("button-5-ghost", "Ghost"),
    ("button-5-link", "Link"),
    ("button-5-text", "Text"),
];

const OUTLINES: &[(&str, &str)] = &[
    ("button-outline-1", "Primary Button"),
    ("button-outline-2", "Normal Button"),
    ("button-outline-4-danger", "Danger Button"),
    ("button-outline-4-warning", "Warning Button"),
    ("button-outline-4-success", "Success Button"),
    ("button-outline-5-info", "Info Button"),
    ("button-outline-5-ghost", "Ghost Button"),
    ("button-outline-5-link", "Link Button"),
    ("button-outline-5-text", "Text Button"),
];

async fn open_button(server: bool) -> HeadlessDesktop {
    let mut host = explorer(server).await;
    assert!(host.enter_named("catalog-components"));
    assert!(host.enter_named("Button"));
    host.redraw();
    host
}

#[valtron_test]
async fn button_variants_and_outlines_each_send_their_named_action() {
    for server in [false, true] {
        let mut host = open_button(server).await;
        for width in [1320., 640.] {
            host.resize(size(px(width), px(760.)));
            let panel = host.named_bounds("panel-content").unwrap();
            for &(name, label) in VARIANTS.iter().chain(OUTLINES) {
                assert_eq!(host.named_text(name).as_deref(), Some(label), "{name}");
                let control = host.named_bounds(name).unwrap();
                assert!(control.left() >= panel.left() && control.right() <= panel.right());
            }
        }
        for (index, &(name, label)) in VARIANTS.iter().chain(OUTLINES).enumerate() {
            assert!(host.focus_named(name), "Focus {name}");
            host.press_key(if index % 2 == 0 { "enter" } else { "space" });
            host.redraw();
            assert_eq!(
                host.named_text("button-demo-last-action"),
                Some(format!("Activated: {label}")),
                "{name}"
            );
            assert_eq!(
                host.named_text("button-demo-activation-count"),
                Some(format!("Example activations: {}", index + 1))
            );
        }
        assert_eq!(
            host.named_text("button-activation-count").as_deref(),
            Some("Accepted activations: 0")
        );
    }
}

#[valtron_test]
async fn button_variants_keep_disabled_loading_selected_and_compact_independent() {
    for server in [false, true] {
        let mut host = open_button(server).await;
        let name = "button-1";
        assert_eq!(host.named_text(name).as_deref(), Some("Primary"));
        let normal_height = host.named_bounds(name).unwrap().size.height;
        assert_eq!(host.selected_flag(name), Some(false));
        assert!(host.enter_named("button-option-disabled"));
        assert_eq!(host.selected_flag("button-option-disabled"), Some(true));
        for &(variant, _) in VARIANTS.iter().chain(OUTLINES) {
            assert!(!host.focus_named(variant), "Keep {variant} disabled");
            assert!(
                !host.invoke_named(variant),
                "Reject activation of {variant}"
            );
        }
        for option in [
            "button-option-loading",
            "button-option-selected",
            "button-option-compact",
        ] {
            assert!(host.enter_named(option), "Toggle {option}");
            host.redraw();
            assert_eq!(host.selected_flag(option), Some(true));
        }
        for &(variant, _) in VARIANTS.iter().chain(OUTLINES) {
            assert!(!host.focus_named(variant), "Keep {variant} disabled");
            assert!(
                !host.invoke_named(variant),
                "Reject activation of {variant}"
            );
            assert_eq!(host.selected_flag(variant), Some(true));
        }
        assert!(host.named_bounds(name).unwrap().size.height < normal_height);
        assert!(host.enter_named("button-option-disabled"));
        host.redraw();
        assert_eq!(host.selected_flag("button-option-loading"), Some(true));
        for &(variant, _) in VARIANTS.iter().chain(OUTLINES) {
            assert!(!host.focus_named(variant), "Keep {variant} loading");
            assert!(
                !host.invoke_named(variant),
                "Reject activation while {variant} loads"
            );
            assert!(host.named_bounds(&format!("{variant}-busy")).is_some());
        }
        assert!(host.enter_named("button-option-loading"));
        host.redraw();
        assert_eq!(host.selected_flag("button-option-selected"), Some(true));
        assert_eq!(host.selected_flag("button-option-compact"), Some(true));
        assert!(host.enter_named(name));
        host.redraw();
        assert_eq!(
            host.named_text("button-demo-activation-count").as_deref(),
            Some("Example activations: 1")
        );
        assert!(host.enter_named("button-demo-reset"));
        host.redraw();
        assert_eq!(host.named_bounds(name).unwrap().size.height, normal_height);
        assert_eq!(host.selected_flag(name), Some(false));
        assert_eq!(
            host.named_text("button-demo-activation-count").as_deref(),
            Some("Example activations: 0")
        );
    }
}

#[valtron_test]
async fn button_reference_sections_have_reachable_named_controls_and_progress() {
    let sections = [
        "pressed",
        "variants",
        "icons",
        "progress",
        "outline",
        "dropdown",
        "horizontal",
        "vertical",
        "selection",
        "icon-only",
        "custom-size",
        "custom-color",
    ];
    let additional_actions = [
        "custom-pressed-style",
        "button-icon-1",
        "button-icon-2",
        "button-icon-3",
        "button-icon-4",
        "button-icon-5-ghost",
        "button-icon-6-link",
        "button-icon-6-text",
        "button-dropdown-caret-primary",
        "button-dropdown-caret-default",
        "button-outline-3",
        "button-dropdown-caret-ghost",
        "button-dropdown-caret-link",
        "button-dropdown-caret-small",
        "button-one",
        "button-two",
        "button-three",
        "button-vertical-one",
        "button-vertical-two",
        "button-vertical-three",
        "icon-button-primary",
        "icon-button-danger",
        "icon-button-small-primary",
        "icon-button-outline",
        "icon-button-ghost",
        "icon-button-9",
        "button-6-custom",
        "button-outline-6-custom",
        "button-outline-6-custom-1",
    ];
    for server in [false, true] {
        let mut host = open_button(server).await;
        host.resize(size(px(640.), px(760.)));
        let mut previous = px(0.);
        for section in sections {
            let name = format!("button-section-{section}");
            let bounds = host
                .named_bounds(&name)
                .unwrap_or_else(|| panic!("Measure {name}"));
            assert!(bounds.top() > previous);
            previous = bounds.top();
        }
        for (i, value) in [25, 35, 68, 85].into_iter().enumerate() {
            let number = i + 1;
            let name = format!("circle-progress-{number}");
            assert_eq!(host.named_text(&name), Some(format!("{value}%")));
            assert!(!host.invoke_named(&name));
            assert!(host
                .named_bounds(&format!("progress-button-{number}-ring"))
                .is_some());
        }
        assert!(!host.focus_named("icon-button-secondary"));
        assert_eq!(
            host.named_text("icon-button-primary").as_deref(),
            Some("Search")
        );
        assert_eq!(
            host.named_bounds("icon-button-9").unwrap().size,
            size(px(24.), px(24.))
        );
        let horizontal_first = host.named_bounds("button-one").unwrap();
        let horizontal_second = host.named_bounds("button-two").unwrap();
        assert_eq!(horizontal_first.top(), horizontal_second.top());
        assert_eq!(horizontal_first.right(), horizontal_second.left());
        let vertical_first = host.named_bounds("button-vertical-one").unwrap();
        let vertical_second = host.named_bounds("button-vertical-two").unwrap();
        assert_eq!(vertical_first.left(), vertical_second.left());
        assert_eq!(vertical_first.bottom(), vertical_second.top());
        assert!(host.focus_named("button-vertical-one"));
        host.press_key("tab");
        assert_eq!(host.focused_name().as_deref(), Some("button-vertical-two"));
        host.press_key("tab");
        assert_eq!(
            host.focused_name().as_deref(),
            Some("button-vertical-three")
        );
        host.press_key("shift-tab");
        assert_eq!(host.focused_name().as_deref(), Some("button-vertical-two"));
        assert_eq!(host.selected_flag("button-option-shadow"), Some(true));
        assert!(host.enter_named("button-option-shadow"));
        assert_eq!(host.selected_flag("button-option-shadow"), Some(false));
        for name in additional_actions {
            assert!(host.invoke_named(name), "Activate {name}");
            host.redraw();
        }
        assert_eq!(
            host.named_text("button-demo-activation-count"),
            Some(format!("Example activations: {}", additional_actions.len()))
        );
        let scroll = host.named_bounds("panel-detail-scroll").unwrap();
        for _ in 0..12 {
            let last = host.named_bounds("button-outline-6-custom-1").unwrap();
            if scroll.contains(&last.center()) {
                break;
            }
            host.scroll_event(ScrollEvent {
                position: scroll.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(-320.))),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            });
            host.redraw();
        }
        let last = host
            .named_bounds("button-outline-6-custom-1")
            .unwrap()
            .center();
        assert!(
            scroll.contains(&last),
            "The final example must scroll into view"
        );
        host.pointer_press(last);
        host.pointer_release(last);
        host.redraw();
        assert_eq!(
            host.named_text("button-demo-activation-count"),
            Some(format!(
                "Example activations: {}",
                additional_actions.len() + 1
            ))
        );
    }
}

#[valtron_test]
async fn button_reference_selection_group_switches_between_single_and_multiple() {
    for server in [false, true] {
        let mut host = open_button(server).await;
        assert!(host.enter_named("disabled-toggle-button"));
        host.redraw();
        assert_eq!(host.selected_flag("disabled-toggle-button"), Some(true));
        assert!(host.enter_named("selected-toggle-button"));
        host.redraw();
        assert_eq!(host.selected_flag("disabled-toggle-button"), Some(false));
        assert_eq!(host.selected_flag("selected-toggle-button"), Some(true));
        assert!(host.enter_named("button-option-multiple"));
        host.redraw();
        assert!(host.enter_named("compact-toggle-button"));
        host.redraw();
        assert_eq!(host.selected_flag("selected-toggle-button"), Some(true));
        assert_eq!(host.selected_flag("compact-toggle-button"), Some(true));
        assert!(host.enter_named("compact-toggle-button"));
        assert_eq!(host.selected_flag("compact-toggle-button"), Some(false));
        assert_eq!(host.selected_flag("selected-toggle-button"), Some(true));
        assert_eq!(host.selected_flag("button-size-medium"), Some(true));

        let sizes = [
            ("button-size-xs", 24.),
            ("button-size-small", 30.),
            ("button-size-medium", 38.),
            ("button-size-large", 46.),
        ];
        for width in [1320., 640.] {
            host.resize(size(px(width), px(760.)));
            let mut previous = px(0.);
            for (name, minimum) in sizes {
                assert!(host.enter_named(name), "Select {name} at width {width}");
                for (choice, _) in sizes {
                    assert_eq!(host.selected_flag(choice), Some(choice == name));
                }
                let height = host.named_bounds("button-1").unwrap().size.height;
                assert!(
                    height >= px(minimum) && height > previous,
                    "{name} at width {width}: height {height:?}, minimum {minimum}, previous {previous:?}"
                );
                previous = height;
            }
        }
    }
}
