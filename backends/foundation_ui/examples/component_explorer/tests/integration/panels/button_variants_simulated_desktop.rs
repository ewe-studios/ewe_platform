//! Measure the Button gallery on the simulated desktop.

use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use crate::{
    button::variants::protocol::{
        ButtonSize, Control, Example, GalleryOption, GroupChoice, Variant, ADDITIONAL_ACTIONS,
        PROGRESS, SIZES, VARIANTS,
    },
    simulated_button::{open, open_gallery},
    simulated_button_variants::{control_name, scroll_to_final_example, REVIEW_WIDTHS},
};

#[valtron_test]
async fn variants_fit_the_panel_at_both_review_widths() {
    for server in [false, true] {
        let mut desktop = open_gallery(server).await;
        desktop.resize(size(px(1141.), px(1399.)));
        // The continuation image scrolls the detail up by 961 pixels.
        for (section, top, height) in [
            ("pressed", 232., 66.),
            ("variants", 397., 114.),
            ("icons", 610., 66.),
            ("progress", 775., 66.),
            ("outline", 940., 149.),
            ("dropdown", 1188., 114.),
            ("horizontal", 1382., 66.),
            ("vertical", 1528., 130.),
            ("selection", 1757., 66.),
            ("icon-only", 1922., 66.),
            ("custom-size", 2087., 58.),
            ("custom-color", 2225., 66.),
        ] {
            let region = desktop
                .named_bounds(&format!("button-section-{section}-frame"))
                .unwrap();
            assert_eq!(region.origin, gpui::point(px(271.), px(top)), "{section}");
            assert_eq!(region.size, size(px(854.), px(height)), "{section}");
        }
        let mut previous = None;
        for id in [
            "button-icon-1",
            "button-icon-2",
            "button-icon-3",
            "button-icon-4",
            "button-icon-5-ghost",
            "button-icon-6-link",
            "button-icon-6-text",
        ] {
            let bounds = desktop.named_bounds(id).unwrap();
            assert_eq!(bounds.center().y, px(643.), "{id}");
            if let Some(right) = previous {
                assert_eq!(bounds.left(), right + px(16.), "{id}");
            }
            previous = Some(bounds.right());
        }
        let first = desktop.named_bounds("icon-button-primary").unwrap();
        assert_eq!(first.center(), gpui::point(px(578.), px(1955.)));
        for width in REVIEW_WIDTHS {
            desktop.resize(size(px(width), px(760.)));
            let panel = desktop
                .named_bounds("panel-content")
                .expect("Measure the panel");
            for example in &VARIANTS {
                let name = control_name(Control::Variant(example.variant));
                let control = desktop
                    .named_bounds(name)
                    .unwrap_or_else(|| panic!("Measure {name}"));
                assert!(
                    control.left() >= panel.left() && control.right() <= panel.right(),
                    "{name} fits at width {width}, server = {server}"
                );
            }
        }
    }
}

#[valtron_test]
async fn compact_width_busy_indicators_and_reset_follow_option_changes() {
    use GalleryOption::{Compact, Disabled, Loading, Selected};

    let primary = control_name(Control::Variant(Variant::Primary));
    for server in [false, true] {
        let mut desktop = open_gallery(server).await;
        let normal = desktop.named_bounds(primary).unwrap().size;
        for option in [Disabled, Loading, Selected] {
            enter(&mut desktop, Control::Option(option));
        }
        let busy = desktop.named_bounds(primary).unwrap().size;
        enter(&mut desktop, Control::Option(Compact));
        let compact = desktop.named_bounds(primary).unwrap().size;
        assert!(
            compact.width < busy.width,
            "Compact Primary is narrower, server = {server}"
        );
        assert_eq!(compact.height, busy.height);

        enter(&mut desktop, Control::Option(Disabled));
        for example in &VARIANTS {
            let name = control_name(Control::Variant(example.variant));
            assert!(
                desktop.named_bounds(&format!("{name}-busy")).is_some(),
                "{name} displays a busy indicator, server = {server}"
            );
        }

        enter(&mut desktop, Control::Option(Loading));
        enter(&mut desktop, Control::Variant(Variant::Primary));
        enter(&mut desktop, Control::Option(Compact));
        enter(&mut desktop, Control::Option(Selected));
        assert_eq!(
            desktop
                .named_bounds(primary)
                .expect("Measure reset Primary")
                .size,
            normal,
            "Reset restores Primary size, server = {server}"
        );
    }
}

#[valtron_test]
async fn reference_sections_rings_custom_size_and_group_joins_are_visible() {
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
    for server in [false, true] {
        let desktop = open(server, REVIEW_WIDTHS[1]).await;
        let mut previous = px(0.);
        for section in sections {
            let name = format!("button-section-{section}");
            let bounds = desktop
                .named_bounds(&name)
                .unwrap_or_else(|| panic!("Measure {name}"));
            assert!(bounds.top() > previous, "{name} follows its prior section");
            previous = bounds.top();
        }
        for number in 1..=PROGRESS.len() {
            assert!(
                desktop
                    .named_bounds(&format!("progress-button-{number}-ring"))
                    .is_some(),
                "Measure progress ring {number}"
            );
        }

        let bounds = |example| {
            let name = control_name(Control::Example(example));
            desktop
                .named_bounds(name)
                .unwrap_or_else(|| panic!("Measure {name}"))
        };
        assert_eq!(bounds(Example::Favorite).size, size(px(24.), px(24.)));

        let horizontal_first = bounds(Example::HorizontalOne);
        let horizontal_second = bounds(Example::HorizontalTwo);
        assert_eq!(horizontal_first.top(), horizontal_second.top());
        assert_eq!(horizontal_first.right(), horizontal_second.left());

        let vertical_first = bounds(Example::VerticalOne);
        let vertical_second = bounds(Example::VerticalTwo);
        assert_eq!(vertical_first.left(), vertical_second.left());
        assert_eq!(vertical_first.bottom(), vertical_second.top());
    }
}

#[valtron_test]
async fn final_reference_example_scrolls_into_the_pointer_region() {
    for server in [false, true] {
        let mut desktop = open(server, REVIEW_WIDTHS[1]).await;
        enter(&mut desktop, Control::Option(GalleryOption::Shadow));
        for example in ADDITIONAL_ACTIONS {
            let name = control_name(Control::Example(example));
            assert!(desktop.invoke_named(name), "Activate {name}");
            desktop.redraw();
        }
        let scroll = desktop
            .named_bounds("panel-detail-scroll")
            .expect("Measure the detail scroll region");

        scroll_to_final_example(&mut desktop);

        let name = control_name(Control::Example(Example::CustomOutlineWithIcon));
        let center = desktop
            .named_bounds(name)
            .expect("Measure the final example")
            .center();
        assert!(
            scroll.contains(&center),
            "The final example must scroll into view"
        );
    }
}

#[valtron_test]
async fn primary_matches_each_kit_height_at_both_review_widths() {
    let primary = control_name(Control::Variant(Variant::Primary));
    for server in [false, true] {
        let mut desktop = open_gallery(server).await;
        for control in [
            Control::Choice(GroupChoice::Disabled),
            Control::Choice(GroupChoice::Selected),
            Control::Option(GalleryOption::Multiple),
            Control::Choice(GroupChoice::Compact),
            Control::Choice(GroupChoice::Compact),
        ] {
            enter(&mut desktop, control);
        }
        for width in REVIEW_WIDTHS {
            desktop.resize(size(px(width), px(760.)));

            for button_size in SIZES {
                let expected = match button_size {
                    ButtonSize::ExtraSmall => px(20.),
                    ButtonSize::Small => px(24.),
                    ButtonSize::Medium | ButtonSize::Large => px(32.),
                };
                enter(&mut desktop, Control::Size(button_size));
                let height = desktop
                    .named_bounds(primary)
                    .expect("Measure Primary")
                    .size
                    .height;
                assert_eq!(height, expected, "{button_size:?} at width {width}");
            }
        }
    }
}

fn enter(desktop: &mut HeadlessDesktop, control: Control) {
    crate::simulated_button_variants::show_choices(desktop, control);
    let name = control_name(control);
    assert!(desktop.enter_named(name), "Activate {name}");
    desktop.redraw();
}

fn check_info_icon_loading(desktop: &mut HeadlessDesktop) {
    let glyph = "icon-button-secondary-glyph";
    let spinner = "icon-button-secondary-busy";
    assert!(desktop.named_bounds(glyph).is_some(), "Info at rest");
    assert!(desktop.named_bounds(spinner).is_none());

    enter(desktop, Control::Option(GalleryOption::Loading));
    assert!(desktop.named_bounds(glyph).is_none());
    assert!(
        desktop.named_bounds(spinner).is_some(),
        "Loading replaces Info"
    );

    enter(desktop, Control::Option(GalleryOption::Loading));
    assert!(desktop.named_bounds(glyph).is_some(), "Loading clears");
    assert!(desktop.named_bounds(spinner).is_none());
}

#[valtron_test]
async fn local_info_icon_restores_after_loading() {
    check_info_icon_loading(&mut open_gallery(false).await);
}

#[valtron_test]
async fn in_process_server_info_icon_restores_after_loading() {
    check_info_icon_loading(&mut open_gallery(true).await);
}
