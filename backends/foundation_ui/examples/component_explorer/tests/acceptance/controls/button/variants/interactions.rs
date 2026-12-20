//! Run each interaction on a fresh desktop in each delivery mode.
use super::protocol::{Control, Example, GalleryOption, GroupChoice, SIZES, VARIANTS};
use crate::{
    simulated_button::open,
    simulated_button_variants::{
        control_name, custom_pointer_fills, scroll_to_final_example, show_choices,
    },
};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

fn activate(d: &mut HeadlessDesktop, c: Control) {
    show_choices(d, c);
    let name = control_name(c);
    assert!(d.enter_named(name), "Activate {name}");
    d.redraw();
}

fn selection(d: &HeadlessDesktop, expected: [bool; 4]) {
    use GroupChoice::*;
    for (choice, value) in [Disabled, Loading, Selected, Compact]
        .into_iter()
        .zip(expected)
    {
        assert_eq!(
            d.selected_flag(control_name(Control::Choice(choice))),
            Some(value),
            "{choice:?}"
        );
    }
}

fn options(d: &mut HeadlessDesktop, expected: [bool; 6]) {
    use GalleryOption::*;
    assert!(d.enter_named("button-options"));
    d.redraw();
    let mut bottom = px(0.);
    for ((choice, label), state) in [
        (Disabled, "Disabled"),
        (Loading, "Loading"),
        (Selected, "Selected"),
        (Compact, "Compact"),
        (Shadow, "Shadow"),
        (Multiple, "Multiple selection"),
    ]
    .into_iter()
    .zip(expected)
    {
        let name = control_name(Control::Option(choice));
        assert_eq!(d.named_text(name).as_deref(), Some(label));
        assert_eq!(d.selected_flag(name), Some(state), "{label}");
        assert_eq!(
            d.named_menu_mark(name).as_deref(),
            state.then_some("✓"),
            "{label}"
        );
        let bounds = d.named_bounds(name).unwrap();
        assert!(
            bounds.top() >= bottom && bounds.size.height > px(0.),
            "{label}"
        );
        bottom = bounds.bottom();
    }
}

fn toolbar(d: &mut HeadlessDesktop) {
    assert_eq!(d.named_text("story-size").as_deref(), Some("Size: Medium"));
    assert_eq!(d.named_text("button-options").as_deref(), Some("Options"));
    let size = d.named_bounds("story-size").unwrap();
    let menu = d.named_bounds("button-options").unwrap();
    assert!(size.right() <= menu.left());
    assert_eq!(size.center().y, menu.center().y);
    assert!(menu.bottom() < d.named_bounds("custom-pressed-style").unwrap().top());
    selection(d, [false; 4]);
    options(d, [false, false, false, false, true, false]);
}

fn loading(d: &mut HeadlessDesktop) {
    activate(d, Control::Option(GalleryOption::Loading));
    selection(d, [false, true, false, false]);
    for name in [
        "custom-pressed-style",
        "button-0",
        "button-icon-1",
        "button-dropdown-caret-primary",
        "button-outline-1",
        "button-6-custom",
    ] {
        let busy = format!("{name}-busy");
        for _ in 0..2 {
            assert!(!d.invoke_named(name), "{name}");
            d.redraw();
            let indicator = d.named_bounds(&busy).unwrap();
            assert!(indicator.size.width > px(0.) && indicator.size.height > px(0.));
            assert!(d.named_bounds(name).unwrap().contains(&indicator.center()));
        }
    }
    groups(d);
    for name in ["button-one", "button-vertical-one"] {
        assert!(d.invoke_named(name));
        d.redraw();
    }
    activate(d, Control::Option(GalleryOption::Loading));
    assert_eq!(d.named_bounds("custom-pressed-style-busy"), None);
    assert!(d.invoke_named("custom-pressed-style"));
}

fn disabled(d: &mut HeadlessDesktop) {
    activate(d, Control::Option(GalleryOption::Disabled));
    selection(d, [true, false, false, false]);
    for name in [
        "custom-pressed-style",
        "button-0",
        "button-icon-1",
        "button-one",
        "button-vertical-three",
        "button-outline-1",
        "button-6-custom",
        "button-dropdown-caret-primary",
    ] {
        let label = d.named_text(name).expect("Read the disabled button label");
        assert!(!d.invoke_named(name), "{name}");
        assert!(!d.enter_named(name), "{name}");
        assert_eq!(d.named_text(name), Some(label));
    }
    activate(d, Control::Choice(GroupChoice::Loading));
    selection(d, [false, true, false, false]);
    options(d, [false, true, false, false, true, false]);
}

fn selected_and_shadow(d: &mut HeadlessDesktop) {
    activate(d, Control::Option(GalleryOption::Selected));
    for shadow in [true, false] {
        if !shadow {
            activate(d, Control::Option(GalleryOption::Shadow));
        }
        selection(d, [false, false, true, false]);
        for item in &VARIANTS {
            let name = control_name(Control::Variant(item.variant));
            assert_eq!(d.selected_flag(name), Some(true));
            assert_eq!(d.named_text(name).as_deref(), Some(item.label));
        }
    }
    options(d, [false, false, true, false, false, false]);
}

fn compact(d: &mut HeadlessDesktop) {
    let normal = d.named_bounds("button-0").unwrap().size;
    let pressed = d.named_bounds("custom-pressed-style").unwrap().size;
    let icon = d.named_bounds("button-icon-1-glyph").unwrap().size;
    activate(d, Control::Option(GalleryOption::Compact));
    selection(d, [false, false, false, true]);
    let reduced = d.named_bounds("button-0").unwrap().size;
    assert!(reduced.width < normal.width);
    assert_eq!(normal.height, reduced.height);
    assert_eq!(
        d.named_bounds("custom-pressed-style").unwrap().size,
        pressed
    );
    assert_eq!(d.named_bounds("button-icon-1-glyph").unwrap().size, icon);
    assert_eq!(d.named_text("button-icon-1").as_deref(), Some("Confirm"));
    assert_eq!(d.named_text("button-0").as_deref(), Some("Default"));
}

fn choose(d: &mut HeadlessDesktop, multiple: bool) {
    if multiple {
        activate(d, Control::Option(GalleryOption::Multiple));
    }
    activate(d, Control::Choice(GroupChoice::Compact));
    selection(d, [false, false, false, true]);
    activate(d, Control::Choice(GroupChoice::Selected));
    selection(d, [false, false, true, multiple]);
    options(d, [false, false, true, multiple, true, multiple]);
}
fn single(d: &mut HeadlessDesktop) {
    choose(d, false);
}
fn multiple(d: &mut HeadlessDesktop) {
    choose(d, true);
}

fn caret(d: &mut HeadlessDesktop) {
    let name = "button-dropdown-caret-primary";
    let glyph = format!("{name}-glyph");
    let initial = d.named_bounds(&glyph).unwrap();
    assert!(initial.center().x > d.named_bounds(name).unwrap().center().x);
    let controls = |desktop: &HeadlessDesktop| {
        let mut tree: serde_json::Value =
            serde_json::from_str(&desktop.current_accessibility_tree().unwrap()).unwrap();
        // Timestamps differ on every draw. Compare the full tree and focus.
        tree["frame"]["rendered_at"] = serde_json::Value::Null;
        tree
    };
    let before = controls(d);
    assert!(d.invoke_named(name));
    d.redraw();
    assert!(!d.named_expanded(name).unwrap_or(false));
    assert_eq!(d.named_bounds(&glyph), Some(initial));
    assert_eq!(controls(d), before);
}

fn groups(d: &mut HeadlessDesktop) {
    for (names, vertical) in [
        (&["button-one", "button-two", "button-three"][..], false),
        (
            &[
                "button-vertical-one",
                "button-vertical-two",
                "button-vertical-three",
            ],
            true,
        ),
        (
            &[
                "disabled-toggle-button",
                "loading-toggle-button",
                "selected-toggle-button",
                "compact-toggle-button",
            ],
            false,
        ),
    ] {
        for pair in names.windows(2) {
            let a = d.named_bounds(pair[0]).unwrap();
            let b = d.named_bounds(pair[1]).unwrap();
            if vertical {
                assert_eq!(
                    (a.left(), a.bottom(), a.right()),
                    (b.left(), b.top(), b.right())
                );
            } else {
                assert_eq!(
                    (a.top(), a.right(), a.bottom()),
                    (b.top(), b.left(), b.bottom())
                );
            }
        }
    }
}

fn icon_row(d: &mut HeadlessDesktop) {
    use Example::*;
    let mut last = None;
    let middle = d.named_bounds("icon-button-primary").unwrap().center().y;
    for icon in [Search, Info, Close, SmallSearch, OutlineSearch, GhostBack] {
        let name = control_name(Control::Example(icon));
        let b = d.named_bounds(name).unwrap();
        assert_eq!(b.size, size(px(32.), px(32.)));
        assert_eq!(b.center().y, middle);
        if let Some(previous) = last {
            assert_eq!(previous, b.center().x);
        }
        last = Some(b.center().x + px(48.));
        let glyph = d.named_bounds(&format!("{name}-glyph")).unwrap();
        assert_eq!(glyph.center(), b.center());
        assert!(!d.invoke_named(name));
    }
}

fn custom_color(d: &mut HeadlessDesktop) {
    let viewport = d.named_bounds("panel-detail-scroll").unwrap();
    let name = "button-outline-6-custom-1";
    assert!(d.named_bounds(name).unwrap().top() > viewport.bottom());
    scroll_to_final_example(d);
    let bounds = d.named_bounds(name).unwrap();
    assert!(bounds.bottom() <= viewport.bottom() && bounds.top() >= viewport.top());
    let bell = d.named_bounds("button-outline-6-custom-1-glyph").unwrap();
    assert!(bounds.contains(&bell.center()) && bell.center().x < bounds.center().x);
    let color = d.named_text_color(name).unwrap();
    let magenta = if d.is_dark() { "#c084fc" } else { "#9333ea" };
    assert_eq!(color.to_ascii_lowercase(), magenta);
    for id in ["button-6-custom", "button-outline-6-custom"] {
        assert_eq!(d.named_text_color(id).as_ref(), Some(&color));
    }
    assert_ne!(d.named_text_color("button-0").as_ref(), Some(&color));
}

const CUSTOM_FACES: [&str; 3] = [
    "button-6-custom",
    "button-outline-6-custom",
    "button-outline-6-custom-1",
];
const POINTER_STATES: [&str; 5] = ["idle", "hover", "held", "released inside", "exited"];

fn assert_magenta(dark: bool, fill: gpui::Rgba, alpha: f32, name: &str, phase: &str) {
    let rgb = if dark {
        [192., 132., 252.]
    } else {
        [147., 51., 234.]
    };
    for (actual, expected) in
        [fill.r, fill.g, fill.b, fill.a]
            .into_iter()
            .zip([rgb[0], rgb[1], rgb[2], alpha * 255.])
    {
        assert!(
            (actual * 255. - expected).abs() <= 1.,
            "{name} {phase}: expected magenta at {alpha} opacity, got {fill:?}"
        );
    }
}

fn custom_pointer_states(d: &mut HeadlessDesktop) {
    let dark = d.is_dark();
    for name in CUSTOM_FACES {
        let fills = custom_pointer_fills(d, name);
        for ((phase, fill), alpha) in POINTER_STATES
            .into_iter()
            .zip(fills)
            .zip([0.2, 0.1, 0.2, 0.1, 0.2])
        {
            assert_magenta(dark, fill, alpha, name, phase);
        }
    }
}

fn unavailable_custom_faces(d: &mut HeadlessDesktop, option: GalleryOption) {
    let dark = d.is_dark();
    let normal = CUSTOM_FACES.map(|name| custom_pointer_fills(d, name)[0]);
    d.scroll_to_offset("panel-detail-scroll", px(0.));
    d.redraw();
    activate(d, Control::Option(option));
    for (index, name) in CUSTOM_FACES.into_iter().enumerate() {
        let fills = custom_pointer_fills(d, name);
        assert!(
            !d.invoke_named(name),
            "{name} accepts input during {option:?}"
        );
        let alpha = match option {
            GalleryOption::Disabled => {
                assert_ne!(fills[0], normal[index], "{name} must dim");
                if index == 0 {
                    0.15
                } else {
                    0.1
                }
            }
            GalleryOption::Loading => {
                assert_magenta(dark, normal[index], 0.2, name, "idle");
                // The scene applies the whole button opacity to the fill and the symbol.
                let art = crate::simulated_button_variants::IconArtwork::new(name, true);
                let spinner = art.sprite(d, "loader");
                assert!((spinner.color.a - 0.8).abs() <= 1. / 255., "{name} spinner");
                let busy = d
                    .named_bounds(&format!("{name}-busy"))
                    .expect("Measure the loading indicator");
                assert!(busy.size.width > px(0.) && busy.size.height > px(0.));
                assert!(d.named_bounds(name).unwrap().contains(&busy.center()));
                0.2 * 0.8
            }
            _ => unreachable!("Only Disabled and Loading reject input"),
        };
        for (phase, fill) in POINTER_STATES.into_iter().zip(fills) {
            assert_magenta(dark, fill, alpha, name, phase);
        }
    }
}

fn custom_disabled_fill(d: &mut HeadlessDesktop) {
    unavailable_custom_faces(d, GalleryOption::Disabled);
}

fn custom_loading_fill(d: &mut HeadlessDesktop) {
    unavailable_custom_faces(d, GalleryOption::Loading);
}

fn custom_row_geometry(d: &mut HeadlessDesktop) {
    d.resize(size(px(1141.), px(1399.)));
    scroll_to_final_example(d);
    let section = d.named_bounds("button-section-custom-color").unwrap();
    let faces = CUSTOM_FACES.map(|name| d.named_bounds(name).unwrap());
    for (face, width) in faces.iter().zip([117., 115., 121.]) {
        assert_eq!(face.size.height, px(32.));
        assert!((face.size.width - px(width)).abs() <= px(1.));
        assert_eq!(face.center().y, faces[0].center().y);
    }
    for pair in faces.windows(2) {
        assert_eq!(pair[1].left() - pair[0].right(), px(16.));
    }
    let left = faces[0].left() - section.left();
    let right = section.right() - faces[2].right();
    assert!((left - right).abs() <= px(1.));
}

fn heart(d: &mut HeadlessDesktop) {
    for (choice, side) in [(SIZES[2], 16.), (SIZES[3], 24.)] {
        activate(d, Control::Size(choice));
        let face = d.named_bounds("icon-button-9").unwrap();
        let glyph = d.named_bounds("icon-button-9-glyph").unwrap();
        assert_eq!(face.size, size(px(24.), px(24.)));
        assert_eq!(glyph.size, size(px(side), px(side)));
        assert_eq!(face.center(), glyph.center());
    }
}

fn press_shadow(d: &mut HeadlessDesktop) {
    let name = "custom-pressed-style";
    let button = d.named_bounds(name).unwrap();
    let check = |app: &mut HeadlessDesktop, expected: bool| {
        app.redraw();
        let scale = app.scale_factor();
        let target = app.named_bounds(name).unwrap().scale(scale);
        let mut layers = app
            .painted_shadows()
            .into_iter()
            .filter(|shadow| target.contains(&shadow.shape_bounds.center()))
            .map(|s| s.blur_radius.0 / scale)
            .collect::<Vec<_>>();
        layers.sort_by(f32::total_cmp);
        if expected {
            assert_eq!(layers, [2., 3.]);
        } else {
            assert_eq!(layers, Vec::<f32>::new());
        }
    };
    check(d, true);
    d.pointer_press(button.center());
    check(d, false);
    d.pointer_release(button.center());
    check(d, true);
    activate(d, Control::Option(GalleryOption::Loading));
    let center = d.named_bounds(name).unwrap().center();
    check(d, true);
    d.pointer_press(center);
    check(d, true);
    assert!(d.named_bounds("custom-pressed-style-busy").is_some());
    d.pointer_release(center);
    check(d, true);
    activate(d, Control::Option(GalleryOption::Shadow));
    check(d, false);
}

fn keyboard_selection(d: &mut HeadlessDesktop) {
    let normal = d.named_bounds("button-0").unwrap().size.width;
    for key in ["enter", "space"] {
        activate(d, Control::Choice(GroupChoice::Compact));
        selection(d, [false, false, false, true]);
        assert!(d.named_bounds("button-0").unwrap().size.width < normal);
        assert!(d.focus_named("selected-toggle-button"));
        d.press_key(key);
        d.redraw();
        selection(d, [false, false, true, false]);
        assert_eq!(d.named_bounds("button-0").unwrap().size.width, normal);
    }
    activate(d, Control::Option(GalleryOption::Multiple));
    activate(d, Control::Choice(GroupChoice::Compact));
    selection(d, [false, false, true, true]);
    assert!(d.focus_named("compact-toggle-button"));
    d.press_key("space");
    d.redraw();
    selection(d, [false, false, true, false]);
}

fn disable_during_loading(d: &mut HeadlessDesktop) {
    activate(d, Control::Option(GalleryOption::Loading));
    activate(d, Control::Option(GalleryOption::Disabled));
    selection(d, [true, true, false, false]);
    for icon in [
        Example::Search,
        Example::Info,
        Example::Close,
        Example::SmallSearch,
        Example::OutlineSearch,
        Example::GhostBack,
    ] {
        let id = control_name(Control::Example(icon));
        assert!(d.named_bounds(&format!("{id}-busy")).is_some());
        assert!(d.named_bounds(&format!("{id}-glyph")).is_none());
    }
    for name in [
        "button-one",
        "button-two",
        "button-three",
        "button-vertical-one",
        "button-vertical-two",
        "button-vertical-three",
    ] {
        assert!(!d.invoke_named(name));
    }
    activate(d, Control::Choice(GroupChoice::Selected));
    selection(d, [false, false, true, false]);
}

fn alternate_theme(d: &mut HeadlessDesktop) {
    use super::protocol::PROGRESS;
    let dark = d.is_dark();
    assert!(d.enter_named("catalog-theme"));
    d.redraw();
    assert_ne!(d.is_dark(), dark);
    outline_colors(d);
    for (value, expected) in PROGRESS {
        d.scroll_to_offset("panel-detail-scroll", px(0.));
        assert_eq!(
            crate::simulated_button_variants::progress_percentage(d, value),
            expected
        );
    }
    super::icon_only::inspect_icon_colors(d);
    custom_pointer_states(d);
}

fn checked_size(d: &mut HeadlessDesktop, expected: &str) {
    show_choices(d, Control::Size(SIZES[0]));
    for choice in SIZES {
        let id = control_name(Control::Size(choice));
        let current = d.named_text(id).unwrap() == expected;
        assert_eq!(d.selected_flag(id), Some(current), "{id}");
        assert_eq!(
            d.named_menu_mark(id).as_deref(),
            current.then_some("✓"),
            "{id}"
        );
    }
}

fn sizes(d: &mut HeadlessDesktop) {
    checked_size(d, "Medium");
    for ((choice, label), height) in SIZES
        .into_iter()
        .zip(["XSmall", "Small", "Medium", "Large"])
        .zip([20., 24., 32., 32.])
    {
        activate(d, Control::Size(choice));
        assert_eq!(d.named_text("story-size"), Some(format!("Size: {label}")));
        checked_size(d, label);
        for id in [
            "button-0",
            "button-dropdown-caret-small",
            "icon-button-primary",
            "icon-button-small-primary",
        ] {
            assert_eq!(
                d.named_bounds(id).unwrap().size.height,
                px(height),
                "{label} {id}"
            );
        }
        assert_eq!(
            d.named_bounds("icon-button-9").unwrap().size,
            size(px(24.), px(24.))
        );
    }
}

fn outline_colors(d: &mut HeadlessDesktop) {
    let dark = d.is_dark();
    for (name, light_color, dark_color) in [
        ("button-outline-1", "#171717", "#fafafa"),
        ("button-outline-4-danger", "#ef4444", "#f87171"),
        ("button-outline-5-ghost", "#171717", "#fafafa"),
        ("button-outline-5-link", "#0a0a0a", "#fafafa"),
    ] {
        let expected = if dark { dark_color } else { light_color };
        assert_eq!(
            d.named_text_color(name).unwrap().to_ascii_lowercase(),
            expected,
            "{name}"
        );
    }
    let mut accents = std::collections::BTreeSet::new();
    for name in [
        "button-outline-4-danger",
        "button-outline-4-warning",
        "button-outline-4-success",
        "button-outline-5-info",
    ] {
        assert!(
            accents.insert(d.named_text_color(name).unwrap().to_ascii_lowercase()),
            "Repeated outline color on {name}"
        );
    }
}

fn reference_rows(d: &mut HeadlessDesktop) {
    d.resize(size(px(1141.), px(1399.)));
    // Verify wrapping within the three constrained Kit rows.
    for (key, rows) in [
        (
            "variants",
            &[
                &[
                    "button-0",
                    "button-1",
                    "button-2",
                    "button-4",
                    "button-4-warning",
                ][..],
                &[
                    "button-4-success",
                    "button-5-info",
                    "button-5-ghost",
                    "button-5-link",
                    "button-5-text",
                ],
            ][..],
        ),
        (
            "outline",
            &[
                &[
                    "button-outline-1",
                    "button-outline-2",
                    "button-outline-4-danger",
                ][..],
                &[
                    "button-outline-4-warning",
                    "button-outline-4-success",
                    "button-outline-5-info",
                    "button-outline-5-ghost",
                ],
                &["button-outline-5-link", "button-outline-5-text"],
            ][..],
        ),
        (
            "dropdown",
            &[
                &[
                    "button-dropdown-caret-primary",
                    "button-dropdown-caret-default",
                    "button-outline-3",
                ][..],
                &[
                    "button-dropdown-caret-ghost",
                    "button-dropdown-caret-link",
                    "button-dropdown-caret-small",
                ],
            ][..],
        ),
    ] {
        let section = d.named_bounds(&format!("button-section-{key}")).unwrap();
        let mut prior = None;
        for row in rows {
            let first = d.named_bounds(row[0]).unwrap();
            if let Some(previous) = prior {
                assert_eq!(first.top(), previous, "{key} row gap");
            }
            let mut right = first.left();
            for (i, name) in row.iter().enumerate() {
                let b = d.named_bounds(name).unwrap();
                assert!(
                    b.left() >= section.left() && b.right() <= section.right(),
                    "{name}"
                );
                assert_eq!(b.center().y, first.center().y, "{name}");
                if i > 0 {
                    assert_eq!(b.left(), right + px(16.), "{name} gap");
                }
                right = b.right();
            }
            let left_space = first.left() - section.left();
            let right_space = section.right() - right;
            assert!(
                (left_space - right_space).abs() <= px(1.),
                "{key} row alignment"
            );
            prior = Some(first.bottom() + px(16.));
        }
    }
}

macro_rules! run_gallery {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    let mut desktop = open($server, 1320.).await;
                    super::$case(&mut desktop);
                }
            )+
        }
    };
}
macro_rules! both {
    ($($case:ident),+) => {
        run_gallery!(local, false, $($case),+);
        run_gallery!(signed_server, true, $($case),+);
    };
}
both!(
    alternate_theme,
    press_shadow,
    keyboard_selection,
    disable_during_loading,
    heart,
    outline_colors,
    reference_rows,
    toolbar,
    loading,
    disabled,
    selected_and_shadow,
    compact,
    single,
    multiple,
    caret,
    groups,
    icon_row,
    custom_color,
    custom_row_geometry,
    custom_pointer_states,
    custom_disabled_fill,
    custom_loading_fill,
    sizes
);
