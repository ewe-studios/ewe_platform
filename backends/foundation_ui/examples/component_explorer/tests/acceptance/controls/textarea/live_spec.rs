//! Shared `Textarea` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveTextareaSpec, Step},
    live_protocol::{Check, Input, LiveTextareaPanel},
};

/// Enumerate shared live acceptance scenarios for the `Textarea` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndHeadingsRender,
    InsertReplaceAndSizeMenuWork,
    ComposerAndNotesTypingWork,
    TokensWorkflowSaveRestoreSendReadonlyDisabled,
    ThemeTogglePreservesTextareaSections,
}

/// Execute one shared `Textarea` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveTextareaPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveTextareaSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndHeadingsRender => {
            spec.verify_all(&[
                Check::Text("textarea-size", "Size: Medium"),
                Check::Text("textarea-notes-heading", "Textarea"),
                Check::Visible("textarea-notes-frame"),
                Check::Visible("textarea-notes"),
                Check::Text("textarea-notes-position", "0:0"),
                Check::Text("textarea-no-wrap-heading", "No Wrap"),
                Check::Visible("textarea-no-wrap-frame"),
                Check::Visible("textarea-no-wrap"),
                Check::Text("textarea-auto-grow-heading", "Auto Grow"),
                Check::Visible("textarea-auto-grow-frame"),
                Check::Visible("textarea-auto-grow"),
                Check::Text("textarea-spell-check-heading", "Spell Check"),
                Check::Visible("textarea-spell-check-frame"),
                Check::Visible("textarea-spell-check"),
                Check::Text(
                    "textarea-auto-grow-no-wrap-heading",
                    "Auto Grow with No Wrap",
                ),
                Check::Visible("textarea-auto-grow-no-wrap"),
                Check::Text("textarea-chat-heading", "Submit on Enter (Chat)"),
                Check::Visible("textarea-chat"),
                Check::Text("textarea-chat-count", "0"),
                Check::Text("textarea-composer-heading", "Paste Images (Composer)"),
                Check::Visible("textarea-composer"),
                Check::Absent("textarea-composer-attachments"),
                Check::Text("textarea-tokens-heading", "Atomic inline tokens"),
                Check::Visible("textarea-tokens"),
                Check::Enabled("textarea-tokens-restore", false),
                Check::Absent("textarea-tokens-status"),
            ])
            .await;
        }
        Scenario::InsertReplaceAndSizeMenuWork => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("textarea-notes-insert"),
                    checks: &[
                        Check::DraftStartsWith("textarea-notes", "Hello 你好Hello 世界"),
                        Check::Text("textarea-notes-position", "0:8"),
                    ],
                },
                Step {
                    input: Input::Tap("textarea-notes-replace"),
                    checks: &[
                        Check::Draft("textarea-notes", "Hello 你好"),
                        Check::Text("textarea-notes-position", "0:8"),
                    ],
                },
                Step {
                    input: Input::Tap("textarea-size"),
                    checks: &[Check::Visible("textarea-size-menu")],
                },
                Step {
                    input: Input::Tap("textarea-size-large"),
                    checks: &[
                        Check::Absent("textarea-size-menu"),
                        Check::Text("textarea-size", "Size: Large"),
                    ],
                },
                Step {
                    input: Input::Tap("textarea-size"),
                    checks: &[Check::Visible("textarea-size-menu")],
                },
                Step {
                    input: Input::Tap("textarea-size-medium"),
                    checks: &[
                        Check::Absent("textarea-size-menu"),
                        Check::Text("textarea-size", "Size: Medium"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ComposerAndNotesTypingWork => {
            spec.run_steps(&[
                Step {
                    input: Input::TypeText("textarea-composer", "Release notes draft"),
                    checks: &[
                        Check::Draft("textarea-composer", "Release notes draft"),
                        Check::Absent("textarea-composer-attachments"),
                    ],
                },
                Step {
                    input: Input::TypeText("textarea-chat", "Hello from live test"),
                    checks: &[
                        Check::Draft("textarea-chat", "Hello from live test"),
                        Check::Text("textarea-chat-count", "0"),
                    ],
                },
            ])
            .await;
        }
        Scenario::TokensWorkflowSaveRestoreSendReadonlyDisabled => {
            spec.run_steps(&[
                Step {
                    input: Input::Tap("textarea-tokens-save"),
                    checks: &[
                        Check::Enabled("textarea-tokens-restore", true),
                        Check::Text("textarea-tokens-status", "Draft saved"),
                    ],
                },
                Step {
                    input: Input::Tap("textarea-tokens-cmd"),
                    checks: &[Check::TextContains("textarea-tokens-text", "/commit-pr")],
                },
                Step {
                    input: Input::Tap("textarea-tokens-restore"),
                    checks: &[Check::Text("textarea-tokens-status", "Draft restored")],
                },
                Step {
                    input: Input::Tap("textarea-tokens-chip-0"),
                    checks: &[Check::Text(
                        "textarea-tokens-status",
                        "Would run /commit-pr",
                    )],
                },
                Step {
                    input: Input::Tap("textarea-tokens-send"),
                    checks: &[Check::TextContains(
                        "textarea-tokens-status",
                        "with 4 references",
                    )],
                },
                Step {
                    input: Input::Tap("textarea-tokens-readonly"),
                    checks: &[
                        Check::Enabled("textarea-tokens-cmd", false),
                        Check::Enabled("textarea-tokens-restore", false),
                    ],
                },
                Step {
                    input: Input::Tap("textarea-tokens-disabled"),
                    checks: &[
                        Check::Enabled("textarea-tokens", false),
                        Check::Enabled("textarea-tokens-send", false),
                        Check::Enabled("textarea-tokens-save", false),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesTextareaSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Visible("textarea-notes-frame"),
                        Check::Visible("textarea-no-wrap-frame"),
                        Check::Visible("textarea-auto-grow-frame"),
                        Check::Visible("textarea-spell-check-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Visible("textarea-notes-frame"),
                        Check::Visible("textarea-no-wrap-frame"),
                        Check::Visible("textarea-auto-grow-frame"),
                        Check::Visible("textarea-spell-check-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
