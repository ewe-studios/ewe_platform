//! Shared `Rating` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveRatingSpec, Step},
    live_protocol::{Check, Input, LiveRatingPanel},
};

/// Enumerate shared live acceptance scenarios for the `Rating` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndScoresRender,
    SelectingDefaultStarUpdatesDefaultAndColor,
    SelectingFilledStarLowersRating,
    SelectingColorStarUpdatesOnlyColor,
    DisabledRatingRejectsSelection,
    SizeMenuSwitchesSizeAndKeepsScores,
    ThemeTogglePreservesRatingSections,
}

/// Execute one shared `Rating` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveRatingPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveRatingSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndScoresRender => {
            spec.verify_all(&[
                Check::Text("rating-size", "Size: Medium"),
                Check::Text("rating-stars-title", "Default"),
                Check::Text(
                    "rating-stars-description",
                    "Select a value directly from the rating.",
                ),
                Check::Visible("rating-stars-frame"),
                Check::Checked("rating-stars-1", true),
                Check::Checked("rating-stars-2", true),
                Check::Checked("rating-stars-3", true),
                Check::Checked("rating-stars-4", false),
                Check::Checked("rating-stars-5", false),
                Check::Text("rating-disabled-title", "Disabled"),
                Check::Visible("rating-disabled-frame"),
                Check::Checked("rating-disabled-1", true),
                Check::Checked("rating-disabled-2", true),
                Check::Checked("rating-disabled-3", false),
                Check::Disabled("rating-disabled-5"),
                Check::Text("rating-green-title", "Color"),
                Check::Visible("rating-green-frame"),
                Check::Checked("rating-green-1", true),
                Check::Checked("rating-green-2", true),
                Check::Checked("rating-green-3", true),
                Check::Checked("rating-green-4", false),
                Check::Checked("rating-green-5", false),
                Check::Text("rating-changes", "Rating changes: 0"),
                Check::Absent("rating-size-large"),
            ])
            .await;
        }
        Scenario::SelectingDefaultStarUpdatesDefaultAndColor => {
            spec.run_steps(&[Step {
                input: Input::Tap("rating-stars-4"),
                checks: &[
                    Check::Checked("rating-stars-4", true),
                    Check::Checked("rating-stars-5", false),
                    Check::Checked("rating-green-4", true),
                    Check::Checked("rating-green-5", false),
                    Check::Text("rating-changes", "Rating changes: 1"),
                ],
            }])
            .await;
        }
        Scenario::SelectingFilledStarLowersRating => {
            spec.run_steps(&[Step {
                input: Input::Tap("rating-stars-3"),
                checks: &[
                    Check::Checked("rating-stars-2", true),
                    Check::Checked("rating-stars-3", false),
                    Check::Checked("rating-green-2", true),
                    Check::Checked("rating-green-3", false),
                    Check::Text("rating-changes", "Rating changes: 1"),
                ],
            }])
            .await;
        }
        Scenario::SelectingColorStarUpdatesOnlyColor => {
            spec.run_steps(&[Step {
                input: Input::Tap("rating-green-5"),
                checks: &[
                    Check::Checked("rating-green-5", true),
                    Check::Checked("rating-stars-3", true),
                    Check::Checked("rating-stars-4", false),
                    Check::Checked("rating-disabled-2", true),
                    Check::Text("rating-changes", "Rating changes: 1"),
                ],
            }])
            .await;
        }
        Scenario::DisabledRatingRejectsSelection => {
            spec.run_steps(&[Step {
                input: Input::TryTapDisabled("rating-disabled-5"),
                checks: &[
                    Check::Disabled("rating-disabled-5"),
                    Check::Checked("rating-disabled-2", true),
                    Check::Checked("rating-disabled-3", false),
                    Check::Checked("rating-disabled-5", false),
                    Check::Text("rating-changes", "Rating changes: 0"),
                ],
            }])
            .await;
        }
        Scenario::SizeMenuSwitchesSizeAndKeepsScores => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("rating-size"),
                    checks: &[
                        Check::Visible("rating-size-extra-small"),
                        Check::Visible("rating-size-small"),
                        Check::Visible("rating-size-medium"),
                        Check::Visible("rating-size-large"),
                    ],
                },
                Step {
                    input: Input::Tap("rating-size-large"),
                    checks: &[
                        Check::Text("rating-size", "Size: Large"),
                        Check::Absent("rating-size-large"),
                        Check::Checked("rating-stars-3", true),
                        Check::Checked("rating-stars-4", false),
                        Check::Checked("rating-green-3", true),
                        Check::Checked("rating-disabled-2", true),
                        Check::Text("rating-changes", "Rating changes: 0"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesRatingSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("rating-stars-title", "Default"),
                        Check::Visible("rating-stars-frame"),
                        Check::Visible("rating-disabled-frame"),
                        Check::Visible("rating-green-frame"),
                        Check::Checked("rating-stars-3", true),
                        Check::Text("rating-changes", "Rating changes: 0"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("rating-stars-title", "Default"),
                        Check::Visible("rating-stars-frame"),
                        Check::Checked("rating-stars-3", true),
                    ],
                },
            ])
            .await;
        }
    }
}
