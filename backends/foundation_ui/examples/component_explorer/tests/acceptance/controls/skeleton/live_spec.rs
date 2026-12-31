//! Shared `Skeleton` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveSkeletonSpec, Step},
    live_protocol::{Check, Input, LiveSkeletonPanel},
};

/// Enumerate shared live acceptance scenarios for the `Skeleton` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialTextAndCardSectionsRender,
    SkeletonShapesRemainNonInteractive,
    ThemeTogglePreservesSkeletonPlaceholders,
}

/// Execute one shared `Skeleton` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveSkeletonPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveSkeletonSpec::new(driver);
    match scenario {
        Scenario::InitialTextAndCardSectionsRender => {
            spec.verify_all(&[
                Check::Text("skeleton-text-heading", "Text"),
                Check::Text(
                    "skeleton-text-description",
                    "Represents an avatar and text while profile content loads.",
                ),
                Check::Visible("skeleton-text-frame"),
                Check::Visible("skeleton-text-row"),
                Check::Visible("skeleton-avatar"),
                Check::Visible("skeleton-text-first"),
                Check::Visible("skeleton-text-second"),
                Check::Text("skeleton-card-heading", "Card"),
                Check::Text(
                    "skeleton-card-description",
                    "Combines media and text placeholders in a content card.",
                ),
                Check::Visible("skeleton-card-frame"),
                Check::Visible("skeleton-card-stack"),
                Check::Visible("skeleton-media"),
                Check::Visible("skeleton-card-first"),
                Check::Visible("skeleton-card-second"),
            ])
            .await;
        }
        Scenario::SkeletonShapesRemainNonInteractive => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("skeleton-avatar"),
                    checks: &[
                        Check::Text("skeleton-text-heading", "Text"),
                        Check::Visible("skeleton-text-frame"),
                        Check::Visible("skeleton-avatar"),
                    ],
                },
                Step {
                    input: Input::Click("skeleton-media"),
                    checks: &[
                        Check::Text("skeleton-card-heading", "Card"),
                        Check::Visible("skeleton-card-frame"),
                        Check::Visible("skeleton-media"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesSkeletonPlaceholders => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("skeleton-text-frame"),
                        Check::Visible("skeleton-avatar"),
                        Check::Visible("skeleton-card-frame"),
                        Check::Visible("skeleton-media"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("skeleton-text-frame"),
                        Check::Visible("skeleton-avatar"),
                        Check::Visible("skeleton-card-frame"),
                        Check::Visible("skeleton-media"),
                    ],
                },
            ])
            .await;
        }
    }
}
