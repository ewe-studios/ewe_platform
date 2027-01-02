//! Define shared `NativeMenu` scenarios executed across Web, Android, and iOS.

use super::{
    live_dsl::{LiveNativeMenuSpec, Step},
    live_protocol::{Check, Input, LiveNativeMenuPanel},
};

/// Enumerate every live acceptance scenario for `NativeMenu`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scenario {
    GalleryLayout,
    DropdownAndWordWrapToggle,
    BuilderMenuAndNestedSubmenus,
    MenuItemsAndThemeToggle,
}

const GALLERY_LAYOUT_CHECKS: &[Check] = &[
    Check::Visible("nm-gallery"),
    Check::Text("nm-builder-heading", "Builder API"),
    Check::Text(
        "nm-builder-description",
        "Supports disabled items, checked states, and submenus.",
    ),
    Check::Visible("nm-builder-trigger"),
    Check::Text("nm-items-heading", "Menu Items"),
    Check::Text(
        "nm-items-description",
        "Existing GPUI menu definitions can be reused directly.",
    ),
    Check::Visible("nm-items-trigger"),
    Check::Text("nm-dropdown-heading", "Dropdown"),
    Check::Text(
        "nm-dropdown-description",
        "A native menu can open from any anchored control.",
    ),
    Check::Visible("nm-dropdown-trigger"),
    Check::Text("nm-dropdown-trigger", "Open Menu"),
    Check::Absent("nm-popup"),
];

const DROPDOWN_AND_WORD_WRAP_STEPS: &[Step] = &[
    Step {
        input: Input::Click("nm-dropdown-trigger"),
        checks: &[
            Check::Visible("nm-popup"),
            Check::Visible("nm-item-cut"),
            Check::Visible("nm-item-copy"),
            Check::Visible("nm-item-paste"),
            Check::Visible("nm-item-disabled-item"),
            Check::Visible("nm-item-word-wrap"),
            Check::Visible("nm-item-word-wrap-check"),
            Check::Visible("nm-item-open-recent"),
            Check::Visible("nm-item-select-all"),
        ],
    },
    Step {
        input: Input::Click("nm-item-word-wrap"),
        checks: &[Check::Absent("nm-popup")],
    },
    Step {
        input: Input::Click("nm-dropdown-trigger"),
        checks: &[
            Check::Visible("nm-popup"),
            Check::Visible("nm-item-word-wrap"),
            Check::Absent("nm-item-word-wrap-check"),
        ],
    },
    Step {
        input: Input::Click("nm-item-word-wrap"),
        checks: &[Check::Absent("nm-popup")],
    },
    Step {
        input: Input::Click("nm-builder-trigger"),
        checks: &[
            Check::Visible("nm-popup"),
            Check::Visible("nm-item-word-wrap-check"),
        ],
    },
    Step {
        input: Input::Dismiss,
        checks: &[Check::Absent("nm-popup")],
    },
];

const BUILDER_SUBMENU_STEPS: &[Step] = &[
    Step {
        input: Input::Click("nm-builder-trigger"),
        checks: &[
            Check::Visible("nm-popup"),
            Check::Visible("nm-item-open-recent"),
        ],
    },
    Step {
        input: Input::Click("nm-item-open-recent"),
        checks: &[
            Check::Visible("nm-popup-1"),
            Check::Visible("nm-item-project-a"),
            Check::Visible("nm-item-project-b"),
            Check::Visible("nm-item-more"),
        ],
    },
    Step {
        input: Input::Click("nm-item-more"),
        checks: &[
            Check::Visible("nm-popup-2"),
            Check::Visible("nm-item-project-c"),
            Check::Visible("nm-item-project-d"),
        ],
    },
    Step {
        input: Input::Click("nm-item-project-c"),
        checks: &[
            Check::Absent("nm-popup"),
            Check::Absent("nm-popup-1"),
            Check::Absent("nm-popup-2"),
        ],
    },
];

const MENU_ITEMS_AND_THEME_STEPS: &[Step] = &[
    Step {
        input: Input::Click("nm-items-trigger"),
        checks: &[
            Check::Visible("nm-popup"),
            Check::Visible("nm-item-copy"),
            Check::Visible("nm-item-paste"),
            Check::Visible("nm-item-share"),
        ],
    },
    Step {
        input: Input::Click("nm-item-share"),
        checks: &[
            Check::Visible("nm-popup-1"),
            Check::Visible("nm-item-email"),
            Check::Visible("nm-item-message"),
        ],
    },
    Step {
        input: Input::Click("nm-item-email"),
        checks: &[Check::Absent("nm-popup"), Check::Absent("nm-popup-1")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(true),
            Check::Visible("nm-builder-trigger"),
            Check::Visible("nm-dropdown-trigger"),
        ],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[
            Check::ThemeDark(false),
            Check::Visible("nm-builder-trigger"),
            Check::Visible("nm-dropdown-trigger"),
        ],
    },
];

pub(super) async fn run_scenario<D: LiveNativeMenuPanel>(driver: &mut D, scenario: Scenario) {
    let mut spec = LiveNativeMenuSpec::new(driver);
    match scenario {
        Scenario::GalleryLayout => spec.verify_all(GALLERY_LAYOUT_CHECKS).await,
        Scenario::DropdownAndWordWrapToggle => spec.run_steps(DROPDOWN_AND_WORD_WRAP_STEPS).await,
        Scenario::BuilderMenuAndNestedSubmenus => spec.run_steps(BUILDER_SUBMENU_STEPS).await,
        Scenario::MenuItemsAndThemeToggle => spec.run_steps(MENU_ITEMS_AND_THEME_STEPS).await,
    }
}
