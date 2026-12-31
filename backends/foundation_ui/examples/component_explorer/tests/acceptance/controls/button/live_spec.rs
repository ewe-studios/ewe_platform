//! Define the shared live `Button` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveButtonSpec, Step},
    live_protocol::{Check, Input, LiveButtonPanel, OptionToggle, SectionCard, SizeOption},
};

pub(super) const LABELED_BUTTONS: [(&str, &str, bool); 46] = [
    ("custom-pressed-style", "Press me", true),
    ("button-0", "Default", true),
    ("button-1", "Primary", true),
    ("button-2", "Secondary", true),
    ("button-4", "Danger", true),
    ("button-4-warning", "Warning", true),
    ("button-4-success", "Success", true),
    ("button-5-info", "Info", true),
    ("button-5-ghost", "Ghost", true),
    ("button-5-link", "Link", true),
    ("button-5-text", "Text", true),
    ("button-icon-1", "Confirm", true),
    ("button-icon-2", "Abort", true),
    ("button-icon-3", "Maximize", true),
    ("button-icon-4", "Custom Child", true),
    ("button-icon-5-ghost", "Confirm", true),
    ("button-icon-6-link", "Link", true),
    ("button-icon-6-text", "Text Button", true),
    ("button-outline-1", "Primary Button", true),
    ("button-outline-2", "Normal Button", true),
    ("button-outline-4-danger", "Danger Button", true),
    ("button-outline-4-warning", "Warning Button", true),
    ("button-outline-4-success", "Success Button", true),
    ("button-outline-5-info", "Info Button", true),
    ("button-outline-5-ghost", "Ghost Button", true),
    ("button-outline-5-link", "Link Button", true),
    ("button-outline-5-text", "Text Button", true),
    ("button-dropdown-caret-primary", "Primary Button", true),
    ("button-dropdown-caret-default", "Default Button", true),
    ("button-outline-3", "Secondary Button", true),
    ("button-dropdown-caret-ghost", "Ghost Button", true),
    ("button-dropdown-caret-link", "Link Button", true),
    ("button-dropdown-caret-small", "Small Button", true),
    ("button-one", "One", true),
    ("button-two", "Two", true),
    ("button-three", "Three", true),
    ("button-vertical-one", "One", true),
    ("button-vertical-two", "Two", true),
    ("button-vertical-three", "Three", true),
    ("disabled-toggle-button", "Disabled", true),
    ("loading-toggle-button", "Loading", true),
    ("selected-toggle-button", "Selected", true),
    ("compact-toggle-button", "Compact", true),
    ("button-6-custom", "Custom Button", true),
    ("button-outline-6-custom", "Outline Button", true),
    ("button-outline-6-custom-1", "Icon Button", true),
];

pub(super) const ICON_ONLY_AND_PROGRESS_IDS: [&str; 11] = [
    "progress-button-1",
    "progress-button-2",
    "progress-button-3",
    "progress-button-4",
    "icon-button-primary",
    "icon-button-secondary",
    "icon-button-danger",
    "icon-button-small-primary",
    "icon-button-outline",
    "icon-button-ghost",
    "icon-button-9",
];

pub(super) const ICON_GLYPH_IDS: [&str; 21] = [
    "button-icon-1-glyph",
    "button-icon-2-glyph",
    "button-icon-3-glyph",
    "button-icon-4-caret",
    "button-icon-4-eye",
    "button-icon-5-ghost-glyph",
    "button-icon-6-link-glyph",
    "button-icon-6-text-glyph",
    "progress-button-1-ring",
    "progress-button-2-ring",
    "progress-button-3-ring",
    "progress-button-4-ring",
    "button-dropdown-caret-primary-glyph",
    "button-dropdown-caret-default-glyph",
    "button-outline-3-glyph",
    "button-dropdown-caret-ghost-glyph",
    "button-dropdown-caret-link-glyph",
    "button-dropdown-caret-small-glyph",
    "icon-button-primary-glyph",
    "icon-button-9-glyph",
    "button-outline-6-custom-1-glyph",
];

const DEFAULT_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

const DEFAULT_OPTIONS: &[(&str, bool)] = &[
    ("Disabled", false),
    ("Loading", false),
    ("Selected", false),
    ("Compact", false),
    ("Shadow", true),
    ("Multiple selection", false),
];

const MULTIPLE_SELECTED_COMPACT_OPTIONS: &[(&str, bool)] = &[
    ("Disabled", false),
    ("Loading", false),
    ("Selected", true),
    ("Compact", true),
    ("Shadow", false),
    ("Multiple selection", true),
];

pub(super) const TOOLBAR_SIZES_FLOW: &[Step] = &[
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(DEFAULT_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeOption::XSmall),
        checks: &[
            Check::MenusClosed,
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
            Check::MenusClosed,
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
            Check::MenusClosed,
            Check::SizeLabel(SizeOption::Large.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Medium),
        checks: &[
            Check::MenusClosed,
            Check::SizeLabel(SizeOption::Medium.toolbar_label()),
        ],
    },
];

pub(super) const OPTIONS_DISABLED_AND_LOADING_FLOW: &[Step] = &[
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(DEFAULT_OPTIONS)],
    },
    Step {
        input: Input::ToggleMenuOption(OptionToggle::Disabled),
        checks: &[
            Check::MenusClosed,
            Check::ButtonSelected("disabled-toggle-button", true),
            Check::ButtonEnabled("button-0", false),
            Check::ButtonEnabled("button-1", false),
            Check::ButtonEnabled("button-outline-1", false),
            Check::ButtonEnabled("button-6-custom", false),
            Check::ButtonEnabled("button-one", false),
        ],
    },
    Step {
        input: Input::ToggleSelectionChip(OptionToggle::Loading),
        checks: &[
            Check::ButtonSelected("disabled-toggle-button", false),
            Check::ButtonSelected("loading-toggle-button", true),
            Check::ButtonEnabled("button-1", true),
            Check::ButtonEnabled("button-one", true),
            Check::SpinnerVisible("button-icon-1-busy", true),
            Check::SpinnerVisible("button-dropdown-caret-primary-busy", true),
            Check::SpinnerVisible("icon-button-primary-busy", true),
            Check::SpinnerVisible("button-outline-6-custom-1-busy", true),
        ],
    },
    Step {
        input: Input::ToggleSelectionChip(OptionToggle::Loading),
        checks: &[
            Check::ButtonSelected("loading-toggle-button", false),
            Check::SpinnerVisible("button-icon-1-busy", false),
            Check::SpinnerVisible("icon-button-primary-busy", false),
            Check::ElementVisible("button-icon-1-glyph"),
            Check::ElementVisible("icon-button-primary-glyph"),
        ],
    },
];

pub(super) const SELECTION_SHADOW_AND_MULTIPLE_FLOW: &[Step] = &[
    Step {
        input: Input::ToggleSelectionChip(OptionToggle::Selected),
        checks: &[
            Check::ButtonSelected("selected-toggle-button", true),
            Check::ButtonSelected("button-1", true),
            Check::ButtonSelected("button-outline-1", true),
            Check::ButtonSelected("button-6-custom", true),
        ],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[],
    },
    Step {
        input: Input::ToggleMenuOption(OptionToggle::Shadow),
        checks: &[Check::MenusClosed],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[],
    },
    Step {
        input: Input::ToggleMenuOption(OptionToggle::Multiple),
        checks: &[Check::MenusClosed],
    },
    Step {
        input: Input::ToggleSelectionChip(OptionToggle::Compact),
        checks: &[
            Check::ButtonSelected("selected-toggle-button", true),
            Check::ButtonSelected("compact-toggle-button", true),
        ],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(MULTIPLE_SELECTED_COMPACT_OPTIONS)],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Button")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Button")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveButtonPanel>(driver: &mut D) {
    let mut spec = LiveButtonSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Button")).await;
    spec.verify_check(Check::SizeLabel("Size: Medium")).await;
    spec.verify_check(Check::MenusClosed).await;

    for section in SectionCard::ALL {
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    for (id, label, interactive) in LABELED_BUTTONS {
        spec.verify_check(Check::ButtonLabel(id, label)).await;
        spec.verify_check(Check::ButtonEnabled(id, true)).await;
        if interactive {
            spec.perform(Input::ActivateButton(id)).await;
        }
    }

    for id in ICON_ONLY_AND_PROGRESS_IDS {
        spec.verify_check(Check::ElementVisible(id)).await;
    }

    for glyph_id in ICON_GLYPH_IDS {
        spec.verify_check(Check::ElementVisible(glyph_id)).await;
    }
}

pub(super) async fn run_toolbar_sizes<D: LiveButtonPanel>(driver: &mut D) {
    LiveButtonSpec::new(driver)
        .run_steps(TOOLBAR_SIZES_FLOW)
        .await;
}

pub(super) async fn run_options_disabled_and_loading<D: LiveButtonPanel>(driver: &mut D) {
    LiveButtonSpec::new(driver)
        .run_steps(OPTIONS_DISABLED_AND_LOADING_FLOW)
        .await;
}

pub(super) async fn run_selection_shadow_and_multiple<D: LiveButtonPanel>(driver: &mut D) {
    LiveButtonSpec::new(driver)
        .run_steps(SELECTION_SHADOW_AND_MULTIPLE_FLOW)
        .await;
}

pub(super) async fn run_theme_toggle<D: LiveButtonPanel>(driver: &mut D) {
    LiveButtonSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    ToolbarSizes,
    OptionsDisabledAndLoading,
    SelectionShadowAndMultiple,
    ThemeToggle,
}

pub(super) async fn run_scenario<D: LiveButtonPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::ToolbarSizes => run_toolbar_sizes(driver).await,
        Scenario::OptionsDisabledAndLoading => run_options_disabled_and_loading(driver).await,
        Scenario::SelectionShadowAndMultiple => run_selection_shadow_and_multiple(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
