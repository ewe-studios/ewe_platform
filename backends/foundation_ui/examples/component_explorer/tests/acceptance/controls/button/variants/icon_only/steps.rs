//! Each position has a fresh fixture and an independent reference.
use super::super::measurements::same_position;
use super::super::{
    gallery::then_art_matches,
    protocol::{ButtonVariantsPanel, Control, Example, GalleryOption, InputResult, SIZES},
};
use crate::simulated_button::Section;
use crate::simulated_button_variants::{DesktopButtonVariants as Desktop, Gallery, PaintedSymbol};

pub(in crate::button::variants) const GLYPHS: [&str; 6] =
    ["search", "info", "close", "search", "search", "arrow-left"];
pub(in crate::button::variants) const SLOTS: [Example; 6] = [
    Example::Search,
    Example::Info,
    Example::Close,
    Example::SmallSearch,
    Example::OutlineSearch,
    Example::GhostBack,
];

fn icon(slot: usize) -> Control {
    Control::Example(SLOTS[slot])
}
fn given_icons_arrive(g: &Gallery) {
    assert_eq!(g.title(), Some("Button"));
}
pub(super) fn enabled_button_without_visible_text(g: &Gallery, slot: usize) {
    given_icons_arrive(g);
    then_the_face_has_no_visible_caption(g, slot);
}
fn then_the_face_has_no_visible_caption(g: &Gallery, slot: usize) {
    let buttons = g.icon_buttons();
    assert_eq!(buttons.len(), 6);
    let button = &buttons[slot];
    assert_eq!(
        button.label,
        ["Search", "Info", "Close", "Search", "Search", "Back"][slot]
    );
    assert!(button.enabled, "{slot} must start enabled");
    assert!(!button.command, "The Kit example binds no command");
    assert!(button.captions.is_empty(), "Unexpected caption on {slot}");
}

pub(in crate::button::variants) fn then_sprite_matches(symbol: &PaintedSymbol, asset: &str) {
    then_art_matches(&symbol.artwork, asset);
    assert!(
        symbol.offset.iter().all(|delta| delta.abs() <= 1.),
        "Off-center {asset}"
    );
    assert!(symbol.in_mask, "Clipped {asset}");
}
fn then_the_stroke_matches(d: &mut Desktop, slot: usize) {
    let dark = d.dark();
    let color = match slot {
        0 | 3 => {
            if dark {
                0x1717_17ff
            } else {
                0xfafa_faff
            }
        }
        2 => {
            if dark {
                0xf871_71ff
            } else {
                0xef44_44ff
            }
        }
        5 if !dark => 0x1717_17ff,
        _ => {
            if dark {
                0xfafa_faff
            } else {
                0x0a0a_0aff
            }
        }
    };

    let paint = d.symbol(icon(slot), false);
    then_sprite_matches(&paint, GLYPHS[slot]);
    channels(paint.color, u32::to_be_bytes(color).map(f32::from));
}
fn given_icons_are_visible(d: &mut Desktop) {
    assert_eq!(d.surface_error(), None);
    assert_eq!(d.title().as_deref(), Some("Button"));
    d.reveal_final_example();
}
fn when_i_change_size(d: &mut Desktop, scale: usize) -> InputResult {
    d.enter(Control::Size(SIZES[scale]))
}
fn then_action_succeeds(actual: InputResult) {
    assert_eq!(actual, InputResult::Accepted);
}
fn then_the_square_matches(d: &mut Desktop, slot: usize, scale: usize) {
    let face = d.face(icon(slot));
    let side = [20., 24., 32., 32.][scale];
    assert_eq!(face.dimensions(), (side, side), "{slot} square");
    assert!(d.viewport().contains(face.center()));
    if scale == 2 {
        let section = d.section(Section::IconOnly);
        let expected = section.center()[0] + [-120., -72., -24., 24., 72., 120.][slot];
        assert!(
            (face.center()[0] - expected).abs() <= 1.,
            "{slot} row position"
        );
        if slot > 0 {
            let previous = d.face(icon(slot - 1));
            same_position(face.x - previous.right(), 16.);
            same_position(face.center()[1], previous.center()[1]);
        }
    }

    let glyph = d.glyph(icon(slot)).expect("Read icon");
    let edge = [12., 14., 16., 24.][scale];
    assert_eq!(glyph.dimensions(), (edge, edge));
    assert_eq!(glyph.center(), face.center());
    then_the_symbol_is_painted(d, slot);
}
fn then_the_symbol_is_painted(d: &mut Desktop, slot: usize) {
    then_sprite_matches(&d.symbol(icon(slot), false), GLYPHS[slot]);
}
fn then_the_face_matches(d: &mut Desktop, slot: usize) {
    let dark = d.dark();
    let paint = d.paint(icon(slot));
    let mut covered = 0.;
    for &(area, overlaps) in &paint.clips {
        assert!(area > 0.);
        assert!(!overlaps);
        covered += area;
    }
    if !paint.clips.is_empty() {
        assert!(
            (covered - paint.area).abs() <= paint.area * f32::EPSILON,
            "Clipped icon face"
        );
    }
    let expected = match slot {
        0 | 3 => {
            if dark {
                [249., 249., 249., 255.]
            } else {
                [23., 23., 23., 255.]
            }
        }
        1 | 4 => {
            if dark {
                [24., 24., 27., 255.]
            } else {
                [247., 247., 250., 255.]
            }
        }
        2 => {
            if dark {
                [248., 113., 113., 51.]
            } else {
                [239., 68., 68., 51.]
            }
        }
        5 => {
            assert!(
                paint.fills.is_empty() && paint.edges.is_empty(),
                "Ghost must have no fill or frame"
            );
            return;
        }
        _ => unreachable!(),
    };
    assert_eq!(paint.fills.len(), 1);
    channels(paint.fills[0], expected);
    if matches!(slot, 1 | 4) {
        assert_eq!(paint.edges.len(), 1);
        let (color, widths) = paint.edges[0];
        assert_eq!(widths, [d.scale(); 4]);
        channels(
            color,
            if dark {
                [113., 113., 122., 255.]
            } else {
                [107., 110., 120., 255.]
            },
        );
    } else {
        assert!(paint.edges.is_empty(), "Solid faces have no outline");
    }
}

fn channels(color: [f32; 4], expected: [f32; 4]) {
    for (channel, value) in color.into_iter().zip(expected) {
        assert!(
            (channel * 255. - value).abs() <= 1.,
            "Expected {expected:?}, got {color:?}"
        );
    }
}

fn then_the_spinner_rotates(d: &mut Desktop, slot: usize, before: &PaintedSymbol) {
    let asset = if matches!(slot, 0 | 5) {
        "loader-circle"
    } else {
        "loader"
    };
    then_sprite_matches(before, asset);
    let after = d.symbol(icon(slot), true);
    then_sprite_matches(&after, asset);
    assert!(
        (after.rotation - before.rotation).sin().abs() > 0.1,
        "Stationary spinner on {slot}"
    );
}
fn when_spinner_advances(d: &mut Desktop, slot: usize) -> PaintedSymbol {
    let before = d.symbol(icon(slot), true);
    d.advance(100);
    before
}
fn when_i_invoke_icon(d: &mut Desktop, slot: usize) -> InputResult {
    d.invoke(icon(slot))
}
fn then_icon_rejects_input(actual: InputResult) {
    assert_eq!(actual, InputResult::Rejected);
}
fn when_i_toggle_loading(d: &mut Desktop) -> InputResult {
    d.return_to_top();
    let result = d.enter(Control::Option(GalleryOption::Loading));
    d.reveal_final_example();
    result
}
fn given_the_idle_symbol(d: &Desktop, slot: usize) -> (f32, f32) {
    assert_eq!(d.busy(icon(slot)), None);
    d.face(icon(slot)).dimensions()
}
fn then_the_face_is_unchanged(d: &mut Desktop, slot: usize, initial: (f32, f32), loading: bool) {
    let face = d.face(icon(slot));
    assert_eq!(face.dimensions(), initial);
    let art = if loading {
        assert_eq!(d.glyph(icon(slot)), None);
        d.busy(icon(slot)).expect("Read spinner")
    } else {
        assert_eq!(d.busy(icon(slot)), None);
        d.glyph(icon(slot)).expect("Read icon")
    };
    assert_eq!(art.dimensions(), (16., 16.));
    assert_eq!(art.center(), face.center());
}
pub(in crate::button::variants) fn inspect_icon_colors(d: &mut Desktop) {
    for (slot, asset) in GLYPHS.iter().enumerate() {
        then_the_face_matches(d, slot);
        then_the_stroke_matches(d, slot);
        assert_eq!(
            d.glyph(icon(slot)).unwrap().center(),
            d.face(icon(slot)).center(),
            "{asset}"
        );
    }
}
fn then_the_icon_has_its_accessible_name(d: &Desktop, slot: usize) {
    let names = ["Search", "Info", "Close", "Search", "Search", "Back"];
    let roles = d
        .roles()
        .into_iter()
        .filter(|item| names.contains(&item.0.as_str()))
        .skip_while(|entry| entry.0 != "Search")
        .take(6)
        .collect::<Vec<_>>();
    assert_eq!(
        roles[slot],
        (names[slot].to_owned(), "Button".to_owned(), false)
    );
}
pub(super) fn accessible_button_at_rest(d: &mut Desktop, slot: usize) {
    given_icons_are_visible(d);
    then_the_icon_has_its_accessible_name(d, slot);
}
pub(super) fn symbol_stroke_and_contours(d: &mut Desktop, slot: usize) {
    given_icons_are_visible(d);
    then_the_stroke_matches(d, slot);
}
pub(super) fn symbol_paint_bounds(d: &mut Desktop, slot: usize) {
    given_icons_are_visible(d);
    then_the_symbol_is_painted(d, slot);
}
pub(super) fn rotating_loading_symbol(d: &mut Desktop, slot: usize) {
    given_icons_are_visible(d);
    let result = when_i_toggle_loading(d);
    then_action_succeeds(result);
    let before = when_spinner_advances(d, slot);
    then_the_spinner_rotates(d, slot, &before);
}
pub(super) fn painted_face(d: &mut Desktop, slot: usize) {
    given_icons_are_visible(d);
    then_the_face_matches(d, slot);
}
pub(super) fn loading_replaces_then_restores_symbol(d: &mut Desktop, slot: usize) {
    given_icons_are_visible(d);
    let initial = given_the_idle_symbol(d, slot);
    let result = when_i_toggle_loading(d);
    then_action_succeeds(result);
    then_the_face_is_unchanged(d, slot, initial, true);
    let result = when_i_invoke_icon(d, slot);
    then_icon_rejects_input(result);
    let result = when_i_toggle_loading(d);
    then_action_succeeds(result);
    then_the_face_is_unchanged(d, slot, initial, false);
    let result = when_i_invoke_icon(d, slot);
    then_icon_rejects_input(result);
    then_the_symbol_is_painted(d, slot);
}
pub(super) fn geometry(d: &mut Desktop, slot: usize, scale: usize) {
    given_button_is_open(d);
    if scale != 2 {
        let result = when_i_change_size(d, scale);
        then_action_succeeds(result);
    }
    given_icons_are_visible(d);
    then_the_square_matches(d, slot, scale);
}
fn given_button_is_open(d: &mut Desktop) {
    assert_eq!(d.title().as_deref(), Some("Button"));
}
