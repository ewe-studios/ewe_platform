//! Shared `Badge` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveBadgeSpec, Step},
    live_protocol::{Check, Input, LiveBadgePanel},
};

/// Enumerate shared live acceptance scenarios for the `Badge` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySections,
    SelectXSmallAndSmallSizes,
    SelectLargeAndRestoreMedium,
    ThemeTogglePreservesGallery,
}

/// Execute one shared `Badge` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveBadgePanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveBadgeSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySections => {
            spec.verify_all(&[
                Check::Text("badge-current-size", "Size: Medium"),
                Check::Absent("badge-size-xsmall"),
                Check::Absent("badge-size-small"),
                Check::Absent("badge-size-medium"),
                Check::Absent("badge-size-large"),
                Check::Text("badge-icon-heading", "Icon"),
                Check::Text("badge-bell-count", "3"),
                Check::Text("badge-inbox-count", "99+"),
                Check::Text("badge-count-heading", "Count"),
                Check::Text("badge-first-count", "3"),
                Check::Text("badge-second-count", "99+"),
                Check::Text("badge-badge-icon-heading", "Badge icon"),
                Check::Visible("badge-check"),
                Check::Visible("badge-star"),
                Check::Text("badge-dot-heading", "Dot"),
                Check::Visible("badge-available"),
                Check::Text("badge-color-heading", "Color"),
                Check::Text("badge-blue-count", "3"),
                Check::Visible("badge-green-dot"),
                Check::Text("badge-nested-heading", "Nested"),
                Check::Text("badge-nested-check-count", "99+"),
                Check::Text("badge-nested-star-count", "2"),
                Check::Text("badge-nested-asterisk-count", "3"),
                Check::Visible("badge-nested-sun-dot"),
            ])
            .await;
        }
        Scenario::SelectXSmallAndSmallSizes => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("badge-current-size"),
                    checks: &[
                        Check::Visible("badge-size-xsmall"),
                        Check::Visible("badge-size-small"),
                        Check::Visible("badge-size-medium"),
                        Check::Visible("badge-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("badge-size-xsmall"),
                    checks: &[
                        Check::Text("badge-current-size", "Size: XSmall"),
                        Check::Absent("badge-size-xsmall"),
                        Check::Text("badge-bell-count", "3"),
                        Check::Text("badge-first-count", "3"),
                        Check::Visible("badge-available"),
                    ],
                },
                Step {
                    input: Input::Click("badge-current-size"),
                    checks: &[Check::Visible("badge-size-small")],
                },
                Step {
                    input: Input::Click("badge-size-small"),
                    checks: &[
                        Check::Text("badge-current-size", "Size: Small"),
                        Check::Absent("badge-size-small"),
                        Check::Text("badge-inbox-count", "99+"),
                        Check::Text("badge-second-count", "99+"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SelectLargeAndRestoreMedium => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("badge-current-size"),
                    checks: &[Check::Visible("badge-size-large")],
                },
                Step {
                    input: Input::Click("badge-size-large"),
                    checks: &[
                        Check::Text("badge-current-size", "Size: Large"),
                        Check::Absent("badge-size-large"),
                        Check::Text("badge-nested-check-count", "99+"),
                        Check::Text("badge-nested-star-count", "2"),
                    ],
                },
                Step {
                    input: Input::Click("badge-current-size"),
                    checks: &[Check::Visible("badge-size-medium")],
                },
                Step {
                    input: Input::Click("badge-size-medium"),
                    checks: &[
                        Check::Text("badge-current-size", "Size: Medium"),
                        Check::Absent("badge-size-medium"),
                        Check::Text("badge-blue-count", "3"),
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
                        Check::Text("badge-current-size", "Size: Medium"),
                        Check::Text("badge-bell-count", "3"),
                        Check::Text("badge-nested-check-count", "99+"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("badge-current-size", "Size: Medium"),
                        Check::Text("badge-first-count", "3"),
                    ],
                },
            ])
            .await;
        }
    }
}
