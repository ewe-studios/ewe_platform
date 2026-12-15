//! Alert operations and evidence shared by all hosts.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Notice {
    Reporting,
    DismissReporting,
    CloseMaintenance,
    Calendar,
    Dismissals,
    Update,
    Import,
    Expiry,
    Disconnected,
    MaintenanceTitle,
    Maintenance,
    WorkspaceTitle,
    Workspace,
    Members,
    Billing,
    TransferTitle,
    Transfer,
    Recovery,
    PaymentTitle,
    Payment,
    Card,
    Funds,
    Address,
    OverlapTitle,
    Overlap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AlertSize {
    ExtraSmall,
    Small,
    Medium,
    Large,
}

pub(super) struct AlertView {
    pub messages: BTreeMap<Notice, String>,
    pub absent: Vec<Notice>,
    pub banner_spacing: Option<f64>,
}

pub(super) trait AlertDriver {
    async fn open_alerts(&mut self, notices: &[Notice]) -> AlertView;
    async fn dismiss_reporting(&mut self, remaining: &[Notice]) -> AlertView;
    async fn check_dismissal(&mut self) -> AlertView;
    async fn close_maintenance(&mut self) -> AlertView;
    async fn reset_alerts(&mut self) -> AlertView;
    async fn choose_size(&mut self, size: AlertSize, previous_spacing: f64) -> AlertView;
}
