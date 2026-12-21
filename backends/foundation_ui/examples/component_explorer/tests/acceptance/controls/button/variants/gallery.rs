//! Compare the delivered Button story with the Kit sections and drawings.
use crate::simulated_button_variants::{visible, Gallery};
use foundation_core::valtron::valtron_test;
use foundation_ui_native::desktop::DesktopNode;
use foundation_ui_wire::{
    drawing::DrawingCommand::{Line, Move},
    NodeKind,
};

const SECTIONS: [(&str, &str, &str, &[&str]); 12] = [
    ("pressed", "Pressed style", "", &["Press me"]),
    (
        "variants",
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
        "icons",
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
        "progress",
        "Progress",
        "Buttons can show determinate progress.",
        &[],
    ),
    (
        "outline",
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
        "dropdown",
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
        "horizontal",
        "Horizontal group",
        "",
        &["One", "Two", "Three"],
    ),
    ("vertical", "Vertical group", "", &["One", "Two", "Three"]),
    (
        "selection",
        "Selection group",
        "Groups support single or multiple selection.",
        &["Disabled", "Loading", "Selected", "Compact"],
    ),
    (
        "icon-only",
        "Icon-only",
        "Compact actions can omit visible labels.",
        &["Search", "Info", "Close", "Search", "Search", "Back"],
    ),
    (
        "custom-size",
        "Custom size",
        "A fixed pixel size is available for compact icon actions.",
        &["Favorite"],
    ),
    (
        "custom-color",
        "Custom color",
        "",
        &["Custom Button", "Outline Button", "Icon Button"],
    ),
];

fn has_class(node: &DesktopNode, class: &str) -> bool {
    node.classes().split_whitespace().any(|c| c == class)
}

fn page_description_matches_kit(g: &Gallery) {
    assert_eq!(
        g.node("panel-description").text(),
        Some("Displays a button or a component that looks like a button.")
    );
}

fn complete_story_in_kit_order(g: &Gallery) {
    assert_eq!(g.node("panel-title").text(), Some("Button"));
    let items = visible(g.node("button-demo-gallery"));
    let sections = items
        .iter()
        .filter(|n| has_class(n, "button-demo-section"))
        .map(|n| n.name().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        sections,
        SECTIONS.map(|(key, ..)| format!("button-section-{key}"))
    );
    let leading = items
        .iter()
        .take_while(|n| !has_class(n, "button-demo-section"))
        .filter_map(|n| n.text())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(leading, ["Size: Medium", "Options"]);
}

fn exact_section_copy_and_actions(g: &Gallery) {
    for (key, title, description, labels) in SECTIONS {
        let items = visible(g.node(&format!("button-section-{key}")));
        let headings = items
            .iter()
            .filter(|n| {
                has_class(n, "button-demo-heading") || has_class(n, "button-demo-description")
            })
            .map(|n| n.text().unwrap())
            .collect::<Vec<_>>();
        let expected = [title, description]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect::<Vec<_>>();
        assert_eq!(headings, expected, "{key}");
        let buttons = items
            .iter()
            .filter(|n| n.kind() == NodeKind::BUTTON)
            .collect::<Vec<_>>();
        assert_eq!(
            buttons
                .iter()
                .map(|n| n.text().unwrap())
                .collect::<Vec<_>>(),
            labels,
            "{title}"
        );
        for n in buttons {
            assert_eq!(
                n.tap_action().is_some(),
                !matches!(key, "icon-only" | "custom-size"),
                "{title} {:?}",
                n.name()
            );
        }
    }
}

fn symbol(g: &Gallery, name: &str, shape: &str) {
    let file = match shape {
        "Caret" => "chevron-down".to_owned(),
        "ArrowLeft" => "arrow-left".to_owned(),
        _ => shape.to_lowercase(),
    };
    crate::simulated_button_variants::verify_source(g.node(name), &file);
}

fn ordered_faces_and_unlabelled_symbols(g: &Gallery) {
    for (section, expected) in [
        (
            "icons",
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
            "dropdown",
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
            "icon-only",
            &["Search", "Info", "Close", "Search", "Search", "ArrowLeft"],
        ),
        ("custom-size", &["Heart"]),
        (
            "custom-color",
            &["Custom Button", "Outline Button", "Bell", "Icon Button"],
        ),
    ] {
        let mut index = 0;
        for node in visible(g.node(&format!("button-section-{section}"))) {
            if has_class(node, "button-demo-heading")
                || has_class(node, "button-demo-description")
                || has_class(node, "button-with-content-trigger")
            {
                continue;
            }
            if node.kind() == NodeKind::IMAGE {
                symbol(g, node.name().unwrap(), expected[index]);
            } else if let Some(text) = node.text().filter(|s| !s.is_empty()) {
                assert!(
                    !matches!(section, "icon-only" | "custom-size"),
                    "Visible caption {text}"
                );
                assert_eq!(text, expected[index], "{section}");
            } else {
                continue;
            }
            index += 1;
        }
        assert_eq!(index, expected.len(), "{section}");
    }
}

fn progress_matches_four_labels_and_sweeps(g: &Gallery) {
    let rows = visible(g.node("button-section-progress"))
        .into_iter()
        .filter_map(|n| n.name())
        .filter(|n| n.starts_with("progress-button-") && !n.ends_with("-ring"))
        .collect::<Vec<_>>();
    assert_eq!(
        rows,
        [
            "progress-button-1",
            "progress-button-2",
            "progress-button-3",
            "progress-button-4"
        ]
    );
    for (row, percent) in rows.into_iter().zip([25., 35., 68., 85.]) {
        let nodes = visible(g.node(row));
        let content = nodes
            .iter()
            .filter_map(|n| {
                if n.kind() == NodeKind::DRAWING_SURFACE {
                    Some("ring")
                } else {
                    n.text().filter(|s| !s.is_empty())
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(content, ["ring", "Installing..."], "{row}");
        assert!(nodes.iter().all(|n| n.tap_action().is_none()));
        let marks = &g.drawing(&format!("{row}-ring")).marks;
        assert_eq!(marks.len(), 2);
        for (mark, value) in marks.iter().zip([100., percent]) {
            let mut prior = 0_f32;
            let mut sweep = 0_f32;
            for (i, &cmd) in mark.commands.iter().enumerate() {
                let [x, y] = match cmd {
                    Move(p) if i == 0 => p,
                    Line(p) if i > 0 => p,
                    _ => panic!("Disconnected ring"),
                };
                let radius = (x - 0.5).hypot(y - 0.5);
                assert!(radius > 0. && radius <= 0.5);
                if let Move([x0, y0]) = mark.commands[0] {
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

macro_rules! register_delivery {
    ($mode:ident, $server:literal, $($case:ident),+) => {
        mod $mode {
            use super::*;
            $(
                #[valtron_test]
                async fn $case() {
                    let gallery = Gallery::read($server).await;
                    super::$case(&gallery);
                }
            )+
        }
    };
}
macro_rules! both_modes {
    ($($case:ident),+) => {
        register_delivery!(local, false, $($case),+);
        register_delivery!(signed_server, true, $($case),+);
    };
}
both_modes!(
    page_description_matches_kit,
    complete_story_in_kit_order,
    exact_section_copy_and_actions,
    ordered_faces_and_unlabelled_symbols,
    progress_matches_four_labels_and_sweeps
);
