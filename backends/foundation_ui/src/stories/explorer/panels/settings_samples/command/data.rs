//! Keep source order and row identities when the query changes.
pub(super) const SECTIONS: &[(&str, &str, &str)] = &[
    (
        "inline",
        "Inline",
        "A palette rendered in place, with groups, icons and shortcuts.",
    ),
    (
        "dialog",
        "Dialog",
        "A dialog palette with its search field focused, a live match count and key hints.",
    ),
    (
        "quick",
        "Quick actions",
        "A no-search palette focused on arrow-key navigation.",
    ),
    (
        "scrollable",
        "Scrollable",
        "More commands than fit, capped at 220px.",
    ),
    (
        "variable",
        "Variable-height rows",
        "Each custom row keeps its own intrinsic height while the list remains virtualized.",
    ),
    (
        "stock",
        "Search panel",
        r#"A palette used as a search panel whose custom filter checks symbols before company names — try "a", "hk" or "tesla"."#,
    ),
];

pub(super) struct Entry {
    pub label: &'static str,
    pub icon: &'static str,
    pub key: &'static str,
    pub aliases: &'static [&'static str],
}
const fn entry(label: &'static str, icon: &'static str, key: &'static str) -> Entry {
    Entry {
        label,
        icon,
        key,
        aliases: &[],
    }
}
const INLINE: &[Entry] = &[
    entry("Calendar", "calendar", ""),
    Entry {
        aliases: &["smile", "icon"],
        ..entry("Search Emoji", "search", "")
    },
    entry("Calculator", "frame", ""),
    entry("Profile", "user", "p"),
    entry("Billing", "circle-user", "b"),
    entry("Settings", "settings", "s"),
];
const QUICK: &[Entry] = &[
    entry("New File", "plus", ""),
    entry("Duplicate", "copy", ""),
    entry("Move to Trash", "delete", ""),
];
const VARIABLE: &[Entry] = &[
    Entry {
        aliases: &["small-row"],
        ..entry("Compact custom row", "", "")
    },
    Entry {
        aliases: &["large-row"],
        ..entry("Expanded custom row", "", "")
    },
];
const LONG: &[Entry] = &[
    entry("Home", "layout-dashboard", "h"),
    entry("Inbox", "inbox", "i"),
    entry("Documents", "file", "d"),
    entry("Folders", "folder", "f"),
    entry("New File", "plus", "n"),
    entry("Copy", "copy", "c"),
    entry("Delete", "delete", "backspace"),
    entry("Profile", "user", ""),
    entry("Notifications", "bell", ""),
    entry("Help & Support", "info", ""),
    entry("Palette", "palette", ""),
    entry("Terminal", "square-terminal", ""),
    entry("Globe", "globe", ""),
];
pub(super) fn entries(key: &str) -> &'static [Entry] {
    match key {
        "quick" => QUICK,
        "variable" => VARIABLE,
        "scrollable" => LONG,
        "stock" => &[],
        _ => INLINE,
    }
}
pub(super) fn group(key: &str, i: usize) -> (usize, usize, &'static str) {
    match key {
        "inline" | "dialog" if i < 3 => (0, 0, "Suggestions"),
        "inline" | "dialog" => (1, 3, "Settings"),
        "scrollable" => match i {
            0..=3 => (0, 0, "Navigation"),
            4..=6 => (1, 4, "Actions"),
            7..=9 => (2, 7, "Account"),
            _ => (3, 10, "Tools"),
        },
        "stock" => (0, 0, "Popular"),
        _ => (0, 0, ""),
    }
}

pub(super) const STOCKS: &[(&str, &str, &str, &str)] = &[
    ("AAPL.US", "Apple Inc.", "228.52", "+1.24%"),
    ("NVDA.US", "NVIDIA Corporation", "134.81", "-0.62%"),
    ("TSLA.US", "Tesla, Inc.", "251.44", "+3.18%"),
    ("MSFT.US", "Microsoft Corporation", "428.02", "+0.41%"),
    ("AMZN.US", "Amazon.com, Inc.", "186.33", "-1.07%"),
    ("700.HK", "Tencent Holdings Ltd.", "412.60", "+0.87%"),
    ("9988.HK", "Alibaba Group Holding Ltd.", "82.15", "-2.31%"),
    ("3690.HK", "Meituan", "128.90", "+1.66%"),
    (
        "600519.SH",
        "Kweichow Moutai Co., Ltd.",
        "1482.00",
        "-0.34%",
    ),
    ("000858.SZ", "Wuliangye Yibin Co., Ltd.", "142.77", "+0.19%"),
];
