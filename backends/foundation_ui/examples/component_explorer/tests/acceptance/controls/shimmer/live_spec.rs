//! Shared `Shimmer` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveShimmerSpec, Step},
    live_protocol::{Check, Input, LiveShimmerPanel},
};

/// Enumerate shared live acceptance scenarios for the `Shimmer` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndLabelsRender,
    ReplayButtonTriggersOneShotPlayback,
    ThemeTogglePreservesShimmerSections,
}

/// Execute one shared `Shimmer` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveShimmerPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveShimmerSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndLabelsRender => {
            spec.verify_all(&[
                Check::Text("shimmer-default-heading", "Default"),
                Check::Visible("shimmer-default-frame"),
                Check::Text("shimmer-default-0", "Thinking…"),
                Check::Text("shimmer-default-1", "Searching the current project…"),
                Check::Text("shimmer-color-heading", "Color"),
                Check::Visible("shimmer-color-frame"),
                Check::Text("shimmer-color-0", "Automatic theme-aware highlight"),
                Check::Text("shimmer-color-1", "Primary highlight"),
                Check::Text("shimmer-color-2", "Success highlight"),
                Check::Text("shimmer-duration-heading", "Duration"),
                Check::Text("shimmer-duration-0", "Quick sweep · 1 second"),
                Check::Text("shimmer-duration-2", "Relaxed sweep · 4 seconds"),
                Check::Text("shimmer-spread-heading", "Spread"),
                Check::Text("shimmer-spread-0", "Narrow highlight · 0.12"),
                Check::Text("shimmer-spread-3", "Fixed highlight · 48px"),
                Check::Text("shimmer-direction-heading", "Direction"),
                Check::Text("shimmer-direction-0", "Forward · left to right"),
                Check::Text("shimmer-direction-1", "Reverse · right to left"),
                Check::Text("shimmer-play-once-heading", "Play once"),
                Check::Text(
                    "shimmer-play-once-label",
                    "A single sweep completes and then stops",
                ),
                Check::Text("shimmer-replay", "Replay"),
                Check::Text("shimmer-reusable-heading", "Reusable style"),
                Check::Text("shimmer-reusable-0", "Analyzing source files…"),
                Check::Text("shimmer-typography-heading", "Typography and wrapping"),
                Check::Text("shimmer-typography-compact", "Compact supporting status"),
                Check::Text("shimmer-typography-prominent", "Prominent status"),
                Check::Text("shimmer-marker-heading", "Marker"),
                Check::Text("shimmer-marker-text", "Generating an answer…"),
                Check::Text("shimmer-attachment-heading", "Attachment"),
                Check::Text("shimmer-attachment-title", "meeting-transcript.pdf"),
                Check::Text(
                    "shimmer-attachment-subtitle",
                    "Extracting key discussion points",
                ),
            ])
            .await;
        }
        Scenario::ReplayButtonTriggersOneShotPlayback => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("shimmer-replay"),
                    checks: &[
                        Check::Visible("shimmer-play-once-frame"),
                        Check::Text(
                            "shimmer-play-once-label",
                            "A single sweep completes and then stops",
                        ),
                        Check::Text("shimmer-replay", "Replay"),
                    ],
                },
                Step {
                    input: Input::Click("shimmer-replay"),
                    checks: &[
                        Check::Visible("shimmer-play-once-frame"),
                        Check::Text(
                            "shimmer-play-once-label",
                            "A single sweep completes and then stops",
                        ),
                        Check::Text("shimmer-replay", "Replay"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesShimmerSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("shimmer-default-frame"),
                        Check::Visible("shimmer-default-0"),
                        Check::Visible("shimmer-color-frame"),
                        Check::Visible("shimmer-play-once-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("shimmer-default-frame"),
                        Check::Visible("shimmer-default-0"),
                        Check::Visible("shimmer-color-frame"),
                        Check::Visible("shimmer-play-once-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
