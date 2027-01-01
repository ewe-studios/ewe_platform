//! Shared `InputGroup` acceptance scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveInputGroupSpec, Step},
    live_protocol::{Check, Input, LiveInputGroupPanel},
};

/// Enumerate shared live acceptance scenarios for the `InputGroup` panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    InitialSectionsAndDefaultSearchRender,
    TextAddonsAndButtonsWork,
    DropdownMenusAndPopoverWork,
    ActionsShortcutValidationAndDisabledStates,
    ComposersFormAndChatWork,
    ThemeTogglePreservesInputGroupSections,
}

/// Execute one shared `InputGroup` scenario against any live host driver.
#[allow(clippy::too_many_lines)]
pub(super) async fn run_scenario<D: LiveInputGroupPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveInputGroupSpec::new(driver);
    match scenario {
        Scenario::InitialSectionsAndDefaultSearchRender => {
            spec.verify_all(&[
                Check::Text("input-group-default-heading", "Default"),
                Check::Visible("input-group-default-frame"),
                Check::Text("input-group-default-count", "12 results"),
                Check::Text("input-group-alignment-heading", "Alignment"),
                Check::Visible("input-group-alignment-frame"),
                Check::Text("input-group-icons-heading", "Icons"),
                Check::Visible("input-group-icons-frame"),
                Check::Text("input-group-text-heading", "Text"),
                Check::Visible("input-group-text-frame"),
                Check::Text("input-group-buttons-heading", "Buttons"),
                Check::Visible("input-group-buttons-frame"),
                Check::Text("input-group-sizes-heading", "Sizes"),
                Check::Visible("input-group-sizes-frame"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::TypeText("input-group-default-search", "button"),
                    checks: &[Check::Text("input-group-default-count", "1 results")],
                },
                Step {
                    input: Input::TypeText("input-group-default-search", ""),
                    checks: &[Check::Text("input-group-default-count", "12 results")],
                },
            ])
            .await;
        }
        Scenario::TextAddonsAndButtonsWork => {
            spec.verify_all(&[
                Check::Text("input-group-text-https", "https://"),
                Check::Draft("input-group-text-website", "gpui-kit.com"),
                Check::Text("input-group-text-dollar", "$"),
                Check::Text("input-group-text-usd", "USD"),
                Check::Text("input-group-text-prefix", "https://"),
                Check::Draft("input-group-text-domain", "example"),
                Check::Text("input-group-text-suffix", ".com"),
                Check::Text("input-group-text-company", "@company.com"),
                Check::Draft("input-group-buttons-url", "https://gpui-kit.com"),
                Check::Enabled("input-group-buttons-url"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::Tap("input-group-text-favorite"),
                    checks: &[Check::Visible("input-group-text-favorite")],
                },
                Step {
                    input: Input::Tap("input-group-buttons-copy"),
                    checks: &[Check::Visible("input-group-buttons-copy")],
                },
                Step {
                    input: Input::Tap("input-group-buttons-toggle-password"),
                    checks: &[Check::Visible("input-group-buttons-toggle-password")],
                },
            ])
            .await;
        }
        Scenario::DropdownMenusAndPopoverWork => {
            spec.verify_all(&[
                Check::Draft("input-group-menu-filename", "notes.txt"),
                Check::Absent("input-group-menu-file-popup"),
                Check::Absent("input-group-menu-scope-popup"),
                Check::Absent("input-group-menu-country-popup"),
                Check::Absent("input-group-popover-panel"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::Tap("input-group-menu-file-trigger"),
                    checks: &[Check::Visible("input-group-menu-file-popup")],
                },
                Step {
                    input: Input::Tap("input-group-menu-file-clear"),
                    checks: &[
                        Check::Absent("input-group-menu-file-popup"),
                        Check::Draft("input-group-menu-filename", ""),
                    ],
                },
                Step {
                    input: Input::Tap("input-group-menu-file-trigger"),
                    checks: &[Check::Visible("input-group-menu-file-popup")],
                },
                Step {
                    input: Input::Tap("input-group-menu-file-reset"),
                    checks: &[
                        Check::Absent("input-group-menu-file-popup"),
                        Check::Draft("input-group-menu-filename", "notes.txt"),
                    ],
                },
                Step {
                    input: Input::Tap("input-group-menu-scope-trigger"),
                    checks: &[Check::Visible("input-group-menu-scope-popup")],
                },
                Step {
                    input: Input::Tap("input-group-menu-scope-1"),
                    checks: &[
                        Check::Absent("input-group-menu-scope-popup"),
                        Check::Text("input-group-menu-scope-trigger-label", "Blog posts"),
                    ],
                },
                Step {
                    input: Input::Tap("input-group-menu-country-trigger"),
                    checks: &[Check::Visible("input-group-menu-country-popup")],
                },
                Step {
                    input: Input::Tap("input-group-menu-country-2"),
                    checks: &[
                        Check::Absent("input-group-menu-country-popup"),
                        Check::Text("input-group-menu-country-trigger-label", "+46"),
                    ],
                },
                Step {
                    input: Input::Tap("input-group-popover-trigger"),
                    checks: &[
                        Check::Visible("input-group-popover-panel"),
                        Check::Text("input-group-popover-title", "Address details"),
                        Check::Text("input-group-popover-address", "https://gpui-kit.com"),
                    ],
                },
                Step {
                    input: Input::TypeText("input-group-popover-host", "example.org"),
                    checks: &[Check::Text(
                        "input-group-popover-address",
                        "https://example.org",
                    )],
                },
            ])
            .await;
        }
        Scenario::ActionsShortcutValidationAndDisabledStates => {
            spec.verify_all(&[
                Check::Draft("input-group-actions-project", "Input Group"),
                Check::Text("input-group-loading-status", "Please wait…"),
                Check::Text("input-group-spinner-3-status", "Saving…"),
                Check::Text(
                    "input-group-validation-email-message",
                    "Validation comes from the application's field value.",
                ),
                Check::Disabled("input-group-disabled-input"),
                Check::Disabled("input-group-disabled-search"),
                Check::Disabled("input-group-disabled-invalid-input"),
                Check::Text(
                    "input-group-disabled-invalid-message",
                    "The error remains visible while editing is unavailable.",
                ),
                Check::Disabled("input-group-ta-disabled"),
                Check::Disabled("input-group-ta-disabled-post"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::Tap("input-group-actions-clear"),
                    checks: &[Check::Draft("input-group-actions-project", "")],
                },
                Step {
                    input: Input::Tap("input-group-actions-reset"),
                    checks: &[Check::Draft("input-group-actions-project", "Input Group")],
                },
                Step {
                    input: Input::SubmitText("input-group-shortcut-search", "Calendar"),
                    checks: &[Check::Text(
                        "input-group-shortcut-result",
                        "Submitted search: Calendar",
                    )],
                },
                Step {
                    input: Input::TypeText("input-group-validation-email", "bad"),
                    checks: &[Check::Text(
                        "input-group-validation-email-message",
                        "Enter an email address such as you@example.com.",
                    )],
                },
                Step {
                    input: Input::TypeText("input-group-validation-email", "ada@example.com"),
                    checks: &[Check::Text(
                        "input-group-validation-email-message",
                        "Validation comes from the application's field value.",
                    )],
                },
                Step {
                    input: Input::TryTapDisabled("input-group-disabled-search"),
                    checks: &[
                        Check::Disabled("input-group-disabled-search"),
                        Check::Draft("input-group-disabled-input", "Unavailable"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ComposersFormAndChatWork => {
            spec.verify_all(&[
                Check::Text("input-group-ta-counter-footer", "120 characters left"),
                Check::Text("input-group-script-run-count", "Run count: 0"),
                Check::Disabled("input-group-comment-cancel"),
                Check::Disabled("input-group-comment-post"),
                Check::Disabled("input-group-autogrow-submit"),
                Check::Text("input-group-chat-count", "0/280"),
                Check::Disabled("input-group-chat-send"),
                Check::Absent("input-group-chat-attachment"),
            ])
            .await;
            spec.run_steps(&[
                Step {
                    input: Input::TypeText("input-group-ta-counter", "Hello"),
                    checks: &[Check::Text(
                        "input-group-ta-counter-footer",
                        "115 characters left",
                    )],
                },
                Step {
                    input: Input::Tap("input-group-script-run"),
                    checks: &[Check::Text("input-group-script-run-count", "Run count: 1")],
                },
                Step {
                    input: Input::TypeText("input-group-comment-editor", "Hello"),
                    checks: &[
                        Check::Enabled("input-group-comment-cancel"),
                        Check::Enabled("input-group-comment-post"),
                        Check::Text("input-group-comment-count", "5 characters"),
                    ],
                },
                Step {
                    input: Input::Tap("input-group-comment-post"),
                    checks: &[Check::Text("input-group-comment-posted", "Posted: Hello")],
                },
                Step {
                    input: Input::TypeText("input-group-autogrow-editor", "Hello"),
                    checks: &[Check::Enabled("input-group-autogrow-submit")],
                },
                Step {
                    input: Input::Tap("input-group-autogrow-submit"),
                    checks: &[Check::Text(
                        "input-group-autogrow-submitted",
                        "Submitted: Hello",
                    )],
                },
                Step {
                    input: Input::Tap("input-group-contact-save"),
                    checks: &[Check::Text(
                        "input-group-contact-saved",
                        "Saved: Ada Lovelace — ada@example.com",
                    )],
                },
                Step {
                    input: Input::TypeText("input-group-chat-editor", "Hello"),
                    checks: &[
                        Check::Text("input-group-chat-count", "5/280"),
                        Check::Enabled("input-group-chat-send"),
                    ],
                },
                Step {
                    input: Input::Tap("input-group-chat-attach"),
                    checks: &[Check::Visible("input-group-chat-attachment")],
                },
                Step {
                    input: Input::Tap("input-group-chat-send"),
                    checks: &[
                        Check::Text("input-group-chat-receipt", "Sent: Hello"),
                        Check::Absent("input-group-chat-attachment"),
                    ],
                },
            ])
            .await;
        }
        Scenario::ThemeTogglePreservesInputGroupSections => {
            spec.run_steps(&[
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(true),
                        Check::Text("input-group-default-heading", "Default"),
                        Check::Visible("input-group-default-frame"),
                        Check::Visible("input-group-alignment-frame"),
                        Check::Visible("input-group-icons-frame"),
                        Check::Visible("input-group-text-frame"),
                    ],
                },
                Step {
                    input: Input::ToggleTheme,
                    checks: &[
                        Check::ThemeDark(false),
                        Check::Text("input-group-default-heading", "Default"),
                        Check::Visible("input-group-default-frame"),
                    ],
                },
            ])
            .await;
        }
    }
}
