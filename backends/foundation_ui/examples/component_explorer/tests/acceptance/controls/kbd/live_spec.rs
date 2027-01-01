//! Shared `Kbd` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveKbdSpec, Step},
    live_protocol::{Check, Input, LiveKbdPanel},
};

/// Enumerate shared live acceptance scenarios for the `Kbd` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    DefaultShortcutsSection,
    OutlinedShortcutsSection,
    LiteralLabelsSection,
    ThemeTogglePreservesGallery,
}

/// Execute one shared `Kbd` scenario against any live host driver.
pub(super) async fn run_scenario<D: LiveKbdPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveKbdSpec::new(driver);
    match scenario {
        Scenario::DefaultShortcutsSection => {
            spec.verify_all(&[
                Check::Text("kbd-default-title", "Default"),
                Check::Text(
                    "kbd-default-description",
                    "Displays single keys and multi-key shortcuts.",
                ),
                Check::Visible("kbd-default-frame"),
                Check::KeycapText("kbd-shift-p", "⇧⌘P", "Shift+Win+P"),
                Check::KeycapText("kbd-control-t", "⌃⌘T", "Ctrl+Win+T"),
                Check::KeycapText("kbd-minus", "⌘-", "Win+-"),
                Check::KeycapText("kbd-plus", "⌘+", "Win++"),
                Check::KeycapText("kbd-escape", "⎋", "Esc"),
                Check::KeycapText("kbd-backspace", "⌫", "Backspace"),
                Check::Text("kbd-slash", "/"),
                Check::KeycapText("kbd-enter", "⏎", "Enter"),
            ])
            .await;
        }
        Scenario::OutlinedShortcutsSection => {
            spec.verify_all(&[
                Check::Text("kbd-outlined-title", "Outlined"),
                Check::Text(
                    "kbd-outlined-description",
                    "An outlined treatment adds emphasis on dense surfaces.",
                ),
                Check::Visible("kbd-outlined-frame"),
                Check::KeycapText("kbd-outlined-shift-p", "⇧⌘P", "Shift+Win+P"),
                Check::KeycapText("kbd-outlined-control-t", "⌃⌘T", "Ctrl+Win+T"),
                Check::KeycapText("kbd-outlined-enter", "⏎", "Enter"),
            ])
            .await;
        }
        Scenario::LiteralLabelsSection => {
            spec.verify_all(&[
                Check::Text("kbd-label-title", "Label"),
                Check::Text(
                    "kbd-label-description",
                    "Shows text that is not a single keystroke, such as a range or a choice of keys.",
                ),
                Check::Visible("kbd-label-frame"),
                Check::Text("kbd-label-esc", "Esc"),
                Check::Text("kbd-label-range", "⌘1–9"),
                Check::Text("kbd-label-arrows", "↑↓"),
                Check::Text("kbd-label-choice", "Enter / Tab"),
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesGallery => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("kbd-default-title", "Default"),
                        Check::KeycapText("kbd-shift-p", "⇧⌘P", "Shift+Win+P"),
                        Check::Text("kbd-outlined-title", "Outlined"),
                        Check::KeycapText("kbd-outlined-enter", "⏎", "Enter"),
                        Check::Text("kbd-label-title", "Label"),
                        Check::Text("kbd-label-choice", "Enter / Tab"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("kbd-default-title", "Default"),
                        Check::KeycapText("kbd-plus", "⌘+", "Win++"),
                        Check::Text("kbd-label-range", "⌘1–9"),
                    ],
                },
            ])
            .await;
        }
    }
}
