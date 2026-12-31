//! Define the shared live `Checkbox` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveCheckboxSpec, Step},
    live_protocol::{Check, Input, LiveCheckboxPanel, SectionCard, SizeOption, TriState},
};

const INITIAL_STATES: [(&str, TriState, bool); 12] = [
    ("checkbox-updates", TriState::Unchecked, true),
    ("checkbox-remember", TriState::Checked, true),
    ("checkbox-unlabelled", TriState::Unchecked, true),
    ("checkbox-all", TriState::Indeterminate, true),
    ("checkbox-readme", TriState::Checked, true),
    ("checkbox-cargo", TriState::Unchecked, true),
    ("checkbox-main", TriState::Unchecked, true),
    ("checkbox-disabled-on", TriState::Checked, false),
    ("checkbox-disabled-off", TriState::Unchecked, false),
    ("checkbox-automatic", TriState::Unchecked, true),
    ("checkbox-notify", TriState::Unchecked, true),
    ("checkbox-terms", TriState::Unchecked, true),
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
            Check::CheckboxState("checkbox-remember", TriState::Checked),
            Check::CheckboxState("checkbox-all", TriState::Indeterminate),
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
            Check::CheckboxState("checkbox-remember", TriState::Checked),
            Check::CheckboxState("checkbox-all", TriState::Indeterminate),
        ],
    },
];

pub(super) const DEFAULT_AND_UNLABELLED_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("checkbox-updates"),
        checks: &[
            Check::CheckboxState("checkbox-updates", TriState::Checked),
            Check::CheckboxState("checkbox-remember", TriState::Checked),
        ],
    },
    Step {
        input: Input::Tap("checkbox-remember"),
        checks: &[
            Check::CheckboxState("checkbox-updates", TriState::Checked),
            Check::CheckboxState("checkbox-remember", TriState::Unchecked),
        ],
    },
    Step {
        input: Input::Tap("checkbox-unlabelled"),
        checks: &[Check::CheckboxState(
            "checkbox-unlabelled",
            TriState::Checked,
        )],
    },
    Step {
        input: Input::Tap("checkbox-unlabelled"),
        checks: &[Check::CheckboxState(
            "checkbox-unlabelled",
            TriState::Unchecked,
        )],
    },
    Step {
        input: Input::PressSpace("checkbox-updates"),
        checks: &[Check::CheckboxState(
            "checkbox-updates",
            TriState::Unchecked,
        )],
    },
    Step {
        input: Input::Tap("checkbox-remember"),
        checks: &[Check::CheckboxState("checkbox-remember", TriState::Checked)],
    },
];

pub(super) const INDETERMINATE_AND_DISABLED_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[
            Check::CheckboxState("checkbox-all", TriState::Indeterminate),
            Check::CheckboxState("checkbox-readme", TriState::Checked),
            Check::CheckboxState("checkbox-cargo", TriState::Unchecked),
            Check::CheckboxState("checkbox-main", TriState::Unchecked),
        ],
    },
    Step {
        input: Input::Tap("checkbox-cargo"),
        checks: &[
            Check::CheckboxState("checkbox-cargo", TriState::Checked),
            Check::CheckboxState("checkbox-all", TriState::Indeterminate),
        ],
    },
    Step {
        input: Input::Tap("checkbox-main"),
        checks: &[
            Check::CheckboxState("checkbox-main", TriState::Checked),
            Check::CheckboxState("checkbox-all", TriState::Checked),
        ],
    },
    Step {
        input: Input::Tap("checkbox-all"),
        checks: &[
            Check::CheckboxState("checkbox-all", TriState::Unchecked),
            Check::CheckboxState("checkbox-readme", TriState::Unchecked),
            Check::CheckboxState("checkbox-cargo", TriState::Unchecked),
            Check::CheckboxState("checkbox-main", TriState::Unchecked),
        ],
    },
    Step {
        input: Input::Tap("checkbox-all"),
        checks: &[
            Check::CheckboxState("checkbox-all", TriState::Checked),
            Check::CheckboxState("checkbox-readme", TriState::Checked),
            Check::CheckboxState("checkbox-cargo", TriState::Checked),
            Check::CheckboxState("checkbox-main", TriState::Checked),
        ],
    },
    Step {
        input: Input::Tap("checkbox-cargo"),
        checks: &[Check::CheckboxState(
            "checkbox-all",
            TriState::Indeterminate,
        )],
    },
    Step {
        input: Input::Tap("checkbox-main"),
        checks: &[
            Check::CheckboxState("checkbox-all", TriState::Indeterminate),
            Check::CheckboxState("checkbox-readme", TriState::Checked),
            Check::CheckboxState("checkbox-cargo", TriState::Unchecked),
            Check::CheckboxState("checkbox-main", TriState::Unchecked),
        ],
    },
    Step {
        input: Input::TapDisabled("checkbox-disabled-on"),
        checks: &[
            Check::CheckboxEnabled("checkbox-disabled-on", false),
            Check::CheckboxState("checkbox-disabled-on", TriState::Checked),
        ],
    },
    Step {
        input: Input::TapDisabled("checkbox-disabled-off"),
        checks: &[
            Check::CheckboxEnabled("checkbox-disabled-off", false),
            Check::CheckboxState("checkbox-disabled-off", TriState::Unchecked),
        ],
    },
];

pub(super) const LABELS_SUPPORTING_AND_LINK_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("checkbox-automatic-help"),
        checks: &[Check::CheckboxState(
            "checkbox-automatic",
            TriState::Checked,
        )],
    },
    Step {
        input: Input::Tap("checkbox-automatic-help"),
        checks: &[Check::CheckboxState(
            "checkbox-automatic",
            TriState::Unchecked,
        )],
    },
    Step {
        input: Input::Tap("checkbox-notify"),
        checks: &[Check::CheckboxState("checkbox-notify", TriState::Checked)],
    },
    Step {
        input: Input::Tap("checkbox-notify"),
        checks: &[Check::CheckboxState("checkbox-notify", TriState::Unchecked)],
    },
    Step {
        input: Input::Tap("checkbox-terms-link"),
        checks: &[Check::CheckboxState("checkbox-terms", TriState::Unchecked)],
    },
    Step {
        input: Input::Tap("checkbox-terms"),
        checks: &[Check::CheckboxState("checkbox-terms", TriState::Checked)],
    },
    Step {
        input: Input::Tap("checkbox-terms"),
        checks: &[Check::CheckboxState("checkbox-terms", TriState::Unchecked)],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Checkbox")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Checkbox")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveCheckboxPanel>(driver: &mut D) {
    let mut spec = LiveCheckboxSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Checkbox")).await;
    spec.verify_check(Check::Description(
        "Select one or more independent options.",
    ))
    .await;
    spec.verify_check(Check::SizeLabel("Size: Medium")).await;
    spec.verify_check(Check::SizeMenuClosed).await;

    for section in SectionCard::ALL {
        let (title_id, title_text) = section.title();
        let (desc_id, desc_text) = section.description();
        spec.verify_check(Check::TextEquals(title_id, title_text))
            .await;
        spec.verify_check(Check::TextEquals(desc_id, desc_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for (id, state, enabled) in INITIAL_STATES {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::CheckboxEnabled(id, enabled)).await;
        spec.verify_check(Check::CheckboxState(id, state)).await;
    }

    for (id, expected) in [
        (
            "checkbox-automatic-help",
            "Download updates when the application is idle.",
        ),
        ("checkbox-terms-before", "Read the"),
        ("checkbox-terms-link", "terms of service"),
        ("checkbox-terms-after", "before continuing."),
    ] {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
}

pub(super) async fn run_toolbar_sizes<D: LiveCheckboxPanel>(driver: &mut D) {
    LiveCheckboxSpec::new(driver)
        .run_steps(TOOLBAR_SIZES_FLOW)
        .await;
}

pub(super) async fn run_default_and_unlabelled<D: LiveCheckboxPanel>(driver: &mut D) {
    LiveCheckboxSpec::new(driver)
        .run_steps(DEFAULT_AND_UNLABELLED_FLOW)
        .await;
}

pub(super) async fn run_indeterminate_and_disabled<D: LiveCheckboxPanel>(driver: &mut D) {
    LiveCheckboxSpec::new(driver)
        .run_steps(INDETERMINATE_AND_DISABLED_FLOW)
        .await;
}

pub(super) async fn run_labels_supporting_and_link<D: LiveCheckboxPanel>(driver: &mut D) {
    LiveCheckboxSpec::new(driver)
        .run_steps(LABELS_SUPPORTING_AND_LINK_FLOW)
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveCheckboxPanel>(driver: &mut D) {
    LiveCheckboxSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Checkbox` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    ToolbarSizes,
    DefaultAndUnlabelled,
    IndeterminateAndDisabled,
    LabelsSupportingAndLink,
    ThemeToggle,
}

/// Execute one shared `Checkbox` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveCheckboxPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::ToolbarSizes => run_toolbar_sizes(driver).await,
        Scenario::DefaultAndUnlabelled => run_default_and_unlabelled(driver).await,
        Scenario::IndeterminateAndDisabled => run_indeterminate_and_disabled(driver).await,
        Scenario::LabelsSupportingAndLink => run_labels_supporting_and_link(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
