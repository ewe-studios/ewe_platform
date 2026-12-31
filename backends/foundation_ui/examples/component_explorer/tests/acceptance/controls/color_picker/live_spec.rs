//! Shared `ColorPicker` acceptance scenarios executed across Android and iOS.

use super::{
    live_dsl::{LiveColorPickerSpec, Step},
    live_protocol::{Check, Input, LiveColorPickerPanel},
};

/// Enumerate shared live acceptance scenarios for the `ColorPicker` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialRenderAndSizeVariants,
    ThemeAccentSwatchSelection,
    HslaTabAndAlphaHexUpdate,
    ThemeToggle,
}

/// Execute one shared `ColorPicker` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveColorPickerPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveColorPickerSpec::new(driver);
    match scenario {
        Scenario::InitialRenderAndSizeVariants => {
            spec.verify_all(&[
                Check::Text("panel-title", "ColorPicker"),
                Check::Text("color-picker-theme-heading", "Theme Color"),
                Check::Text("color-picker-accent-value", "#6366F1"),
                Check::Text("color-picker-first-value", "#6366F1"),
                Check::Text("color-picker-size", "Size: Medium"),
                Check::Absent("color-picker-popup"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::Tap("color-picker-size"),
                    checks: &[
                        Check::Visible("color-picker-popup"),
                        Check::Visible("color-picker-size-xs"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-size-xs"),
                    checks: &[
                        Check::Absent("color-picker-popup"),
                        Check::Text("color-picker-size", "Size: XSmall"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-size"),
                    checks: &[
                        Check::Visible("color-picker-popup"),
                        Check::Visible("color-picker-size-lg"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-size-lg"),
                    checks: &[
                        Check::Absent("color-picker-popup"),
                        Check::Text("color-picker-size", "Size: Large"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeAccentSwatchSelection => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("color-picker-accent"),
                    checks: &[
                        Check::Visible("color-picker-popup"),
                        Check::Visible("color-picker-palette"),
                        Check::Visible("color-picker-shade-ef4444"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-shade-ef4444"),
                    checks: &[
                        Check::Absent("color-picker-popup"),
                        Check::Text("color-picker-accent-value", "#EF4444"),
                        Check::Text("color-picker-first-value", "#6366F1"),
                    ],
                },
            ])
            .await;
        }
        Scenario::HslaTabAndAlphaHexUpdate => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("color-picker-first"),
                    checks: &[
                        Check::Visible("color-picker-popup"),
                        Check::Visible("color-picker-hsla"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-hsla"),
                    checks: &[
                        Check::Visible("color-picker-hue"),
                        Check::Visible("color-picker-saturation"),
                        Check::Visible("color-picker-lightness"),
                        Check::Visible("color-picker-alpha"),
                        Check::Visible("color-picker-hex"),
                    ],
                },
                Step {
                    input: Input::Type("color-picker-hex", "#33669980"),
                    checks: &[Check::Text("color-picker-alpha-value", "50")],
                },
                Step {
                    input: Input::DismissPopup,
                    checks: &[Check::Absent("color-picker-popup")],
                },
            ])
            .await;
        }
        Scenario::ThemeToggle => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("color-picker-accent-value", "#6366F1"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("color-picker-accent-value", "#6366F1"),
                    ],
                },
            ])
            .await;
        }
    }
}
