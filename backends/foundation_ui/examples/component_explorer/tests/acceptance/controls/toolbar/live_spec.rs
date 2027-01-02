//! Shared `Toolbar` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveToolbarSpec, Step},
    live_protocol::{Check, Input, LiveToolbarPanel},
};

/// Enumerate shared live acceptance scenarios for the `Toolbar` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndDefaultsRender,
    FormattingTogglesAndFontSelectWork,
    MixedControlsSearchMarketAndOrderStatusWork,
    SizeMenuAndDisabledToggleWork,
    ThemeTogglePreservesToolbarState,
}

/// Execute one shared `Toolbar` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveToolbarPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveToolbarSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndDefaultsRender => {
            spec.verify_all(&[
                Check::Text("toolbar-size", "Size: Medium"),
                Check::Absent("toolbar-size-menu"),
                Check::Text("toolbar-default-heading", "Default"),
                Check::Text(
                    "toolbar-default-description",
                    "Keep document, history, and formatting commands in one compact editor toolbar.",
                ),
                Check::Visible("toolbar-default-frame"),
                Check::Enabled("toolbar-new", true),
                Check::Enabled("toolbar-save", true),
                Check::Enabled("toolbar-undo", true),
                Check::Enabled("toolbar-redo", true),
                Check::Pressed("toolbar-bold", true),
                Check::Pressed("toolbar-italic", false),
                Check::Pressed("toolbar-underline", false),
                Check::Text("toolbar-font-label", "Inter"),
                Check::Absent("toolbar-font-menu"),
                Check::Text("toolbar-mixed-heading", "Mixed controls"),
                Check::Text(
                    "toolbar-mixed-description",
                    "Select and Combobox inherit the same density while preserving their own popup behavior.",
                ),
                Check::Visible("toolbar-mixed-frame"),
                Check::Draft("toolbar-search", ""),
                Check::Text("toolbar-market-label", "All markets"),
                Check::Absent("toolbar-market-menu"),
                Check::Text("toolbar-order-status-label", "Order status"),
                Check::Absent("toolbar-order-status-menu"),
                Check::Enabled("toolbar-refresh", true),
                Check::Enabled("toolbar-configure-columns", true),
            ])
            .await;
        }
        Scenario::FormattingTogglesAndFontSelectWork => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("toolbar-italic"),
                    checks: &[
                        Check::Pressed("toolbar-bold", true),
                        Check::Pressed("toolbar-italic", true),
                        Check::Pressed("toolbar-underline", false),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-underline"),
                    checks: &[
                        Check::Pressed("toolbar-bold", true),
                        Check::Pressed("toolbar-italic", true),
                        Check::Pressed("toolbar-underline", true),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-bold"),
                    checks: &[
                        Check::Pressed("toolbar-bold", false),
                        Check::Pressed("toolbar-italic", true),
                        Check::Pressed("toolbar-underline", true),
                        Check::Text("toolbar-font-label", "Inter"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-font-trigger"),
                    checks: &[
                        Check::Visible("toolbar-font-menu"),
                        Check::Visible("toolbar-font-georgia"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-font-georgia"),
                    checks: &[
                        Check::Absent("toolbar-font-menu"),
                        Check::Text("toolbar-font-label", "Georgia"),
                        Check::Pressed("toolbar-bold", false),
                        Check::Pressed("toolbar-italic", true),
                        Check::Pressed("toolbar-underline", true),
                    ],
                },
            ])
            .await;
        }
        Scenario::MixedControlsSearchMarketAndOrderStatusWork => {
            spec.run_steps(&[
                Step {
                    input: Input::TypeText("toolbar-search", "AAPL"),
                    checks: &[
                        Check::Draft("toolbar-search", "AAPL"),
                        Check::Text("toolbar-market-label", "All markets"),
                        Check::Text("toolbar-order-status-label", "Order status"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-market-trigger"),
                    checks: &[
                        Check::Visible("toolbar-market-menu"),
                        Check::Visible("toolbar-market-hk"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-market-hk"),
                    checks: &[
                        Check::Absent("toolbar-market-menu"),
                        Check::Text("toolbar-market-label", "Hong Kong"),
                        Check::Draft("toolbar-search", "AAPL"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-order-status-trigger"),
                    checks: &[
                        Check::Visible("toolbar-order-status-menu"),
                        Check::Visible("toolbar-order-status-query"),
                    ],
                },
                Step {
                    input: Input::TypeText("toolbar-order-status-query", "fill"),
                    checks: &[
                        Check::Visible("toolbar-order-status-filled"),
                        Check::Absent("toolbar-order-status-open"),
                        Check::Absent("toolbar-order-status-in-progress"),
                        Check::Absent("toolbar-order-status-cancelled"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-order-status-filled"),
                    checks: &[
                        Check::Absent("toolbar-order-status-menu"),
                        Check::Text("toolbar-order-status-label", "Filled"),
                        Check::Text("toolbar-market-label", "Hong Kong"),
                        Check::Draft("toolbar-search", "AAPL"),
                    ],
                },
            ])
            .await;
        }
        Scenario::SizeMenuAndDisabledToggleWork => {
            spec.run_steps(&[
                Step {
                    input: Input::Click("toolbar-size"),
                    checks: &[
                        Check::Visible("toolbar-size-menu"),
                        Check::Visible("toolbar-size-xsmall"),
                        Check::Visible("toolbar-size-small"),
                        Check::Visible("toolbar-size-medium"),
                        Check::Visible("toolbar-option-disabled"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-size-xsmall"),
                    checks: &[
                        Check::Absent("toolbar-size-menu"),
                        Check::Text("toolbar-size", "Size: XSmall"),
                        Check::Text("toolbar-font-label", "Inter"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-size"),
                    checks: &[Check::Visible("toolbar-size-menu")],
                },
                Step {
                    input: Input::Click("toolbar-size-small"),
                    checks: &[
                        Check::Absent("toolbar-size-menu"),
                        Check::Text("toolbar-size", "Size: Small"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-size"),
                    checks: &[Check::Visible("toolbar-size-menu")],
                },
                Step {
                    input: Input::Click("toolbar-size-medium"),
                    checks: &[
                        Check::Absent("toolbar-size-menu"),
                        Check::Text("toolbar-size", "Size: Medium"),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-size"),
                    checks: &[Check::Visible("toolbar-size-menu")],
                },
                Step {
                    input: Input::Click("toolbar-option-disabled"),
                    checks: &[
                        Check::Absent("toolbar-size-menu"),
                        Check::Enabled("toolbar-new", false),
                        Check::Enabled("toolbar-bold", false),
                        Check::Enabled("toolbar-font-trigger", false),
                        Check::Enabled("toolbar-market-trigger", false),
                        Check::Enabled("toolbar-order-status-trigger", false),
                    ],
                },
                Step {
                    input: Input::Click("toolbar-size"),
                    checks: &[Check::Visible("toolbar-size-menu")],
                },
                Step {
                    input: Input::Click("toolbar-option-disabled"),
                    checks: &[
                        Check::Absent("toolbar-size-menu"),
                        Check::Enabled("toolbar-new", true),
                        Check::Enabled("toolbar-bold", true),
                        Check::Enabled("toolbar-font-trigger", true),
                        Check::Enabled("toolbar-market-trigger", true),
                        Check::Enabled("toolbar-order-status-trigger", true),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesToolbarState => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("toolbar-default-frame"),
                        Check::Text("toolbar-font-label", "Inter"),
                        Check::Visible("toolbar-mixed-frame"),
                        Check::Text("toolbar-market-label", "All markets"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("toolbar-default-frame"),
                        Check::Text("toolbar-font-label", "Inter"),
                        Check::Visible("toolbar-mixed-frame"),
                        Check::Text("toolbar-market-label", "All markets"),
                    ],
                },
            ])
            .await;
        }
    }
}
