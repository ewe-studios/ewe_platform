//! Shared `TimeField` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveTimeFieldSpec, Step},
    live_protocol::{Check, Input, LiveTimeFieldPanel},
};

/// Enumerate shared live acceptance scenarios for the `TimeField` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    SizeMenuUpdatesAllSectionsAndCloses,
    DisabledGuardAndInvalidAvailability,
    ThemeTogglePreservesTimeFields,
}

/// Execute one shared `TimeField` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveTimeFieldPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveTimeFieldSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Text("time-field-size", "Size: Medium"),
                Check::Absent("time-field-size-choices"),
                Check::Text("time-field-default-heading", "Default"),
                Check::Visible("time-field-default-frame"),
                Check::Text("time-field-default-hour", "09"),
                Check::Text("time-field-default-minute", "30"),
                Check::Text("time-field-default-value", "Value: 09:30:00"),
                Check::Enabled("time-field-default-hour", true),
                Check::Enabled("time-field-default-minute", true),
                Check::Text("time-field-seconds-heading", "With seconds"),
                Check::Visible("time-field-seconds-frame"),
                Check::Text("time-field-seconds-hour", "09"),
                Check::Text("time-field-seconds-minute", "30"),
                Check::Text("time-field-seconds-second", "00"),
                Check::Text("time-field-twelve-heading", "12-hour clock"),
                Check::Visible("time-field-twelve-frame"),
                Check::Text("time-field-twelve-hour", "09"),
                Check::Text("time-field-twelve-minute", "30"),
                Check::Text("time-field-twelve-period", "AM"),
                Check::Text("time-field-disabled-heading", "Disabled"),
                Check::Absent("time-field-disabled-description"),
                Check::Visible("time-field-disabled-frame"),
                Check::Text("time-field-disabled-hour", "09"),
                Check::Text("time-field-disabled-minute", "30"),
                Check::Text("time-field-invalid-heading", "Invalid"),
                Check::Visible("time-field-invalid-frame"),
                Check::Text("time-field-invalid-hour", "09"),
                Check::Text("time-field-invalid-minute", "30"),
            ])
            .await;
        }
        Scenario::SizeMenuUpdatesAllSectionsAndCloses => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("time-field-size"),
                    checks: &[
                        Check::Visible("time-field-size-choices"),
                        Check::Visible("time-field-size-xsmall"),
                        Check::Visible("time-field-size-small"),
                        Check::Visible("time-field-size-medium"),
                        Check::Visible("time-field-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("time-field-size-xsmall"),
                    checks: &[
                        Check::Absent("time-field-size-choices"),
                        Check::Text("time-field-size", "Size: XSmall"),
                        Check::Text("time-field-default-value", "Value: 09:30:00"),
                    ],
                },
                Step {
                    input: Input::Click("time-field-size"),
                    checks: &[Check::Visible("time-field-size-choices")],
                },
                Step {
                    input: Input::Click("time-field-size-small"),
                    checks: &[
                        Check::Absent("time-field-size-choices"),
                        Check::Text("time-field-size", "Size: Small"),
                    ],
                },
                Step {
                    input: Input::Click("time-field-size"),
                    checks: &[Check::Visible("time-field-size-choices")],
                },
                Step {
                    input: Input::Click("time-field-size-large"),
                    checks: &[
                        Check::Absent("time-field-size-choices"),
                        Check::Text("time-field-size", "Size: Large"),
                    ],
                },
                Step {
                    input: Input::Click("time-field-size"),
                    checks: &[Check::Visible("time-field-size-choices")],
                },
                Step {
                    input: Input::Click("time-field-size-medium"),
                    checks: &[
                        Check::Absent("time-field-size-choices"),
                        Check::Text("time-field-size", "Size: Medium"),
                        Check::Text("time-field-default-hour", "09"),
                        Check::Text("time-field-default-minute", "30"),
                        Check::Text("time-field-seconds-second", "00"),
                        Check::Text("time-field-twelve-period", "AM"),
                    ],
                },
            ])
            .await;
        }
        Scenario::DisabledGuardAndInvalidAvailability => {
            spec.verify_all(&[
                Check::Visible("time-field-disabled-frame"),
                Check::Enabled("time-field-disabled-hour", false),
                Check::Enabled("time-field-disabled-minute", false),
                Check::Text("time-field-disabled-hour", "09"),
                Check::Text("time-field-disabled-minute", "30"),
                Check::Visible("time-field-invalid-frame"),
                Check::Enabled("time-field-invalid-hour", true),
                Check::Enabled("time-field-invalid-minute", true),
                Check::Text("time-field-invalid-hour", "09"),
                Check::Text("time-field-invalid-minute", "30"),
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesTimeFields => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("time-field-default-frame"),
                        Check::Text("time-field-default-value", "Value: 09:30:00"),
                        Check::Visible("time-field-seconds-frame"),
                        Check::Visible("time-field-twelve-frame"),
                        Check::Text("time-field-twelve-period", "AM"),
                        Check::Visible("time-field-disabled-frame"),
                        Check::Visible("time-field-invalid-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("time-field-default-frame"),
                        Check::Text("time-field-default-value", "Value: 09:30:00"),
                        Check::Visible("time-field-seconds-frame"),
                        Check::Visible("time-field-twelve-frame"),
                        Check::Text("time-field-twelve-period", "AM"),
                        Check::Visible("time-field-disabled-frame"),
                        Check::Visible("time-field-invalid-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
