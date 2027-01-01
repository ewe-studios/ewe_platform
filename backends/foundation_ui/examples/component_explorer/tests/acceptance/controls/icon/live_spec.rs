//! Shared `Icon` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveIconSpec, Step},
    live_protocol::{Check, Input, LiveIconPanel},
};

/// Enumerate shared live acceptance scenarios for the `Icon` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSixSectionsAndIconSlotsRender,
    SearchButtonAndActionsMenuUpdateReport,
    CompactIconButtonsAndCustomCounterPreserveReport,
    ThemeTogglePreservesIconSections,
}

const INITIAL_CHECKS: &[Check] = &[
    Check::Text("icon-svg-heading", "SVG bytes"),
    Check::Text(
        "icon-svg-description",
        "Embedded icons share the same sizing, colors, and loading behavior.",
    ),
    Check::Visible("icon-svg-frame"),
    Check::Visible("icon-search"),
    Check::Visible("icon-searching"),
    Check::Visible("icon-actions"),
    Check::Text(
        "icon-result",
        "Choose a button or menu item to try the icon slots.",
    ),
    Check::Text("icon-clone-heading", "Cloning and views"),
    Check::Text("icon-clone-label", "Clone"),
    Check::Text("icon-entity-label", "Entity"),
    Check::Visible("icon-clone-frame"),
    Check::Text("icon-set-heading", "Icons"),
    Check::Visible("icon-set-frame"),
    Check::Text("icon-color-heading", "Color"),
    Check::Visible("icon-color-frame"),
    Check::Text("icon-buttons-heading", "Icon Buttons"),
    Check::Visible("icon-buttons-frame"),
    Check::Visible("icon-btn-muted"),
    Check::Visible("icon-btn-danger"),
    Check::Visible("icon-btn-success"),
    Check::Text("icon-custom-heading", "Custom Size"),
    Check::Visible("icon-custom-frame"),
    Check::Text("icon-custom-counter", "10"),
];

const SEARCH_AND_MENU_STEPS: &[Step] = &[
    Step {
        input: Input::Click("icon-search"),
        checks: &[Check::Text(
            "icon-result",
            "Search selected from the button.",
        )],
    },
    Step {
        input: Input::Click("icon-actions"),
        checks: &[
            Check::Visible("icon-actions-popup"),
            Check::Visible("icon-actions-search"),
            Check::Text("icon-result", "Search selected from the button."),
        ],
    },
    Step {
        input: Input::Click("icon-actions-search"),
        checks: &[
            Check::Absent("icon-actions-popup"),
            Check::Text("icon-result", "Search selected from the menu."),
        ],
    },
];

const COMPACT_BUTTON_STEPS: &[Step] = &[
    Step {
        input: Input::Click("icon-search"),
        checks: &[Check::Text(
            "icon-result",
            "Search selected from the button.",
        )],
    },
    Step {
        input: Input::Click("icon-searching"),
        checks: &[Check::Text(
            "icon-result",
            "Search selected from the button.",
        )],
    },
    Step {
        input: Input::Click("icon-btn-muted"),
        checks: &[Check::Text(
            "icon-result",
            "Search selected from the button.",
        )],
    },
    Step {
        input: Input::Click("icon-btn-danger"),
        checks: &[Check::Text(
            "icon-result",
            "Search selected from the button.",
        )],
    },
    Step {
        input: Input::Click("icon-btn-success"),
        checks: &[Check::Text(
            "icon-result",
            "Search selected from the button.",
        )],
    },
    Step {
        input: Input::Click("icon-custom-counter"),
        checks: &[
            Check::Text("icon-custom-counter", "10"),
            Check::Text("icon-result", "Search selected from the button."),
        ],
    },
];

const THEME_TOGGLE_STEPS: &[Step] = &[
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Visible("icon-svg-frame"),
            Check::Visible("icon-set-frame"),
            Check::Visible("icon-color-frame"),
            Check::Visible("icon-custom-frame"),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Visible("icon-svg-frame"),
            Check::Visible("icon-set-frame"),
            Check::Visible("icon-color-frame"),
            Check::Visible("icon-custom-frame"),
        ],
    },
];

/// Execute one shared `Icon` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveIconPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveIconSpec::new(driver);
    match scenario {
        Scenario::InitialSixSectionsAndIconSlotsRender => {
            spec.verify_all(INITIAL_CHECKS).await;
        }
        Scenario::SearchButtonAndActionsMenuUpdateReport => {
            spec.run_steps(SEARCH_AND_MENU_STEPS).await;
        }
        Scenario::CompactIconButtonsAndCustomCounterPreserveReport => {
            spec.run_steps(COMPACT_BUTTON_STEPS).await;
        }
        Scenario::ThemeTogglePreservesIconSections => {
            spec.run_steps(THEME_TOGGLE_STEPS).await;
        }
    }
}
