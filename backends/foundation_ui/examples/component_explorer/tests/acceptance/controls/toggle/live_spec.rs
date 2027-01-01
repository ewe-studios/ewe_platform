//! Shared `Toggle` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveToggleSpec, Step},
    live_protocol::{Check, Input, LiveTogglePanel, SizeOption},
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
            Check::Text("toggle-size", SizeOption::XSmall.toolbar_label()),
            Check::Visible("toggle-preview"),
            Check::Pressed("toggle-preview", true),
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
            Check::Text("toggle-size", SizeOption::Small.toolbar_label()),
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
            Check::Text("toggle-size", SizeOption::Large.toolbar_label()),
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
            Check::Text("toggle-size", SizeOption::Medium.toolbar_label()),
            Check::Visible("toggle-default-sec-frame"),
            Check::Visible("toggle-single-sec-frame"),
        ],
    },
];

const INITIAL_CHECKS: &[Check] = &[
    Check::Text("panel-title", "Toggle"),
    Check::Text(
        "panel-description",
        "Choose a period and formatting options.",
    ),
    Check::Text("toggle-size", "Size: Medium"),
    Check::SizeMenuClosed,
    Check::Text("toggle-default-sec-heading", "Default"),
    Check::Visible("toggle-default-sec-frame"),
    Check::Pressed("toggle-preview", true),
    Check::Pressed("toggle-favorite", false),
    Check::Text("toggle-variants-sec-heading", "Variants"),
    Check::Visible("toggle-variants-sec-frame"),
    Check::Pressed("toggle-ghost-bell", false),
    Check::Pressed("toggle-outline-bell", false),
    Check::Text("toggle-group-sec-heading", "Group"),
    Check::Visible("toggle-group-sec-frame"),
    Check::Pressed("toggle-bold", false),
    Check::Pressed("toggle-italic", false),
    Check::Pressed("toggle-code", false),
    Check::Text("toggle-current-formatting", "None"),
    Check::Text("toggle-single-sec-heading", "Single selection"),
    Check::Visible("toggle-single-sec-frame"),
    Check::Pressed("toggle-day", false),
    Check::Pressed("toggle-week", true),
    Check::Pressed("toggle-month", false),
    Check::Text("toggle-current-period", "Week"),
    Check::Pressed("toggle-compact", false),
    Check::Pressed("toggle-comfortable", false),
    Check::Pressed("toggle-spacious", false),
];

const INDEPENDENT_AND_GROUP_FLOW: &[Step] = &[
    Step {
        input: Input::Click("toggle-preview"),
        checks: &[
            Check::Pressed("toggle-preview", false),
            Check::Pressed("toggle-favorite", false),
        ],
    },
    Step {
        input: Input::Click("toggle-favorite"),
        checks: &[
            Check::Pressed("toggle-preview", false),
            Check::Pressed("toggle-favorite", true),
        ],
    },
    Step {
        input: Input::Click("toggle-ghost-bell"),
        checks: &[
            Check::Pressed("toggle-ghost-bell", true),
            Check::Pressed("toggle-outline-check", false),
        ],
    },
    Step {
        input: Input::Click("toggle-outline-check"),
        checks: &[
            Check::Pressed("toggle-ghost-bell", true),
            Check::Pressed("toggle-outline-check", true),
        ],
    },
    Step {
        input: Input::Click("toggle-bold"),
        checks: &[
            Check::Pressed("toggle-bold", true),
            Check::Text("toggle-current-formatting", "Bold"),
        ],
    },
    Step {
        input: Input::Click("toggle-italic"),
        checks: &[
            Check::Pressed("toggle-bold", true),
            Check::Pressed("toggle-italic", true),
            Check::Text("toggle-current-formatting", "Bold, Italic"),
        ],
    },
    Step {
        input: Input::Click("toggle-bold"),
        checks: &[
            Check::Pressed("toggle-bold", false),
            Check::Pressed("toggle-italic", true),
            Check::Text("toggle-current-formatting", "Italic"),
        ],
    },
];

const SINGLE_SELECTION_FLOW: &[Step] = &[
    Step {
        input: Input::Click("toggle-day"),
        checks: &[
            Check::Pressed("toggle-day", true),
            Check::Pressed("toggle-week", false),
            Check::Pressed("toggle-month", false),
            Check::Text("toggle-current-period", "Day"),
        ],
    },
    Step {
        input: Input::Click("toggle-day"),
        checks: &[
            Check::Pressed("toggle-day", false),
            Check::Pressed("toggle-week", false),
            Check::Pressed("toggle-month", false),
            Check::Text("toggle-current-period", "None"),
        ],
    },
    Step {
        input: Input::Click("toggle-month"),
        checks: &[
            Check::Pressed("toggle-month", true),
            Check::Text("toggle-current-period", "Month"),
        ],
    },
    Step {
        input: Input::Click("toggle-spacious"),
        checks: &[
            Check::Pressed("toggle-spacious", true),
            Check::Pressed("toggle-month", true),
        ],
    },
    Step {
        input: Input::Click("toggle-compact"),
        checks: &[
            Check::Pressed("toggle-compact", true),
            Check::Pressed("toggle-spacious", false),
            Check::Pressed("toggle-month", true),
        ],
    },
];

const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Text("panel-title", "Toggle"),
            Check::Visible("toggle-default-sec-frame"),
            Check::Visible("toggle-variants-sec-frame"),
            Check::Visible("toggle-group-sec-frame"),
            Check::Visible("toggle-single-sec-frame"),
            Check::Pressed("toggle-preview", true),
            Check::Pressed("toggle-week", true),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Text("panel-title", "Toggle"),
            Check::Visible("toggle-default-sec-frame"),
            Check::Visible("toggle-variants-sec-frame"),
            Check::Visible("toggle-group-sec-frame"),
            Check::Visible("toggle-single-sec-frame"),
            Check::Pressed("toggle-preview", true),
            Check::Pressed("toggle-week", true),
        ],
    },
];

/// Enumerate shared live acceptance scenarios for the `Toggle` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    AllSectionsAndInitialStatesRender,
    IndependentAndGroupTogglesUpdateState,
    SingleSelectionGroupsSwitchAndClear,
    ToolbarSizeMenuUpdatesToggleSizes,
    ThemeTogglePreservesToggleSections,
}

/// Execute one shared `Toggle` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveTogglePanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveToggleSpec::new(driver);
    match scenario {
        Scenario::AllSectionsAndInitialStatesRender => {
            spec.verify_all(INITIAL_CHECKS).await;
        }
        Scenario::IndependentAndGroupTogglesUpdateState => {
            spec.run_steps(INDEPENDENT_AND_GROUP_FLOW).await;
        }
        Scenario::SingleSelectionGroupsSwitchAndClear => {
            spec.run_steps(SINGLE_SELECTION_FLOW).await;
        }
        Scenario::ToolbarSizeMenuUpdatesToggleSizes => {
            spec.run_steps(TOOLBAR_SIZES_FLOW).await;
        }
        Scenario::ThemeTogglePreservesToggleSections => {
            spec.run_steps(THEME_TOGGLE_FLOW).await;
        }
    }
}
