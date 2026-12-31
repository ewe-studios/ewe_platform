//! Shared `Breadcrumb` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveBreadcrumbSpec, Step},
    live_protocol::{Check, Input, LiveBreadcrumbPanel},
};

/// Enumerate shared live acceptance scenarios for the `Breadcrumb` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialDefaultAndInteractivePaths,
    InteractiveLevelsUpdateSelectionReport,
    PlainLocationsKeepSelectionUnchanged,
    ThemeTogglePreservesBreadcrumbState,
}

/// Execute one shared `Breadcrumb` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveBreadcrumbPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveBreadcrumbSpec::new(driver);
    match scenario {
        Scenario::InitialDefaultAndInteractivePaths => {
            spec.verify_all(&[
                Check::Visible("breadcrumb-demo"),
                Check::Text("breadcrumb-default-title", "Default"),
                Check::Text(
                    "breadcrumb-default-description",
                    "Shows the current location in a hierarchy.",
                ),
                Check::Visible("breadcrumb-default-frame"),
                Check::Text("breadcrumb-default-home", "Home"),
                Check::Text("breadcrumb-default-documents", "Documents"),
                Check::Text("breadcrumb-default-projects", "Projects"),
                Check::Text("breadcrumb-interactive-title", "Interactive"),
                Check::Text(
                    "breadcrumb-interactive-description",
                    "Earlier levels can respond to navigation clicks.",
                ),
                Check::Visible("breadcrumb-interactive-frame"),
                Check::Text("breadcrumb-home", "Home"),
                Check::Text("breadcrumb-documents", "Documents"),
                Check::Text("breadcrumb-projects", "Projects"),
                Check::Text("breadcrumb-current", "Current"),
                Check::Absent("breadcrumb-result"),
                Check::Absent("breadcrumb-reset"),
            ])
            .await;
        }
        Scenario::InteractiveLevelsUpdateSelectionReport => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("breadcrumb-documents"),
                    checks: &[
                        Check::Text("breadcrumb-result", "Selected: Documents"),
                        Check::Text("breadcrumb-default-home", "Home"),
                        Check::Text("breadcrumb-current", "Current"),
                    ],
                },
                Step {
                    input: Input::Click("breadcrumb-projects"),
                    checks: &[
                        Check::Text("breadcrumb-result", "Selected: Projects"),
                        Check::Text("breadcrumb-documents", "Documents"),
                    ],
                },
                Step {
                    input: Input::Click("breadcrumb-current"),
                    checks: &[
                        Check::Text("breadcrumb-result", "Selected: Current"),
                        Check::Text("breadcrumb-projects", "Projects"),
                    ],
                },
            ])
            .await;
        }
        Scenario::PlainLocationsKeepSelectionUnchanged => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("breadcrumb-default-home"),
                    checks: &[Check::Absent("breadcrumb-result")],
                },
                Step {
                    input: Input::Click("breadcrumb-default-projects"),
                    checks: &[Check::Absent("breadcrumb-result")],
                },
                Step {
                    input: Input::Click("breadcrumb-home"),
                    checks: &[Check::Absent("breadcrumb-result")],
                },
                Step {
                    input: Input::Click("breadcrumb-documents"),
                    checks: &[Check::Text("breadcrumb-result", "Selected: Documents")],
                },
                Step {
                    input: Input::Click("breadcrumb-home"),
                    checks: &[Check::Text("breadcrumb-result", "Selected: Documents")],
                },
                Step {
                    input: Input::Click("breadcrumb-default-documents"),
                    checks: &[Check::Text("breadcrumb-result", "Selected: Documents")],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesBreadcrumbState => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("breadcrumb-projects"),
                    checks: &[Check::Text("breadcrumb-result", "Selected: Projects")],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("breadcrumb-default-frame"),
                        Check::Visible("breadcrumb-interactive-frame"),
                        Check::Text("breadcrumb-result", "Selected: Projects"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("breadcrumb-default-frame"),
                        Check::Visible("breadcrumb-interactive-frame"),
                        Check::Text("breadcrumb-result", "Selected: Projects"),
                    ],
                },
            ])
            .await;
        }
    }
}
