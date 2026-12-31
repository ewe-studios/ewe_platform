//! Shared `Progress` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveProgressSpec, Step},
    live_protocol::{Check, Input, LiveProgressPanel},
};

/// Enumerate shared live acceptance scenarios for the `Progress` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    ValueMenuUpdatesBothDisplays,
    SizeMenuUpdatesToolbarLabel,
    LoadingOptionTogglesIndeterminateState,
    ThemeTogglePreservesGallery,
}

/// Execute one shared `Progress` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveProgressPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveProgressSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Text("progress-size-menu", "Size: Medium"),
                Check::Text("progress-value-menu", "Value: 25%"),
                Check::Text("progress-options-menu", "Options"),
                Check::Visible("progress-play"),
                Check::Absent("progress-xsmall"),
                Check::Absent("progress-value-0"),
                Check::Absent("progress-loading"),
                Check::Text("progress-heading-upload", "Upload"),
                Check::Text(
                    "progress-caption-upload",
                    "Pair progress with a clear label, value, and status.",
                ),
                Check::Visible("progress-frame-upload"),
                Check::Visible("progress-upload-card"),
                Check::Text("progress-upload", "Uploading design-assets.zip"),
                Check::Text("progress-upload-value", "25%"),
                Check::Visible("progress-bar"),
                Check::Absent("progress-sweep"),
                Check::Text("progress-transfer", "24.8 MB of 96 MB"),
                Check::Text("progress-estimate", "About 1 min left"),
                Check::Text("progress-heading-circular", "Circular"),
                Check::Text(
                    "progress-caption-circular",
                    "Use a compact radial indicator for focused tasks.",
                ),
                Check::Visible("progress-frame-circular"),
                Check::Visible("progress-circular-card"),
                Check::Visible("progress-ring"),
                Check::Absent("progress-spinner"),
                Check::Text("progress-radial", "25%"),
                Check::Text("progress-analysis", "Analyzing project"),
                Check::Text(
                    "progress-description",
                    "Scanning components and dependencies.",
                ),
            ])
            .await;
        }
        Scenario::ValueMenuUpdatesBothDisplays => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("progress-value-menu"),
                    checks: &[
                        Check::Visible("progress-value-0"),
                        Check::Visible("progress-value-25"),
                        Check::Visible("progress-value-75"),
                        Check::Visible("progress-value-100"),
                    ],
                },
                Step {
                    input: Input::Click("progress-value-75"),
                    checks: &[
                        Check::Absent("progress-value-75"),
                        Check::Text("progress-value-menu", "Value: 75%"),
                        Check::Text("progress-upload-value", "75%"),
                        Check::Text("progress-radial", "75%"),
                    ],
                },
                Step {
                    input: Input::Click("progress-value-menu"),
                    checks: &[Check::Visible("progress-value-100")],
                },
                Step {
                    input: Input::Click("progress-value-100"),
                    checks: &[
                        Check::Absent("progress-value-100"),
                        Check::Text("progress-value-menu", "Value: 100%"),
                        Check::Text("progress-upload-value", "100%"),
                        Check::Text("progress-radial", "100%"),
                    ],
                },
                Step {
                    input: Input::Click("progress-value-menu"),
                    checks: &[Check::Visible("progress-value-0")],
                },
                Step {
                    input: Input::Click("progress-value-0"),
                    checks: &[
                        Check::Absent("progress-value-0"),
                        Check::Text("progress-value-menu", "Value: 0%"),
                        Check::Text("progress-upload-value", "0%"),
                        Check::Text("progress-radial", "0%"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SizeMenuUpdatesToolbarLabel => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("progress-size-menu"),
                    checks: &[
                        Check::Visible("progress-xsmall"),
                        Check::Visible("progress-small"),
                        Check::Visible("progress-medium"),
                        Check::Visible("progress-large"),
                    ],
                },
                Step {
                    input: Input::Click("progress-xsmall"),
                    checks: &[
                        Check::Absent("progress-xsmall"),
                        Check::Text("progress-size-menu", "Size: XSmall"),
                        Check::Text("progress-upload-value", "25%"),
                        Check::Text("progress-radial", "25%"),
                    ],
                },
                Step {
                    input: Input::Click("progress-size-menu"),
                    checks: &[Check::Visible("progress-large")],
                },
                Step {
                    input: Input::Click("progress-large"),
                    checks: &[
                        Check::Absent("progress-large"),
                        Check::Text("progress-size-menu", "Size: Large"),
                        Check::Text("progress-upload-value", "25%"),
                        Check::Text("progress-radial", "25%"),
                    ],
                },
                Step {
                    input: Input::Click("progress-size-menu"),
                    checks: &[Check::Visible("progress-medium")],
                },
                Step {
                    input: Input::Click("progress-medium"),
                    checks: &[
                        Check::Absent("progress-medium"),
                        Check::Text("progress-size-menu", "Size: Medium"),
                    ],
                },
            ])
            .await;
        }
        Scenario::LoadingOptionTogglesIndeterminateState => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("progress-options-menu"),
                    checks: &[Check::Visible("progress-loading")],
                },
                Step {
                    input: Input::Click("progress-loading"),
                    checks: &[
                        Check::Absent("progress-loading"),
                        Check::Visible("progress-sweep"),
                        Check::Absent("progress-bar"),
                        Check::Text("progress-estimate", "Calculating…"),
                        Check::Visible("progress-spinner"),
                        Check::Absent("progress-ring"),
                        Check::Absent("progress-radial"),
                        Check::Text("progress-description", "Preparing analysis…"),
                    ],
                },
                Step {
                    input: Input::Click("progress-options-menu"),
                    checks: &[Check::Visible("progress-loading")],
                },
                Step {
                    input: Input::Click("progress-loading"),
                    checks: &[
                        Check::Absent("progress-loading"),
                        Check::Visible("progress-bar"),
                        Check::Absent("progress-sweep"),
                        Check::Text("progress-estimate", "About 1 min left"),
                        Check::Visible("progress-ring"),
                        Check::Absent("progress-spinner"),
                        Check::Text("progress-radial", "25%"),
                        Check::Text(
                            "progress-description",
                            "Scanning components and dependencies.",
                        ),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesGallery => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("progress-heading-upload", "Upload"),
                        Check::Text("progress-upload-value", "25%"),
                        Check::Visible("progress-bar"),
                        Check::Text("progress-heading-circular", "Circular"),
                        Check::Text("progress-radial", "25%"),
                        Check::Visible("progress-ring"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("progress-heading-upload", "Upload"),
                        Check::Text("progress-upload-value", "25%"),
                        Check::Text("progress-radial", "25%"),
                    ],
                },
            ])
            .await;
        }
    }
}
