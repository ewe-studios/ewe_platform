//! Shared `DescriptionList` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveDescriptionListSpec, Step},
    live_protocol::{Check, Input, LiveDescriptionListPanel},
};

/// Enumerate shared live acceptance scenarios for the `DescriptionList` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSummaryRenders,
    SelectSizesFromMenu,
    ToggleVerticalAndBorderedOptions,
    ThemeTogglePreservesSummary,
}

/// Execute one shared `DescriptionList` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveDescriptionListPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveDescriptionListSpec::new(driver);
    match scenario {
        Scenario::InitialSummaryRenders => {
            spec.verify_all(&[
                Check::Text("description-list-size", "Size: Medium"),
                Check::Text("description-list-options", "Options"),
                Check::Absent("description-list-size-xsmall"),
                Check::Absent("description-list-size-small"),
                Check::Absent("description-list-size-medium"),
                Check::Absent("description-list-size-large"),
                Check::Absent("description-list-vertical"),
                Check::Absent("description-list-bordered"),
                Check::Visible("description-list-sample"),
                Check::Text("description-list-name-label", "Name"),
                Check::Text("description-list-name-value", "GPUI Component"),
                Check::Text("description-list-description-label", "Description"),
                Check::Text(
                    "description-list-description-paragraph-1",
                    "UI components for building fantastic desktop application by using GPUI.",
                ),
                Check::Visible("description-list-description-paragraph-2"),
                Check::Text(
                    "description-list-description-paragraph-3",
                    "You can easily create your native desktop application by using GPUI Component.",
                ),
                Check::Text("description-list-version-label", "Version"),
                Check::Text("description-list-version-value", "0.1.0"),
                Check::Text("description-list-license-label", "License"),
                Check::Text("description-list-license-value", "Apache-2.0"),
                Check::Text("description-list-author-label", "Author"),
                Check::Text("description-list-author-value", "Longbridge"),
                Check::Text("description-list-repository-label", "Repository"),
                Check::Text(
                    "description-list-repository-value",
                    "https://github.com/longbridge/gpui-kit",
                ),
                Check::Text("description-list-category-label", "Category"),
                Check::Text("description-list-category-value", "UI, Desktop, Framework"),
                Check::Text(
                    "description-list-platform-label",
                    "This is a long label for Platform",
                ),
                Check::Text("description-list-platform-value", "macOS, Windows, Linux"),
            ])
            .await;
        }
        Scenario::SelectSizesFromMenu => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("description-list-size"),
                    checks: &[
                        Check::Visible("description-list-size-xsmall"),
                        Check::Visible("description-list-size-small"),
                        Check::Visible("description-list-size-medium"),
                        Check::Visible("description-list-size-large"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-size-xsmall"),
                    checks: &[
                        Check::Text("description-list-size", "Size: XSmall"),
                        Check::Absent("description-list-size-xsmall"),
                        Check::Visible("description-list-sample"),
                        Check::Text("description-list-name-value", "GPUI Component"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-size"),
                    checks: &[Check::Visible("description-list-size-small")],
                },
                Step {
                    input: Input::Click("description-list-size-small"),
                    checks: &[
                        Check::Text("description-list-size", "Size: Small"),
                        Check::Absent("description-list-size-small"),
                        Check::Visible("description-list-sample"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-size"),
                    checks: &[Check::Visible("description-list-size-large")],
                },
                Step {
                    input: Input::Click("description-list-size-large"),
                    checks: &[
                        Check::Text("description-list-size", "Size: Large"),
                        Check::Absent("description-list-size-large"),
                        Check::Visible("description-list-sample"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-size"),
                    checks: &[Check::Visible("description-list-size-medium")],
                },
                Step {
                    input: Input::Click("description-list-size-medium"),
                    checks: &[
                        Check::Text("description-list-size", "Size: Medium"),
                        Check::Absent("description-list-size-medium"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ToggleVerticalAndBorderedOptions => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("description-list-options"),
                    checks: &[
                        Check::Visible("description-list-vertical"),
                        Check::Visible("description-list-bordered"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-vertical"),
                    checks: &[
                        Check::Absent("description-list-vertical"),
                        Check::Absent("description-list-bordered"),
                        Check::Visible("description-list-sample"),
                        Check::Text("description-list-name-value", "GPUI Component"),
                        Check::Text("description-list-platform-value", "macOS, Windows, Linux"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-options"),
                    checks: &[Check::Visible("description-list-bordered")],
                },
                Step {
                    input: Input::Click("description-list-bordered"),
                    checks: &[
                        Check::Absent("description-list-bordered"),
                        Check::Visible("description-list-sample"),
                        Check::Text("description-list-version-value", "0.1.0"),
                        Check::Text("description-list-author-value", "Longbridge"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-options"),
                    checks: &[Check::Visible("description-list-vertical")],
                },
                Step {
                    input: Input::Click("description-list-vertical"),
                    checks: &[
                        Check::Absent("description-list-vertical"),
                        Check::Visible("description-list-sample"),
                    ],
                },
                Step {
                    input: Input::Click("description-list-options"),
                    checks: &[Check::Visible("description-list-bordered")],
                },
                Step {
                    input: Input::Click("description-list-bordered"),
                    checks: &[
                        Check::Absent("description-list-bordered"),
                        Check::Visible("description-list-sample"),
                        Check::Text("description-list-name-value", "GPUI Component"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesSummary => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("description-list-size", "Size: Medium"),
                        Check::Text("description-list-options", "Options"),
                        Check::Visible("description-list-sample"),
                        Check::Text("description-list-name-value", "GPUI Component"),
                        Check::Text("description-list-version-value", "0.1.0"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("description-list-size", "Size: Medium"),
                        Check::Text("description-list-options", "Options"),
                        Check::Visible("description-list-sample"),
                        Check::Text("description-list-name-value", "GPUI Component"),
                        Check::Text("description-list-version-value", "0.1.0"),
                    ],
                },
            ])
            .await;
        }
    }
}
