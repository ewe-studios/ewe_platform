//! Shared `Stepper` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveStepperSpec, Step},
    live_protocol::{Check, Input, LiveStepperPanel},
};

/// Enumerate shared live acceptance scenarios for the `Stepper` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    SelectStepsAndToggleVerticalAxis,
    SelectSizesAndToggleDisabled,
    ThemeTogglePreservesSteppers,
}

/// Execute one shared `Stepper` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveStepperPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveStepperSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Text("stepper-size", "Size: Medium"),
                Check::Text("stepper-options", "Options"),
                Check::Absent("stepper-size-xsmall"),
                Check::Absent("stepper-size-small"),
                Check::Absent("stepper-size-medium"),
                Check::Absent("stepper-size-large"),
                Check::Absent("stepper-disabled"),
                Check::Absent("stepper-axis"),
                Check::Text("stepper-sec-primary-heading", "Horizontal Stepper"),
                Check::Visible("stepper-sec-primary-frame"),
                Check::Visible("stepper-first"),
                Check::Visible("stepper-second"),
                Check::Visible("stepper-third"),
                Check::Text("stepper-sec-icons-heading", "Icon Stepper"),
                Check::Visible("stepper-sec-icons-frame"),
                Check::Visible("stepper-order"),
                Check::Visible("stepper-shipping"),
                Check::Visible("stepper-preview"),
                Check::Visible("stepper-finish"),
                Check::Text("stepper-sec-vertical-heading", "Vertical Stepper"),
                Check::Visible("stepper-sec-vertical-frame"),
                Check::Visible("stepper-building"),
                Check::Visible("stepper-asterisk"),
                Check::Visible("stepper-folder"),
                Check::Visible("stepper-check"),
                Check::Text("stepper-building-description", "Description for step 1."),
                Check::Text("stepper-sec-center-heading", "Text Center"),
                Check::Visible("stepper-sec-center-frame"),
                Check::Visible("stepper-center-1"),
                Check::Visible("stepper-center-2"),
                Check::Visible("stepper-center-3"),
                Check::Text("stepper-center-1-description", "Desc for step 1."),
            ])
            .await;
        }
        Scenario::SelectStepsAndToggleVerticalAxis => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("stepper-third"),
                    checks: &[
                        Check::Visible("stepper-first"),
                        Check::Visible("stepper-second"),
                        Check::Visible("stepper-third"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-shipping"),
                    checks: &[
                        Check::Visible("stepper-order"),
                        Check::Visible("stepper-shipping"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-options"),
                    checks: &[
                        Check::Visible("stepper-disabled"),
                        Check::Visible("stepper-axis"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-axis"),
                    checks: &[
                        Check::Absent("stepper-axis"),
                        Check::Text("stepper-sec-primary-heading", "Vertical Stepper"),
                        Check::Visible("stepper-third"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-options"),
                    checks: &[Check::Visible("stepper-axis")],
                },
                Step {
                    input: Input::Click("stepper-axis"),
                    checks: &[
                        Check::Absent("stepper-axis"),
                        Check::Text("stepper-sec-primary-heading", "Horizontal Stepper"),
                        Check::Visible("stepper-third"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SelectSizesAndToggleDisabled => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("stepper-size"),
                    checks: &[
                        Check::Visible("stepper-size-xsmall"),
                        Check::Visible("stepper-size-small"),
                        Check::Visible("stepper-size-medium"),
                        Check::Visible("stepper-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-size-xsmall"),
                    checks: &[
                        Check::Text("stepper-size", "Size: XSmall"),
                        Check::Absent("stepper-size-xsmall"),
                        Check::Visible("stepper-first"),
                        Check::Visible("stepper-order"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-size"),
                    checks: &[Check::Visible("stepper-size-large")],
                },
                Step {
                    input: Input::Click("stepper-size-large"),
                    checks: &[
                        Check::Text("stepper-size", "Size: Large"),
                        Check::Absent("stepper-size-large"),
                        Check::Visible("stepper-first"),
                        Check::Visible("stepper-center-1"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-size"),
                    checks: &[Check::Visible("stepper-size-medium")],
                },
                Step {
                    input: Input::Click("stepper-size-medium"),
                    checks: &[
                        Check::Text("stepper-size", "Size: Medium"),
                        Check::Absent("stepper-size-medium"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-options"),
                    checks: &[Check::Visible("stepper-disabled")],
                },
                Step {
                    input: Input::Click("stepper-disabled"),
                    checks: &[
                        Check::Absent("stepper-disabled"),
                        Check::Visible("stepper-first"),
                    ],
                },
                Step {
                    input: Input::Click("stepper-options"),
                    checks: &[Check::Visible("stepper-disabled")],
                },
                Step {
                    input: Input::Click("stepper-disabled"),
                    checks: &[
                        Check::Absent("stepper-disabled"),
                        Check::Visible("stepper-first"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesSteppers => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("stepper-size", "Size: Medium"),
                        Check::Visible("stepper-sec-primary-frame"),
                        Check::Visible("stepper-sec-icons-frame"),
                        Check::Visible("stepper-sec-vertical-frame"),
                        Check::Visible("stepper-sec-center-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("stepper-size", "Size: Medium"),
                        Check::Visible("stepper-sec-primary-frame"),
                        Check::Visible("stepper-sec-icons-frame"),
                        Check::Visible("stepper-sec-vertical-frame"),
                        Check::Visible("stepper-sec-center-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
