//! Define the shared `DropdownButton` executable specification scenarios.

use super::{
    dsl::Step,
    protocol::{Check, Group, Input, OptionName, SizeChoice},
};

const EXPORT_ITEMS: &[&str] = &["Export all rows (.csv)", "Download report (.pdf)"];
const SAVE_ITEMS: &[&str] = &["Save as new file…", "Save as template…"];
const RECENT_ITEMS: &[&str] = &["Quarterly Report.gpui", "Watchlist Layout.gpui"];

const DEFAULT_OPTIONS: &[(&str, bool)] = &[
    ("Disabled", false),
    ("Loading", false),
    ("Selected", false),
    ("Compact", false),
    ("Shadow", true),
];

const SHADOW_OFF_OPTIONS: &[(&str, bool)] = &[
    ("Disabled", false),
    ("Loading", false),
    ("Selected", true),
    ("Compact", false),
    ("Shadow", false),
];

const SHADOW_ON_OPTIONS: &[(&str, bool)] = &[
    ("Disabled", false),
    ("Loading", false),
    ("Selected", true),
    ("Compact", false),
    ("Shadow", true),
];

const COMPACT_ON_OPTIONS: &[(&str, bool)] = &[
    ("Disabled", false),
    ("Loading", false),
    ("Selected", false),
    ("Compact", true),
    ("Shadow", true),
];

const DEFAULT_SIZES: &[(&str, bool)] = &[
    ("XSmall", false),
    ("Small", false),
    ("Medium", true),
    ("Large", false),
];

pub(super) const DEFAULT_GALLERY: &[Step] = &[Step {
    input: Input::Observe,
    checks: &[
        Check::SizeLabel("Size: Medium"),
        Check::LastAction("Nothing yet"),
        Check::PrimaryLabel(Group::Export, "Export"),
        Check::PrimaryLabel(Group::Save, "Save"),
        Check::PrimaryLabel(Group::Recent, "Open latest"),
        Check::AllMenusClosed,
    ],
}];

pub(super) const EXPORT_PRIMARY_AND_MENU: &[Step] = &[
    Step {
        input: Input::ChoosePrimary(Group::Export),
        checks: &[
            Check::LastAction("Exported current view"),
            Check::AllMenusClosed,
        ],
    },
    Step {
        input: Input::OpenMenu(Group::Export),
        checks: &[Check::MenuOpen(Group::Export, EXPORT_ITEMS)],
    },
    Step {
        input: Input::ChooseItem(Group::Export, 0),
        checks: &[Check::LastAction("Exported as CSV"), Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenMenu(Group::Export),
        checks: &[Check::MenuOpen(Group::Export, EXPORT_ITEMS)],
    },
    Step {
        input: Input::ChooseItem(Group::Export, 1),
        checks: &[
            Check::LastAction("Exported as PDF"),
            Check::PrimaryLabel(Group::Export, "Export"),
            Check::AllMenusClosed,
        ],
    },
];

pub(super) const SAVE_PRIMARY_AND_MENU: &[Step] = &[
    Step {
        input: Input::ChoosePrimary(Group::Save),
        checks: &[Check::LastAction("Saved document"), Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenMenu(Group::Save),
        checks: &[Check::MenuOpen(Group::Save, SAVE_ITEMS)],
    },
    Step {
        input: Input::ChooseItem(Group::Save, 0),
        checks: &[
            Check::LastAction("Saved as a new file"),
            Check::AllMenusClosed,
        ],
    },
    Step {
        input: Input::OpenMenu(Group::Save),
        checks: &[Check::MenuOpen(Group::Save, SAVE_ITEMS)],
    },
    Step {
        input: Input::ChooseItem(Group::Save, 1),
        checks: &[
            Check::LastAction("Saved as a template"),
            Check::AllMenusClosed,
        ],
    },
];

pub(super) const RECENT_PRIMARY_AND_MENU: &[Step] = &[
    Step {
        input: Input::ChoosePrimary(Group::Recent),
        checks: &[
            Check::LastAction("Opened latest file"),
            Check::AllMenusClosed,
        ],
    },
    Step {
        input: Input::OpenMenu(Group::Recent),
        checks: &[Check::MenuOpen(Group::Recent, RECENT_ITEMS)],
    },
    Step {
        input: Input::ChooseItem(Group::Recent, 0),
        checks: &[
            Check::LastAction("Opened Quarterly Report.gpui"),
            Check::AllMenusClosed,
        ],
    },
    Step {
        input: Input::OpenMenu(Group::Recent),
        checks: &[Check::MenuOpen(Group::Recent, RECENT_ITEMS)],
    },
    Step {
        input: Input::ChooseItem(Group::Recent, 1),
        checks: &[
            Check::LastAction("Opened Watchlist Layout.gpui"),
            Check::AllMenusClosed,
        ],
    },
];

pub(super) const DISMISS_OPEN_MENUS: &[Step] = &[
    Step {
        input: Input::OpenMenu(Group::Export),
        checks: &[Check::MenuOpen(Group::Export, EXPORT_ITEMS)],
    },
    Step {
        input: Input::Dismiss,
        checks: &[Check::AllMenusClosed, Check::LastAction("Nothing yet")],
    },
    Step {
        input: Input::OpenMenu(Group::Recent),
        checks: &[Check::MenuOpen(Group::Recent, RECENT_ITEMS)],
    },
    Step {
        input: Input::Dismiss,
        checks: &[Check::AllMenusClosed, Check::LastAction("Nothing yet")],
    },
];

pub(super) const OUTSIDE_CLICK_DISMISSES_MENU: &[Step] = &[
    Step {
        input: Input::OpenMenu(Group::Export),
        checks: &[Check::MenuOpen(Group::Export, EXPORT_ITEMS)],
    },
    Step {
        input: Input::ClickOutside,
        checks: &[Check::AllMenusClosed, Check::LastAction("Nothing yet")],
    },
];

pub(super) const TOOLBAR_SIZE_SELECTION: &[Step] = &[
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(DEFAULT_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeChoice::Large),
        checks: &[Check::SizeLabel("Size: Large"), Check::AllMenusClosed],
    },
];

pub(super) const TOOLBAR_DISABLED_BLOCKS_CONTROLS: &[Step] = &[
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(DEFAULT_OPTIONS)],
    },
    Step {
        input: Input::ToggleOption(OptionName::Disabled),
        checks: &[
            Check::AllMenusClosed,
            Check::Disabled(Group::Export, true),
            Check::Disabled(Group::Save, true),
            Check::Disabled(Group::Recent, true),
        ],
    },
    Step {
        input: Input::OpenMenu(Group::Export),
        checks: &[Check::AllMenusClosed, Check::LastAction("Nothing yet")],
    },
    Step {
        input: Input::ChoosePrimary(Group::Save),
        checks: &[Check::AllMenusClosed, Check::LastAction("Nothing yet")],
    },
];

pub(super) const TOOLBAR_LOADING_ONLY_SAVE_BUSY: &[Step] = &[
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(DEFAULT_OPTIONS)],
    },
    Step {
        input: Input::ToggleOption(OptionName::Loading),
        checks: &[
            Check::AllMenusClosed,
            Check::LastAction("Nothing yet"),
            Check::Busy(Group::Export, false),
            Check::Busy(Group::Save, true),
            Check::Busy(Group::Recent, false),
        ],
    },
    Step {
        input: Input::OpenMenu(Group::Save),
        checks: &[Check::MenuOpen(Group::Save, SAVE_ITEMS)],
    },
];

pub(super) const TOOLBAR_SELECTED_AND_SHADOW: &[Step] = &[
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(DEFAULT_OPTIONS)],
    },
    Step {
        input: Input::ToggleOption(OptionName::Selected),
        checks: &[
            Check::AllMenusClosed,
            Check::Selected(Group::Export, true),
            Check::Selected(Group::Save, false),
            Check::Selected(Group::Recent, true),
        ],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[],
    },
    Step {
        input: Input::ToggleOption(OptionName::Shadow),
        checks: &[Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(SHADOW_OFF_OPTIONS)],
    },
    Step {
        input: Input::ToggleOption(OptionName::Shadow),
        checks: &[Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(SHADOW_ON_OPTIONS)],
    },
];

pub(super) const TOOLBAR_COMPACT_AND_ALL_SIZES: &[Step] = &[
    Step {
        input: Input::OpenSizes,
        checks: &[Check::SizesMenu(DEFAULT_SIZES)],
    },
    Step {
        input: Input::ChooseSize(SizeChoice::XSmall),
        checks: &[Check::SizeLabel("Size: XSmall"), Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeChoice::Small),
        checks: &[Check::SizeLabel("Size: Small"), Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenSizes,
        checks: &[],
    },
    Step {
        input: Input::ChooseSize(SizeChoice::Medium),
        checks: &[Check::SizeLabel("Size: Medium"), Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(DEFAULT_OPTIONS)],
    },
    Step {
        input: Input::ToggleOption(OptionName::Compact),
        checks: &[Check::AllMenusClosed],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(COMPACT_ON_OPTIONS)],
    },
    Step {
        input: Input::ToggleOption(OptionName::Compact),
        checks: &[Check::AllMenusClosed],
    },
    Step {
        input: Input::ChoosePrimary(Group::Export),
        checks: &[
            Check::LastAction("Exported current view"),
            Check::AllMenusClosed,
        ],
    },
    Step {
        input: Input::OpenOptions,
        checks: &[Check::OptionsMenu(DEFAULT_OPTIONS)],
    },
];
