//! Define the shared live `Switch` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveSwitchSpec, Step},
    live_protocol::{Check, Input, LiveSwitchPanel, SectionCard, SizeOption},
};

const INITIAL_STATES: [(&str, bool, bool); 9] = [
    ("switch-enabled", true, true),
    ("switch-security", false, true),
    ("switch-transcribe", false, true),
    ("switch-download", true, false),
    ("switch-locked", true, false),
    ("switch-airplane", true, false),
    ("switch-success", true, true),
    ("switch-destructive", false, true),
    ("switch-disabled", true, false),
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
            Check::SwitchState("switch-enabled", true),
            Check::SwitchState("switch-security", false),
            Check::SwitchState("switch-disabled", true),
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
            Check::SwitchState("switch-enabled", true),
            Check::SwitchState("switch-security", false),
            Check::SwitchState("switch-disabled", true),
        ],
    },
];

pub(super) const DEFAULT_AND_LONG_LABELS_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("switch-enabled"),
        checks: &[
            Check::SwitchState("switch-enabled", false),
            Check::SwitchState("switch-security", false),
        ],
    },
    Step {
        input: Input::Tap("switch-security"),
        checks: &[
            Check::SwitchState("switch-enabled", false),
            Check::SwitchState("switch-security", true),
        ],
    },
    Step {
        input: Input::PressSpace("switch-enabled"),
        checks: &[Check::SwitchState("switch-enabled", true)],
    },
    Step {
        input: Input::Tap("switch-transcribe"),
        checks: &[Check::SwitchState("switch-transcribe", true)],
    },
    Step {
        input: Input::PressSpace("switch-transcribe"),
        checks: &[Check::SwitchState("switch-transcribe", false)],
    },
    Step {
        input: Input::Tap("switch-security"),
        checks: &[Check::SwitchState("switch-security", false)],
    },
];

pub(super) const DISABLED_AND_COLOR_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("switch-success"),
        checks: &[
            Check::SwitchState("switch-success", false),
            Check::SwitchState("switch-destructive", false),
        ],
    },
    Step {
        input: Input::Tap("switch-destructive"),
        checks: &[
            Check::SwitchState("switch-success", false),
            Check::SwitchState("switch-destructive", true),
        ],
    },
    Step {
        input: Input::PressSpace("switch-success"),
        checks: &[Check::SwitchState("switch-success", true)],
    },
    Step {
        input: Input::Tap("switch-destructive"),
        checks: &[Check::SwitchState("switch-destructive", false)],
    },
    Step {
        input: Input::TapDisabled("switch-download"),
        checks: &[
            Check::SwitchEnabled("switch-download", false),
            Check::SwitchState("switch-download", true),
        ],
    },
    Step {
        input: Input::TapDisabled("switch-locked"),
        checks: &[
            Check::SwitchEnabled("switch-locked", false),
            Check::SwitchState("switch-locked", true),
        ],
    },
    Step {
        input: Input::TapDisabled("switch-airplane"),
        checks: &[
            Check::SwitchEnabled("switch-airplane", false),
            Check::SwitchState("switch-airplane", true),
        ],
    },
    Step {
        input: Input::TapDisabled("switch-disabled"),
        checks: &[
            Check::SwitchEnabled("switch-disabled", false),
            Check::SwitchState("switch-disabled", true),
        ],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Switch")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Switch")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveSwitchPanel>(driver: &mut D) {
    let mut spec = LiveSwitchSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Switch")).await;
    spec.verify_check(Check::Description("Turn a preference on or off."))
        .await;
    spec.verify_check(Check::SizeLabel("Size: Medium")).await;
    spec.verify_check(Check::SizeMenuClosed).await;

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

    for (id, checked, enabled) in INITIAL_STATES {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::SwitchEnabled(id, enabled)).await;
        spec.verify_check(Check::SwitchState(id, checked)).await;
    }
}

pub(super) async fn run_toolbar_sizes<D: LiveSwitchPanel>(driver: &mut D) {
    LiveSwitchSpec::new(driver)
        .run_steps(TOOLBAR_SIZES_FLOW)
        .await;
}

pub(super) async fn run_default_and_long_labels<D: LiveSwitchPanel>(driver: &mut D) {
    LiveSwitchSpec::new(driver)
        .run_steps(DEFAULT_AND_LONG_LABELS_FLOW)
        .await;
}

pub(super) async fn run_disabled_and_color<D: LiveSwitchPanel>(driver: &mut D) {
    LiveSwitchSpec::new(driver)
        .run_steps(DISABLED_AND_COLOR_FLOW)
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveSwitchPanel>(driver: &mut D) {
    LiveSwitchSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Switch` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    ToolbarSizes,
    DefaultAndLongLabels,
    DisabledAndColor,
    ThemeToggle,
}

/// Execute one shared `Switch` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveSwitchPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::ToolbarSizes => run_toolbar_sizes(driver).await,
        Scenario::DefaultAndLongLabels => run_default_and_long_labels(driver).await,
        Scenario::DisabledAndColor => run_disabled_and_color(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
