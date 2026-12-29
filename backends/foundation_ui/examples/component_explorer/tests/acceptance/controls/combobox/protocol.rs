//! Define the Combobox domain actions, observations, and driver trait.

use std::future::Future;

/// Identify one Combobox gallery section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picker {
    Default,
    Multiple,
    Groups,
    Disabled,
    Icons,
    Check,
    Footer,
    Custom,
    Badges,
    Maximum,
    Pinned,
    Rich,
    Overflow,
    Count,
}

impl Picker {
    /// Return the stable element identifier prefix for this picker.
    pub(super) const fn prefix(self) -> &'static str {
        match self {
            Self::Default => "combobox-default",
            Self::Multiple => "combobox-multiple",
            Self::Groups => "combobox-groups",
            Self::Disabled => "combobox-disabled",
            Self::Icons => "combobox-icons",
            Self::Check => "combobox-check",
            Self::Footer => "combobox-footer",
            Self::Custom => "combobox-custom",
            Self::Badges => "combobox-badges",
            Self::Maximum => "combobox-maximum",
            Self::Pinned => "combobox-pinned",
            Self::Rich => "combobox-rich",
            Self::Overflow => "combobox-overflow",
            Self::Count => "combobox-count",
        }
    }
}

/// Identify one summary report line in the Values section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Report {
    Basic,
    Grouped,
    Badges,
    Count,
}

impl Report {
    /// Return the element identifier and key prefix for this report.
    pub(super) const fn id_and_key(self) -> (&'static str, &'static str) {
        match self {
            Self::Basic => ("combobox-values-basic", "basic"),
            Self::Grouped => ("combobox-values-grouped", "grouped"),
            Self::Badges => ("combobox-values-multi_badges", "multi_badges"),
            Self::Count => ("combobox-values-multi_count", "multi_count"),
        }
    }
}

/// Describe one user action on a Combobox control.
#[derive(Clone, Copy, Debug)]
pub(super) enum Input {
    Open(Picker),
    Search(Picker, &'static str),
    ClearSearch(Picker),
    SelectRow(Picker, usize),
    RemoveFirstBadge,
    ClickFooter(Picker, &'static str),
}

/// Describe one expected observable state of a Combobox control.
#[derive(Clone, Copy, Debug)]
pub(super) enum Check {
    PopupOpen(Picker),
    PopupClosed(Picker),
    Query(Picker, &'static str),
    Rows(Picker, &'static [&'static str]),
    EmptyState(Picker),
    TriggerLabel(Picker, &'static str),
    ReportValue(Report, &'static str),
    RowDisabled(Picker, usize),
    RowEnabled(Picker, usize),
    RowChecked(Picker, usize, bool),
    RowBadge(Picker, usize, Option<&'static str>),
    ElementPresent(Picker, &'static str, bool),
    ElementText(Picker, &'static str, &'static str),
}

/// Drive a mounted Combobox panel on one host.
pub(super) trait ComboboxPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
