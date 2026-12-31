//! Shared `Label` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveLabelSpec, Step},
    live_protocol::{Check, Input, LiveLabelPanel},
};

const LATIN_SAMPLE: &str = "Design system documentation";
const CJK_SAMPLE: &str = "AAA中文BB";
const BALANCE_SAMPLE: &str = "$9,182.10";
const LATIN_MASKED: &str = "•••••••••••••••••••••••••••";
const CJK_MASKED: &str = "•••••••";
const BALANCE_MASKED: &str = "•••••••••";

/// Enumerate shared live acceptance scenarios for the `Label` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySections,
    SearchAndPrefixMatch,
    MaskAndRevealControls,
    ThemeTogglePreservesGallery,
}

/// Execute one shared `Label` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveLabelPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveLabelSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySections => {
            spec.verify_all(&[
                Check::Visible("label-options"),
                Check::Absent("label-option-prefix"),
                Check::Text("label-default-heading", "Default"),
                Check::Text("label-default-account", "Account details"),
                Check::Text("label-default-company", "Company address"),
                Check::Text("label-default-company-secondary", "Optional"),
                Check::Text("label-default-owner", "Workspace owner"),
                Check::Text("label-default-owner-secondary", "Administrator"),
                Check::Text("label-highlighting-heading", "Highlighting"),
                Check::Visible("label-query"),
                Check::Visible("label-mask"),
                Check::Text("label-highlight-latin", LATIN_SAMPLE),
                Check::Text("label-highlight-cjk", CJK_SAMPLE),
                Check::Text("label-layout-heading", "Layout"),
                Check::Text("label-layout-start", "Start aligned"),
                Check::Text("label-layout-center", "Center aligned"),
                Check::Text("label-layout-end", "End aligned"),
                Check::Text(
                    "label-layout-wrap",
                    "Long labels wrap cleanly inside constrained layouts.",
                ),
                Check::Text("label-masked-heading", "Masked"),
                Check::Text("label-masked-caption", "Available balance"),
                Check::Text("label-masked-balance", BALANCE_SAMPLE),
                Check::Visible("label-masked-toggle"),
            ])
            .await;
        }
        Scenario::SearchAndPrefixMatch => {
            spec.run_steps(&[
                Step {
                    input: Input::TypeQuery("system"),
                    checks: &[
                        Check::Highlights("label-highlight-latin", &["system"]),
                        Check::Highlights("label-highlight-cjk", &[]),
                    ],
                },
                Step {
                    input: Input::Click("label-options"),
                    checks: &[Check::Visible("label-option-prefix")],
                },
                Step {
                    input: Input::Click("label-option-prefix"),
                    checks: &[
                        Check::Absent("label-option-prefix"),
                        Check::Highlights("label-highlight-latin", &[]),
                        Check::Text("label-highlight-latin", LATIN_SAMPLE),
                    ],
                },
                Step {
                    input: Input::TypeQuery("Design"),
                    checks: &[Check::Highlights("label-highlight-latin", &["Design"])],
                },
            ])
            .await;
        }
        Scenario::MaskAndRevealControls => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("label-mask"),
                    checks: &[
                        Check::Text("label-highlight-latin", LATIN_MASKED),
                        Check::Text("label-highlight-cjk", CJK_MASKED),
                        Check::Text("label-masked-balance", BALANCE_MASKED),
                    ],
                },
                Step {
                    input: Input::Click("label-masked-toggle"),
                    checks: &[
                        Check::Text("label-highlight-latin", LATIN_SAMPLE),
                        Check::Text("label-highlight-cjk", CJK_SAMPLE),
                        Check::Text("label-masked-balance", BALANCE_SAMPLE),
                    ],
                },
                Step {
                    input: Input::Click("label-masked-toggle"),
                    checks: &[
                        Check::Text("label-highlight-latin", LATIN_MASKED),
                        Check::Text("label-highlight-cjk", CJK_MASKED),
                        Check::Text("label-masked-balance", BALANCE_MASKED),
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
                        Check::Text("label-default-account", "Account details"),
                        Check::Text("label-masked-balance", BALANCE_SAMPLE),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("label-default-account", "Account details"),
                        Check::Text("label-masked-balance", BALANCE_SAMPLE),
                    ],
                },
            ])
            .await;
        }
    }
}
