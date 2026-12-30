//! Press one button and observe its replacement in the native window.

#[cfg(target_os = "linux")]
use foundation_ui::gpui::inspection::ElementCollection;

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

#[cfg(target_os = "linux")]
const SCROLL_STEP_NOTCHES: i16 = 4;

#[cfg(target_os = "linux")]
const MAX_SCROLL_STEPS: usize = 16;

#[cfg(target_os = "linux")]
fn scroll_anchor(window: &WindowObservation, height: f64) -> String {
    let mid = height / 2.0;
    window
        .elements
        .iter()
        .filter(|(id, item)| {
            id.starts_with("tooltip-")
                && item.bounds.is_some_and(|b| {
                    let center = b.y + b.height / 2.0;
                    center > 140.0 && center < height - 40.0
                })
        })
        .min_by(|(_, a), (_, b)| {
            let da = a
                .bounds
                .map_or(f64::MAX, |r| (r.y + r.height / 2.0 - mid).abs());
            let db = b
                .bounds
                .map_or(f64::MAX, |r| (r.y + r.height / 2.0 - mid).abs());
            da.total_cmp(&db)
        })
        .map_or_else(|| "tooltip-button-heading".into(), |(id, _)| id.clone())
}

// Scroll the target button into the visible Linux window before pointer interaction.
#[cfg(target_os = "linux")]
async fn ensure_visible(driver: &mut DesktopDriver, target_id: &str) {
    let build_request = |steps: Vec<WindowStep>| WindowRequest {
        steps,
        required: vec![
            button(target_id),
            ElementSelector {
                id: "panel-description".into(),
                role: ElementRole::Text,
                require_bounds: true,
                border: None,
            },
        ],
        collect: [ElementRole::Text, ElementRole::Button]
            .into_iter()
            .map(|role| ElementCollection {
                id_prefix: "tooltip-".into(),
                role,
            })
            .collect(),
        ..WindowRequest::default()
    };
    let mut window = driver.observe(build_request(vec![])).await;
    let Some(height) = window.window_bounds.map(|b| b.height) else {
        return;
    };
    let top_margin = window
        .elements
        .get("panel-description")
        .and_then(|entry| entry.bounds)
        .map_or(140.0, |b| b.y + b.height + 4.0);
    let bottom_limit = (height - 80.0).max(top_margin + 80.0);
    let mut previous_y = window
        .elements
        .get(target_id)
        .and_then(|item| item.bounds)
        .map(|b| b.y);
    for _ in 0..MAX_SCROLL_STEPS {
        let Some(y) = previous_y else {
            break;
        };
        let notches = if y > bottom_limit {
            SCROLL_STEP_NOTCHES
        } else if y < top_margin {
            -SCROLL_STEP_NOTCHES
        } else {
            break;
        };
        let anchor = scroll_anchor(&window, height);
        window = driver
            .observe(build_request(vec![WindowStep::Scroll {
                id: anchor,
                notches,
            }]))
            .await;
        let next_y = window
            .elements
            .get(target_id)
            .and_then(|item| item.bounds)
            .map(|b| b.y);
        if next_y.is_some_and(|ny| (ny - y).abs() <= 1.0) {
            break;
        }
        previous_y = next_y;
    }
}

impl TooltipProtocol for DesktopDriver {
    async fn open_and_observe(&mut self) -> ButtonObservation {
        self.open_example(Example::Tooltip).await;
        observe(self, vec![], REMOVE, RESTORE).await
    }

    async fn remove_and_observe(&mut self) -> ButtonObservation {
        #[cfg(target_os = "linux")]
        ensure_visible(self, REMOVE).await;
        observe(
            self,
            vec![WindowStep::Press { id: REMOVE.into() }],
            RESTORE,
            REMOVE,
        )
        .await
    }

    async fn restore_and_observe(&mut self) -> ButtonObservation {
        #[cfg(target_os = "linux")]
        ensure_visible(self, RESTORE).await;
        observe(
            self,
            vec![WindowStep::Press { id: RESTORE.into() }],
            REMOVE,
            RESTORE,
        )
        .await
    }
}
