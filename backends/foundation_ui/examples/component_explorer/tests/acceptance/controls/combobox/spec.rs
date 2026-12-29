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
