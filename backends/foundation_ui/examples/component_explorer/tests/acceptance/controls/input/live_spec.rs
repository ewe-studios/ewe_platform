//! Define the shared live `Input` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveInputSpec, Step},
    live_protocol::{Check, Input, LiveInputPanel, SectionCard, SizeOption},
};

pub(super) const CONTENT_TYPE_FIELDS: [(&str, &str); 12] = [
    ("input-ct-name", "Jane Doe"),
    ("input-ct-username", "jane.doe"),
    ("input-ct-password", "current-password"),
    ("input-ct-new-password", "new-password"),
    ("input-ct-otp", "123456"),
    ("input-ct-email", "jane.doe@example.com"),
    ("input-ct-phone", "+1 415 555 0198"),
    ("input-ct-url", "https://example.com"),
    ("input-ct-card", "4242 4242 4242 4242"),
    ("input-ct-exp", "12/28"),
    ("input-ct-cvc", "123"),
    ("input-ct-postal", "94107"),
];

pub(super) const VISIBLE_CONTROLS: [&str; 32] = [
    "input-default-1",
    "input-default-1-clear",
    "input-default-2",
    "input-state-disabled",
    "input-state-readonly",
    "input-state-password",
    "input-state-password-toggle",
    "input-state-password-clear",
    "input-ct-password-toggle",
    "input-ct-new-password-toggle",
    "input-ct-cvc-toggle",
    "input-align-center",
    "input-align-right",
    "input-prefix",
    "input-prefix-search-icon",
    "input-both",
    "input-both-search-icon",
    "input-both-info",
    "input-suffix",
    "input-suffix-info",
    "input-complete",
    "input-complete-clear",
    "input-complete-info",
    "input-complete-disabled",
    "input-complete-disabled-info",
    "input-currency",
    "input-phone",
    "input-pattern",
    "input-validation",
    "input-escape",
    "input-focused-value",
    "input-custom-field",
];

pub(super) const TOKEN_AND_MENU_CONTROLS: [&str; 17] = [
    "input-context-field",
    "input-color-field",
    "input-single-tokens",
    "input-single-tokens-cmd",
    "input-single-tokens-img",
    "input-single-tokens-skill",
    "input-single-tokens-mention",
    "input-single-tokens-send",
    "input-single-tokens-save",
    "input-single-tokens-restore",
    "input-single-tokens-readonly",
    "input-single-tokens-disabled",
    "input-single-tokens-text",
    "input-single-tokens-refs",
    "input-single-tokens-chips",
    "input-metric-field",
    "input-completion-field",
];

const DEFAULT_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

const LARGE_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", false),
    ("Large", true),
];

pub(super) const TOOLBAR_SIZES_FLOW: &[Step] = &[
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(DEFAULT_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::XSmall),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::XSmall.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Small),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::Small.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Large),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::Large.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(LARGE_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Medium),
        checks: &[
            Check::SizeMenuClosed,
            Check::SizeLabel(SizeOption::Medium.toolbar_label()),
        ],
    },
];

pub(super) const DEFAULT_CLEAR_AND_PASSWORD_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("input-default-1-clear"),
        checks: &[
            Check::ElementAbsent("input-default-1-clear"),
            Check::FieldValue("input-default-1", ""),
        ],
    },
    Step {
        input: Input::TypeText("input-default-1", "Hello Explorer"),
        checks: &[
            Check::ElementVisible("input-default-1-clear"),
            Check::FieldValue("input-default-1", "Hello Explorer"),
        ],
    },
    Step {
        input: Input::TypeText("input-default-2", "qa@example.com"),
        checks: &[Check::FieldValue("input-default-2", "qa@example.com")],
    },
    Step {
        input: Input::Observe,
        checks: &[
            Check::FieldMasked("input-state-password", true),
            Check::FieldMasked("input-ct-password", true),
            Check::FieldMasked("input-ct-new-password", true),
            Check::FieldMasked("input-ct-cvc", true),
        ],
    },
    Step {
        input: Input::Tap("input-state-password-toggle"),
        checks: &[Check::FieldMasked("input-state-password", false)],
    },
    Step {
        input: Input::Tap("input-state-password-toggle"),
        checks: &[Check::FieldMasked("input-state-password", true)],
    },
    Step {
        input: Input::Tap("input-state-password-clear"),
        checks: &[
            Check::ElementAbsent("input-state-password-clear"),
            Check::FieldValue("input-state-password", ""),
        ],
    },
    Step {
        input: Input::Tap("input-ct-password-toggle"),
        checks: &[Check::FieldMasked("input-ct-password", false)],
    },
];

pub(super) const PREFIX_FORMAT_AND_ESCAPE_FLOW: &[Step] = &[
    Step {
        input: Input::TypeText("input-prefix", "search"),
        checks: &[
            Check::ElementVisible("input-prefix-clear"),
            Check::FieldValue("input-prefix", "search"),
        ],
    },
    Step {
        input: Input::Tap("input-prefix-clear"),
        checks: &[
            Check::ElementAbsent("input-prefix-clear"),
            Check::FieldValue("input-prefix", ""),
        ],
    },
    Step {
        input: Input::TypeText("input-both", "both"),
        checks: &[
            Check::ElementVisible("input-both-clear"),
            Check::FieldValue("input-both", "both"),
        ],
    },
    Step {
        input: Input::TypeText("input-suffix", "Ab9"),
        checks: &[
            Check::ElementVisible("input-suffix-clear"),
            Check::FieldValue("input-suffix", "Ab9"),
        ],
    },
    Step {
        input: Input::Tap("input-complete-clear"),
        checks: &[
            Check::ElementAbsent("input-complete-clear"),
            Check::FieldValue("input-complete", ""),
        ],
    },
    Step {
        input: Input::TypeText("input-currency", "1234.5"),
        checks: &[Check::TextContains("input-currency-value", "1234.5")],
    },
    Step {
        input: Input::TypeText("input-phone", "4155550198"),
        checks: &[
            Check::TextContains("input-phone-value", "(415)-555-0198"),
            Check::TextContains("input-phone-unmask", "4155550198"),
        ],
    },
    Step {
        input: Input::TypeText("input-pattern", "abc123def"),
        checks: &[
            Check::TextContains("input-pattern-value", "abc-123-def"),
            Check::TextContains("input-pattern-unmask", "abc123def"),
        ],
    },
    Step {
        input: Input::TypeText("input-validation", "12.5"),
        checks: &[Check::FieldValue("input-validation", "12.5")],
    },
    Step {
        input: Input::TypeText("input-escape", "esc"),
        checks: &[
            Check::ElementVisible("input-escape-clear"),
            Check::FieldValue("input-escape", "esc"),
        ],
    },
    Step {
        input: Input::Tap("input-escape-clear"),
        checks: &[
            Check::ElementAbsent("input-escape-clear"),
            Check::FieldValue("input-escape", ""),
        ],
    },
];

pub(super) const CONTEXT_TOKENS_AND_MENUS_FLOW: &[Step] = &[
    Step {
        input: Input::TypeText("input-context-field", "hello"),
        checks: &[Check::FieldValue("input-context-field", "hello")],
    },
    Step {
        input: Input::Tap("input-context-open"),
        checks: &[Check::ElementVisible("input-context-popup")],
    },
    Step {
        input: Input::Tap("input-context-custom"),
        checks: &[
            Check::ElementAbsent("input-context-popup"),
            Check::TextEquals("input-context-status", "Selected: hello"),
        ],
    },
    Step {
        input: Input::Tap("input-single-tokens-cmd"),
        checks: &[Check::TextContains(
            "input-single-tokens-text",
            "/commit-pr",
        )],
    },
    Step {
        input: Input::Tap("input-single-tokens-save"),
        checks: &[Check::TextEquals(
            "input-single-tokens-status",
            "Draft saved",
        )],
    },
    Step {
        input: Input::Tap("input-single-tokens-chip-0"),
        checks: &[Check::TextEquals(
            "input-single-tokens-status",
            "Would open Alice's profile",
        )],
    },
    Step {
        input: Input::Tap("input-single-tokens-send"),
        checks: &[Check::TextContains("input-single-tokens-status", "Sent")],
    },
    Step {
        input: Input::Tap("input-single-tokens-readonly"),
        checks: &[Check::FieldReadOnly("input-single-tokens", true)],
    },
    Step {
        input: Input::Tap("input-single-tokens-readonly"),
        checks: &[Check::FieldReadOnly("input-single-tokens", false)],
    },
    Step {
        input: Input::Tap("input-single-tokens-disabled"),
        checks: &[Check::FieldEnabled("input-single-tokens", false)],
    },
    Step {
        input: Input::Tap("input-single-tokens-disabled"),
        checks: &[Check::FieldEnabled("input-single-tokens", true)],
    },
    Step {
        input: Input::TypeText("input-metric-field", "cpu"),
        checks: &[Check::ElementVisible("input-metric-popup")],
    },
    Step {
        input: Input::Tap("input-metric-item-0"),
        checks: &[
            Check::ElementAbsent("input-metric-popup"),
            Check::FieldValue("input-metric-field", "cpu.load"),
        ],
    },
    Step {
        input: Input::TypeText("input-completion-field", "echo $HO"),
        checks: &[Check::ElementVisible("input-completion-popup")],
    },
    Step {
        input: Input::Tap("input-completion-item-0"),
        checks: &[
            Check::ElementAbsent("input-completion-popup"),
            Check::TextEquals("input-completion-status", "Completed $HOME"),
        ],
    },
    Step {
        input: Input::SubmitText("input-completion-field", "plain command"),
        checks: &[Check::TextEquals(
            "input-completion-status",
            "Submitted \"plain command\"",
        )],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Input")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Input")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveInputPanel>(driver: &mut D) {
    let mut spec = LiveInputSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Input")).await;
    spec.verify_check(Check::SizeLabel("Size: Medium")).await;
    spec.verify_check(Check::SizeMenuClosed).await;

    for section in SectionCard::ALL {
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for id in VISIBLE_CONTROLS {
        spec.verify_check(Check::ElementVisible(id)).await;
    }

    for id in TOKEN_AND_MENU_CONTROLS {
        spec.verify_check(Check::ElementVisible(id)).await;
    }

    for (id, initial) in CONTENT_TYPE_FIELDS {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::FieldValue(id, initial)).await;
        spec.verify_check(Check::FieldEnabled(id, true)).await;
    }

    spec.verify_check(Check::FieldValue(
        "input-default-1",
        "Hello 世界，this is GPUI component, this is a long text.",
    ))
    .await;
    spec.verify_check(Check::FieldPlaceholder(
        "input-default-2",
        "Enter text here...",
    ))
    .await;
    spec.verify_check(Check::FieldEnabled("input-state-disabled", false))
        .await;
    spec.verify_check(Check::FieldReadOnly("input-state-readonly", true))
        .await;
    spec.verify_check(Check::FieldValue("input-align-center", "Centered Text"))
        .await;
    spec.verify_check(Check::FieldValue("input-align-right", "Right Aligned Text"))
        .await;
    spec.verify_check(Check::FieldEnabled("input-complete", true))
        .await;
    spec.verify_check(Check::FieldEnabled("input-complete-disabled", false))
        .await;
    spec.verify_check(Check::FieldValue(
        "input-color-field",
        "Custom text color input",
    ))
    .await;
}

pub(super) async fn run_toolbar_sizes<D: LiveInputPanel>(driver: &mut D) {
    LiveInputSpec::new(driver)
        .run_steps(TOOLBAR_SIZES_FLOW)
        .await;
}

pub(super) async fn run_default_clear_and_password<D: LiveInputPanel>(driver: &mut D) {
    LiveInputSpec::new(driver)
        .run_steps(DEFAULT_CLEAR_AND_PASSWORD_FLOW)
        .await;
}

pub(super) async fn run_prefix_format_and_escape<D: LiveInputPanel>(driver: &mut D) {
    LiveInputSpec::new(driver)
        .run_steps(PREFIX_FORMAT_AND_ESCAPE_FLOW)
        .await;
}

pub(super) async fn run_context_tokens_and_menus<D: LiveInputPanel>(driver: &mut D) {
    LiveInputSpec::new(driver)
        .run_steps(CONTEXT_TOKENS_AND_MENUS_FLOW)
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveInputPanel>(driver: &mut D) {
    LiveInputSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Input` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    ToolbarSizes,
    DefaultClearAndPassword,
    PrefixFormatAndEscape,
    ContextTokensAndMenus,
    ThemeToggle,
}

pub(super) async fn run_scenario<D: LiveInputPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::ToolbarSizes => run_toolbar_sizes(driver).await,
        Scenario::DefaultClearAndPassword => run_default_clear_and_password(driver).await,
        Scenario::PrefixFormatAndEscape => run_prefix_format_and_escape(driver).await,
        Scenario::ContextTokensAndMenus => run_context_tokens_and_menus(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
