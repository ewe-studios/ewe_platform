//! Shared `LiveRegion` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveLiveRegionSpec, Step},
    live_protocol::{Check, Input, LiveLiveRegionPanel},
};

/// Enumerate shared live acceptance scenarios for the `LiveRegion` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialPoliteAndAssertiveSectionsRender,
    PoliteSaveIncrementsAnnouncementCount,
    AssertiveFailureAnnouncesAndClearsSilentlyOnSave,
    ThemeTogglePreservesLiveRegions,
}

/// Execute one shared `LiveRegion` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveLiveRegionPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveLiveRegionSpec::new(driver);
    match scenario {
        Scenario::InitialPoliteAndAssertiveSectionsRender => {
            spec.verify_all(&[
                Check::Text("live-region-polite-heading", "Polite"),
                Check::Visible("live-region-polite-frame"),
                Check::Text("live-region-save", "Save"),
                Check::Text("live-region-save-status", "Not saved"),
                Check::Text("live-region-assertive-heading", "Assertive"),
                Check::Visible("live-region-assertive-frame"),
                Check::Text("live-region-fail", "Fail Save"),
                Check::Text("live-region-error-status", ""),
            ])
            .await;
        }
        Scenario::PoliteSaveIncrementsAnnouncementCount => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("live-region-save"),
                    checks: &[
                        Check::Text("live-region-save-status", "Saved 1 time"),
                        Check::Text("live-region-error-status", ""),
                    ],
                },
                Step {
                    input: Input::Click("live-region-save"),
                    checks: &[
                        Check::Text("live-region-save-status", "Saved 2 times"),
                        Check::Text("live-region-error-status", ""),
                    ],
                },
            ])
            .await;
        }
        Scenario::AssertiveFailureAnnouncesAndClearsSilentlyOnSave => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("live-region-fail"),
                    checks: &[
                        Check::Text("live-region-save-status", "Not saved"),
                        Check::Text("live-region-error-status", "Could not save: disk full"),
                    ],
                },
                Step {
                    input: Input::Click("live-region-save"),
                    checks: &[
                        Check::Text("live-region-save-status", "Saved 1 time"),
                        Check::Text("live-region-error-status", ""),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesLiveRegions => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("live-region-save"),
                    checks: &[Check::Text("live-region-save-status", "Saved 1 time")],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("live-region-polite-frame"),
                        Check::Text("live-region-save-status", "Saved 1 time"),
                        Check::Visible("live-region-assertive-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("live-region-polite-frame"),
                        Check::Text("live-region-save-status", "Saved 1 time"),
                        Check::Visible("live-region-assertive-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
