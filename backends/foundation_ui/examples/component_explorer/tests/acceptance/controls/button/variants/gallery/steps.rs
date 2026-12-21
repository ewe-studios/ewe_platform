//! Inspect the signed story content independently of the desktop layout.
use crate::simulated_button_variants::{kit_art, Artwork, Content, Gallery};

use crate::simulated_button::Section;
use crate::simulated_button_variants::Segment::{Line, Start};

use super::super::icon_only::{GLYPHS, SLOTS};
const SECTIONS: [(Section, &str, &str, &[&str]); 12] = [
    (Section::Pressed, "Pressed style", "", &["Press me"]),
    (
        Section::Variants,
        "Variants",
        "Visual treatments communicate action priority.",
        &[
            "Default",
            "Primary",
            "Secondary",
            "Danger",
            "Warning",
            "Success",
            "Info",
            "Ghost",
            "Link",
            "Text",
        ],
    ),
    (
        Section::Icons,
        "Icons",
        "Icons can lead labels or appear in custom content.",
        &[
            "Confirm",
            "Abort",
            "Maximize",
            "Custom Child",
            "Confirm",
            "Link",
            "Text Button",
        ],
    ),
    (
        Section::Progress,
        "Progress",
        "Buttons can show determinate progress.",
        &[],
    ),
    (
        Section::Outline,
        "Outline",
        "Outlined treatments keep actions visually quiet.",
        &[
            "Primary Button",
            "Normal Button",
            "Danger Button",
            "Warning Button",
            "Success Button",
            "Info Button",
            "Ghost Button",
            "Link Button",
            "Text Button",
        ],
    ),
    (
        Section::Dropdown,
        "Dropdown",
        "A caret indicates an attached menu.",
        &[
            "Primary Button",
            "Default Button",
            "Secondary Button",
            "Ghost Button",
            "Link Button",
            "Small Button",
        ],
    ),
    (
        Section::Horizontal,
        "Horizontal group",
        "",
        &["One", "Two", "Three"],
    ),
    (
        Section::Vertical,
        "Vertical group",
        "",
        &["One", "Two", "Three"],
    ),
    (
        Section::Selection,
        "Selection group",
        "Groups support single or multiple selection.",
        &["Disabled", "Loading", "Selected", "Compact"],
    ),
    (
        Section::IconOnly,
        "Icon-only",
        "Compact actions can omit visible labels.",
        &["Search", "Info", "Close", "Search", "Search", "Back"],
    ),
    (
        Section::CustomSize,
        "Custom size",
        "A fixed pixel size is available for compact icon actions.",
        &["Favorite"],
    ),
    (
        Section::CustomColor,
        "Custom color",
        "",
        &["Custom Button", "Outline Button", "Icon Button"],
    ),
];

pub(in crate::button::variants) fn then_art_matches(art: &Artwork, asset: &str) {
    let served = if asset == "search" {
        "button-search"
    } else {
        asset
    };
    assert_eq!(art.source, format!("/explorer-media/{served}.svg"));
    assert_eq!(art.contours, kit_art(asset), "{asset} contours and stroke");
}

fn given_button_arrives(g: &Gallery) {
    assert_eq!(g.title(), Some("Button"));
}
fn then_the_description_matches(g: &Gallery) {
    assert_eq!(
        g.description(),
        Some("Displays a button or a component that looks like a button.")
    );
}
fn then_the_story_is_in_kit_order(g: &Gallery) {
    assert_eq!(g.sections(), SECTIONS.map(|(key, ..)| key));
    assert_eq!(g.toolbar(), ["Size: Medium", "Options"]);
}
fn then_copy_and_actions_match(g: &Gallery) {
    for (key, title, description, labels) in SECTIONS {
        let copy = g.copy(key);
        let headings = [title, description]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>();
        assert_eq!(copy.headings, headings, "{key:?}");
        assert_eq!(
            copy.buttons
                .iter()
                .map(|(label, _)| *label)
                .collect::<Vec<_>>(),
            labels,
            "{title}"
        );
        for (label, action) in copy.buttons {
            assert_eq!(
                action,
                !matches!(key, Section::IconOnly | Section::CustomSize),
                "{title} {label}"
            );
        }
    }
}
fn then_symbol_matches(art: &Artwork, shape: &str) {
    let file = match shape {
        "Caret" => "chevron-down".to_owned(),
        "ArrowLeft" => "arrow-left".to_owned(),
        _ => shape.to_lowercase(),
    };
    then_art_matches(art, &file);
}
fn then_labels_and_symbols_follow_the_reference(g: &Gallery) {
    for (section, expected) in [
        (
            Section::Icons,
            &[
                "Check",
                "Confirm",
                "Close",
                "Abort",
                "Maximize",
                "Maximize",
                "Custom Child",
                "Caret",
                "Eye",
                "Check",
                "Confirm",
                "Check",
                "Link",
                "Check",
                "Text Button",
            ][..],
        ),
        (
            Section::Dropdown,
            &[
                "Primary Button",
                "Caret",
                "Default Button",
                "Caret",
                "Secondary Button",
                "Caret",
                "Ghost Button",
                "Caret",
                "Link Button",
                "Caret",
                "Small Button",
                "Caret",
            ],
        ),
        (
            Section::IconOnly,
            &["Search", "Info", "Close", "Search", "Search", "ArrowLeft"],
        ),
        (Section::CustomSize, &["Heart"]),
        (
            Section::CustomColor,
            &["Custom Button", "Outline Button", "Bell", "Icon Button"],
        ),
    ] {
        let content = g.content(section);
        assert_eq!(content.len(), expected.len(), "{section:?}");
        for (item, &expected_label) in content.into_iter().zip(expected) {
            match item {
                Content::Symbol(art) => then_symbol_matches(&art, expected_label),
                Content::Label(label) => {
                    assert!(
                        !matches!(section, Section::IconOnly | Section::CustomSize),
                        "Visible caption {label}"
                    );
                    assert_eq!(label, expected_label, "{section:?}");
                }
            }
        }
    }
}
fn then_progress_rows_match(g: &Gallery) {
    let rows = g.ring_order();
    assert_eq!(rows, ["1", "2", "3", "4"]);
    for (row, percent) in rows.into_iter().zip([25., 35., 68., 85.]) {
        let ring = g.ring(row);
        assert_eq!(ring.cells, ["ring", "Installing..."], "{row}");
        assert!(!ring.interactive);
        let marks = &ring.paths;
        assert_eq!(marks.len(), 2);
        for (mark, value) in marks.iter().zip([100., percent]) {
            let mut prior = 0_f32;
            let mut sweep = 0_f32;
            for (i, &cmd) in mark.iter().enumerate() {
                let [x, y] = match cmd {
                    Start(p) if i == 0 => p,
                    Line(p) if i > 0 => p,
                    _ => panic!("Disconnected ring"),
                };
                let radius = (x - 0.5).hypot(y - 0.5);
                assert!(radius > 0. && radius <= 0.5);
                if let Start([x0, y0]) = mark[0] {
                    assert!((radius - (x0 - 0.5).hypot(y0 - 0.5)).abs() < 0.001);
                }
                let angle = (x - 0.5).atan2(0.5 - y);
                if i == 0 {
                    assert!(angle.abs() < 0.01);
                } else {
                    let delta = (angle - prior).rem_euclid(std::f32::consts::TAU);
                    assert!(delta < std::f32::consts::PI);
                    sweep += delta;
                }
                prior = angle;
            }
            assert!(
                (100. * sweep / std::f32::consts::TAU - value).abs() < 0.1,
                "{row}"
            );
        }
    }
}

pub(crate) fn transport(g: &Gallery) {
    given_button_arrives(g);
    then_all_icon_faces_arrive(g);
}
fn then_all_icon_faces_arrive(g: &Gallery) {
    assert_eq!(g.icon_buttons().len(), 6);
    for (slot, example) in SLOTS.into_iter().enumerate() {
        let face = g.transport(example);
        assert_eq!(face.position, Some(slot));
        assert_eq!(
            face.label,
            Some(["Search", "Info", "Close", "Search", "Search", "Back"][slot])
        );
        assert!(face.enabled, "{example:?} must start enabled");
        assert!(!face.command);
        assert!(face.content_trigger);
        assert!(face.captions.iter().all(|caption| caption.is_empty()));
        assert_eq!(face.images.len(), 1);
        assert!(face.images[0].0);
        then_art_matches(&face.images[0].1, GLYPHS[slot]);
    }
}
pub(super) fn page_description_matches_kit(g: &Gallery) {
    given_button_arrives(g);
    then_the_description_matches(g);
}
pub(super) fn complete_story_in_kit_order(g: &Gallery) {
    given_button_arrives(g);
    then_the_story_is_in_kit_order(g);
}
pub(super) fn exact_section_copy_and_actions(g: &Gallery) {
    given_button_arrives(g);
    then_copy_and_actions_match(g);
}
pub(super) fn ordered_faces_and_unlabelled_symbols(g: &Gallery) {
    given_button_arrives(g);
    then_labels_and_symbols_follow_the_reference(g);
}
pub(super) fn progress_matches_four_labels_and_sweeps(g: &Gallery) {
    given_button_arrives(g);
    then_progress_rows_match(g);
}
