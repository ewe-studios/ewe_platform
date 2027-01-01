//! Shared `GroupBox` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveGroupBoxSpec, Step},
    live_protocol::{Check, Input, LiveGroupBoxPanel},
};

const INITIAL_CHECKS: &[Check] = &[
    Check::Text("panel-title", "GroupBox"),
    Check::Text(
        "panel-description",
        "A styled container element that with an optional title to groups related content together.",
    ),
    Check::Text("group-box-default-heading", "Default"),
    Check::Text("group-box-default-title", "Email notifications"),
    Check::Visible("group-box-default-frame"),
    Check::Checked("group-box-email-all", false),
    Check::Checked("group-box-email-product", false),
    Check::Checked("group-box-email-account", false),
    Check::Text("group-box-save-preferences", "Save preferences"),
    Check::Text("group-box-filled-heading", "Filled"),
    Check::Text("group-box-filled-title", "Contributions & activity"),
    Check::Visible("group-box-filled-frame"),
    Check::Checked("group-box-filled-private-profile", true),
    Check::Checked("group-box-filled-private-contributions", false),
    Check::Text(
        "group-box-filled-footer",
        "Private contributions never reveal repository names.",
    ),
    Check::Text("group-box-outlined-heading", "Outlined"),
    Check::Text("group-box-outlined-title", "Appearance"),
    Check::Visible("group-box-outlined-frame"),
    Check::Checked("group-box-appearance-light", false),
    Check::Checked("group-box-appearance-dark", false),
    Check::Checked("group-box-appearance-system", true),
    Check::Text("group-box-without-title-heading", "Without Title"),
    Check::Visible("group-box-without-title-frame"),
    Check::Absent("group-box-without-title-title"),
    Check::Checked("group-box-without-title-private-profile", true),
    Check::Text("group-box-custom-heading", "Custom Style"),
    Check::Visible("group-box-custom-frame"),
    Check::Text("group-box-custom-title", "This is a custom style"),
];

const CHECKBOX_STEPS: &[Step] = &[
    Step {
        input: Input::Click("group-box-email-product"),
        checks: &[
            Check::Checked("group-box-email-all", false),
            Check::Checked("group-box-email-product", true),
            Check::Checked("group-box-email-account", false),
            Check::Checked("group-box-appearance-system", true),
        ],
    },
    Step {
        input: Input::Click("group-box-email-all"),
        checks: &[
            Check::Checked("group-box-email-all", true),
            Check::Checked("group-box-email-product", true),
            Check::Checked("group-box-email-account", false),
        ],
    },
    Step {
        input: Input::Click("group-box-save-preferences"),
        checks: &[
            Check::Checked("group-box-email-all", true),
            Check::Checked("group-box-email-product", true),
            Check::Checked("group-box-email-account", false),
        ],
    },
];

const SWITCH_STEPS: &[Step] = &[
    Step {
        input: Input::Click("group-box-filled-private-contributions"),
        checks: &[
            Check::Checked("group-box-filled-private-profile", true),
            Check::Checked("group-box-filled-private-contributions", true),
            Check::Checked("group-box-without-title-private-profile", true),
            Check::Text(
                "group-box-filled-footer",
                "Private contributions never reveal repository names.",
            ),
        ],
    },
    Step {
        input: Input::Click("group-box-without-title-private-profile"),
        checks: &[
            Check::Checked("group-box-without-title-private-profile", false),
            Check::Checked("group-box-filled-private-profile", true),
            Check::Checked("group-box-filled-private-contributions", true),
        ],
    },
    Step {
        input: Input::Click("group-box-save-contributions"),
        checks: &[
            Check::Checked("group-box-filled-private-profile", true),
            Check::Checked("group-box-filled-private-contributions", true),
            Check::Checked("group-box-without-title-private-profile", false),
        ],
    },
];

const RADIO_STEPS: &[Step] = &[
    Step {
        input: Input::Click("group-box-appearance-dark"),
        checks: &[
            Check::Checked("group-box-appearance-light", false),
            Check::Checked("group-box-appearance-dark", true),
            Check::Checked("group-box-appearance-system", false),
        ],
    },
    Step {
        input: Input::Click("group-box-appearance-light"),
        checks: &[
            Check::Checked("group-box-appearance-light", true),
            Check::Checked("group-box-appearance-dark", false),
            Check::Checked("group-box-appearance-system", false),
            Check::ThemeDark(false),
        ],
    },
    Step {
        input: Input::Click("group-box-appearance-system"),
        checks: &[
            Check::Checked("group-box-appearance-light", false),
            Check::Checked("group-box-appearance-dark", false),
            Check::Checked("group-box-appearance-system", true),
        ],
    },
];

const THEME_STEPS: &[Step] = &[
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Text("panel-title", "GroupBox"),
            Check::Visible("group-box-default-frame"),
            Check::Visible("group-box-filled-frame"),
            Check::Visible("group-box-outlined-frame"),
            Check::Visible("group-box-without-title-frame"),
            Check::Visible("group-box-custom-frame"),
            Check::Checked("group-box-appearance-system", true),
            Check::Checked("group-box-filled-private-profile", true),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Text("panel-title", "GroupBox"),
            Check::Visible("group-box-default-frame"),
            Check::Visible("group-box-filled-frame"),
            Check::Visible("group-box-outlined-frame"),
            Check::Visible("group-box-without-title-frame"),
            Check::Visible("group-box-custom-frame"),
            Check::Checked("group-box-appearance-system", true),
            Check::Checked("group-box-filled-private-profile", true),
        ],
    },
];

/// Enumerate shared live acceptance scenarios for the `GroupBox` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    AllSectionsAndInitialStatesRender,
    DefaultCheckboxesAndSavePreserveIndependentState,
    FilledAndWithoutTitleSwitchesOperateIndependently,
    OutlinedAppearanceRadiosSwitchExclusively,
    ThemeTogglePreservesGroupBoxSections,
}

/// Execute one shared `GroupBox` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveGroupBoxPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveGroupBoxSpec::new(driver);
    match scenario {
        Scenario::AllSectionsAndInitialStatesRender => spec.verify_all(INITIAL_CHECKS).await,
        Scenario::DefaultCheckboxesAndSavePreserveIndependentState => {
            spec.run_steps(CHECKBOX_STEPS).await;
        }
        Scenario::FilledAndWithoutTitleSwitchesOperateIndependently => {
            spec.run_steps(SWITCH_STEPS).await;
        }
        Scenario::OutlinedAppearanceRadiosSwitchExclusively => spec.run_steps(RADIO_STEPS).await,
        Scenario::ThemeTogglePreservesGroupBoxSections => spec.run_steps(THEME_STEPS).await,
    }
}
