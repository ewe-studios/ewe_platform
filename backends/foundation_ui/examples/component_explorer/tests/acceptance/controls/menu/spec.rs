//! Define shared live `Menu` acceptance scenarios covering every card and variant.

use super::{
    dsl::{LiveMenuSpec, Step},
    protocol::{Check, Input, LiveMenuPanel, SectionCard},
};

pub(super) const EDIT_COMMANDS_AND_CUSTOM_ROWS_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::ElementVisible("menu-item-about"),
            Check::ElementVisible("menu-item-handle-click"),
            Check::ElementVisible("menu-item-copy"),
            Check::ElementVisible("menu-item-cut"),
            Check::ElementVisible("menu-item-paste"),
            Check::ElementVisible("menu-item-check-side"),
            Check::ElementVisible("menu-item-search"),
            Check::ElementVisible("menu-item-search-medium"),
            Check::TextEquals("menu-item-custom-subtitle-label", "Custom Element"),
            Check::TextEquals("menu-item-custom-subtitle-detail", "This is sub-title"),
            Check::TextEquals("menu-item-custom-checked-detail", "checked"),
            Check::TextEquals("menu-item-custom-info-label", "Custom"),
            Check::TextEquals("menu-item-custom-info-detail", "element"),
            Check::ElementEnabled("menu-item-disabled-item", false),
        ],
    },
    Step {
        input: Input::Tap("menu-item-handle-click"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked Handle Click"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::TapDisabled("menu-item-disabled-item"),
        checks: &[Check::ResultEquals("You have clicked Handle Click")],
    },
    Step {
        input: Input::Tap("menu-item-copy"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked copy"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::Tap("menu-item-cut"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked cut"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::Tap("menu-item-paste"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked paste"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::Tap("menu-item-custom-subtitle"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked on custom element"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::Tap("menu-item-custom-info"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked info: 0"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::Tap("menu-item-search-medium"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked search all"),
        ],
    },
];

pub(super) const CHECK_SIDE_CYCLE_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::ElementPresent("menu-item-check-side-check", false),
        ],
    },
    Step {
        input: Input::Tap("menu-item-check-side"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have used check at side: Some(Left)"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::TextEquals("menu-item-check-side-label", "Check Side Some(Left)"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-custom-checked"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have used check at side: Some(Right)"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::TextEquals("menu-item-check-side-label", "Check Side Some(Right)"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-check-side"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have used check at side: None"),
        ],
    },
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::ElementPresent("menu-item-check-side-check", false),
        ],
    },
    Step {
        input: Input::Dismiss,
        checks: &[Check::ElementPresent("menu-popup", false)],
    },
];

pub(super) const SUBMENUS_AND_LINKS_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("menu-edit"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::Tap("menu-item-links"),
        checks: &[
            Check::ElementPresent("menu-popup-1", true),
            Check::TextEquals("menu-item-gpui-component-label", "GPUI Component"),
            Check::TextEquals("menu-item-gpui-kit-label", "GPUI Kit"),
            Check::TextEquals("menu-item-zed-label", "Zed"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-other-links"),
        checks: &[
            Check::ElementPresent("menu-popup-1", true),
            Check::TextEquals("menu-item-crates-label", "Crates"),
            Check::TextEquals("menu-item-rust-docs-label", "Rust Docs"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-nested"),
        checks: &[
            Check::ElementPresent("menu-popup-2", true),
            Check::TextEquals("menu-item-docs-rs-label", "Docs.rs"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-deeper"),
        checks: &[
            Check::ElementPresent("menu-popup-3", true),
            Check::TextEquals("menu-item-gpui-kit-label", "GPUI Kit"),
        ],
    },
    Step {
        input: Input::Dismiss,
        checks: &[Check::ElementPresent("menu-popup", false)],
    },
];

pub(super) const DESTRUCTIVE_MENU_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("menu-destructive"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::TextEquals("menu-item-copy-label", "Copy"),
            Check::TextEquals("menu-item-search-label", "Search"),
            Check::TextEquals("menu-item-rename-label", "Rename"),
            Check::TextEquals("menu-item-close-label", "Close"),
            Check::TextEquals("menu-item-delete-label", "Delete"),
            Check::TextEquals("menu-item-delete-permanently-label", "Delete Permanently"),
            Check::ElementEnabled("menu-item-close", true),
            Check::ElementEnabled("menu-item-delete", true),
            Check::ElementEnabled("menu-item-delete-permanently", false),
        ],
    },
    Step {
        input: Input::Tap("menu-item-rename"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked Rename"),
        ],
    },
    Step {
        input: Input::Tap("menu-destructive"),
        checks: &[Check::ElementPresent("menu-popup", true)],
    },
    Step {
        input: Input::TapDisabled("menu-item-delete-permanently"),
        checks: &[Check::ResultEquals("You have clicked Rename")],
    },
    Step {
        input: Input::Dismiss,
        checks: &[Check::ElementPresent("menu-popup", false)],
    },
];

pub(super) const CONTEXT_REGIONS_AND_NESTED_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("menu-context-1"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::TextEquals("menu-item-this-is-a-label-label", "This is a label"),
            Check::ElementPresent("menu-item-about-external", false),
        ],
    },
    Step {
        input: Input::Tap("menu-item-settings"),
        checks: &[
            Check::ElementPresent("menu-popup-1", true),
            Check::TextEquals("menu-item-info-0-label", "Info 0"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-more"),
        checks: &[
            Check::ElementPresent("menu-popup-2", true),
            Check::TextEquals("menu-item-more-item-1-label", "More Item 1"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-even-more"),
        checks: &[
            Check::ElementPresent("menu-popup-3", true),
            Check::TextEquals("menu-item-deep-item-1-label", "Deep Item 1"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-deepest"),
        checks: &[
            Check::ElementPresent("menu-popup-4", true),
            Check::TextEquals("menu-item-leaf-1-label", "Leaf 1"),
            Check::TextEquals("menu-item-leaf-2-label", "Leaf 2"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-leaf-2"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked info: 2"),
        ],
    },
    Step {
        input: Input::Tap("menu-context-2"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::TextEquals("menu-item-about-label", "About"),
            Check::TextEquals("menu-item-item-1-label", "Item 1"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-item-1"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked info: 1"),
        ],
    },
    Step {
        input: Input::Tap("menu-context-3"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::TextEquals("menu-item-item-1-label", "Item 1"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-item-1"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked info: 1"),
        ],
    },
];

pub(super) const SCROLLABLE_MENUS_FLOW: &[Step] = &[
    Step {
        input: Input::Tap("menu-long"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::ElementPresent("menu-scroll", true),
            Check::TextEquals("menu-item-total-100-items-label", "Total 100 items"),
            Check::ElementVisible("menu-item-0"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-more-99"),
        checks: &[
            Check::ElementPresent("menu-popup-1", true),
            Check::TextEquals("menu-item-99-copy-label", "Item 99 copy"),
            Check::TextEquals("menu-item-99-duplicate-label", "Item 99 duplicate"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-99-duplicate"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked info: 99"),
        ],
    },
    Step {
        input: Input::Tap("menu-short"),
        checks: &[
            Check::ElementPresent("menu-popup", true),
            Check::ElementPresent("menu-scroll", false),
            Check::TextEquals("menu-item-total-100-items-label", "Total 100 items"),
            Check::TextEquals("menu-item-0-label", "Item 0"),
            Check::TextEquals("menu-item-4-label", "Item 4"),
        ],
    },
    Step {
        input: Input::Tap("menu-item-3"),
        checks: &[
            Check::ElementPresent("menu-popup", false),
            Check::ResultEquals("You have clicked info: 3"),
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
        checks: &[Check::IsDark(true), Check::Title("Menu")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Menu")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveMenuPanel>(driver: &mut D) {
    let mut spec = LiveMenuSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Menu")).await;
    spec.verify_check(Check::Description("Popup menu and context menu"))
        .await;
    spec.verify_check(Check::ElementPresent("menu-popup", false))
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

    for (id, expected) in [
        ("menu-edit", "Edit"),
        ("menu-destructive", "Destructive Actions"),
        ("menu-context-1-label", "Right click to open ContextMenu"),
        (
            "menu-context-1-hint",
            "You can right click anywhere in this area to open the context menu.",
        ),
        (
            "menu-context-2-label",
            "Here is another area with context menu.",
        ),
        ("menu-context-3-label", "ContextMenu area 1"),
        ("menu-long", "Scrollable Menu (100 items)"),
        ("menu-short", "Scrollable Menu (5 items)"),
    ] {
        spec.verify_check(Check::ElementVisible(id)).await;
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }
}

/// Enumerate every shared live `Menu` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    EditCommandsAndCustomRows,
    CheckSideCycle,
    SubmenusAndLinks,
    DestructiveMenu,
    ContextRegionsAndNested,
    ScrollableMenus,
    ThemeToggle,
}

/// Execute one shared `Menu` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveMenuPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveMenuSpec::new(driver);
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::EditCommandsAndCustomRows => {
            spec.run_steps(EDIT_COMMANDS_AND_CUSTOM_ROWS_FLOW).await;
        }
        Scenario::CheckSideCycle => spec.run_steps(CHECK_SIDE_CYCLE_FLOW).await,
        Scenario::SubmenusAndLinks => spec.run_steps(SUBMENUS_AND_LINKS_FLOW).await,
        Scenario::DestructiveMenu => spec.run_steps(DESTRUCTIVE_MENU_FLOW).await,
        Scenario::ContextRegionsAndNested => {
            spec.run_steps(CONTEXT_REGIONS_AND_NESTED_FLOW).await;
        }
        Scenario::ScrollableMenus => spec.run_steps(SCROLLABLE_MENUS_FLOW).await,
        Scenario::ThemeToggle => spec.run_steps(THEME_TOGGLE_FLOW).await,
    }
}
