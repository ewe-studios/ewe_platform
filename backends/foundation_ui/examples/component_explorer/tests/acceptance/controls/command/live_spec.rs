//! Shared `Command` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveCommandSpec, Step},
    live_protocol::{Check, Input, LiveCommandPanel},
};

/// Enumerate shared live acceptance scenarios for the `Command` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialGallerySectionsRender,
    InlineSearchFilterAndConfirm,
    DialogPaletteOpenFilterAndConfirm,
    ThemeTogglePreservesCommandPalettes,
}

/// Execute one shared `Command` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveCommandPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveCommandSpec::new(driver);
    match scenario {
        Scenario::InitialGallerySectionsRender => {
            spec.verify_all(&[
                Check::Absent("command-last-confirmed"),
                Check::Text("command-inline-heading", "Inline"),
                Check::Visible("command-inline-palette"),
                Check::Text("command-inline-row-0-label", "Calendar"),
                Check::Text("command-inline-row-1-label", "Search Emoji"),
                Check::Text("command-inline-row-3-label", "Profile"),
                Check::Text("command-dialog-heading", "Dialog"),
                Check::Visible("command-dialog-trigger"),
                Check::Text("command-quick-heading", "Quick actions"),
                Check::Visible("command-quick-palette"),
                Check::Text("command-quick-row-0-label", "New File"),
                Check::Text("command-scrollable-heading", "Scrollable"),
                Check::Visible("command-scrollable-palette"),
                Check::Text("command-variable-heading", "Variable-height rows"),
                Check::Visible("command-variable-palette"),
                Check::Text("command-stock-heading", "Search panel"),
                Check::Visible("command-stock-trigger"),
            ])
            .await;
        }
        Scenario::InlineSearchFilterAndConfirm => {
            spec.run_steps(&[
                Step {
                    input: Input::Type("command-inline-query", "smile"),
                    checks: &[
                        Check::Visible("command-inline-row-1"),
                        Check::Absent("command-inline-row-0"),
                    ],
                },
                Step {
                    input: Input::Click("command-inline-row-1"),
                    checks: &[Check::Text("command-last-confirmed", "section 0, row 1")],
                },
            ])
            .await;
        }
        Scenario::DialogPaletteOpenFilterAndConfirm => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("command-dialog-trigger"),
                    checks: &[
                        Check::Visible("command-dialog-modal"),
                        Check::Text("command-dialog-title", "Commands"),
                        Check::Text("command-dialog-count", "6 matches"),
                    ],
                },
                Step {
                    input: Input::Type("command-dialog-query", "profile"),
                    checks: &[
                        Check::Text("command-dialog-count", "1 match"),
                        Check::Visible("command-dialog-row-3"),
                        Check::Absent("command-dialog-row-0"),
                    ],
                },
                Step {
                    input: Input::Click("command-dialog-row-3"),
                    checks: &[
                        Check::Absent("command-dialog-modal"),
                        Check::Text("command-last-confirmed", "section 1, row 0"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesCommandPalettes => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("command-inline-palette"),
                        Check::Visible("command-dialog-trigger"),
                        Check::Visible("command-quick-palette"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("command-inline-palette"),
                        Check::Visible("command-dialog-trigger"),
                        Check::Visible("command-quick-palette"),
                    ],
                },
            ])
            .await;
        }
    }
}
