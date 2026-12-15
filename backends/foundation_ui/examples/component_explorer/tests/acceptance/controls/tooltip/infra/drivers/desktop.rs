//! Press one button and observe its replacement in the native window.

use super::super::super::protocol::{ButtonObservation, TooltipProtocol};
use crate::infra::{
    DesktopDriver, ElementRole, ElementSelector, Example, WindowObservation, WindowRequest,
    WindowStep,
};

const REMOVE: &str = "tooltip-remove";
const RESTORE: &str = "tooltip-restore";

fn button(id: &str) -> ElementSelector {
    ElementSelector {
        id: id.into(),
        role: ElementRole::Button,
        require_bounds: true,
        border: None,
    }
}

async fn observe(
    driver: &mut DesktopDriver,
    steps: Vec<WindowStep>,
    visible: &str,
    absent: &str,
) -> ButtonObservation {
    let window: WindowObservation = driver
        .observe(WindowRequest {
            steps,
            required: vec![button(visible)],
            absent: vec![button(absent)],
            ..WindowRequest::default()
        })
        .await;
    let element = window
        .elements
        .get(visible)
        .expect("Read the visible button");
    let bounds = element.bounds.expect("Measure the button");
    ButtonObservation {
        label: element.text.clone(),
        width: bounds.width,
        height: bounds.height,
    }
}

impl TooltipProtocol for DesktopDriver {
    async fn open_and_observe(&mut self) -> ButtonObservation {
        self.open_example(Example::Tooltip).await;
        observe(self, vec![], REMOVE, RESTORE).await
    }

    async fn remove_and_observe(&mut self) -> ButtonObservation {
        observe(
            self,
            vec![WindowStep::Press { id: REMOVE.into() }],
            RESTORE,
            REMOVE,
        )
        .await
    }

    async fn restore_and_observe(&mut self) -> ButtonObservation {
        observe(
            self,
            vec![WindowStep::Press { id: RESTORE.into() }],
            REMOVE,
            RESTORE,
        )
        .await
    }
}
