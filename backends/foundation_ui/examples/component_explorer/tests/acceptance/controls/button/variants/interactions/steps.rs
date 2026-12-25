//! Exercise the public Button examples through the simulated desktop driver.
use super::super::measurements::same_position;
use super::super::protocol::{
    ButtonVariantsPanel, Control, Example, GalleryOption, GroupChoice, InputResult, Key, Variant,
    SIZES, VARIANTS,
};
use crate::simulated_button::{Rect, Section};
use crate::simulated_button_variants::DesktopButtonVariants as Desktop;
use crate::simulated_button_variants::PointerSamples;

fn given_the_gallery_is_open(d: &mut Desktop) {
    assert_eq!(d.surface_error(), None);
    assert_eq!(d.title().as_deref(), Some("Button"));
}
fn when_i_activate(d: &mut Desktop, c: Control) -> InputResult {
    d.enter(c)
}
fn when_i_invoke(d: &mut Desktop, c: Control) -> InputResult {
    d.invoke(c)
}
fn when_i_focus(d: &mut Desktop, c: Control) -> InputResult {
    d.focus(c)
}
fn when_i_press(d: &mut Desktop, k: Key) {
    d.press(k);
}
fn then_input_is(actual: InputResult, expected: InputResult, c: Control) {
    assert_eq!(actual, expected, "{c:?}");
}
fn when_i_return_to_the_top(d: &mut Desktop) {
    d.return_to_top();
}
fn when_i_hold(d: &mut Desktop) {
    d.hold(Control::Example(Example::PressMe));
}
fn when_i_release(d: &mut Desktop) {
    d.release(Control::Example(Example::PressMe));
}
fn when_i_use_the_reference_window(d: &mut Desktop) {
    d.use_reference_window();
}
fn when_i_reveal_the_last_example(d: &mut Desktop) {
    d.reveal_final_example();
}
fn when_i_open_options(d: &mut Desktop) -> bool {
    d.options()
}
fn then_menu_opened(opened: bool) {
    assert!(opened);
}
fn when_i_change_theme(d: &mut Desktop) -> (bool, bool) {
    (d.dark(), d.change_theme())
}
fn then_theme_changed(d: &mut Desktop, (dark, changed): (bool, bool)) {
    assert!(changed);
    assert_ne!(dark, d.dark());
}
fn when_i_move_and_press(d: &mut Desktop, control: Control) -> PointerSamples {
    d.pointer_samples(control)
}
fn then_pointer_samples(samples: &PointerSamples) -> [[f32; 4]; 5] {
    assert!(samples.both_in_view);
    assert!(!samples.exit_inside);
    samples.colors
}
pub(super) fn alternate_theme(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let theme = when_i_change_theme(d);
    then_theme_changed(d, theme);
    when_i_review_the_themed_gallery(d);
}
pub(super) fn press_shadow(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    then_shadow(d, true);
    when_i_hold(d);
    then_shadow(d, false);
    when_i_release(d);
    then_shadow(d, true);
    let result = when_i_activate(d, Control::Option(GalleryOption::Loading));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Loading),
    );
    then_shadow(d, true);
    when_i_hold(d);
    then_shadow(d, true);
    then_press_me_is_busy(d);
    when_i_release(d);
    then_shadow(d, true);
    let result = when_i_activate(d, Control::Option(GalleryOption::Shadow));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Shadow),
    );
    then_shadow(d, false);
}
pub(super) fn keyboard_selection(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let normal = given_default_width(d);
    for key in [Key::Enter, Key::Space] {
        let result = when_i_activate(d, Control::Choice(GroupChoice::Compact));
        then_input_is(
            result,
            InputResult::Accepted,
            Control::Choice(GroupChoice::Compact),
        );
        then_group_selection_is(d, [false, false, false, true]);
        then_width_decreased(d, normal);
        let result = when_i_focus(d, Control::Choice(GroupChoice::Selected));
        then_input_is(
            result,
            InputResult::Accepted,
            Control::Choice(GroupChoice::Selected),
        );
        when_i_press(d, key);
        then_group_selection_is(d, [false, false, true, false]);
        then_width_restored(d, normal);
    }
    let result = when_i_activate(d, Control::Option(GalleryOption::Multiple));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Multiple),
    );
    let result = when_i_activate(d, Control::Choice(GroupChoice::Compact));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Choice(GroupChoice::Compact),
    );
    then_group_selection_is(d, [false, false, true, true]);
    let result = when_i_focus(d, Control::Choice(GroupChoice::Compact));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Choice(GroupChoice::Compact),
    );
    when_i_press(d, Key::Space);
    then_group_selection_is(d, [false, false, true, false]);
}
pub(super) fn disable_during_loading(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let result = when_i_activate(d, Control::Option(GalleryOption::Loading));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Loading),
    );
    let result = when_i_activate(d, Control::Option(GalleryOption::Disabled));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Disabled),
    );
    then_disabling_preserves_the_spinners(d);
    for icon in [
        Example::HorizontalOne,
        Example::HorizontalTwo,
        Example::HorizontalThree,
        Example::VerticalOne,
        Example::VerticalTwo,
        Example::VerticalThree,
    ] {
        let result = when_i_invoke(d, Control::Example(icon));
        then_input_is(result, InputResult::Rejected, Control::Example(icon));
    }
    let result = when_i_activate(d, Control::Choice(GroupChoice::Selected));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Choice(GroupChoice::Selected),
    );
    then_group_selection_is(d, [false, false, true, false]);
}
pub(super) fn heart(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    for (choice, side) in [(SIZES[2], 16.), (SIZES[3], 24.)] {
        let result = when_i_activate(d, Control::Size(choice));
        then_input_is(result, InputResult::Accepted, Control::Size(choice));
        then_favorite_keeps_its_face_size(d, side);
    }
}
pub(super) fn outline_colors(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    then_outlines_use_the_kit_palette(d);
}
pub(super) fn reference_rows(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_use_the_reference_window(d);
    then_wrapped_rows_match_kit(d);
}
pub(super) fn toolbar(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    then_the_toolbar_starts_with_shadow_only(d);
    let opened = when_i_open_options(d);
    then_menu_opened(opened);
    then_options_are(d, [false, false, false, false, true, false]);
}
pub(super) fn loading(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let result = when_i_activate(d, Control::Option(GalleryOption::Loading));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Loading),
    );
    then_group_selection_is(d, [false, true, false, false]);
    for name in [
        Control::Example(Example::PressMe),
        Control::Variant(Variant::Default),
        Control::Example(Example::IconConfirm),
        Control::Example(Example::CaretPrimary),
        Control::Variant(Variant::OutlinePrimary),
        Control::Example(Example::Custom),
    ] {
        for _ in 0..2 {
            let actual = when_i_invoke(d, name);
            then_input_is(actual, InputResult::Rejected, name);
            then_busy_is_centered(d, name);
        }
    }
    then_joined_faces_share_edges(d);
    for name in [
        Control::Example(Example::HorizontalOne),
        Control::Example(Example::VerticalOne),
    ] {
        let actual = when_i_invoke(d, name);
        then_input_is(actual, InputResult::Accepted, name);
    }
    let result = when_i_activate(d, Control::Option(GalleryOption::Loading));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Loading),
    );
    then_no_spinner(d);

    let actual = when_i_invoke(d, Control::Example(Example::PressMe));
    then_input_is(
        actual,
        InputResult::Accepted,
        Control::Example(Example::PressMe),
    );
}
pub(super) fn disabled(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let result = when_i_activate(d, Control::Option(GalleryOption::Disabled));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Disabled),
    );
    then_group_selection_is(d, [true, false, false, false]);
    for name in [
        Control::Example(Example::PressMe),
        Control::Variant(Variant::Default),
        Control::Example(Example::IconConfirm),
        Control::Example(Example::HorizontalOne),
        Control::Example(Example::VerticalThree),
        Control::Variant(Variant::OutlinePrimary),
        Control::Example(Example::Custom),
        Control::Example(Example::CaretPrimary),
    ] {
        let label = given_label(d, name);
        let actual = when_i_invoke(d, name);
        then_input_is(actual, InputResult::Rejected, name);
        let actual = when_i_activate(d, name);
        then_input_is(actual, InputResult::Rejected, name);
        then_label_remains(d, name, label);
    }
    let result = when_i_activate(d, Control::Choice(GroupChoice::Loading));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Choice(GroupChoice::Loading),
    );
    then_group_selection_is(d, [false, true, false, false]);
    let opened = when_i_open_options(d);
    then_menu_opened(opened);
    then_options_are(d, [false, true, false, false, true, false]);
}
pub(super) fn selected_and_shadow(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let result = when_i_activate(d, Control::Option(GalleryOption::Selected));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Selected),
    );
    then_selected_labels(d);
    let result = when_i_activate(d, Control::Option(GalleryOption::Shadow));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Shadow),
    );
    then_selected_labels(d);
    let opened = when_i_open_options(d);
    then_menu_opened(opened);
    then_options_are(d, [false, false, true, false, false, false]);
}
pub(super) fn compact(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let initial = given_original_dimensions(d);
    let result = when_i_activate(d, Control::Option(GalleryOption::Compact));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Option(GalleryOption::Compact),
    );
    then_compact_preserves_label_height_and_glyph(d, initial);
}
pub(super) fn single(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_use_single_selection(d);
}
pub(super) fn multiple(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_use_multiple_selection(d);
}
pub(super) fn caret(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let state = given_decorative_caret(d);
    let result = when_i_invoke(d, Control::Example(Example::CaretPrimary));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Example(Example::CaretPrimary),
    );
    then_the_caret_is_decorative(d, state);
}
pub(super) fn groups(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    then_joined_faces_share_edges(d);
}
pub(super) fn icon_row(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    then_icons_form_a_centered_row(d);
    for icon in [
        Example::Search,
        Example::Info,
        Example::Close,
        Example::SmallSearch,
        Example::OutlineSearch,
        Example::GhostBack,
    ] {
        let actual = when_i_invoke(d, Control::Example(icon));
        then_input_is(actual, InputResult::Rejected, Control::Example(icon));
    }
}
pub(super) fn custom_color(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    let viewport = given_the_bell_is_below_the_viewport(d);
    when_i_reveal_the_last_example(d);
    then_the_bell_uses_the_custom_color(d, viewport);
}
pub(super) fn custom_row_geometry(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_use_the_reference_window(d);
    when_i_reveal_the_last_example(d);
    then_the_custom_row_is_centered(d);
}
pub(super) fn custom_pointer_states(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_check_custom_pointer_states(d);
}
pub(super) fn custom_disabled_fill(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_compare_custom_faces(d, GalleryOption::Disabled);
}
pub(super) fn custom_loading_fill(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_compare_custom_faces(d, GalleryOption::Loading);
}
pub(super) fn sizes(d: &mut Desktop) {
    given_the_gallery_is_open(d);
    when_i_compare_sizes(d);
}
fn then_group_selection_is(d: &mut Desktop, expected: [bool; 4]) {
    use GroupChoice::*;
    for (choice, value) in [Disabled, Loading, Selected, Compact]
        .into_iter()
        .zip(expected)
    {
        assert_eq!(
            d.selection(Control::Choice(choice)),
            Some(value),
            "{choice:?}"
        );
    }
}

fn then_options_are(d: &mut Desktop, expected: [bool; 6]) {
    use GalleryOption::*;

    let mut bottom = 0.;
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
        let name = Control::Option(choice);
        assert_eq!(d.label(name).as_deref(), Some(label));
        assert_eq!(d.selection(name), Some(state), "{label}");
        assert_eq!(d.mark(name).as_deref(), state.then_some("✓"), "{label}");
        let bounds = d.face(name);
        assert!(bounds.y >= bottom && bounds.height > 0., "{label}");
        bottom = bounds.bottom();
    }
}

fn then_the_toolbar_starts_with_shadow_only(d: &mut Desktop) {
    let [(current, size), (options_label, menu)] = d.toolbar();
    assert_eq!(current.as_deref(), Some("Size: Medium"));
    assert_eq!(options_label.as_deref(), Some("Options"));
    assert!(size.right() <= menu.x);
    same_position(size.center()[1], menu.center()[1]);
    assert!(menu.bottom() < d.face(Control::Example(Example::PressMe)).y);
    then_group_selection_is(d, [false; 4]);
}

fn then_busy_is_centered(d: &Desktop, name: Control) {
    let indicator = d.busy(name).unwrap();
    assert!(indicator.width > 0. && indicator.height > 0.);
    assert!(d.face(name).contains(indicator.center()));
}

fn then_no_spinner(d: &Desktop) {
    assert_eq!(d.busy(Control::Example(Example::PressMe)), None);
}

fn given_label(d: &mut Desktop, c: Control) -> String {
    d.label(c).expect("Read the disabled button label")
}
fn then_label_remains(d: &mut Desktop, c: Control, label: String) {
    assert_eq!(d.label(c), Some(label));
}

fn then_selected_labels(d: &mut Desktop) {
    then_group_selection_is(d, [false, false, true, false]);
    for item in &VARIANTS {
        let name = Control::Variant(item.variant);
        assert_eq!(d.selection(name), Some(true));
        assert_eq!(d.label(name).as_deref(), Some(item.label));
    }
}

type Dimensions = [(f32, f32); 3];
fn given_original_dimensions(d: &Desktop) -> Dimensions {
    let normal = d.face(Control::Variant(Variant::Default)).dimensions();
    let pressed = d.face(Control::Example(Example::PressMe)).dimensions();
    let icon = d
        .glyph(Control::Example(Example::IconConfirm))
        .unwrap()
        .dimensions();
    [normal, pressed, icon]
}
fn then_compact_preserves_label_height_and_glyph(
    d: &mut Desktop,
    [normal, pressed, icon]: Dimensions,
) {
    then_group_selection_is(d, [false, false, false, true]);
    let reduced = d.face(Control::Variant(Variant::Default)).dimensions();
    assert!(reduced.0 < normal.0);
    same_position(normal.1, reduced.1);
    assert_eq!(
        d.face(Control::Example(Example::PressMe)).dimensions(),
        pressed
    );
    assert_eq!(
        d.glyph(Control::Example(Example::IconConfirm))
            .unwrap()
            .dimensions(),
        icon
    );
    assert_eq!(
        d.label(Control::Example(Example::IconConfirm)).as_deref(),
        Some("Confirm")
    );
    assert_eq!(
        d.label(Control::Variant(Variant::Default)).as_deref(),
        Some("Default")
    );
}

fn when_i_choose_compact_then_selected(d: &mut Desktop, multiple: bool) {
    if multiple {
        let result = when_i_activate(d, Control::Option(GalleryOption::Multiple));
        then_input_is(
            result,
            InputResult::Accepted,
            Control::Option(GalleryOption::Multiple),
        );
    }
    let result = when_i_activate(d, Control::Choice(GroupChoice::Compact));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Choice(GroupChoice::Compact),
    );
    then_group_selection_is(d, [false, false, false, true]);
    let result = when_i_activate(d, Control::Choice(GroupChoice::Selected));
    then_input_is(
        result,
        InputResult::Accepted,
        Control::Choice(GroupChoice::Selected),
    );
    then_group_selection_is(d, [false, false, true, multiple]);
    let opened = when_i_open_options(d);
    then_menu_opened(opened);
    then_options_are(d, [false, false, true, multiple, true, multiple]);
}
fn when_i_use_single_selection(d: &mut Desktop) {
    when_i_choose_compact_then_selected(d, false);
}
fn when_i_use_multiple_selection(d: &mut Desktop) {
    when_i_choose_compact_then_selected(d, true);
}

fn given_decorative_caret(d: &Desktop) -> (Rect, serde_json::Value) {
    let name = Control::Example(Example::CaretPrimary);

    let initial = d.glyph(name).unwrap();
    assert!(initial.center()[0] > d.face(name).center()[0]);
    let before = d.controls();
    (initial, before)
}
fn then_the_caret_is_decorative(d: &Desktop, (initial, before): (Rect, serde_json::Value)) {
    let name = Control::Example(Example::CaretPrimary);
    assert!(!d.expanded(name));
    assert_eq!(d.glyph(name), Some(initial));
    assert_eq!(d.controls(), before);
}

fn then_joined_faces_share_edges(d: &mut Desktop) {
    for (names, vertical) in [
        (
            &[
                Control::Example(Example::HorizontalOne),
                Control::Example(Example::HorizontalTwo),
                Control::Example(Example::HorizontalThree),
            ][..],
            false,
        ),
        (
            &[
                Control::Example(Example::VerticalOne),
                Control::Example(Example::VerticalTwo),
                Control::Example(Example::VerticalThree),
            ],
            true,
        ),
        (
            &[
                Control::Choice(GroupChoice::Disabled),
                Control::Choice(GroupChoice::Loading),
                Control::Choice(GroupChoice::Selected),
                Control::Choice(GroupChoice::Compact),
            ],
            false,
        ),
    ] {
        for pair in names.windows(2) {
            let a = d.face(pair[0]);
            let b = d.face(pair[1]);
            if vertical {
                assert_eq!((a.x, a.bottom(), a.right()), (b.x, b.y, b.right()));
            } else {
                assert_eq!((a.y, a.right(), a.bottom()), (b.y, b.x, b.bottom()));
            }
        }
    }
}

fn then_icons_form_a_centered_row(d: &mut Desktop) {
    use Example::*;
    let mut last = None;
    let middle = d.face(Control::Example(Example::Search)).center()[1];
    for icon in [Search, Info, Close, SmallSearch, OutlineSearch, GhostBack] {
        let name = Control::Example(icon);
        let b = d.face(name);
        assert_eq!(b.dimensions(), (32., 32.));
        same_position(b.center()[1], middle);
        if let Some(previous) = last {
            same_position(previous, b.center()[0]);
        }
        last = Some(b.center()[0] + 48.);
        let glyph = d.glyph(name).unwrap();
        assert_eq!(glyph.center(), b.center());
    }
}

fn given_the_bell_is_below_the_viewport(d: &Desktop) -> Rect {
    let viewport = d.viewport();
    let name = Control::Example(Example::CustomOutlineWithIcon);
    assert!(d.face(name).y > viewport.bottom());
    viewport
}
fn then_the_bell_uses_the_custom_color(d: &mut Desktop, viewport: Rect) {
    let name = Control::Example(Example::CustomOutlineWithIcon);
    let bounds = d.face(name);
    assert!(bounds.bottom() <= viewport.bottom() && bounds.y >= viewport.y);
    let bell = d
        .glyph(Control::Example(Example::CustomOutlineWithIcon))
        .unwrap();
    assert!(bounds.contains(bell.center()) && bell.center()[0] < bounds.center()[0]);
    let color = d.tint(name).unwrap();
    let magenta = if d.dark() { "#c084fc" } else { "#9333ea" };
    assert_eq!(color.to_ascii_lowercase(), magenta);
    for id in [
        Control::Example(Example::Custom),
        Control::Example(Example::CustomOutline),
    ] {
        assert_eq!(d.tint(id).as_ref(), Some(&color));
    }
    assert_ne!(
        d.tint(Control::Variant(Variant::Default)).as_ref(),
        Some(&color)
    );
}

const CUSTOM_FACES: [Control; 3] = [
    Control::Example(Example::Custom),
    Control::Example(Example::CustomOutline),
    Control::Example(Example::CustomOutlineWithIcon),
];
const POINTER_STATES: [&str; 5] = ["idle", "hover", "held", "released inside", "exited"];

fn assert_magenta(dark: bool, fill: [f32; 4], alpha: f32, name: Control, phase: &str) {
    let rgb = if dark {
        [192., 132., 252.]
    } else {
        [147., 51., 234.]
    };
    for (actual, expected) in fill.into_iter().zip([rgb[0], rgb[1], rgb[2], alpha * 255.]) {
        assert!(
            (actual * 255. - expected).abs() <= 1.,
            "{name:?} {phase}: expected magenta at {alpha} opacity, got {fill:?}"
        );
    }
}

fn when_i_check_custom_pointer_states(d: &mut Desktop) {
    let dark = d.dark();
    for name in CUSTOM_FACES {
        let fills = then_pointer_samples(&when_i_move_and_press(d, name));
        then_custom_pointer_colors(dark, name, fills);
    }
}
fn then_custom_pointer_colors(dark: bool, name: Control, fills: [[f32; 4]; 5]) {
    for ((phase, fill), alpha) in POINTER_STATES
        .into_iter()
        .zip(fills)
        .zip([0.2, 0.1, 0.2, 0.1, 0.2])
    {
        assert_magenta(dark, fill, alpha, name, phase);
    }
}

fn when_i_compare_custom_faces(d: &mut Desktop, option: GalleryOption) {
    let normal = CUSTOM_FACES.map(|name| then_pointer_samples(&when_i_move_and_press(d, name))[0]);
    when_i_return_to_the_top(d);

    let result = when_i_activate(d, Control::Option(option));
    then_input_is(result, InputResult::Accepted, Control::Option(option));
    for (index, name) in CUSTOM_FACES.into_iter().enumerate() {
        let fills = then_pointer_samples(&when_i_move_and_press(d, name));
        let actual = when_i_invoke(d, name);
        then_input_is(actual, InputResult::Rejected, name);
        then_unavailable_face(d, option, index, normal[index], fills);
    }
}
fn then_unavailable_face(
    d: &mut Desktop,
    option: GalleryOption,
    index: usize,
    normal: [f32; 4],
    fills: [[f32; 4]; 5],
) {
    let name = CUSTOM_FACES[index];
    let dark = d.dark();
    let alpha = match option {
        GalleryOption::Disabled => {
            assert_ne!(fills[0], normal, "{name:?} must dim");
            if index == 0 {
                0.15
            } else {
                0.1
            }
        }
        GalleryOption::Loading => {
            assert_magenta(dark, normal, 0.2, name, "idle");
            // The scene applies the whole button opacity to the fill and the symbol.
            let spinner = d.symbol(name, true);
            super::super::icon_only::then_sprite_matches(&spinner, "loader");
            assert!(
                (spinner.color[3] - 0.8).abs() <= 1. / 255.,
                "{name:?} spinner"
            );
            let busy = d.busy(name).expect("Measure the loading indicator");
            assert!(busy.width > 0. && busy.height > 0.);
            assert!(d.face(name).contains(busy.center()));
            0.2 * 0.8
        }
        _ => unreachable!("Only Disabled and Loading reject input"),
    };
    for (phase, fill) in POINTER_STATES.into_iter().zip(fills) {
        assert_magenta(dark, fill, alpha, name, phase);
    }
}

fn then_the_custom_row_is_centered(d: &mut Desktop) {
    let section = d.section(Section::CustomColor);
    let faces = CUSTOM_FACES.map(|name| d.face(name));
    for (face, width) in faces.iter().zip([117., 115., 121.]) {
        same_position(face.height, 32.);
        assert!((face.width - width).abs() <= 1.);
        same_position(face.center()[1], faces[0].center()[1]);
    }
    for pair in faces.windows(2) {
        same_position(pair[1].x - pair[0].right(), 16.);
    }
    let left = faces[0].x - section.x;
    let right = section.right() - faces[2].right();
    assert!((left - right).abs() <= 1.);
}

fn then_favorite_keeps_its_face_size(d: &Desktop, side: f32) {
    let face = d.face(Control::Example(Example::Favorite));
    let glyph = d.glyph(Control::Example(Example::Favorite)).unwrap();
    assert_eq!(face.dimensions(), (24., 24.));
    assert_eq!(glyph.dimensions(), (side, side));
    assert_eq!(face.center(), glyph.center());
}

fn then_shadow(d: &mut Desktop, visible: bool) {
    let expected = if visible { vec![2., 3.] } else { vec![] };
    assert_eq!(
        d.shadow_layers(Control::Example(Example::PressMe)),
        expected
    );
}
fn then_press_me_is_busy(d: &Desktop) {
    assert!(d.busy(Control::Example(Example::PressMe)).is_some());
}

fn given_default_width(d: &Desktop) -> f32 {
    d.face(Control::Variant(Variant::Default)).width
}
fn then_width_decreased(d: &Desktop, w: f32) {
    assert!(given_default_width(d) < w);
}
fn then_width_restored(d: &Desktop, w: f32) {
    same_position(given_default_width(d), w);
}

fn then_disabling_preserves_the_spinners(d: &mut Desktop) {
    then_group_selection_is(d, [true, true, false, false]);
    for icon in [
        Example::Search,
        Example::Info,
        Example::Close,
        Example::SmallSearch,
        Example::OutlineSearch,
        Example::GhostBack,
    ] {
        let id = Control::Example(icon);
        assert!(d.busy(id).is_some());
        assert!(d.glyph(id).is_none());
    }
}
fn when_i_show_progress(d: &mut Desktop, value: super::super::protocol::Progress) {
    d.show_progress(value);
}
fn then_ring_matches(d: &mut Desktop, value: super::super::protocol::Progress, expected: &str) {
    super::super::spec::check_ring(&d.ring(value), value, expected);
}
fn when_i_review_the_themed_gallery(d: &mut Desktop) {
    use super::super::protocol::PROGRESS;
    then_outlines_use_the_kit_palette(d);
    for (value, expected) in PROGRESS {
        when_i_return_to_the_top(d);
        when_i_show_progress(d, value);
        then_ring_matches(d, value, expected);
    }
    when_i_reveal_the_last_example(d);
    super::super::icon_only::inspect_icon_colors(d);
    when_i_check_custom_pointer_states(d);
}

fn then_size_is_checked(d: &mut Desktop, expected: &str) {
    for (choice, label) in SIZES
        .into_iter()
        .zip(["XSmall", "Small", "Medium", "Large"])
    {
        let id = Control::Size(choice);
        assert_eq!(d.label(id).as_deref(), Some(label));
        let current = label == expected;
        assert_eq!(d.selection(id), Some(current), "{id:?}");
        assert_eq!(d.mark(id).as_deref(), current.then_some("✓"), "{id:?}");
    }
}

fn when_i_compare_sizes(d: &mut Desktop) {
    let opened = when_i_open_sizes(d);
    then_menu_opened(opened);
    then_size_is_checked(d, "Medium");
    for ((choice, label), height) in SIZES
        .into_iter()
        .zip(["XSmall", "Small", "Medium", "Large"])
        .zip([20., 24., 32., 32.])
    {
        let result = when_i_activate(d, Control::Size(choice));
        then_input_is(result, InputResult::Accepted, Control::Size(choice));
        then_size_label_is(d, label);
        let opened = when_i_open_sizes(d);
        then_menu_opened(opened);
        then_size_is_checked(d, label);
        then_heights_match(d, height);
    }
}
fn then_size_label_is(d: &mut Desktop, label: &str) {
    assert_eq!(d.toolbar()[0].0, Some(format!("Size: {label}")));
}
fn then_heights_match(d: &Desktop, height: f32) {
    for id in [
        Control::Variant(Variant::Default),
        Control::Example(Example::CaretSmall),
        Control::Example(Example::Search),
        Control::Example(Example::SmallSearch),
    ] {
        same_position(d.face(id).height, height);
    }
    assert_eq!(
        d.face(Control::Example(Example::Favorite)).dimensions(),
        (24., 24.)
    );
}

fn then_outlines_use_the_kit_palette(d: &mut Desktop) {
    let dark = d.dark();
    for (name, light_color, dark_color) in [
        (Control::Variant(Variant::Default), "#0a0a0a", "#fafafa"),
        (Control::Variant(Variant::Primary), "#fafafa", "#171717"),
        (Control::Variant(Variant::Secondary), "#171717", "#fafafa"),
        (Control::Variant(Variant::Danger), "#ef4444", "#f87171"),
        (Control::Variant(Variant::Warning), "#eab308", "#facc15"),
        (Control::Variant(Variant::Success), "#22c55e", "#4ade80"),
        (Control::Variant(Variant::Info), "#06b6d4", "#22d3ee"),
        (Control::Variant(Variant::Ghost), "#171717", "#fafafa"),
        (Control::Variant(Variant::Link), "#0a0a0a", "#fafafa"),
        (Control::Variant(Variant::Text), "#0a0a0a", "#fafafa"),
        (
            Control::Variant(Variant::OutlinePrimary),
            "#171717",
            "#fafafa",
        ),
        (
            Control::Variant(Variant::OutlineDanger),
            "#ef4444",
            "#f87171",
        ),
        (
            Control::Variant(Variant::OutlineWarning),
            "#eab308",
            "#facc15",
        ),
        (
            Control::Variant(Variant::OutlineSuccess),
            "#22c55e",
            "#4ade80",
        ),
        (
            Control::Variant(Variant::OutlineInfo),
            "#06b6d4",
            "#22d3ee",
        ),
        (
            Control::Variant(Variant::OutlineGhost),
            "#171717",
            "#fafafa",
        ),
        (Control::Variant(Variant::OutlineLink), "#0a0a0a", "#fafafa"),
    ] {
        let expected = if dark { dark_color } else { light_color };
        assert_eq!(
            d.tint(name).unwrap().to_ascii_lowercase(),
            expected,
            "{name:?}"
        );
    }
    then_variant_fills_use_the_kit_palette(d, dark);
}

fn then_variant_fills_use_the_kit_palette(d: &mut Desktop, dark: bool) {
    for (variant, light_fill, dark_fill) in [
        (
            Variant::Secondary,
            [229., 229., 229., 255.],
            [38., 38., 38., 255.],
        ),
        (
            Variant::Danger,
            [239., 68., 68., 51.],
            [248., 113., 113., 51.],
        ),
        (
            Variant::Warning,
            [234., 179., 8., 51.],
            [250., 204., 21., 51.],
        ),
        (
            Variant::Success,
            [34., 197., 94., 51.],
            [74., 222., 128., 51.],
        ),
        (
            Variant::Info,
            [6., 182., 212., 51.],
            [34., 211., 238., 51.],
        ),
    ] {
        let paint = d.paint(Control::Variant(variant));
        let expected = if dark { dark_fill } else { light_fill };
        assert_eq!(paint.fills.len(), 1, "{variant:?}");
        assert!(paint.edges.is_empty(), "{variant:?} has no border");
        for (actual, target) in paint.fills[0].into_iter().zip(expected) {
            assert!(
                (actual * 255. - target).abs() <= 1.,
                "{variant:?}: expected fill {expected:?}, got {:?}",
                paint.fills[0]
            );
        }
    }
    let mut accents = std::collections::BTreeSet::new();
    for name in [
        Control::Variant(Variant::OutlineDanger),
        Control::Variant(Variant::OutlineWarning),
        Control::Variant(Variant::OutlineSuccess),
        Control::Variant(Variant::OutlineInfo),
    ] {
        assert!(
            accents.insert(d.tint(name).unwrap().to_ascii_lowercase()),
            "Repeated outline color on {name:?}"
        );
    }
}

fn then_wrapped_rows_match_kit(d: &mut Desktop) {
    // Verify wrapping within the three constrained Kit rows.
    for (key, rows) in [
        (
            Section::Variants,
            &[
                &[
                    Control::Variant(Variant::Default),
                    Control::Variant(Variant::Primary),
                    Control::Variant(Variant::Secondary),
                    Control::Variant(Variant::Danger),
                    Control::Variant(Variant::Warning),
                ][..],
                &[
                    Control::Variant(Variant::Success),
                    Control::Variant(Variant::Info),
                    Control::Variant(Variant::Ghost),
                    Control::Variant(Variant::Link),
                    Control::Variant(Variant::Text),
                ],
            ][..],
        ),
        (
            Section::Outline,
            &[
                &[
                    Control::Variant(Variant::OutlinePrimary),
                    Control::Variant(Variant::OutlineNormal),
                    Control::Variant(Variant::OutlineDanger),
                ][..],
                &[
                    Control::Variant(Variant::OutlineWarning),
                    Control::Variant(Variant::OutlineSuccess),
                    Control::Variant(Variant::OutlineInfo),
                    Control::Variant(Variant::OutlineGhost),
                ],
                &[
                    Control::Variant(Variant::OutlineLink),
                    Control::Variant(Variant::OutlineText),
                ],
            ][..],
        ),
        (
            Section::Dropdown,
            &[
                &[
                    Control::Example(Example::CaretPrimary),
                    Control::Example(Example::CaretDefault),
                    Control::Example(Example::CaretSecondary),
                ][..],
                &[
                    Control::Example(Example::CaretGhost),
                    Control::Example(Example::CaretLink),
                    Control::Example(Example::CaretSmall),
                ],
            ][..],
        ),
    ] {
        let section = d.section(key);
        let mut prior = None;
        for row in rows {
            let first = d.face(row[0]);
            if let Some(previous) = prior {
                same_position(first.y, previous);
            }
            let mut right = first.x;
            for (i, &name) in row.iter().enumerate() {
                let b = d.face(name);
                assert!(b.x >= section.x && b.right() <= section.right(), "{name:?}");
                same_position(b.center()[1], first.center()[1]);
                if i > 0 {
                    same_position(b.x, right + 16.);
                }
                right = b.right();
            }
            let left_space = first.x - section.x;
            let right_space = section.right() - right;
            assert!(
                (left_space - right_space).abs() <= 1.,
                "{key:?} row alignment"
            );
            prior = Some(first.bottom() + 16.);
        }
    }
}
fn when_i_open_sizes(d: &mut Desktop) -> bool {
    d.open_choices(Control::Size(SIZES[0]))
}
