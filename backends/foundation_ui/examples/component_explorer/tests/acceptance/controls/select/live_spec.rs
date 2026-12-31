//! Define shared live `Select` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveSelectSpec, Step},
    live_protocol::{Check, Input, LiveSelectPanel, SectionCard, SizeOption},
};

pub(super) const SEARCH_AND_CLEAR_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("select-country-trigger"),
        checks: &[
            Check::ElementPresent("select-country-menu", true),
            Check::ElementVisible("select-country-query"),
            Check::OptionSelected("select-country-ar", true),
        ],
    },
    Step {
        input: Input::TypeText("select-country-query", "japan"),
        checks: &[
            Check::TextEquals("select-country-group-J-heading", "J"),
            Check::ElementVisible("select-country-jp"),
            Check::ElementPresent("select-country-ar", false),
        ],
    },
    Step {
        input: Input::Tap("select-country-jp"),
        checks: &[
            Check::ElementPresent("select-country-menu", false),
            Check::TextEquals("select-country-trigger", "Japan (JP)"),
            Check::TextEquals("select-country-summary", r#"Country: Some("JP")"#),
            Check::ElementVisible("select-clear-country"),
        ],
    },
    Step {
        input: Input::Tap("select-clear-country"),
        checks: &[
            Check::TextEquals("select-country-trigger", "Please select"),
            Check::TextEquals("select-country-summary", "Country: None"),
            Check::ElementPresent("select-clear-country", false),
        ],
    },
];

pub(super) const MENU_WIDTH_AND_LONG_TITLE_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("select-fruit-trigger"),
        checks: &[
            Check::ElementPresent("select-fruit-menu", true),
            Check::ElementVisible("select-fruit-apple"),
            Check::ElementVisible("select-fruit-orange"),
            Check::ElementVisible("select-fruit-watermelon"),
        ],
    },
    Step {
        input: Input::TypeText("select-fruit-query", "watermelon"),
        checks: &[
            Check::ElementVisible("select-fruit-watermelon"),
            Check::ElementPresent("select-fruit-apple", false),
        ],
    },
    Step {
        input: Input::Tap("select-fruit-watermelon"),
        checks: &[
            Check::ElementPresent("select-fruit-menu", false),
            Check::TextEquals(
                "select-fruit-trigger",
                "Watermelon & This is a long long long long long long long long long title",
            ),
            Check::TextEquals(
                "select-fruit-summary",
                r#"fruit: Some("Watermelon & This is a long long long long long long long long long title")"#,
            ),
        ],
    },
];

pub(super) const DISABLED_REJECTS_INPUT_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[
            Check::ElementEnabled("select-locked-trigger", false),
            Check::TextEquals("select-locked-trigger", "Please select"),
            Check::ElementPresent("select-locked-menu", false),
        ],
    },
    Step {
        input: Input::TapDisabled("select-locked-trigger"),
        checks: &[
            Check::ElementEnabled("select-locked-trigger", false),
            Check::TextEquals("select-locked-trigger", "Please select"),
            Check::ElementPresent("select-locked-menu", false),
        ],
    },
];

pub(super) const TITLE_PREFIX_AND_MENU_HEIGHT_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("select-interface-trigger"),
        checks: &[
            Check::ElementPresent("select-interface-menu", true),
            Check::OptionSelected("select-interface-gpui", true),
            Check::ElementVisible("select-interface-slint"),
        ],
    },
    Step {
        input: Input::Tap("select-interface-slint"),
        checks: &[
            Check::ElementPresent("select-interface-menu", false),
            Check::TextEquals("select-interface-trigger", "UI: Slint"),
            Check::TextEquals("select-interface-summary", r#"UI: Some("Slint")"#),
            Check::TextEquals("select-compact-trigger", "UI: GPUI"),
        ],
    },
    Step {
        input: Input::Tap("select-compact-trigger"),
        checks: &[
            Check::ElementPresent("select-compact-menu", true),
            Check::OptionSelected("select-compact-gpui", true),
            Check::ElementVisible("select-compact-cocoa"),
        ],
    },
    Step {
        input: Input::Tap("select-compact-cocoa"),
        checks: &[
            Check::ElementPresent("select-compact-menu", false),
            Check::TextEquals("select-compact-trigger", "UI: Cocoa"),
            Check::TextEquals("select-interface-trigger", "UI: Slint"),
            Check::TextEquals("select-interface-summary", r#"UI: Some("Slint")"#),
        ],
    },
];

pub(super) const VARIABLE_ITEM_HEIGHT_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("var-select-location-trigger"),
        checks: &[
            Check::ElementPresent("var-select-location-menu", true),
            Check::OptionSelected("var-select-location-ask", true),
            Check::ElementVisible("var-select-location-computer"),
            Check::ElementVisible("var-select-location-server"),
            Check::ElementVisible("var-select-location-usb"),
        ],
    },
    Step {
        input: Input::Tap("var-select-location-server"),
        checks: &[
            Check::ElementPresent("var-select-location-menu", false),
            Check::TextEquals("var-select-location-trigger", "Home server"),
        ],
    },
    Step {
        input: Input::Tap("var-select-channel-trigger"),
        checks: &[
            Check::ElementPresent("var-select-channel-menu", true),
            Check::OptionSelected("var-select-channel-stable", true),
            Check::ElementVisible("var-select-channel-beta"),
            Check::ElementVisible("var-select-channel-nightly"),
            Check::ElementVisible("var-select-channel-pinned"),
        ],
    },
    Step {
        input: Input::Tap("var-select-channel-nightly"),
        checks: &[
            Check::ElementPresent("var-select-channel-menu", false),
            Check::TextEquals("var-select-channel-trigger", "Nightly"),
        ],
    },
];

pub(super) const SEARCH_AND_EMPTY_DISMISS_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("select-language-trigger"),
        checks: &[
            Check::ElementPresent("select-language-menu", true),
            Check::ElementVisible("select-language-rust"),
            Check::ElementVisible("select-language-go"),
        ],
    },
    Step {
        input: Input::TypeText("select-language-query", "rust"),
        checks: &[
            Check::ElementVisible("select-language-rust"),
            Check::ElementPresent("select-language-go", false),
        ],
    },
    Step {
        input: Input::Tap("select-language-rust"),
        checks: &[
            Check::ElementPresent("select-language-menu", false),
            Check::TextEquals("select-language-trigger", "Language: Rust"),
            Check::TextEquals("select-language-summary", r#"Language: Some("Rust")"#),
        ],
    },
    Step {
        input: Input::Tap("select-empty-trigger"),
        checks: &[
            Check::ElementPresent("select-empty-menu", true),
            Check::TextEquals("select-empty-empty", "No Data"),
        ],
    },
    Step {
        input: Input::Dismiss,
        checks: &[
            Check::ElementPresent("select-empty-menu", false),
            Check::TextEquals("select-empty-trigger", "Please select"),
        ],
    },
];

pub(super) const CUSTOM_APPEARANCE_PHONE_AND_SEND_FLOW: &[Step] = &[
    Step {
        input: Input::TypeText("select-phone", "123456"),
        checks: &[
            Check::InputValueEquals("select-phone", "123456"),
            Check::TextEquals("select-region-trigger", "CN"),
        ],
    },
    Step {
        input: Input::Tap("select-region-trigger"),
        checks: &[
            Check::ElementPresent("select-region-menu", true),
            Check::OptionSelected("select-region-cn", true),
            Check::ElementVisible("select-region-jp"),
        ],
    },
    Step {
        input: Input::Tap("select-region-jp"),
        checks: &[
            Check::ElementPresent("select-region-menu", false),
            Check::TextEquals("select-region-trigger", "JP"),
            Check::InputValueEquals("select-phone", "123456"),
        ],
    },
    Step {
        input: Input::Tap("select-send"),
        checks: &[Check::TextEquals("select-sent", "JP 123456")],
    },
];

pub(super) const TOOLBAR_SIZE_AND_OPTIONS_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("select-size"),
        checks: &[
            Check::ElementPresent("select-size-menu", true),
            Check::ElementVisible("select-size-extra-small"),
            Check::ElementVisible("select-size-small"),
            Check::ElementVisible("select-size-medium"),
            Check::ElementVisible("select-size-large"),
        ],
    },
    Step {
        input: Input::ChooseSize(SizeOption::XSmall),
        checks: &[
            Check::ElementPresent("select-size-menu", false),
            Check::TextEquals("select-size", SizeOption::XSmall.toolbar_label()),
            Check::TextEquals("select-country-trigger", "Argentina (AR)"),
        ],
    },
    Step {
        input: Input::Tap("select-size"),
        checks: &[Check::ElementPresent("select-size-menu", true)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Small),
        checks: &[
            Check::ElementPresent("select-size-menu", false),
            Check::TextEquals("select-size", SizeOption::Small.toolbar_label()),
        ],
    },
    Step {
        input: Input::Tap("select-size"),
        checks: &[Check::ElementPresent("select-size-menu", true)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Large),
        checks: &[
            Check::ElementPresent("select-size-menu", false),
            Check::TextEquals("select-size", SizeOption::Large.toolbar_label()),
        ],
    },
    Step {
        input: Input::Tap("select-size"),
        checks: &[Check::ElementPresent("select-size-menu", true)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Medium),
        checks: &[
            Check::ElementPresent("select-size-menu", false),
            Check::TextEquals("select-size", SizeOption::Medium.toolbar_label()),
        ],
    },
    Step {
        input: Input::Tap("select-options"),
        checks: &[
            Check::ElementPresent("select-options-menu", true),
            Check::ElementVisible("select-disabled"),
            Check::ElementVisible("select-native-mode"),
        ],
    },
    Step {
        input: Input::Tap("select-disabled"),
        checks: &[
            Check::ElementPresent("select-options-menu", false),
            Check::ElementEnabled("select-country-trigger", false),
            Check::ElementEnabled("select-fruit-trigger", false),
            Check::ElementEnabled("var-select-location-trigger", false),
            Check::ElementEnabled("select-region-trigger", true),
        ],
    },
    Step {
        input: Input::Tap("select-options"),
        checks: &[Check::ElementPresent("select-options-menu", true)],
    },
    Step {
        input: Input::Tap("select-disabled"),
        checks: &[
            Check::ElementPresent("select-options-menu", false),
            Check::ElementEnabled("select-country-trigger", true),
            Check::ElementEnabled("select-fruit-trigger", true),
            Check::ElementEnabled("var-select-location-trigger", true),
            Check::ElementEnabled("select-locked-trigger", false),
        ],
    },
    Step {
        input: Input::Tap("select-options"),
        checks: &[Check::ElementPresent("select-options-menu", true)],
    },
    Step {
        input: Input::Tap("select-native-mode"),
        checks: &[Check::ElementPresent("select-options-menu", false)],
    },
    Step {
        input: Input::Tap("select-options"),
        checks: &[Check::ElementPresent("select-options-menu", true)],
    },
    Step {
        input: Input::Tap("select-native-mode"),
        checks: &[Check::ElementPresent("select-options-menu", false)],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Select")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Select")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveSelectPanel>(driver: &mut D) {
    let mut spec = LiveSelectSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Select")).await;
    spec.verify_check(Check::Description(
        "Displays a list of options for the user to pick from\u{2014}triggered by a button.",
    ))
    .await;
    spec.verify_check(Check::TextEquals("select-size", "Size: Medium"))
        .await;
    spec.verify_check(Check::TextEquals("select-options", "Options"))
        .await;

    for section in SectionCard::ALL {
        let (heading_id, heading_text) = section.heading();
        let (desc_id, desc_text) = section.description();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::TextEquals(desc_id, desc_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for (id, expected, enabled) in [
        ("select-country-trigger", "Argentina (AR)", true),
        ("select-fruit-trigger", "Please select", true),
        ("select-locked-trigger", "Please select", false),
        ("select-interface-trigger", "UI: GPUI", true),
        ("select-compact-trigger", "UI: GPUI", true),
        ("var-select-location-trigger", "Ask every time", true),
        ("var-select-channel-trigger", "Stable", true),
        ("select-language-trigger", "Language", true),
        ("select-empty-trigger", "Please select", true),
        ("select-region-trigger", "CN", true),
    ] {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::TextEquals(id, expected)).await;
        spec.verify_check(Check::ElementEnabled(id, enabled)).await;
    }

    for (id, expected) in [
        ("select-country-summary", r#"Country: Some("AR")"#),
        ("select-fruit-summary", "fruit: None"),
        ("select-interface-summary", r#"UI: Some("GPUI")"#),
        ("select-language-summary", "Language: None"),
        ("select-other-text", "This is other text."),
    ] {
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
}

/// Enumerate every shared live `Select` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    SearchAndClearCountry,
    MenuWidthAndLongTitle,
    DisabledRejectsInput,
    TitlePrefixAndMenuHeight,
    VariableItemHeight,
    SearchAndEmptyDismiss,
    CustomAppearancePhoneAndSend,
    ToolbarSizeAndOptions,
    ThemeToggle,
}

/// Execute one shared `Select` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveSelectPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveSelectSpec::new(driver);
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::SearchAndClearCountry => spec.run_steps(SEARCH_AND_CLEAR_FLOW).await,
        Scenario::MenuWidthAndLongTitle => spec.run_steps(MENU_WIDTH_AND_LONG_TITLE_FLOW).await,
        Scenario::DisabledRejectsInput => spec.run_steps(DISABLED_REJECTS_INPUT_FLOW).await,
        Scenario::TitlePrefixAndMenuHeight => {
            spec.run_steps(TITLE_PREFIX_AND_MENU_HEIGHT_FLOW).await;
        }
        Scenario::VariableItemHeight => spec.run_steps(VARIABLE_ITEM_HEIGHT_FLOW).await,
        Scenario::SearchAndEmptyDismiss => spec.run_steps(SEARCH_AND_EMPTY_DISMISS_FLOW).await,
        Scenario::CustomAppearancePhoneAndSend => {
            spec.run_steps(CUSTOM_APPEARANCE_PHONE_AND_SEND_FLOW).await;
        }
        Scenario::ToolbarSizeAndOptions => spec.run_steps(TOOLBAR_SIZE_AND_OPTIONS_FLOW).await,
        Scenario::ThemeToggle => spec.run_steps(THEME_TOGGLE_FLOW).await,
    }
}
