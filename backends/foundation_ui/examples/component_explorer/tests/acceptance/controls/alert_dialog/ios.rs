//! Run the shared `AlertDialog` executable specification against the live iOS Simulator.

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::{
    infrastructure::testing::ios::IosElementState, inspect::visual::VisualRenderMode,
};

use super::{
    dsl::{AlertDialogExample, Step},
    protocol::{Action, AlertDialogPanel, Key as ProtocolKey, Layout, Target},
    spec::{alert_dialog_examples, AlertDialogSpec},
};
use crate::support::ios::IosExplorerDriver;

const MAX_SCROLL_STEPS: usize = 8;

struct IosAlertDialog<'a> {
    driver: &'a mut IosExplorerDriver,
}

impl IosAlertDialog<'_> {
    fn is_visible_element(state: &IosElementState) -> bool {
        state.exists
            && state.hittable
            && state
                .frame
                .is_some_and(|frame| frame.y >= 0.0 && frame.width > 0.0 && frame.height > 0.0)
    }

    const fn is_gallery_target(target: Target) -> bool {
        !matches!(
            target,
            Target::Modal
                | Target::Body
                | Target::Title
                | Target::Message
                | Target::Footer
                | Target::Cancel
                | Target::Confirm
                | Target::Icon
                | Target::Cross
                | Target::CrossIcon
                | Target::Notification
                | Target::Result
        )
    }

    async fn scroll_to_element(&mut self, id: &str) -> bool {
        if let Ok(state) = self.driver.read_element(id).await {
            if Self::is_visible_element(&state) {
                return true;
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let direction = match self.driver.read_element(id).await {
                Ok(state) if Self::is_visible_element(&state) => return true,
                Ok(state) if state.exists && state.frame.is_some_and(|frame| frame.y < 0.0) => {
                    "down"
                }
                _ => "up",
            };
            let _ = self.driver.scroll(direction, None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        for _ in 0..MAX_SCROLL_STEPS {
            let _ = self.driver.scroll("down", None).await;
            let _ = self.driver.wait_settled().await;
            if let Ok(state) = self.driver.read_element(id).await {
                if Self::is_visible_element(&state) {
                    return true;
                }
            }
        }
        false
    }

    async fn frame(&mut self, target: Target) -> Option<(f64, f64, f64, f64)> {
        let state = self.driver.read_element(target.id()).await.ok()?;
        if !state.exists {
            return None;
        }
        let frame = state.frame?;
        Some((frame.x, frame.y, frame.width, frame.height))
    }
}

impl AlertDialogPanel for IosAlertDialog<'_> {
    async fn act(&mut self, action: Action) {
        match action {
            Action::Click(target) => {
                let id = target.id();
                let _ = self.scroll_to_element(id).await;
                self.driver
                    .tap(id)
                    .await
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Action::ClickBackdrop => {
                self.driver
                    .tap("ewe-modal-backdrop")
                    .await
                    .unwrap_or_else(|error| panic!("Tap ewe-modal-backdrop: {error}"));
            }
            Action::Key(key) => {
                let key_name = match key {
                    ProtocolKey::Escape => "escape",
                    ProtocolKey::Tab => "tab",
                    ProtocolKey::ShiftTab => "shift-tab",
                };
                self.driver
                    .press_key(key_name)
                    .await
                    .unwrap_or_else(|error| panic!("Press key {key_name}: {error}"));
            }
        }
        let _ = self.driver.wait_settled().await;
    }

    async fn closed(&mut self) -> bool {
        self.driver
            .wait_for_element(
                Target::Modal.id(),
                "iOS alert-dialog-modal absent",
                |state| !state.exists,
            )
            .await
            .is_ok()
    }

    async fn visible(&mut self, target: Target) -> bool {
        if self
            .driver
            .read_element(target.id())
            .await
            .is_ok_and(|state| state.exists)
        {
            return true;
        }
        if Self::is_gallery_target(target) {
            let _ = self.scroll_to_element(target.id()).await;
            return self
                .driver
                .read_element(target.id())
                .await
                .is_ok_and(|state| state.exists);
        }
        false
    }

    async fn opener_restored(&mut self, opener: Target) -> bool {
        let _ = self.scroll_to_element(opener.id()).await;
        self.driver
            .read_element(opener.id())
            .await
            .is_ok_and(|state| state.exists && state.hittable)
    }

    async fn text(&mut self, target: Target) -> Option<String> {
        let mut state = self.driver.read_element(target.id()).await.ok()?;
        if !state.exists && Self::is_gallery_target(target) {
            let _ = self.scroll_to_element(target.id()).await;
            state = self.driver.read_element(target.id()).await.ok()?;
        }
        if !state.exists {
            return None;
        }
        if state.label.is_empty() {
            state.value.map(|value| value.trim().to_owned())
        } else {
            Some(state.label.trim().to_owned())
        }
    }

    async fn layout(&mut self, expected: Layout) -> bool {
        match expected {
            Layout::VerticalActions => {
                let Some((_, fy, fw, _)) = self.frame(Target::Footer).await else {
                    return false;
                };
                let Some((_, cy, cw, ch)) = self.frame(Target::Confirm).await else {
                    return false;
                };
                let Some((_, xy, xw, _)) = self.frame(Target::Cancel).await else {
                    return false;
                };
                cy >= fy - 2.0
                    && xy >= cy + ch - 2.0
                    && (cw - fw).abs() <= 4.0
                    && (xw - fw).abs() <= 4.0
            }
            Layout::HorizontalActions => {
                let Some((cx, cy, cw, ch)) = self.frame(Target::Confirm).await else {
                    return false;
                };
                let Some((xx, xy, xw, xh)) = self.frame(Target::Cancel).await else {
                    return false;
                };
                cx >= xx + xw - 2.0
                    && ((cy + ch / 2.0) - (xy + xh / 2.0)).abs() <= 4.0
                    && (cw - xw).abs() <= 4.0
                    && (ch - xh).abs() <= 4.0
            }
            Layout::FullWidthConfirm => {
                let Some((_, _, fw, _)) = self.frame(Target::Footer).await else {
                    return false;
                };
                let Some((_, _, cw, _)) = self.frame(Target::Confirm).await else {
                    return false;
                };
                (cw - fw).abs() <= 4.0
            }
            Layout::HeaderIconLeading => {
                let Some((ix, iy, iw, _)) = self.frame(Target::Icon).await else {
                    return false;
                };
                let Some((tx, ty, _, _)) = self.frame(Target::Title).await else {
                    return false;
                };
                ix + iw <= tx + 2.0 && (iy - ty).abs() <= 6.0
            }
            Layout::HeaderIconTopCentered => {
                let Some((ix, iy, iw, ih)) = self.frame(Target::Icon).await else {
                    return false;
                };
                let Some((tx, ty, tw, _)) = self.frame(Target::Title).await else {
                    return false;
                };
                let container = match self.frame(Target::Modal).await {
                    Some((mx, my, mw, mh)) if my <= iy && my + mh >= iy + ih => Some((mx, mw)),
                    _ => self
                        .frame(Target::Footer)
                        .await
                        .map(|(fx, _, fw, _)| (fx, fw)),
                };
                let Some((cx, cw)) = container else {
                    return false;
                };
                iy + ih <= ty + 2.0
                    && ((ix + iw / 2.0) - (cx + cw / 2.0)).abs() <= 6.0
                    && ((tx + tw / 2.0) - (cx + cw / 2.0)).abs() <= 6.0
            }
            Layout::CrossInHeader => {
                let Some((mx, _, mw, _)) = self.frame(Target::Modal).await else {
                    return false;
                };
                let Some((xx, xy, xw, _)) = self.frame(Target::Cross).await else {
                    return false;
                };
                let Some((_, by, _, _)) = self.frame(Target::Message).await else {
                    return false;
                };
                (xx + xw / 2.0) > (mx + mw / 2.0) && xy < by
            }
        }
    }
}

fn run_ios_case(mode: VisualRenderMode, example: &AlertDialogExample, name: &str) {
    block_on_future_scoped(async {
        let mut driver = IosExplorerDriver::start(mode)
            .await
            .unwrap_or_else(|error| panic!("Start iOS Explorer ({mode:?}): {error}"));
        driver
            .open_panel("AlertDialog")
            .await
            .expect("Open AlertDialog panel on iOS");
        let mut panel = IosAlertDialog {
            driver: &mut driver,
        };
        AlertDialogSpec::new(&mut panel)
            .act_and_observe(example, name)
            .await;
        driver.finish().await.expect("Finish iOS Explorer session");
    });
}

macro_rules! case_name {
    (_) => {
        None
    };
    ($name:ident) => {
        Some(stringify!($name))
    };
}

macro_rules! register_case {
    ($mode:expr, $example:ident, _) => {};
    ($mode:expr, $example:ident, $name:ident) => {
        #[valtron_test]
        fn $name() {
            run_ios_case($mode, &$example, stringify!($name));
        }
    };
}

macro_rules! ios_mode {
    ($mod_name:ident, $mode:expr, $($example:ident { $($name:tt),+ })+) => {
        mod $mod_name {
            use super::*;

            $($(register_case!($mode, $example, $name);)+)+
        }
    };
}

macro_rules! register_ios_modes {
    ($($example:ident { $($name:tt => $action:expr, $then:expr,)+ })+) => {
        $(
            const $example: AlertDialogExample = AlertDialogExample {
                steps: &[$(Step {
                    name: case_name!($name),
                    action: $action,
                    then: &$then,
                },)+],
            };
        )+

        ios_mode!(server_rendered, VisualRenderMode::ServerRendered, $($example { $($name),+ })+);
        ios_mode!(on_device, VisualRenderMode::OnDevice, $($example { $($name),+ })+);
    };
}

alert_dialog_examples!(register_ios_modes);
