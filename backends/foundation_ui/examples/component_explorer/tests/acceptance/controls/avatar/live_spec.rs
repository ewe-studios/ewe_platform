//! Shared `Avatar` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveAvatarSpec, Step},
    live_protocol::{Check, Input, LiveAvatarPanel},
};

/// Enumerate shared live acceptance scenarios for the `Avatar` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndPortraits,
    SelectExtraSmallAndSmallSizes,
    SelectLargeAndReturnToMedium,
    ToggleSizeMenuAndTheme,
}

/// Execute one shared `Avatar` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveAvatarPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveAvatarSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndPortraits => {
            spec.verify_all(&[
                Check::Text("avatar-current-size", "Size: Medium"),
                Check::Absent("avatar-size-xsmall"),
                Check::Text("avatar-image-heading", "Image"),
                Check::Visible("avatar-jason"),
                Check::Visible("avatar-anonymous"),
                Check::Text("avatar-fallback-heading", "Fallback"),
                Check::Text("avatar-initials", "JL"),
                Check::Visible("avatar-user"),
                Check::Visible("avatar-building"),
                Check::Text("avatar-group-heading", "Group"),
                Check::Visible("avatar-default-1"),
                Check::Visible("avatar-default-3"),
                Check::Absent("avatar-default-4"),
                Check::Visible("avatar-limited-1"),
                Check::Visible("avatar-limited-5"),
                Check::Absent("avatar-limited-6"),
                Check::Visible("avatar-ellipsis"),
                Check::Text("avatar-shape-heading", "Custom shape"),
                Check::Visible("avatar-shape"),
                Check::Text("avatar-style-heading", "Custom style"),
                Check::Visible("avatar-style"),
            ])
            .await;
        }
        Scenario::SelectExtraSmallAndSmallSizes => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("avatar-current-size"),
                    checks: &[
                        Check::Visible("avatar-size-xsmall"),
                        Check::Visible("avatar-size-small"),
                        Check::Visible("avatar-size-medium"),
                        Check::Visible("avatar-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("avatar-size-xsmall"),
                    checks: &[
                        Check::Absent("avatar-size-xsmall"),
                        Check::Text("avatar-current-size", "Size: XSmall"),
                        Check::Visible("avatar-jason"),
                        Check::Text("avatar-initials", "JL"),
                    ],
                },
                Step {
                    input: Input::Click("avatar-current-size"),
                    checks: &[Check::Visible("avatar-size-small")],
                },
                Step {
                    input: Input::Click("avatar-size-small"),
                    checks: &[
                        Check::Absent("avatar-size-small"),
                        Check::Text("avatar-current-size", "Size: Small"),
                        Check::Visible("avatar-jason"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SelectLargeAndReturnToMedium => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("avatar-current-size"),
                    checks: &[Check::Visible("avatar-size-large")],
                },
                Step {
                    input: Input::Click("avatar-size-large"),
                    checks: &[
                        Check::Absent("avatar-size-large"),
                        Check::Text("avatar-current-size", "Size: Large"),
                        Check::Visible("avatar-jason"),
                        Check::Visible("avatar-shape"),
                        Check::Visible("avatar-style"),
                    ],
                },
                Step {
                    input: Input::Click("avatar-current-size"),
                    checks: &[Check::Visible("avatar-size-medium")],
                },
                Step {
                    input: Input::Click("avatar-size-medium"),
                    checks: &[
                        Check::Absent("avatar-size-medium"),
                        Check::Text("avatar-current-size", "Size: Medium"),
                        Check::Visible("avatar-jason"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ToggleSizeMenuAndTheme => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("avatar-current-size"),
                    checks: &[Check::Visible("avatar-size-medium")],
                },
                Step {
                    input: Input::Click("avatar-current-size"),
                    checks: &[Check::Absent("avatar-size-medium")],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("avatar-jason"),
                        Check::Text("avatar-initials", "JL"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("avatar-jason"),
                        Check::Text("avatar-initials", "JL"),
                    ],
                },
            ])
            .await;
        }
    }
}
