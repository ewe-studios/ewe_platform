//! Shared `ColorPickerSheet` acceptance scenarios executed across Android and iOS.

use super::{
    live_dsl::{LiveColorPickerSheetSpec, Step},
    live_protocol::{Check, Input, LiveColorPickerSheetPanel},
};

/// Enumerate shared live mobile acceptance scenarios for `ColorPickerSheet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSheetAndFormatStepper,
    RecentSwatchesUpdateReadouts,
    PopupSheetOpensAndSelectsRecentSwatch,
    ThemeToggle,
}

/// Execute one shared `ColorPickerSheet` scenario against any live mobile host driver.
pub(super) async fn run_scenario<D: LiveColorPickerSheetPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveColorPickerSheetSpec::new(driver);
    match scenario {
        Scenario::InitialSheetAndFormatStepper => {
            spec.verify_all(&[
                Check::Visible("color-sheet-inline-card"),
                Check::Text("color-sheet-inline-hex", "FF5D30C7"),
                Check::Text("color-sheet-inline-percent", "78%"),
                Check::Visible("color-sheet-inline-val-h"),
                Check::Text("color-sheet-inline-val-a", "78"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::Tap("color-picker-sheet-inline-mode-next"),
                    checks: &[Check::Visible("color-sheet-inline-val-r")],
                },
                Step {
                    input: Input::Tap("color-picker-sheet-inline-mode-next"),
                    checks: &[Check::Visible("color-sheet-inline-val-hex")],
                },
                Step {
                    input: Input::Tap("color-picker-sheet-inline-mode-prev"),
                    checks: &[Check::Visible("color-sheet-inline-val-r")],
                },
                Step {
                    input: Input::Tap("color-picker-sheet-inline-mode-prev"),
                    checks: &[Check::Visible("color-sheet-inline-val-h")],
                },
            ])
            .await;
        }
        Scenario::RecentSwatchesUpdateReadouts => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("color-picker-sheet-inline-swatch-1"),
                    checks: &[
                        Check::Text("color-sheet-inline-hex", "346AE0C7"),
                        Check::Text("color-sheet-inline-val-h", "221"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-sheet-inline-swatch-10"),
                    checks: &[Check::Text("color-sheet-inline-hex", "2BC491C7")],
                },
            ])
            .await;
        }
        Scenario::PopupSheetOpensAndSelectsRecentSwatch => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("color-picker-sheet"),
                    checks: &[
                        Check::Visible("color-sheet-popup-card"),
                        Check::Text("color-sheet-popup-hex", "FF5D30C7"),
                    ],
                },
                Step {
                    input: Input::Tap("color-picker-sheet-popup-swatch-1"),
                    checks: &[Check::Text("color-sheet-popup-hex", "346AE0C7")],
                },
                Step {
                    input: Input::DismissPopup,
                    checks: &[Check::Absent("color-sheet-popup-card")],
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
                        Check::Visible("color-sheet-inline-card"),
                        Check::Text("color-sheet-inline-hex", "FF5D30C7"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("color-sheet-inline-card"),
                        Check::Text("color-sheet-inline-hex", "FF5D30C7"),
                    ],
                },
            ])
            .await;
        }
    }
}
