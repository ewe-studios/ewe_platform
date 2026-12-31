//! Shared `Spinner` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveSpinnerSpec, Step},
    live_protocol::{Check, Input, LiveSpinnerPanel},
};

/// Enumerate shared live acceptance scenarios for the `Spinner` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    SelectXSmallAndSmallSizes,
    SelectLargeAndRestoreMedium,
    ThemeTogglePreservesSpinners,
}

/// Execute one shared `Spinner` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveSpinnerPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveSpinnerSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Text("spinner-size", "Size: Medium"),
                Check::Absent("spinner-size-xsmall"),
                Check::Absent("spinner-size-small"),
                Check::Absent("spinner-size-medium"),
                Check::Absent("spinner-size-large"),
                Check::Text("spinner-default-heading", "Default"),
                Check::Text(
                    "spinner-default-description",
                    "An indeterminate loading indicator.",
                ),
                Check::Visible("spinner-default-frame"),
                Check::Visible("spinner-default-0"),
                Check::Text("spinner-color-heading", "Color"),
                Check::Text(
                    "spinner-color-description",
                    "Use a color that suits the surrounding status.",
                ),
                Check::Visible("spinner-color-frame"),
                Check::Visible("spinner-color-0"),
                Check::Visible("spinner-color-1"),
                Check::Text("spinner-custom-size-heading", "Custom size"),
                Check::Text(
                    "spinner-custom-size-description",
                    "A fixed pixel size is also supported.",
                ),
                Check::Visible("spinner-custom-size-frame"),
                Check::Visible("spinner-custom-0"),
                Check::Text("spinner-icon-heading", "Icon"),
                Check::Text(
                    "spinner-icon-description",
                    "Replace the default spinner glyph.",
                ),
                Check::Visible("spinner-icon-frame"),
                Check::Visible("spinner-icon-0"),
                Check::Visible("spinner-icon-1"),
                Check::Text("spinner-easing-heading", "Easing"),
                Check::Text(
                    "spinner-easing-description",
                    "Customize the rotation timing curve.",
                ),
                Check::Visible("spinner-easing-frame"),
                Check::Visible("spinner-easing-0"),
                Check::Visible("spinner-easing-1"),
                Check::Visible("spinner-easing-2"),
            ])
            .await;
        }
        Scenario::SelectXSmallAndSmallSizes => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("spinner-size"),
                    checks: &[
                        Check::Visible("spinner-size-xsmall"),
                        Check::Visible("spinner-size-small"),
                        Check::Visible("spinner-size-medium"),
                        Check::Visible("spinner-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("spinner-size-xsmall"),
                    checks: &[
                        Check::Text("spinner-size", "Size: XSmall"),
                        Check::Absent("spinner-size-xsmall"),
                        Check::Visible("spinner-default-0"),
                        Check::Visible("spinner-color-0"),
                        Check::Visible("spinner-custom-0"),
                    ],
                },
                Step {
                    input: Input::Click("spinner-size"),
                    checks: &[Check::Visible("spinner-size-small")],
                },
                Step {
                    input: Input::Click("spinner-size-small"),
                    checks: &[
                        Check::Text("spinner-size", "Size: Small"),
                        Check::Absent("spinner-size-small"),
                        Check::Visible("spinner-default-0"),
                        Check::Visible("spinner-icon-0"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SelectLargeAndRestoreMedium => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("spinner-size"),
                    checks: &[Check::Visible("spinner-size-large")],
                },
                Step {
                    input: Input::Click("spinner-size-large"),
                    checks: &[
                        Check::Text("spinner-size", "Size: Large"),
                        Check::Absent("spinner-size-large"),
                        Check::Visible("spinner-default-0"),
                        Check::Visible("spinner-custom-0"),
                        Check::Visible("spinner-easing-0"),
                    ],
                },
                Step {
                    input: Input::Click("spinner-size"),
                    checks: &[Check::Visible("spinner-size-medium")],
                },
                Step {
                    input: Input::Click("spinner-size-medium"),
                    checks: &[
                        Check::Text("spinner-size", "Size: Medium"),
                        Check::Absent("spinner-size-medium"),
                        Check::Visible("spinner-default-0"),
                        Check::Visible("spinner-color-1"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesSpinners => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("spinner-size", "Size: Medium"),
                        Check::Visible("spinner-default-frame"),
                        Check::Visible("spinner-default-0"),
                        Check::Visible("spinner-custom-size-frame"),
                        Check::Visible("spinner-custom-0"),
                        Check::Visible("spinner-easing-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("spinner-size", "Size: Medium"),
                        Check::Visible("spinner-default-frame"),
                        Check::Visible("spinner-default-0"),
                        Check::Visible("spinner-custom-size-frame"),
                        Check::Visible("spinner-custom-0"),
                    ],
                },
            ])
            .await;
        }
    }
}
