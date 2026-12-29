//! Define the shared Combobox executable specification scenarios.

use super::{
    dsl::Step,
    protocol::{Check, Input, Picker, Report},
};

const ALL_FRAMEWORKS: &[&str] = &["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
const FILTERED_SVELTE: &[&str] = &["SvelteKit"];
const FILTERED_OXFORD: &[&str] = &["Oxford"];

pub(super) const OPEN_DEFAULT: &[Step] = &[Step {
    input: Input::Open(Picker::Default),
    checks: &[
        Check::PopupOpen(Picker::Default),
        Check::Rows(Picker::Default, ALL_FRAMEWORKS),
    ],
}];

pub(super) const FILTER_MIXED_CASE: &[Step] = &[
    Step {
        input: Input::Open(Picker::Default),
        checks: &[
            Check::PopupOpen(Picker::Default),
            Check::Rows(Picker::Default, ALL_FRAMEWORKS),
        ],
    },
    Step {
        input: Input::Search(Picker::Default, "sVeLtE"),
        checks: &[
            Check::Query(Picker::Default, "sVeLtE"),
            Check::Rows(Picker::Default, FILTERED_SVELTE),
        ],
    },
];

pub(super) const CLEAR_SEARCH_QUERY: &[Step] = &[
    Step {
        input: Input::Open(Picker::Default),
        checks: &[Check::PopupOpen(Picker::Default)],
    },
    Step {
        input: Input::Search(Picker::Default, "sVeLtE"),
        checks: &[
            Check::Query(Picker::Default, "sVeLtE"),
            Check::Rows(Picker::Default, FILTERED_SVELTE),
        ],
    },
    Step {
        input: Input::ClearSearch(Picker::Default),
        checks: &[
            Check::Query(Picker::Default, ""),
            Check::Rows(Picker::Default, ALL_FRAMEWORKS),
        ],
    },
];

pub(super) const SELECT_FILTERED_OPTION: &[Step] = &[
    Step {
        input: Input::Open(Picker::Default),
        checks: &[Check::PopupOpen(Picker::Default)],
    },
    Step {
        input: Input::Search(Picker::Default, "sVeLtE"),
        checks: &[Check::Rows(Picker::Default, FILTERED_SVELTE)],
    },
    Step {
        input: Input::SelectRow(Picker::Default, 0),
        checks: &[
            Check::PopupClosed(Picker::Default),
            Check::TriggerLabel(Picker::Default, "SvelteKit"),
            Check::ReportValue(Report::Basic, "basic: [\"SvelteKit\"]"),
        ],
    },
];

pub(super) const SEARCH_EMPTY_STATE: &[Step] = &[
    Step {
        input: Input::Open(Picker::Default),
        checks: &[Check::PopupOpen(Picker::Default)],
    },
    Step {
        input: Input::Search(Picker::Default, "zzzz-no-match"),
        checks: &[
            Check::Query(Picker::Default, "zzzz-no-match"),
            Check::EmptyState(Picker::Default),
        ],
    },
];

pub(super) const MULTIPLE_SELECTION: &[Step] = &[
    Step {
        input: Input::Open(Picker::Multiple),
        checks: &[Check::PopupOpen(Picker::Multiple)],
    },
    Step {
        input: Input::SelectRow(Picker::Multiple, 0),
        checks: &[
            Check::PopupOpen(Picker::Multiple),
            Check::TriggerLabel(Picker::Multiple, "Next.js"),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Multiple, 3),
        checks: &[
            Check::PopupOpen(Picker::Multiple),
            Check::TriggerLabel(Picker::Multiple, "Next.js, Remix"),
        ],
    },
];

pub(super) const GROUPS_AND_DISABLED: &[Step] = &[
    Step {
        input: Input::Open(Picker::Groups),
        checks: &[
            Check::PopupOpen(Picker::Groups),
            Check::RowDisabled(Picker::Groups, 4),
            Check::RowDisabled(Picker::Groups, 7),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Groups, 6),
        checks: &[
            Check::PopupClosed(Picker::Groups),
            Check::TriggerLabel(Picker::Groups, "Tea"),
            Check::ReportValue(Report::Grouped, "grouped: [\"Tea\"]"),
        ],
    },
];

pub(super) const DISABLED_ITEMS_REJECT_SELECTION: &[Step] = &[
    Step {
        input: Input::Open(Picker::Disabled),
        checks: &[
            Check::PopupOpen(Picker::Disabled),
            Check::RowDisabled(Picker::Disabled, 1),
            Check::RowEnabled(Picker::Disabled, 2),
            Check::RowDisabled(Picker::Disabled, 4),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Disabled, 2),
        checks: &[
            Check::PopupClosed(Picker::Disabled),
            Check::TriggerLabel(Picker::Disabled, "Cherries"),
        ],
    },
];

pub(super) const ICONS_IN_OPTIONS_AND_TRIGGER: &[Step] = &[
    Step {
        input: Input::Open(Picker::Icons),
        checks: &[
            Check::PopupOpen(Picker::Icons),
            Check::ElementPresent(Picker::Icons, "row-0-icon", true),
            Check::ElementPresent(Picker::Icons, "row-1-icon", true),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Icons, 1),
        checks: &[
            Check::PopupClosed(Picker::Icons),
            Check::TriggerLabel(Picker::Icons, "Healthcare"),
            Check::ElementPresent(Picker::Icons, "icon", true),
        ],
    },
];

pub(super) const CHECK_ICON_CUSTOM_MARK: &[Step] = &[
    Step {
        input: Input::Open(Picker::Check),
        checks: &[Check::PopupOpen(Picker::Check)],
    },
    Step {
        input: Input::SelectRow(Picker::Check, 3),
        checks: &[
            Check::PopupClosed(Picker::Check),
            Check::TriggerLabel(Picker::Check, "Remix"),
        ],
    },
    Step {
        input: Input::Open(Picker::Check),
        checks: &[
            Check::PopupOpen(Picker::Check),
            Check::RowChecked(Picker::Check, 3, true),
            Check::RowChecked(Picker::Check, 0, false),
        ],
    },
];

pub(super) const CUSTOM_TRIGGER_AND_PILL: &[Step] = &[
    Step {
        input: Input::Open(Picker::Custom),
        checks: &[
            Check::PopupOpen(Picker::Custom),
            Check::ElementPresent(Picker::Custom, "icon", true),
            Check::Rows(Picker::Custom, ALL_FRAMEWORKS),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Custom, 3),
        checks: &[
            Check::PopupClosed(Picker::Custom),
            Check::TriggerLabel(Picker::Custom, "Remix"),
            Check::ElementPresent(Picker::Custom, "icon", true),
        ],
    },
];

pub(super) const REMOVE_BADGE: &[Step] = &[Step {
    input: Input::RemoveFirstBadge,
    checks: &[
        Check::TriggerLabel(Picker::Badges, "Angular"),
        Check::ReportValue(Report::Badges, "multi_badges: [\"Angular\"]"),
    ],
}];

pub(super) const FOOTER_ADD_UNIVERSITY: &[Step] = &[
    Step {
        input: Input::Open(Picker::Footer),
        checks: &[Check::PopupOpen(Picker::Footer)],
    },
    Step {
        input: Input::Search(Picker::Footer, "Oxford"),
        checks: &[
            Check::Query(Picker::Footer, "Oxford"),
            Check::EmptyState(Picker::Footer),
        ],
    },
    Step {
        input: Input::ClickFooter(Picker::Footer, "add"),
        checks: &[Check::Rows(Picker::Footer, FILTERED_OXFORD)],
    },
];

pub(super) const MAXIMUM_SELECTIONS_LIMIT: &[Step] = &[
    Step {
        input: Input::Open(Picker::Maximum),
        checks: &[Check::PopupOpen(Picker::Maximum)],
    },
    Step {
        input: Input::SelectRow(Picker::Maximum, 0),
        checks: &[
            Check::PopupOpen(Picker::Maximum),
            Check::TriggerLabel(Picker::Maximum, "React"),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Maximum, 2),
        checks: &[
            Check::PopupOpen(Picker::Maximum),
            Check::TriggerLabel(Picker::Maximum, "React, Angular"),
            Check::RowDisabled(Picker::Maximum, 5),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Maximum, 2),
        checks: &[
            Check::PopupOpen(Picker::Maximum),
            Check::TriggerLabel(Picker::Maximum, "React"),
            Check::RowEnabled(Picker::Maximum, 5),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Maximum, 5),
        checks: &[
            Check::PopupOpen(Picker::Maximum),
            Check::TriggerLabel(Picker::Maximum, "React, Astro"),
        ],
    },
];

pub(super) const PINNED_ITEMS_STAY_CHECKED: &[Step] = &[
    Step {
        input: Input::Open(Picker::Pinned),
        checks: &[
            Check::PopupOpen(Picker::Pinned),
            Check::RowChecked(Picker::Pinned, 0, true),
            Check::RowChecked(Picker::Pinned, 1, true),
            Check::RowDisabled(Picker::Pinned, 0),
            Check::RowDisabled(Picker::Pinned, 1),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Pinned, 2),
        checks: &[
            Check::PopupClosed(Picker::Pinned),
            Check::TriggerLabel(Picker::Pinned, "Nuxt.js"),
        ],
    },
    Step {
        input: Input::Open(Picker::Pinned),
        checks: &[
            Check::PopupOpen(Picker::Pinned),
            Check::RowChecked(Picker::Pinned, 0, true),
            Check::RowChecked(Picker::Pinned, 1, true),
            Check::RowChecked(Picker::Pinned, 2, true),
        ],
    },
];

pub(super) const RICH_ITEMS_FEATURED_BADGE: &[Step] = &[
    Step {
        input: Input::Open(Picker::Rich),
        checks: &[
            Check::PopupOpen(Picker::Rich),
            Check::RowBadge(Picker::Rich, 0, Some("Featured")),
            Check::RowBadge(Picker::Rich, 1, None),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Rich, 0),
        checks: &[
            Check::PopupClosed(Picker::Rich),
            Check::TriggerLabel(Picker::Rich, "Next.js"),
        ],
    },
];

pub(super) const OVERFLOW_CHIPS_COLLAPSE_AND_PROMOTE: &[Step] = &[
    Step {
        input: Input::Open(Picker::Overflow),
        checks: &[
            Check::PopupOpen(Picker::Overflow),
            Check::ElementText(Picker::Overflow, "first", "React"),
            Check::ElementText(Picker::Overflow, "second", "Angular"),
            Check::ElementText(Picker::Overflow, "more", "+3 more"),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Overflow, 0),
        checks: &[
            Check::PopupOpen(Picker::Overflow),
            Check::ElementText(Picker::Overflow, "first", "Angular"),
            Check::ElementText(Picker::Overflow, "second", "Astro"),
            Check::ElementText(Picker::Overflow, "more", "+2 more"),
        ],
    },
];

pub(super) const COUNT_BADGE_AND_REPORT: &[Step] = &[
    Step {
        input: Input::Open(Picker::Count),
        checks: &[
            Check::PopupOpen(Picker::Count),
            Check::ElementText(Picker::Count, "number", "6"),
            Check::ElementText(Picker::Count, "label", "frameworks selected"),
            Check::ReportValue(
                Report::Count,
                "multi_count: [\"React\", \"Nextjs\", \"Angular\", \"VueJS\", \"Django\", \"Astro\"]",
            ),
        ],
    },
    Step {
        input: Input::SelectRow(Picker::Count, 5),
        checks: &[
            Check::PopupOpen(Picker::Count),
            Check::ElementText(Picker::Count, "number", "5"),
            Check::ReportValue(
                Report::Count,
                "multi_count: [\"React\", \"Nextjs\", \"Angular\", \"VueJS\", \"Django\"]",
            ),
        ],
    },
];
