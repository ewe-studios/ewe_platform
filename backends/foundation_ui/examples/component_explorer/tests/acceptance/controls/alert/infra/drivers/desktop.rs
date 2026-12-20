//! Inspect alert text, controls and spacing in one desktop window.

use super::super::super::protocol::{AlertDriver, AlertSize, AlertView, Notice};
use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
    WindowStep,
};
use foundation_ui_native::infrastructure::testing::desktop::DesktopFormOptions;

impl Notice {
    fn id(self) -> &'static str {
        match self {
            Self::Reporting => "alert-reporting-message",
            Self::DismissReporting => "alert-reporting-dismiss",
            Self::CloseMaintenance => "alert-maintenance-dismiss",
            Self::Calendar => "alert-calendar",
            Self::Dismissals => "alert-dismissals",
            Self::Update => "alert-update-message",
            Self::Import => "alert-import-message",
            Self::Expiry => "alert-expiry-message",
            Self::Disconnected => "alert-disconnected-message",
            Self::MaintenanceTitle => "alert-maintenance-title",
            Self::Maintenance => "alert-maintenance-message",
            Self::WorkspaceTitle => "alert-workspace-title",
            Self::Workspace => "alert-workspace-message",
            Self::Members => "alert-members",
            Self::Billing => "alert-billing",
            Self::TransferTitle => "alert-transfer-title",
            Self::Transfer => "alert-transfer-message",
            Self::Recovery => "alert-recovery-message",
            Self::PaymentTitle => "alert-payment-title",
            Self::Payment => "alert-payment-message",
            Self::Card => "alert-card",
            Self::Funds => "alert-funds",
            Self::Address => "alert-address",
            Self::OverlapTitle => "alert-overlap-title",
            Self::Overlap => "alert-overlap-message",
        }
    }

    fn selector(self) -> ElementSelector {
        let role = match self {
            Self::DismissReporting | Self::CloseMaintenance => ElementRole::Button,
            Self::Calendar => ElementRole::Image,
            _ => ElementRole::Text,
        };
        ElementSelector {
            id: self.id().into(),
            role,
            require_bounds: true,
            border: None,
        }
    }
}

fn spacing(window: &WindowObservation) -> Option<f64> {
    let top = |notice: Notice| {
        window
            .elements
            .get(notice.id())?
            .bounds
            .map(|bounds| bounds.y)
    };
    Some(top(Notice::Import)? - top(Notice::Update)?)
}

async fn read(
    driver: &mut DesktopDriver,
    press: Option<&str>,
    required: &[Notice],
    absent: &[Notice],
) -> AlertView {
    let request = WindowRequest {
        required: required.iter().copied().map(Notice::selector).collect(),
        absent: absent.iter().copied().map(Notice::selector).collect(),
        steps: press
            .into_iter()
            .map(|id| WindowStep::Press { id: id.into() })
            .collect(),
        ..WindowRequest::default()
    };
    evidence(&driver.observe(request).await, required, absent)
}

fn evidence(window: &WindowObservation, required: &[Notice], absent: &[Notice]) -> AlertView {
    let messages = required
        .iter()
        .map(|&notice| (notice, window.elements[notice.id()].text.clone()))
        .collect();
    // The inspector returns only after it verifies each absence selector.
    AlertView {
        messages,
        absent: absent.to_vec(),
        banner_spacing: spacing(window),
    }
}

const REPORTING: &[Notice] = &[Notice::Reporting, Notice::DismissReporting];

impl AlertDriver for DesktopDriver {
    async fn open_alerts(&mut self, notices: &[Notice]) -> AlertView {
        self.open_example(Example::Alert).await;
        read(self, None, notices, &[]).await
    }

    async fn dismiss_reporting(&mut self, remaining: &[Notice]) -> AlertView {
        let mut required = vec![Notice::Dismissals];
        required.extend_from_slice(remaining);
        read(
            self,
            Some(Notice::DismissReporting.id()),
            &required,
            REPORTING,
        )
        .await
    }

    async fn check_dismissal(&mut self) -> AlertView {
        read(self, None, &[Notice::Dismissals], REPORTING).await
    }

    async fn close_maintenance(&mut self) -> AlertView {
        read(
            self,
            Some(Notice::CloseMaintenance.id()),
            &[Notice::MaintenanceTitle, Notice::Maintenance],
            &[],
        )
        .await
    }

    async fn reset_alerts(&mut self) -> AlertView {
        read(self, Some("alert-reset"), REPORTING, &[Notice::Dismissals]).await
    }

    async fn choose_size(&mut self, size: AlertSize, previous_spacing: f64) -> AlertView {
        let id = match size {
            AlertSize::ExtraSmall => "alert-size-xsmall",
            AlertSize::Small => "alert-size-small",
            AlertSize::Medium => "alert-size-medium",
            AlertSize::Large => "alert-size-large",
        };
        let banners = [Notice::Update, Notice::Import];
        let request = WindowRequest {
            required: banners.map(Notice::selector).into(),
            steps: vec![WindowStep::Press { id: id.into() }],
            ..WindowRequest::default()
        };
        let interval = DesktopFormOptions::default().interval;
        let window = self
            .observe_until(request, interval, |window| {
                spacing(window)
                    .is_some_and(|current| (current - previous_spacing).abs() > f64::EPSILON)
            })
            .await;
        evidence(&window, &banners, &[])
    }
}
