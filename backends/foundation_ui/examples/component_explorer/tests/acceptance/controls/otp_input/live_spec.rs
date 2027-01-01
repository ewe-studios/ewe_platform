//! Shared `OtpInput` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveOtpInputSpec, Step},
    live_protocol::{Check, Input, LiveOtpInputPanel},
};

/// Enumerate shared live acceptance scenarios for the `OtpInput` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndMasksRender,
    OptionsMenuTogglesMaskingAcrossRows,
    TypingDigitsCompletesDefaultCodeAndBackspaceEdits,
    DisabledOtpRowRejectsInteraction,
    SizeMenuSwitchesSizeAndPreservesValues,
    ThemeTogglePreservesOtpSections,
}

/// Execute one shared `OtpInput` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveOtpInputPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveOtpInputSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndMasksRender => {
            spec.verify_all(&[
                Check::Text("otp-input-size", "Size: Medium"),
                Check::Text("otp-input-options", "Options"),
                Check::Absent("otp-input-size-large"),
                Check::Absent("otp-input-option-masked"),
                Check::Absent("otp-input-completed"),
                Check::Text("otp-input-default-heading", "Default"),
                Check::Text(
                    "otp-input-default-description",
                    "Six cells with masking and value updates.",
                ),
                Check::Visible("otp-input-default-frame"),
                Check::Visible("otp-input-code-cell-1"),
                Check::Absent("otp-input-code-cell-1-mask"),
                Check::Absent("otp-input-code-cell-1-digit"),
                Check::Text("otp-input-grouping-heading", "Grouping"),
                Check::Visible("otp-input-grouping-frame"),
                Check::Visible("otp-input-single-cell-1-mask"),
                Check::Visible("otp-input-pairs-cell-1-mask"),
                Check::Text("otp-input-custom-heading", "Custom size"),
                Check::Visible("otp-input-custom-frame"),
                Check::Visible("otp-input-custom-cell-1-mask"),
                Check::Text("otp-input-disabled-heading", "Disabled"),
                Check::Visible("otp-input-disabled-frame"),
                Check::Disabled("otp-input-locked-cell-1"),
                Check::Visible("otp-input-locked-cell-1-mask"),
            ])
            .await;
        }
        Scenario::OptionsMenuTogglesMaskingAcrossRows => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("otp-input-options"),
                    checks: &[Check::Visible("otp-input-option-masked")],
                },
                Step {
                    input: Input::Tap("otp-input-option-masked"),
                    checks: &[
                        Check::Absent("otp-input-option-masked"),
                        Check::Absent("otp-input-single-cell-1-mask"),
                        Check::Text("otp-input-single-cell-1-digit", "1"),
                        Check::Text("otp-input-single-cell-6-digit", "6"),
                        Check::Text("otp-input-pairs-cell-1-digit", "0"),
                        Check::Text("otp-input-custom-cell-1-digit", "6"),
                        Check::Text("otp-input-locked-cell-1-digit", "1"),
                    ],
                },
                Step {
                    input: Input::Tap("otp-input-options"),
                    checks: &[Check::Visible("otp-input-option-masked")],
                },
                Step {
                    input: Input::Tap("otp-input-option-masked"),
                    checks: &[
                        Check::Absent("otp-input-option-masked"),
                        Check::Absent("otp-input-single-cell-1-digit"),
                        Check::Visible("otp-input-single-cell-1-mask"),
                        Check::Visible("otp-input-custom-cell-1-mask"),
                        Check::Visible("otp-input-locked-cell-1-mask"),
                    ],
                },
            ])
            .await;
        }
        Scenario::TypingDigitsCompletesDefaultCodeAndBackspaceEdits => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("otp-input-options"),
                    checks: &[Check::Visible("otp-input-option-masked")],
                },
                Step {
                    input: Input::Tap("otp-input-option-masked"),
                    checks: &[Check::Absent("otp-input-option-masked")],
                },
                Step {
                    input: Input::Tap("otp-input-code-cell-1"),
                    checks: &[Check::Visible("otp-input-code-cell-1")],
                },
                Step {
                    input: Input::TypeDigits("otp-input-code", "012345"),
                    checks: &[
                        Check::Text("otp-input-code-cell-1-digit", "0"),
                        Check::Text("otp-input-code-cell-6-digit", "5"),
                        Check::Text("otp-input-completed", "Value: 012345"),
                    ],
                },
                Step {
                    input: Input::Backspace("otp-input-code"),
                    checks: &[
                        Check::Text("otp-input-code-cell-5-digit", "4"),
                        Check::Absent("otp-input-code-cell-6-digit"),
                        Check::Text("otp-input-completed", "Value: 012345"),
                    ],
                },
            ])
            .await;
        }
        Scenario::DisabledOtpRowRejectsInteraction => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("otp-input-options"),
                    checks: &[Check::Visible("otp-input-option-masked")],
                },
                Step {
                    input: Input::Tap("otp-input-option-masked"),
                    checks: &[Check::Absent("otp-input-option-masked")],
                },
                Step {
                    input: Input::TryTapDisabled("otp-input-locked-cell-1"),
                    checks: &[
                        Check::Disabled("otp-input-locked-cell-1"),
                        Check::Text("otp-input-locked-cell-1-digit", "1"),
                        Check::Text("otp-input-locked-cell-6-digit", "6"),
                        Check::Absent("otp-input-completed"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SizeMenuSwitchesSizeAndPreservesValues => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("otp-input-size"),
                    checks: &[
                        Check::Visible("otp-input-size-xsmall"),
                        Check::Visible("otp-input-size-small"),
                        Check::Visible("otp-input-size-medium"),
                        Check::Visible("otp-input-size-large"),
                    ],
                },
                Step {
                    input: Input::Tap("otp-input-size-large"),
                    checks: &[
                        Check::Text("otp-input-size", "Size: Large"),
                        Check::Absent("otp-input-size-large"),
                        Check::Visible("otp-input-single-cell-1-mask"),
                        Check::Visible("otp-input-custom-cell-1-mask"),
                        Check::Visible("otp-input-locked-cell-1-mask"),
                    ],
                },
                Step {
                    input: Input::Tap("otp-input-size"),
                    checks: &[Check::Visible("otp-input-size-small")],
                },
                Step {
                    input: Input::Tap("otp-input-size-small"),
                    checks: &[
                        Check::Text("otp-input-size", "Size: Small"),
                        Check::Absent("otp-input-size-small"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesOtpSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("otp-input-default-heading", "Default"),
                        Check::Visible("otp-input-default-frame"),
                        Check::Visible("otp-input-grouping-frame"),
                        Check::Visible("otp-input-custom-frame"),
                        Check::Visible("otp-input-disabled-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("otp-input-default-heading", "Default"),
                        Check::Visible("otp-input-default-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
