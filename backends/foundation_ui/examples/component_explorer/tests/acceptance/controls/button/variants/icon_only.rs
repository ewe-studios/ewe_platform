//! Check each Kit icon position independently in both delivery modes.
use super::protocol::{Control, Example, GalleryOption, SIZES};
use crate::simulated_button::open;
use crate::simulated_button_variants::{
    control_name, icon_face, icon_roles, scroll_to_final_example, show_choices, Gallery,
    IconArtwork, GLYPHS,
};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::{px, size, HeadlessDesktop};

use gpui::{Rgba, ScaledPixels};

const SLOTS: [Example; 6] = [
    Example::Search,
    Example::Info,
    Example::Close,
    Example::SmallSearch,
    Example::OutlineSearch,
    Example::GhostBack,
];

fn name(slot: usize) -> &'static str {
    control_name(Control::Example(SLOTS[slot]))
}
fn role_and_order(g: &Gallery, slot: usize) {
    let buttons = g.icon_buttons();
    assert_eq!(buttons.len(), 6);
    let button = &buttons[slot];
    assert_eq!(
        button.label,
        ["Search", "Info", "Close", "Search", "Search", "Back"][slot]
    );
    assert!(button.enabled, "{} must start enabled", name(slot));
    assert!(!button.command, "The Kit example binds no command");
    assert!(
        button.captions.is_empty(),
        "Unexpected caption on {}",
        name(slot)
    );
}

fn stroke(art: &IconArtwork, slot: usize, d: &mut HeadlessDesktop) {
    scroll_to_final_example(d);
    let dark = d.is_dark();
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
    let sprite = art.sprite(d, GLYPHS[slot]);
    let tint: Rgba = sprite.color.into();
    channels(tint, u32::to_be_bytes(color).map(f32::from));
}

async fn geometry(server: bool, slot: usize, scale: usize) {
    let art = IconArtwork::new(name(slot), false);
    let d = &mut open(server, 1141.).await;
    if scale != 2 {
        let choice = Control::Size(SIZES[scale]);
        show_choices(d, choice);
        assert!(d.enter_named(control_name(choice)));
        d.redraw();
    }
    scroll_to_final_example(d);
    let face = d.named_bounds(name(slot)).unwrap();
    let side = px([20., 24., 32., 32.][scale]);
    assert_eq!(face.size, size(side, side), "{} square", name(slot));
    assert!(d
        .named_bounds("panel-detail-scroll")
        .unwrap()
        .contains(&face.center()));
    if scale == 2 {
        let section = d.named_bounds("button-section-icon-only").unwrap();
        let expected = section.center().x + px([-120., -72., -24., 24., 72., 120.][slot]);
        assert!(
            (face.center().x - expected).abs() <= px(1.),
            "{} row position",
            name(slot)
        );
        if slot > 0 {
            let previous = d.named_bounds(name(slot - 1)).unwrap();
            assert_eq!(face.left() - previous.right(), px(16.));
            assert_eq!(face.center().y, previous.center().y);
        }
    }
    let icon = art.bounds(d);
    let edge = px([12., 14., 16., 24.][scale]);
    assert_eq!(icon.size, size(edge, edge));
    assert_eq!(icon.center(), face.center());
    art.sprite(d, GLYPHS[slot]);
}

fn treatment(d: &mut HeadlessDesktop, slot: usize) {
    scroll_to_final_example(d);
    let dark = d.is_dark();
    let paint = icon_face(d, name(slot));
    let expected = match slot {
        0 | 3 => {
            if dark {
                [250., 250., 250., 255.]
            } else {
                [23., 23., 23., 255.]
            }
        }
        1 | 4 => {
            if dark {
                [47., 47., 47., 76.5]
            } else {
                [255.; 4]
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
        assert_eq!(widths, [ScaledPixels(d.scale_factor()); 4]);
        channels(
            color,
            if dark {
                [47., 47., 47., 255.]
            } else {
                [229., 229., 229., 255.]
            },
        );
    } else {
        assert!(paint.edges.is_empty(), "Solid faces have no outline");
    }
}

fn channels(color: Rgba, expected: [f32; 4]) {
    for (channel, value) in [color.r, color.g, color.b, color.a]
        .into_iter()
        .zip(expected)
    {
        assert!(
            (channel * 255. - value).abs() <= 1.,
            "Expected {expected:?}, got {color:?}"
        );
    }
}

fn spinner_angle(d: &mut HeadlessDesktop, art: &IconArtwork, slot: usize) -> f32 {
    let asset = if matches!(slot, 0 | 5) {
        "loader-circle"
    } else {
        "loader"
    };
    let matrix = art.sprite(d, asset).transformation.rotation_scale;
    matrix[1][0].atan2(matrix[0][0])
}

async fn rotating_loader(server: bool, slot: usize) {
    let art = IconArtwork::new(name(slot), true);
    let d = &mut open(server, 1141.).await;
    let choice = Control::Option(GalleryOption::Loading);
    show_choices(d, choice);
    assert!(d.enter_named(control_name(choice)));
    d.redraw();
    scroll_to_final_example(d);
    let initial = spinner_angle(d, &art, slot);
    d.advance_animation(std::time::Duration::from_millis(100));
    let next = spinner_angle(d, &art, slot);
    assert!(
        (next - initial).sin().abs() > 0.1,
        "Stationary spinner on {}",
        name(slot)
    );
}

async fn loading_transition(server: bool, slot: usize) {
    let art = IconArtwork::new(name(slot), false);
    let d = &mut open(server, 1141.).await;
    let busy = format!("{}-busy", name(slot));
    let choice = Control::Option(GalleryOption::Loading);
    let initial = d.named_bounds(name(slot)).unwrap().size;
    assert_eq!(d.named_bounds(&busy), None);
    for loading in [true, false] {
        d.scroll_to_offset("panel-detail-scroll", px(0.));
        show_choices(d, choice);
        assert!(d.enter_named(control_name(choice)));
        d.redraw();
        scroll_to_final_example(d);
        let face = d.named_bounds(name(slot)).unwrap();
        assert_eq!(face.size, initial);
        let icon = if loading {
            assert!(!art.is_visible(d));
            d.named_bounds(&busy).expect("Show loading indicator")
        } else {
            assert_eq!(d.named_bounds(&busy), None);
            art.bounds(d)
        };
        assert_eq!(icon.size, size(px(16.), px(16.)));
        assert_eq!(icon.center(), face.center());
        assert!(!d.invoke_named(name(slot)));
        if !loading {
            art.sprite(d, GLYPHS[slot]);
        }
    }
}

pub(super) fn inspect_icon_colors(d: &mut HeadlessDesktop) {
    for (slot, asset) in GLYPHS.iter().enumerate() {
        let art = IconArtwork::new(name(slot), false);
        treatment(d, slot);
        stroke(&art, slot, d);
        assert_eq!(
            art.bounds(d).center(),
            d.named_bounds(name(slot)).unwrap().center(),
            "{asset}"
        );
    }
}

macro_rules! slot_cases {
    ($module:ident, $index:literal, $server:literal) => {
        mod $module {
            use super::*;

            #[valtron_test]
            async fn enabled_button_without_visible_text() {
                let gallery = Gallery::read($server).await;
                role_and_order(&gallery, $index);
            }

            #[valtron_test]
            async fn accessible_button_at_rest() {
                let mut desktop = open($server, 1141.).await;
                scroll_to_final_example(&mut desktop);
                let roles = icon_roles(&desktop);
                let label = ["Search", "Info", "Close", "Search", "Search", "Back"][$index];
                assert_eq!(
                    roles[$index],
                    (label.to_owned(), "Button".to_owned(), false)
                );
            }

            #[valtron_test]
            async fn symbol_stroke_and_contours() {
                let art = IconArtwork::new(name($index), false);
                let mut desktop = open($server, 1141.).await;
                stroke(&art, $index, &mut desktop);
            }

            #[valtron_test]
            async fn symbol_paint_bounds() {
                let art = IconArtwork::new(name($index), false);
                let mut desktop = open($server, 1141.).await;
                scroll_to_final_example(&mut desktop);
                art.sprite(&mut desktop, GLYPHS[$index]);
            }

            #[valtron_test]
            async fn rotating_loading_symbol() {
                rotating_loader($server, $index).await;
            }

            #[valtron_test]
            async fn painted_face() {
                treatment(&mut open($server, 1141.).await, $index);
            }

            #[valtron_test]
            async fn loading_replaces_then_restores_symbol() {
                loading_transition($server, $index).await;
            }

            #[valtron_test]
            async fn medium_square_gap_and_symbol() {
                geometry($server, $index, 2).await;
            }

            #[valtron_test]
            async fn xsmall_square_and_symbol() {
                geometry($server, $index, 0).await;
            }

            #[valtron_test]
            async fn small_square_and_symbol() {
                geometry($server, $index, 1).await;
            }

            #[valtron_test]
            async fn large_square_and_symbol() {
                geometry($server, $index, 3).await;
            }
        }
    };
}

macro_rules! delivery {
    ($mode:ident,$server:literal) => {
        mod $mode {
            use super::*;
            slot_cases!(primary_search, 0, $server);
            slot_cases!(info, 1, $server);
            slot_cases!(danger_close, 2, $server);
            slot_cases!(second_primary_search, 3, $server);
            slot_cases!(outline_search, 4, $server);
            slot_cases!(ghost_arrow_left, 5, $server);
        }
    };
}
delivery!(local, false);
delivery!(in_process_server, true);
