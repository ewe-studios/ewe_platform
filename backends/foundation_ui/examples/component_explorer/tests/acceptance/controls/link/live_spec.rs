//! Shared `Link` acceptance scenarios executed across Web, Android, and iOS.
//!
//! Story 49 (`Link`) shares the `Bubble` gallery section 5 ("Links and buttons").

use super::{
    live_dsl::{LiveLinkSpec, Step},
    live_protocol::{Check, Input, LiveLinkPanel},
};

/// Enumerate shared live acceptance scenarios for the `Link` gallery section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialLinksAndButtonsSectionRenders,
    DocumentationLinkActivationKeepsBubbleTextIntact,
    ReportButtonActionStaysSeparateFromDocumentationLink,
    ThemeTogglePreservesLinksAndButtonsSection,
}

/// Execute one shared `Link` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveLinkPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveLinkSpec::new(driver);
    match scenario {
        Scenario::InitialLinksAndButtonsSectionRenders => {
            spec.verify_all(&[
                Check::Visible("bubble-demo"),
                Check::Text("bubble-heading-5", "Links and buttons"),
                Check::Text(
                    "bubble-caption-5",
                    "Compose external links and application actions inside a bubble.",
                ),
                Check::Visible("bubble-frame-5"),
                Check::Visible("bubble-guide-surface"),
                Check::Text(
                    "bubble-guide",
                    "The implementation guide is available online.",
                ),
                Check::Text(
                    "bubble-documentation-link",
                    "Open the component documentation",
                ),
                Check::Visible("bubble-report-surface"),
                Check::Text("bubble-report", "The generated report is ready."),
                Check::Text("bubble-open-report", "Open report"),
            ])
            .await;
        }
        Scenario::DocumentationLinkActivationKeepsBubbleTextIntact => {
            spec.run_steps(&[Step {
                input: Input::Click("bubble-documentation-link"),
                checks: &[
                    Check::Visible("bubble-frame-5"),
                    Check::Text(
                        "bubble-guide",
                        "The implementation guide is available online.",
                    ),
                    Check::Text(
                        "bubble-documentation-link",
                        "Open the component documentation",
                    ),
                    Check::Text("bubble-report", "The generated report is ready."),
                    Check::Text("bubble-open-report", "Open report"),
                ],
            }])
            .await;
        }
        Scenario::ReportButtonActionStaysSeparateFromDocumentationLink => {
            spec.run_steps(&[Step {
                input: Input::Click("bubble-open-report"),
                checks: &[
                    Check::Visible("bubble-guide-surface"),
                    Check::Text(
                        "bubble-guide",
                        "The implementation guide is available online.",
                    ),
                    Check::Text(
                        "bubble-documentation-link",
                        "Open the component documentation",
                    ),
                    Check::Visible("bubble-report-surface"),
                    Check::Text("bubble-report", "The generated report is ready."),
                    Check::Text("bubble-open-report", "Open report"),
                ],
            }])
            .await;
        }
        Scenario::ThemeTogglePreservesLinksAndButtonsSection => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("bubble-frame-5"),
                        Check::Text(
                            "bubble-documentation-link",
                            "Open the component documentation",
                        ),
                        Check::Text("bubble-open-report", "Open report"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("bubble-frame-5"),
                        Check::Text(
                            "bubble-documentation-link",
                            "Open the component documentation",
                        ),
                        Check::Text("bubble-open-report", "Open report"),
                    ],
                },
            ])
            .await;
        }
    }
}
