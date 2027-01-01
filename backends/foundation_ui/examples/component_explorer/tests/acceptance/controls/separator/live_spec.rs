//! Shared `Separator` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveSeparatorSpec, Step},
    live_protocol::{Check, Input, LiveSeparatorPanel},
};

/// Enumerate shared live acceptance scenarios for the `Separator` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialHorizontalVerticalAndContextSectionsRender,
    SeparatorRulesAndContextLinksRemainNonInteractive,
    ThemeTogglePreservesSeparatorSections,
}

/// Execute one shared `Separator` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveSeparatorPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveSeparatorSpec::new(driver);
    match scenario {
        Scenario::InitialHorizontalVerticalAndContextSectionsRender => {
            verify_initial_sections(&mut spec).await;
        }
        Scenario::SeparatorRulesAndContextLinksRemainNonInteractive => {
            verify_non_interactive_controls(&mut spec).await;
        }
        Scenario::ThemeTogglePreservesSeparatorSections => {
            verify_theme_toggle(&mut spec).await;
        }
    }
}

async fn verify_initial_sections<D: LiveSeparatorPanel>(spec: &mut LiveSeparatorSpec<'_, D>) {
    spec.verify_all(&[
        Check::Text("separator-horizontal-heading", "Horizontal"),
        Check::Text(
            "separator-horizontal-description",
            "Separates stacked content, with optional labels and dashed rules.",
        ),
        Check::Visible("separator-horizontal-frame"),
        Check::Visible("separator-h-solid"),
        Check::Visible("separator-h-label"),
        Check::Text("separator-h-label-label", "With Label"),
        Check::Visible("separator-h-dashed"),
        Check::Visible("separator-h-dashed-label"),
        Check::Text("separator-h-dashed-label-label", "Dashed With Label"),
        Check::Text("separator-vertical-heading", "Vertical"),
        Check::Text(
            "separator-vertical-description",
            "Separates actions or values arranged in a row.",
        ),
        Check::Visible("separator-vertical-frame"),
        Check::Visible("separator-v-solid"),
        Check::Visible("separator-v-label"),
        Check::Text("separator-v-label-label", "Solid"),
        Check::Visible("separator-v-dashed"),
        Check::Visible("separator-v-dashed-label"),
        Check::Text("separator-v-dashed-label-label", "Dashed"),
        Check::Text("separator-context-heading", "In Context"),
        Check::Text(
            "separator-context-description",
            "Horizontal and vertical rules can structure compact content.",
        ),
        Check::Visible("separator-context-frame"),
        Check::Text("separator-context-title", "Hello GPUI Component"),
        Check::Text(
            "separator-context-body",
            "GPUI Component is a Rust GUI components for building fantastic cross-platform desktop application by using GPUI.",
        ),
        Check::Visible("separator-context-h"),
        Check::Text("separator-context-docs", "Docs"),
        Check::Visible("separator-context-v1"),
        Check::Text("separator-context-github", "GitHub"),
        Check::Visible("separator-context-v2"),
        Check::Text("separator-context-source", "Source"),
    ])
    .await;
}

async fn verify_non_interactive_controls<D: LiveSeparatorPanel>(
    spec: &mut LiveSeparatorSpec<'_, D>,
) {
    spec.run_steps(&[
        Step {
            input: Input::Click("separator-h-label"),
            checks: &[
                Check::Text("separator-horizontal-heading", "Horizontal"),
                Check::Text("separator-h-label-label", "With Label"),
            ],
        },
        Step {
            input: Input::Click("separator-v-dashed-label"),
            checks: &[
                Check::Text("separator-vertical-heading", "Vertical"),
                Check::Text("separator-v-dashed-label-label", "Dashed"),
            ],
        },
        Step {
            input: Input::Click("separator-context-docs"),
            checks: &[
                Check::Text("separator-context-heading", "In Context"),
                Check::Text("separator-context-docs", "Docs"),
                Check::Text("separator-context-github", "GitHub"),
                Check::Text("separator-context-source", "Source"),
            ],
        },
    ])
    .await;
}

async fn verify_theme_toggle<D: LiveSeparatorPanel>(spec: &mut LiveSeparatorSpec<'_, D>) {
    spec.run_steps(&[
        Step {
            input: Input::ToggleTheme,
            checks: &[
                Check::ThemeDark(true),
                Check::Visible("separator-horizontal-frame"),
                Check::Text("separator-h-label-label", "With Label"),
                Check::Visible("separator-vertical-frame"),
                Check::Visible("separator-context-frame"),
            ],
        },
        Step {
            input: Input::ToggleTheme,
            checks: &[
                Check::ThemeDark(false),
                Check::Visible("separator-horizontal-frame"),
                Check::Text("separator-h-label-label", "With Label"),
                Check::Visible("separator-vertical-frame"),
                Check::Visible("separator-context-frame"),
            ],
        },
    ])
    .await;
}
