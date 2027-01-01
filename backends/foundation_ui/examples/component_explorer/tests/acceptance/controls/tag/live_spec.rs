//! Shared `Tag` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveTagSpec, Step},
    live_protocol::{Check, Input, LiveTagPanel, SizeOption},
};

const DEFAULT_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

const LARGE_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", false),
    ("Large", true),
];

const TOOLBAR_SIZES_FLOW: &[Step] = &[
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(DEFAULT_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::XSmall),
        checks: &[
            Check::SizeMenuClosed,
            Check::Text("tag-size", SizeOption::XSmall.toolbar_label()),
            Check::Visible("tag-filled-primary"),
            Check::Visible("tag-colors-frame"),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Small),
        checks: &[
            Check::SizeMenuClosed,
            Check::Text("tag-size", SizeOption::Small.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Large),
        checks: &[
            Check::SizeMenuClosed,
            Check::Text("tag-size", SizeOption::Large.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(LARGE_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Medium),
        checks: &[
            Check::SizeMenuClosed,
            Check::Text("tag-size", SizeOption::Medium.toolbar_label()),
            Check::Visible("tag-filled-primary"),
            Check::Visible("tag-outline-primary"),
        ],
    },
];

/// Enumerate shared live acceptance scenarios for the `Tag` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    AllSectionsAndVariantsRender,
    ToolbarSizeMenuUpdatesTagSizes,
    TagChipsRemainNonInteractive,
    ThemeTogglePreservesTagSections,
}

/// Execute one shared `Tag` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveTagPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveTagSpec::new(driver);
    match scenario {
        Scenario::AllSectionsAndVariantsRender => {
            spec.verify_all(&[
                Check::Text("panel-title", "Tag"),
                Check::Text(
                    "panel-description",
                    "A short item that can be used to categorize or label content.",
                ),
                Check::Text("tag-size", "Size: Medium"),
                Check::SizeMenuClosed,
                Check::Text("tag-heading-filled", "Default"),
                Check::Visible("tag-filled-frame"),
                Check::Text("tag-filled-primary", "Tag"),
                Check::Text("tag-filled-secondary", "Secondary"),
                Check::Text("tag-filled-danger", "Danger"),
                Check::Text("tag-filled-success", "Success"),
                Check::Text("tag-filled-warning", "Warning"),
                Check::Text("tag-filled-info", "Info"),
                Check::Text("tag-filled-custom", "Custom"),
                Check::Text("tag-heading-outline", "Outline"),
                Check::Visible("tag-outline-frame"),
                Check::Text("tag-outline-primary", "Tag"),
                Check::Text("tag-outline-danger", "Danger"),
                Check::Text("tag-outline-custom", "Custom"),
                Check::Text("tag-heading-rounded", "Rounded"),
                Check::Visible("tag-rounded-frame"),
                Check::Text("tag-rounded-primary", "Tag"),
                Check::Text("tag-rounded-info", "Info"),
                Check::Absent("tag-rounded-custom"),
                Check::Text("tag-heading-square", "Square"),
                Check::Visible("tag-square-frame"),
                Check::Text("tag-square-primary", "Tag"),
                Check::Text("tag-square-info", "Info"),
                Check::Absent("tag-square-custom"),
                Check::Text("tag-heading-colors", "Colors"),
                Check::Visible("tag-colors-frame"),
                Check::Text("tag-color-neutral", "Neutral"),
                Check::Text("tag-color-blue", "Blue"),
                Check::Text("tag-color-rose", "Rose"),
            ])
            .await;
        }
        Scenario::ToolbarSizeMenuUpdatesTagSizes => {
            spec.run_steps(TOOLBAR_SIZES_FLOW).await;
        }
        Scenario::TagChipsRemainNonInteractive => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("tag-filled-primary"),
                    checks: &[
                        Check::Text("tag-filled-primary", "Tag"),
                        Check::Text("tag-size", "Size: Medium"),
                    ],
                },
                Step {
                    input: Input::Click("tag-outline-danger"),
                    checks: &[
                        Check::Text("tag-outline-danger", "Danger"),
                        Check::Visible("tag-outline-frame"),
                    ],
                },
                Step {
                    input: Input::Click("tag-color-blue"),
                    checks: &[
                        Check::Text("tag-color-blue", "Blue"),
                        Check::Visible("tag-colors-frame"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesTagSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("panel-title", "Tag"),
                        Check::Visible("tag-filled-frame"),
                        Check::Visible("tag-outline-frame"),
                        Check::Visible("tag-colors-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("panel-title", "Tag"),
                        Check::Visible("tag-filled-frame"),
                        Check::Visible("tag-outline-frame"),
                        Check::Visible("tag-colors-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
