//! Shared `Pagination` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LivePaginationSpec, Step},
    live_protocol::{Check, Input, LivePaginationPanel},
};

/// Enumerate shared live acceptance scenarios for the `Pagination` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    NavigateDefaultVisibleAndCompactPagers,
    SelectSizesFromMenu,
    ThemeTogglePreservesPagination,
}

/// Execute one shared `Pagination` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LivePaginationPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LivePaginationSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Text("pagination-size", "Size: Medium"),
                Check::Absent("pagination-size-xsmall"),
                Check::Absent("pagination-size-small"),
                Check::Absent("pagination-size-medium"),
                Check::Absent("pagination-size-large"),
                Check::Text("pagination-default-heading", "Default"),
                Check::Visible("pagination-default-frame"),
                Check::Visible("pagination-default-previous"),
                Check::Visible("pagination-default-page-5"),
                Check::Visible("pagination-default-next"),
                Check::Text("pagination-default-current", "Page 5 of 10"),
                Check::Text("pagination-heading", "Visible Pages"),
                Check::Text(
                    "pagination-description",
                    "Control how many page links remain visible in a larger result set.",
                ),
                Check::Visible("pagination-frame"),
                Check::Visible("pagination-page-1"),
                Check::Visible("pagination-page-50"),
                Check::Visible("pagination-next"),
                Check::Text("pagination-current", "Page 1 of 50"),
                Check::Text("pagination-compact-heading", "Compact Style"),
                Check::Visible("pagination-compact-frame"),
                Check::Visible("pagination-compact-previous"),
                Check::Visible("pagination-compact-next"),
                Check::Text("pagination-compact-current", "Page 3 of 10"),
                Check::Text("pagination-locked-heading", "Disabled"),
                Check::Visible("pagination-locked-frame"),
                Check::Text("pagination-locked-current", "Page 4 of 10"),
                Check::Text("pagination-changes", "Page changes: 0"),
            ])
            .await;
        }
        Scenario::NavigateDefaultVisibleAndCompactPagers => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("pagination-default-previous"),
                    checks: &[
                        Check::Text("pagination-default-current", "Page 4 of 10"),
                        Check::Text("pagination-changes", "Page changes: 1"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-page-2"),
                    checks: &[
                        Check::Text("pagination-current", "Page 2 of 50"),
                        Check::Text("pagination-changes", "Page changes: 2"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-compact-next"),
                    checks: &[
                        Check::Text("pagination-compact-current", "Page 4 of 10"),
                        Check::Text("pagination-changes", "Page changes: 3"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-default-ellipsis-2-3"),
                    checks: &[
                        Check::Visible("pagination-default-gap-menu"),
                        Check::Visible("pagination-default-hidden-2"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-default-hidden-2"),
                    checks: &[
                        Check::Absent("pagination-default-gap-menu"),
                        Check::Text("pagination-default-current", "Page 2 of 10"),
                        Check::Text("pagination-locked-current", "Page 4 of 10"),
                        Check::Text("pagination-changes", "Page changes: 4"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SelectSizesFromMenu => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("pagination-size"),
                    checks: &[
                        Check::Visible("pagination-size-xsmall"),
                        Check::Visible("pagination-size-small"),
                        Check::Visible("pagination-size-medium"),
                        Check::Visible("pagination-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-size-small"),
                    checks: &[
                        Check::Text("pagination-size", "Size: Small"),
                        Check::Absent("pagination-size-small"),
                        Check::Visible("pagination-default-frame"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-size"),
                    checks: &[Check::Visible("pagination-size-large")],
                },
                Step {
                    input: Input::Click("pagination-size-large"),
                    checks: &[
                        Check::Text("pagination-size", "Size: Large"),
                        Check::Absent("pagination-size-large"),
                        Check::Visible("pagination-compact-frame"),
                    ],
                },
                Step {
                    input: Input::Click("pagination-size"),
                    checks: &[Check::Visible("pagination-size-medium")],
                },
                Step {
                    input: Input::Click("pagination-size-medium"),
                    checks: &[
                        Check::Text("pagination-size", "Size: Medium"),
                        Check::Absent("pagination-size-medium"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesPagination => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("pagination-size", "Size: Medium"),
                        Check::Visible("pagination-default-frame"),
                        Check::Visible("pagination-frame"),
                        Check::Visible("pagination-compact-frame"),
                        Check::Visible("pagination-locked-frame"),
                        Check::Text("pagination-default-current", "Page 5 of 10"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("pagination-size", "Size: Medium"),
                        Check::Visible("pagination-default-frame"),
                        Check::Visible("pagination-frame"),
                        Check::Visible("pagination-compact-frame"),
                        Check::Visible("pagination-locked-frame"),
                        Check::Text("pagination-default-current", "Page 5 of 10"),
                    ],
                },
            ])
            .await;
        }
    }
}
