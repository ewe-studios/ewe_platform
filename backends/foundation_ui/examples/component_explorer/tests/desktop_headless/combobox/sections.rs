use super::protocol::Picker::{self, *};
pub(super) const SECTIONS: &[(Picker, &str, &str, &str)] = &[
    (
        Default,
        "Default",
        "Search and choose one option.",
        "Select framework...",
    ),
    (
        Multiple,
        "Multiple",
        "Select more than one option.",
        "Select frameworks...",
    ),
    (Groups, "Groups", "Organize results into groups.", "Apples"),
    (
        Disabled,
        "Disabled items",
        "Keep unavailable options visible.",
        "Select item...",
    ),
    (
        Icons,
        "Icons",
        "Show icons in options and the trigger.",
        "Select industry category",
    ),
    (
        Check,
        "Check icon",
        "Replace the default selection mark.",
        "Select framework...",
    ),
    (
        Footer,
        "Footer",
        "Add an action below the option list.",
        "Harvard University",
    ),
    (
        Custom,
        "Custom trigger",
        "Render custom trigger content.",
        "Select framework",
    ),
    (Badges, "Badges", "Show removable selected badges.", ""),
    (
        Maximum,
        "Maximum selections",
        "Limit how many items can be selected.",
        "Select up to 2 frameworks",
    ),
    (
        Pinned,
        "Pinned items",
        "Keep required items selected.",
        "Select framework...",
    ),
    (
        Rich,
        "Rich items",
        "Render supporting content in option rows.",
        "Select framework...",
    ),
    (
        Overflow,
        "Overflow",
        "Collapse selections after a visible limit.",
        "",
    ),
    (Count, "Count", "Summarize selections as a count.", ""),
    (
        Values,
        "Values",
        "Read selected values from each delegate.",
        "",
    ),
];
