//! Define the Combobox domain actions, observations, and driver trait.

use std::future::Future;

/// Identify one Combobox gallery section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Picker {
    Default,
    Multiple,
    Groups,
    Footer,
    Badges,
}

impl Picker {
    /// Return the stable element identifier prefix for this picker.
    pub(super) const fn prefix(self) -> &'static str {
        match self {
            Self::Default => "combobox-default",
            Self::Multiple => "combobox-multiple",
            Self::Groups => "combobox-groups",
            Self::Footer => "combobox-footer",
            Self::Badges => "combobox-badges",
        }
    }
}

/// Identify one summary report line in the Values section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Report {
    Basic,
    Grouped,
    Badges,
}

impl Report {
    /// Return the element identifier and key prefix for this report.
    pub(super) const fn id_and_key(self) -> (&'static str, &'static str) {
        match self {
            Self::Basic => ("combobox-values-basic", "basic"),
            Self::Grouped => ("combobox-values-grouped", "grouped"),
            Self::Badges => ("combobox-values-multi_badges", "multi_badges"),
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
}

/// Drive a mounted Combobox panel on one host.
pub(super) trait ComboboxPanel {
    fn act(&mut self, input: Input) -> impl Future<Output = ()>;
    fn verify(&mut self, check: Check) -> impl Future<Output = ()>;
}
