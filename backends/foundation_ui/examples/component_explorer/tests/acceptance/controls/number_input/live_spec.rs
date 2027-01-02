//! Shared `NumberInput` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveNumberInputSpec, Step},
    live_protocol::{Check, Input, LiveNumberInputPanel},
};

/// Enumerate shared live acceptance scenarios for the `NumberInput` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    StepDefaultAndDisabledGuard,
    SuffixInfoHelpAndBounds,
    RangeFormattedAndCustomSteps,
    ThemeTogglePreservesNumberInputs,
}

/// Execute one shared `NumberInput` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveNumberInputPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveNumberInputSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Text("number-input-default-heading", "Default"),
                Check::Visible("number-input-default-card"),
                Check::FieldValue("number-input-default", "1"),
                Check::Enabled("number-input-default-decrease", true),
                Check::Enabled("number-input-default-increase", true),
                Check::Text("number-input-disabled-heading", "Disabled"),
                Check::Visible("number-input-disabled-card"),
                Check::FieldValue("number-input-disabled", "100"),
                Check::Enabled("number-input-disabled", false),
                Check::Enabled("number-input-disabled-decrease", false),
                Check::Enabled("number-input-disabled-increase", false),
                Check::Text("number-input-suffix-heading", "Suffix"),
                Check::Visible("number-input-suffix-card"),
                Check::FieldValue("number-input-suffix", ""),
                Check::Visible("number-input-info"),
                Check::Absent("number-input-help"),
                Check::Text("number-input-range-heading", "Range"),
                Check::Visible("number-input-range-card"),
                Check::FieldValue("number-input-range", "10"),
                Check::Enabled("number-input-range-decrease", true),
                Check::Enabled("number-input-range-increase", false),
                Check::Text("number-input-format-heading", "Number format"),
                Check::Visible("number-input-format-card"),
                Check::FieldValue("number-input-format", "1234.56"),
                Check::Text("number-input-custom-heading", "Custom style"),
                Check::Visible("number-input-custom-card"),
                Check::FieldValue("number-input-custom", "0.9"),
            ])
            .await;
        }
        Scenario::StepDefaultAndDisabledGuard => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("number-input-default-decrease"),
                    checks: &[Check::FieldValue("number-input-default", "0")],
                },
                Step {
                    input: Input::Click("number-input-default-decrease"),
                    checks: &[Check::FieldValue("number-input-default", "-1")],
                },
                Step {
                    input: Input::Click("number-input-default-increase"),
                    checks: &[Check::FieldValue("number-input-default", "0")],
                },
                Step {
                    input: Input::Click("number-input-default-increase"),
                    checks: &[
                        Check::FieldValue("number-input-default", "1"),
                        Check::FieldValue("number-input-disabled", "100"),
                        Check::Enabled("number-input-disabled", false),
                        Check::Enabled("number-input-disabled-decrease", false),
                        Check::Enabled("number-input-disabled-increase", false),
                    ],
                },
            ])
            .await;
        }
        Scenario::SuffixInfoHelpAndBounds => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("number-input-info"),
                    checks: &[
                        Check::Visible("number-input-help"),
                        Check::Text(
                            "number-input-help",
                            "Enter digits only. The minimum is zero.",
                        ),
                    ],
                },
                Step {
                    input: Input::Click("number-input-info"),
                    checks: &[Check::Absent("number-input-help")],
                },
                Step {
                    input: Input::Click("number-input-suffix-increase"),
                    checks: &[
                        Check::FieldValue("number-input-suffix", "1"),
                        Check::Enabled("number-input-suffix-decrease", true),
                    ],
                },
                Step {
                    input: Input::Click("number-input-suffix-decrease"),
                    checks: &[
                        Check::FieldValue("number-input-suffix", "0"),
                        Check::Enabled("number-input-suffix-decrease", false),
                    ],
                },
            ])
            .await;
        }
        Scenario::RangeFormattedAndCustomSteps => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("number-input-range-decrease"),
                    checks: &[
                        Check::FieldValue("number-input-range", "9"),
                        Check::Enabled("number-input-range-increase", true),
                    ],
                },
                Step {
                    input: Input::Click("number-input-range-increase"),
                    checks: &[
                        Check::FieldValue("number-input-range", "10"),
                        Check::Enabled("number-input-range-increase", false),
                    ],
                },
                Step {
                    input: Input::Click("number-input-format-increase"),
                    checks: &[Check::FieldValue("number-input-format", "1334.56")],
                },
                Step {
                    input: Input::Click("number-input-format-decrease"),
                    checks: &[Check::FieldValue("number-input-format", "1234.56")],
                },
                Step {
                    input: Input::Click("number-input-custom-increase"),
                    checks: &[Check::FieldValue("number-input-custom", "1.0")],
                },
                Step {
                    input: Input::Click("number-input-custom-increase"),
                    checks: &[Check::FieldValue("number-input-custom", "1.5")],
                },
                Step {
                    input: Input::Click("number-input-custom-decrease"),
                    checks: &[Check::FieldValue("number-input-custom", "1.0")],
                },
                Step {
                    input: Input::Click("number-input-custom-decrease"),
                    checks: &[Check::FieldValue("number-input-custom", "0.9")],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesNumberInputs => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("number-input-default-card"),
                        Check::FieldValue("number-input-default", "1"),
                        Check::Visible("number-input-disabled-card"),
                        Check::Visible("number-input-suffix-card"),
                        Check::Visible("number-input-range-card"),
                        Check::Visible("number-input-format-card"),
                        Check::Visible("number-input-custom-card"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("number-input-default-card"),
                        Check::FieldValue("number-input-default", "1"),
                        Check::Visible("number-input-disabled-card"),
                        Check::Visible("number-input-suffix-card"),
                        Check::Visible("number-input-range-card"),
                        Check::Visible("number-input-format-card"),
                        Check::Visible("number-input-custom-card"),
                    ],
                },
            ])
            .await;
        }
    }
}
