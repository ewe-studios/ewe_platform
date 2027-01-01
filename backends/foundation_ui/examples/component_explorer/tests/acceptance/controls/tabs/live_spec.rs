//! Define shared live `Tabs` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveTabsSpec, Step},
    live_protocol::{Check, Input, LiveTabsPanel, SectionCard, SizeOption, WidthOption},
};

const SIZE_MENU_IDS: &[&str] = &[
    "tabs-size-xsmall",
    "tabs-size-small",
    "tabs-size-medium",
    "tabs-size-large",
];

const WIDTH_MENU_IDS: &[&str] = &[
    "tabs-width-unlimited",
    "tabs-width-60",
    "tabs-width-90",
    "tabs-width-120",
    "tabs-width-160",
];

const DEFAULT_SIZE_ENTRIES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

const LARGE_SIZE_ENTRIES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", false),
    ("Large", true),
];

const DEFAULT_WIDTH_ENTRIES: &[(&str, bool)] = &[
    ("Unlimited", true),
    ("60 px", false),
    ("90 px", false),
    ("120 px", false),
    ("160 px", false),
];

const WIDTH_90_ENTRIES: &[(&str, bool)] = &[
    ("Unlimited", false),
    ("60 px", false),
    ("90 px", true),
    ("120 px", false),
    ("160 px", false),
];

pub(super) const ROW_SELECTION_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("tabs-dynamic-2"),
        checks: &[Check::TabSelected("tabs-dynamic-2", true)],
    },
    Step {
        input: Input::Tap("tabs-underline-documents"),
        checks: &[
            Check::TabSelected("tabs-standard-documents", true),
            Check::TabSelected("tabs-underline-documents", true),
            Check::TabSelected("tabs-pill-documents", true),
            Check::TabSelected("tabs-outline-documents", true),
            Check::TabSelected("tabs-segmented-map", true),
            Check::TabSelected("tabs-folder-documents", true),
            Check::TabSelected("tabs-dynamic-2", true),
            Check::TabSelected("tabs-fill-about", false),
            Check::TabSelected("tabs-fill-profile", false),
        ],
    },
    Step {
        input: Input::Tap("tabs-fill-profile"),
        checks: &[
            Check::TabSelected("tabs-fill-profile", true),
            Check::TabSelected("tabs-underline-profile", true),
            Check::TabSelected("tabs-folder-profile", true),
            Check::ElementEnabled("tabs-standard-profile", false),
        ],
    },
    Step {
        input: Input::Tap("tabs-folder-mail"),
        checks: &[
            Check::TabSelected("tabs-folder-mail", true),
            Check::TabSelected("tabs-underline-mail", true),
        ],
    },
    Step {
        input: Input::Tap("tabs-standard-account"),
        checks: &[
            Check::TabSelected("tabs-standard-account", true),
            Check::TabSelected("tabs-underline-account", true),
            Check::TabSelected("tabs-pill-account", true),
            Check::TabSelected("tabs-outline-account", true),
            Check::TabSelected("tabs-segmented-bot", true),
            Check::TabSelected("tabs-folder-account", true),
        ],
    },
];

pub(super) const DISABLED_AND_PASSIVE_BASE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[
            Check::TabSelected("tabs-standard-account", true),
            Check::ElementEnabled("tabs-standard-profile", false),
            Check::ElementEnabled("tabs-pill-profile", false),
            Check::ElementEnabled("tabs-outline-profile", false),
        ],
    },
    Step {
        input: Input::TapDisabled("tabs-standard-profile"),
        checks: &[Check::TabSelected("tabs-standard-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-pill-profile"),
        checks: &[Check::TabSelected("tabs-pill-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-outline-profile"),
        checks: &[Check::TabSelected("tabs-outline-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-standard-previous"),
        checks: &[Check::TabSelected("tabs-standard-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-standard-next"),
        checks: &[Check::TabSelected("tabs-standard-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-standard-inbox"),
        checks: &[Check::TabSelected("tabs-standard-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-standard-ellipsis"),
        checks: &[Check::TabSelected("tabs-standard-account", true)],
    },
    Step {
        input: Input::TapDisabled("tabs-folder-add"),
        checks: &[Check::TabSelected("tabs-folder-account", true)],
    },
];

pub(super) const DISABLED_SAMPLE_OVERFLOW_OPEN: &[Step] = &[
    Step {
        input: Input::Tap("tabs-more"),
        checks: &[Check::ElementEnabled("tabs-profile", false)],
    },
    Step {
        input: Input::TapDisabled("tabs-profile"),
        checks: &[Check::TextEquals("tabs-selected", "Overview is selected")],
    },
    Step {
        input: Input::Tap("tabs-more"),
        checks: &[Check::ElementPresent("tabs-profile", false)],
    },
];

pub(super) const DISABLED_SAMPLE_OVERFLOW_INLINE: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::ElementEnabled("tabs-profile", false)],
    },
    Step {
        input: Input::TapDisabled("tabs-profile"),
        checks: &[Check::TextEquals("tabs-selected", "Overview is selected")],
    },
];

pub(super) const TOOLBAR_SIZE_AND_WIDTH_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("tabs-fill-profile"),
        checks: &[Check::TabSelected("tabs-fill-profile", true)],
    },
    Step {
        input: Input::OpenSizeMenu,
        checks: &[Check::MenuChecked(
            "tabs-size-menu",
            SIZE_MENU_IDS,
            DEFAULT_SIZE_ENTRIES,
        )],
    },
    Step {
        input: Input::ChooseSize(SizeOption::XSmall),
        checks: &[
            Check::ElementPresent("tabs-size-menu", false),
            Check::TextEquals("tabs-size", SizeOption::XSmall.toolbar_label()),
            Check::TabSelected("tabs-fill-profile", true),
        ],
    },
    Step {
        input: Input::OpenSizeMenu,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Small),
        checks: &[
            Check::ElementPresent("tabs-size-menu", false),
            Check::TextEquals("tabs-size", SizeOption::Small.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizeMenu,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Large),
        checks: &[
            Check::ElementPresent("tabs-size-menu", false),
            Check::TextEquals("tabs-size", SizeOption::Large.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenSizeMenu,
        checks: &[Check::MenuChecked(
            "tabs-size-menu",
            SIZE_MENU_IDS,
            LARGE_SIZE_ENTRIES,
        )],
    },
    Step {
        input: Input::ChooseSize(SizeOption::Medium),
        checks: &[
            Check::ElementPresent("tabs-size-menu", false),
            Check::TextEquals("tabs-size", SizeOption::Medium.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenWidthMenu,
        checks: &[Check::MenuChecked(
            "tabs-width-menu",
            WIDTH_MENU_IDS,
            DEFAULT_WIDTH_ENTRIES,
        )],
    },
    Step {
        input: Input::ChooseWidth(WidthOption::Px60),
        checks: &[
            Check::ElementPresent("tabs-width-menu", false),
            Check::TextEquals("tabs-max-width", WidthOption::Px60.toolbar_label()),
            Check::TextEquals("tabs-pill-documents", "Documents & Files"),
        ],
    },
    Step {
        input: Input::OpenWidthMenu,
        checks: &[],
    },
    Step {
        input: Input::ChooseWidth(WidthOption::Px90),
        checks: &[
            Check::ElementPresent("tabs-width-menu", false),
            Check::TextEquals("tabs-max-width", WidthOption::Px90.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenWidthMenu,
        checks: &[Check::MenuChecked(
            "tabs-width-menu",
            WIDTH_MENU_IDS,
            WIDTH_90_ENTRIES,
        )],
    },
    Step {
        input: Input::ChooseWidth(WidthOption::Px120),
        checks: &[
            Check::ElementPresent("tabs-width-menu", false),
            Check::TextEquals("tabs-max-width", WidthOption::Px120.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenWidthMenu,
        checks: &[],
    },
    Step {
        input: Input::ChooseWidth(WidthOption::Px160),
        checks: &[
            Check::ElementPresent("tabs-width-menu", false),
            Check::TextEquals("tabs-max-width", WidthOption::Px160.toolbar_label()),
        ],
    },
    Step {
        input: Input::OpenWidthMenu,
        checks: &[],
    },
    Step {
        input: Input::ChooseWidth(WidthOption::Unlimited),
        checks: &[
            Check::ElementPresent("tabs-width-menu", false),
            Check::TextEquals("tabs-max-width", WidthOption::Unlimited.toolbar_label()),
            Check::TabSelected("tabs-fill-profile", true),
        ],
    },
];

pub(super) const SHOW_MORE_OVERFLOW_OPEN: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[
            Check::ElementPresent("tabs-standard-more", false),
            Check::ElementPresent("tabs-dynamic-more", false),
            Check::ElementPresent("tabs-fill-more", false),
        ],
    },
    Step {
        input: Input::OpenOptionsMenu,
        checks: &[Check::ElementVisible("tabs-show-more")],
    },
    Step {
        input: Input::ToggleShowMore,
        checks: &[
            Check::ElementVisible("tabs-standard-more"),
            Check::ElementVisible("tabs-underline-more"),
            Check::ElementVisible("tabs-pill-more"),
            Check::ElementVisible("tabs-outline-more"),
            Check::ElementVisible("tabs-segmented-more"),
            Check::ElementVisible("tabs-folder-more"),
            Check::ElementPresent("tabs-dynamic-more", false),
            Check::ElementPresent("tabs-fill-more", false),
        ],
    },
    Step {
        input: Input::Tap("tabs-standard-more"),
        checks: &[
            Check::TabSelected("tabs-standard-more", true),
            Check::ElementVisible("tabs-standard-strip-menu"),
            Check::ElementVisible("tabs-standard-menu-license"),
            Check::ElementEnabled("tabs-standard-menu-profile", false),
        ],
    },
];

pub(super) const SHOW_MORE_OVERFLOW_COLLAPSED_TAIL: &[Step] = &[
    Step {
        input: Input::Tap("tabs-standard-menu-license"),
        checks: &[
            Check::TabSelected("tabs-standard-more", false),
            Check::ElementPresent("tabs-standard-menu-license", false),
        ],
    },
    Step {
        input: Input::Tap("tabs-standard-more"),
        checks: &[
            Check::TabSelected("tabs-standard-more", true),
            Check::TabSelected("tabs-standard-menu-license", true),
        ],
    },
    Step {
        input: Input::Tap("tabs-standard-more"),
        checks: &[
            Check::TabSelected("tabs-standard-more", false),
            Check::ElementPresent("tabs-standard-strip-menu", false),
        ],
    },
    Step {
        input: Input::OpenOptionsMenu,
        checks: &[Check::ElementVisible("tabs-show-more")],
    },
    Step {
        input: Input::ToggleShowMore,
        checks: &[
            Check::ElementPresent("tabs-standard-more", false),
            Check::ElementPresent("tabs-standard-menu-license", false),
            Check::TabSelected("tabs-standard-license", true),
        ],
    },
];

pub(super) const SHOW_MORE_OVERFLOW_INLINE_TAIL: &[Step] = &[
    Step {
        input: Input::Tap("tabs-standard-menu-license"),
        checks: &[
            Check::TabSelected("tabs-standard-license", true),
            Check::TabSelected("tabs-standard-menu-license", true),
            Check::TabSelected("tabs-standard-more", false),
        ],
    },
    Step {
        input: Input::OpenOptionsMenu,
        checks: &[Check::ElementVisible("tabs-show-more")],
    },
    Step {
        input: Input::ToggleShowMore,
        checks: &[
            Check::ElementPresent("tabs-standard-more", false),
            Check::ElementPresent("tabs-standard-menu-license", false),
        ],
    },
];

pub(super) const DYNAMIC_RESET_BASE_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("tabs-dynamic-add"),
        checks: &[
            Check::ElementVisible("tabs-dynamic-3"),
            Check::TextEquals("tabs-dynamic-3", "Draft 4"),
            Check::TabSelected("tabs-dynamic-3", true),
        ],
    },
    Step {
        input: Input::Tap("tabs-dynamic-remove"),
        checks: &[
            Check::ElementPresent("tabs-dynamic-3", false),
            Check::TabSelected("tabs-dynamic-2", true),
        ],
    },
    Step {
        input: Input::Tap("tabs-dynamic-1"),
        checks: &[Check::TabSelected("tabs-dynamic-1", true)],
    },
];

pub(super) const DYNAMIC_RESET_COLLAPSED_TAIL: &[Step] = &[
    Step {
        input: Input::Tap("tabs-more"),
        checks: &[Check::ElementVisible("tabs-details")],
    },
    Step {
        input: Input::Tap("tabs-details"),
        checks: &[
            Check::TextEquals("tabs-selected", "Details is selected"),
            Check::TextEquals("tabs-selection-count", "Tab changes: 1"),
            Check::ElementPresent("tabs-details", false),
        ],
    },
    Step {
        input: Input::Tap("tabs-reset"),
        checks: &[
            Check::TabSelected("tabs-dynamic-0", true),
            Check::TextEquals("tabs-selected", "Overview is selected"),
            Check::TextEquals("tabs-selection-count", "Tab changes: 0"),
        ],
    },
];

pub(super) const DYNAMIC_RESET_INLINE_TAIL: &[Step] = &[
    Step {
        input: Input::Tap("tabs-details"),
        checks: &[
            Check::TextEquals("tabs-selected", "Details is selected"),
            Check::TextEquals("tabs-selection-count", "Tab changes: 1"),
        ],
    },
    Step {
        input: Input::Tap("tabs-reset"),
        checks: &[
            Check::TabSelected("tabs-dynamic-0", true),
            Check::TextEquals("tabs-selected", "Overview is selected"),
            Check::TextEquals("tabs-selection-count", "Tab changes: 0"),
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
        checks: &[Check::IsDark(true), Check::Title("Tabs")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Tabs")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveTabsPanel>(driver: &mut D) {
    let collapsed = driver.sample_overflow_collapsed();
    let mut spec = LiveTabsSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Tabs")).await;
    spec.verify_check(Check::Description(
        "Keep the selected section close at hand.",
    ))
    .await;
    spec.verify_check(Check::TextEquals("tabs-size", "Size: Medium"))
        .await;
    spec.verify_check(Check::TextEquals("tabs-max-width", "Max width: Unlimited"))
        .await;
    spec.verify_check(Check::TextEquals("tabs-options", "Options"))
        .await;

    for section in SectionCard::ALL {
        let (title_id, title_text) = section.title();
        spec.verify_check(Check::TextEquals(title_id, title_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    spec.verify_check(Check::TextEquals(
        "tabs-dynamic-description",
        "Tabs can be added, removed, and composed with prefix and suffix content. Right-click a tab to close it, the others, or those to its right. Drag a tab onto another to move it before or after that tab.",
    ))
    .await;
    spec.verify_check(Check::TextEquals(
        "tabs-fill-description",
        "Segmented tabs can share the available width equally.",
    ))
    .await;

    for id in [
        "tabs-standard-previous",
        "tabs-standard-next",
        "tabs-standard-inbox",
        "tabs-standard-ellipsis",
        "tabs-segmented-bot-glyph",
        "tabs-segmented-calendar-glyph",
        "tabs-segmented-map-glyph",
        "tabs-folder-add",
        "tabs-folder-close-account",
        "tabs-dynamic-add",
        "tabs-dynamic-remove",
        "tabs-dynamic-book-0",
        "tabs-dynamic-close-0",
        "tabs-strip-sample",
        "tabs-overview",
        "tabs-reset",
    ] {
        spec.verify_check(Check::ElementVisible(id)).await;
    }
    if collapsed {
        spec.verify_check(Check::ElementVisible("tabs-more")).await;
        spec.verify_check(Check::ElementPresent("tabs-details", false))
            .await;
    } else {
        spec.verify_check(Check::ElementVisible("tabs-details"))
            .await;
    }

    spec.verify_check(Check::TextEquals("tabs-selected", "Overview is selected"))
        .await;
    spec.verify_check(Check::TextEquals("tabs-selection-count", "Tab changes: 0"))
        .await;
}

pub(super) async fn run_keyboard_navigation<D: LiveTabsPanel>(driver: &mut D) {
    let roving = driver.supports_keyboard_roving();
    let mut spec = LiveTabsSpec::new(driver);
    if !roving {
        spec.perform(Input::Observe).await;
        spec.verify_check(Check::TabSelected("tabs-underline-account", true))
            .await;
        return;
    }
    spec.perform(Input::FocusAndArrowRight("tabs-underline-account"))
        .await;
    spec.verify_check(Check::FocusedId("tabs-underline-profile"))
        .await;
    spec.perform(Input::ActivateFocusedEnter("tabs-underline-profile"))
        .await;
    spec.verify_check(Check::TabSelected("tabs-underline-profile", true))
        .await;
    spec.perform(Input::FocusAndArrowRight("tabs-standard-account"))
        .await;
    spec.verify_check(Check::FocusedId("tabs-standard-documents"))
        .await;
}

/// Enumerate every shared live `Tabs` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    RowSelectionAndSharedIndex,
    DisabledTabsRejectInput,
    ToolbarSizeAndMaxWidth,
    ShowMoreOverflowMenus,
    DynamicAndSampleReset,
    KeyboardNavigation,
    ThemeToggle,
}

/// Execute one shared `Tabs` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveTabsPanel>(driver: &mut D, scenario: Scenario) {
    let collapsed = driver.sample_overflow_collapsed();
    let mut spec = LiveTabsSpec::new(driver);
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::RowSelectionAndSharedIndex => spec.run_steps(ROW_SELECTION_FLOW).await,
        Scenario::DisabledTabsRejectInput => {
            spec.run_steps(DISABLED_AND_PASSIVE_BASE_FLOW).await;
            spec.run_steps(if collapsed {
                DISABLED_SAMPLE_OVERFLOW_OPEN
            } else {
                DISABLED_SAMPLE_OVERFLOW_INLINE
            })
            .await;
        }
        Scenario::ToolbarSizeAndMaxWidth => spec.run_steps(TOOLBAR_SIZE_AND_WIDTH_FLOW).await,
        Scenario::ShowMoreOverflowMenus => {
            spec.run_steps(SHOW_MORE_OVERFLOW_OPEN).await;
            spec.run_steps(if collapsed {
                SHOW_MORE_OVERFLOW_COLLAPSED_TAIL
            } else {
                SHOW_MORE_OVERFLOW_INLINE_TAIL
            })
            .await;
        }
        Scenario::DynamicAndSampleReset => {
            spec.run_steps(DYNAMIC_RESET_BASE_FLOW).await;
            spec.run_steps(if collapsed {
                DYNAMIC_RESET_COLLAPSED_TAIL
            } else {
                DYNAMIC_RESET_INLINE_TAIL
            })
            .await;
        }
        Scenario::KeyboardNavigation => run_keyboard_navigation(driver).await,
        Scenario::ThemeToggle => spec.run_steps(THEME_TOGGLE_FLOW).await,
    }
}
