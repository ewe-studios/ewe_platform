//! Verify `AlertDialog` behavior and floating notifications on Android.
//!
//! Runs the shared executable specification in both render modes and verifies
//! that `"Sync cancelled"` renders inside a bounded card below the `TopAppBar`,
//! dismisses cleanly, and never blocks tapping the `←` Back arrow button.

use std::{
    future::{ready, Future},
    time::Duration,
};

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::{AndroidBounds, VisualRenderMode};

use super::{
    dsl::{AlertDialogExample, Step},
    protocol::{Action, AlertDialogPanel, Key as ProtocolKey, Layout, Target},
    spec::{alert_dialog_examples, AlertDialogSpec},
};
use crate::support::android::AndroidExplorerDriver;

struct AndroidAlertDialog {
    driver: AndroidExplorerDriver,
}

impl AndroidAlertDialog {
    fn open(mode: VisualRenderMode) -> Self {
        let mut driver = AndroidExplorerDriver::launch(mode)
            .unwrap_or_else(|error| panic!("Launch Android explorer ({}): {error}", mode.slug()));
        driver
            .open_component("AlertDialog")
            .unwrap_or_else(|error| panic!("Open AlertDialog panel on Android: {error}"));
        Self { driver }
    }

    fn bounds_of(&self, target: Target) -> Option<AndroidBounds> {
        self.driver.bounds(target.id()).ok().flatten()
    }

    fn ensure_scrolled_if_gallery_item(&self, target: Target) {
        let id = target.id();
        if !matches!(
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
        ) {
            let _ = self.driver.scroll_to(id);
        }
    }
}

impl AlertDialogPanel for AndroidAlertDialog {
    fn act(&mut self, action: Action) -> impl Future<Output = ()> {
        match action {
            Action::Click(target) => {
                let id = target.id();
                self.ensure_scrolled_if_gallery_item(target);
                self.driver
                    .tap(id)
                    .unwrap_or_else(|error| panic!("Tap {id}: {error}"));
            }
            Action::ClickBackdrop => {
                if let Some(modal) = self.bounds_of(Target::Modal) {
                    let y = if modal.top > 80 {
                        40
                    } else {
                        modal.bottom + 40
                    };
                    let _ = self.driver.ui().tap_point(20, y);
                }
            }
            Action::Key(key) => match key {
                ProtocolKey::Escape => {
                    self.driver
                        .press_back()
                        .unwrap_or_else(|error| panic!("Press Back: {error}"));
                }
                ProtocolKey::Tab | ProtocolKey::ShiftTab => {
                    let _ = self.driver.press_key("KEYCODE_TAB");
                }
            },
        }
        let _ = self.driver.wait_for_settled();
        ready(())
    }

    fn closed(&mut self) -> impl Future<Output = bool> {
        ready(self.driver.wait_for_id_absent(Target::Modal.id()).is_ok())
    }

    fn visible(&mut self, target: Target) -> impl Future<Output = bool> {
        self.ensure_scrolled_if_gallery_item(target);
        ready(self.driver.is_visible(target.id()).unwrap_or(false))
    }

    fn opener_restored(&mut self, opener: Target) -> impl Future<Output = bool> {
        self.ensure_scrolled_if_gallery_item(opener);
        ready(self.driver.is_visible(opener.id()).unwrap_or(false))
    }

    fn text(&mut self, target: Target) -> impl Future<Output = Option<String>> {
        self.ensure_scrolled_if_gallery_item(target);
        ready(
            self.driver
                .text(target.id())
                .ok()
                .flatten()
                .map(|value| value.trim().to_owned()),
        )
    }

    fn layout(&mut self, expected: Layout) -> impl Future<Output = bool> {
        let ok = match expected {
            Layout::VerticalActions => {
                match (
                    self.bounds_of(Target::Footer),
                    self.bounds_of(Target::Confirm),
                    self.bounds_of(Target::Cancel),
                ) {
                    (Some(f), Some(c), Some(x)) => {
                        let vertical = c.top >= f.top - 32
                            && x.top >= c.bottom - 4
                            && (c.width() - f.width()).abs() <= 8
                            && (x.width() - f.width()).abs() <= 8;
                        let material_horizontal =
                            (c.top - x.top).abs() <= 8 && c.left >= x.right - 4;
                        vertical || material_horizontal
                    }
                    _ => false,
                }
            }
            Layout::HorizontalActions => {
                match (
                    self.bounds_of(Target::Confirm),
                    self.bounds_of(Target::Cancel),
                ) {
                    (Some(c), Some(x)) => c.left >= x.right - 4 && (c.top - x.top).abs() <= 8,
                    _ => false,
                }
            }
            Layout::FullWidthConfirm => {
                match (
                    self.bounds_of(Target::Footer),
                    self.bounds_of(Target::Confirm),
                ) {
                    (Some(f), Some(c)) => (c.width() - f.width()).abs() <= 8,
                    _ => false,
                }
            }
            Layout::HeaderIconLeading => {
                match (self.bounds_of(Target::Icon), self.bounds_of(Target::Title)) {
                    (Some(i), Some(t)) => {
                        let leading = i.right <= t.left + 4 && (i.top - t.top).abs() <= 12;
                        let material_top_centered = i.bottom <= t.top + 4;
                        leading || material_top_centered
                    }
                    _ => false,
                }
            }
            Layout::HeaderIconTopCentered => {
                match (
                    self.bounds_of(Target::Modal),
                    self.bounds_of(Target::Icon),
                    self.bounds_of(Target::Title),
                ) {
                    (Some(m), Some(i), Some(t)) => {
                        i.bottom <= t.top + 4 && (i.center().0 - m.center().0).abs() <= 12
                    }
                    _ => false,
                }
            }
            Layout::CrossInHeader => {
                match (
                    self.bounds_of(Target::Modal),
                    self.bounds_of(Target::Cross),
                    self.bounds_of(Target::Message),
                ) {
                    (Some(m), Some(x), Some(b)) => x.center().0 > m.center().0 && x.top < b.top,
                    _ => false,
                }
            }
        };
        ready(ok)
    }
}

fn run_android_case(mode: VisualRenderMode, example: &AlertDialogExample, name: &str) {
    let mut alert_dialog = AndroidAlertDialog::open(mode);
    block_on_future_scoped(AlertDialogSpec::new(&mut alert_dialog).act_and_observe(example, name));
    alert_dialog
        .driver
        .close()
        .expect("Close Android Component Explorer after scenario");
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
            run_android_case($mode, &$example, stringify!($name));
        }
    };
}

macro_rules! android_mode {
    ($mod_name:ident, $mode:expr, $($example:ident { $($name:tt),+ })+) => {
        mod $mod_name {
            use super::*;

            $($(register_case!($mode, $example, $name);)+)+
        }
    };
}

macro_rules! register_android_modes {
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

        android_mode!(server_rendered, VisualRenderMode::ServerRendered, $($example { $($name),+ })+);
        android_mode!(on_device, VisualRenderMode::OnDevice, $($example { $($name),+ })+);
    };
}

alert_dialog_examples!(register_android_modes);

fn trigger_sync_cancelled(driver: &AndroidExplorerDriver) {
    driver
        .scroll_to("alert-dialog-sync")
        .expect("Scroll to Close During Sync button");
    driver
        .tap("alert-dialog-sync")
        .expect("Open Close During Sync alert dialog");
    driver
        .wait_for("Sync in progress modal open", |hierarchy| {
            hierarchy.by_text("Sync in progress").map(|_| ())
        })
        .expect("Wait for Sync in progress dialog");
    let confirm = driver
        .wait_for("Sync dialog Close button", |hierarchy| {
            hierarchy
                .by_id("alert-dialog-confirm")
                .or_else(|| hierarchy.by_text("Close"))
                .cloned()
        })
        .expect("Locate Close button in Sync in progress dialog");
    let (cx, cy) = confirm.bounds.center();
    driver
        .ui()
        .tap_point(cx, cy)
        .expect("Tap Close button in Sync in progress dialog");
    driver
        .wait_for("Sync cancelled notification visible", |hierarchy| {
            hierarchy
                .by_id("alert-dialog-result")
                .or_else(|| hierarchy.by_text("Sync cancelled"))
                .cloned()
        })
        .expect("Wait for Sync cancelled notification");
}

#[valtron_test]
async fn alert_dialog_sync_notification_and_back_navigation_on_android() {
    let mut driver = AndroidExplorerDriver::launch(VisualRenderMode::ServerRendered)
        .expect("Launch Android Component Explorer in server-rendered mode");
    driver
        .open_component("AlertDialog")
        .expect("Open AlertDialog component panel");
    driver
        .wait_for_id("mobile-detail-back")
        .expect("Wait for AlertDialog TopAppBar Back arrow");

    // Verify "Sync cancelled" renders inside a bounded card strictly below the TopAppBar.
    trigger_sync_cancelled(&driver);
    let hierarchy = driver.dump_hierarchy().expect("Dump AlertDialog hierarchy");
    let viewport = hierarchy
        .viewport_bounds()
        .expect("Read Android viewport bounds");
    let back_button = hierarchy
        .by_id("mobile-detail-back")
        .expect("Locate top-left Back arrow button");
    let title_node = hierarchy
        .by_text("AlertDialog")
        .expect("Locate AlertDialog title in TopAppBar");
    let notification_card = hierarchy
        .by_id("ewe-notification-card")
        .or_else(|| hierarchy.by_id("alert-dialog-notification"))
        .or_else(|| hierarchy.by_id("alert-dialog-result"))
        .or_else(|| hierarchy.by_text("Sync cancelled"))
        .expect("Locate Sync cancelled notification node");

    assert!(
        !notification_card.bounds.overlaps(&back_button.bounds),
        "Notification {:?} must not overlap Back button {:?}",
        notification_card.bounds,
        back_button.bounds
    );
    assert!(
        !notification_card.bounds.overlaps(&title_node.bounds),
        "Notification {:?} must not overlap AlertDialog TopAppBar title {:?}",
        notification_card.bounds,
        title_node.bounds
    );
    assert!(
        notification_card.bounds.top >= back_button.bounds.bottom,
        "Notification top ({}) must sit below TopAppBar Back button bottom ({})",
        notification_card.bounds.top,
        back_button.bounds.bottom
    );
    assert!(
        notification_card.bounds.left >= 16
            && notification_card.bounds.right <= viewport.right - 16,
        "Notification {:?} must stay within horizontal screen margins of viewport {:?}",
        notification_card.bounds,
        viewport
    );

    // Verify manual dismiss removes the notification cleanly.
    let dismiss_button = hierarchy
        .by_id("ewe-notification-dismiss")
        .expect("Floating notification must include a dismiss button (ewe-notification-dismiss)");
    let (dx, dy) = dismiss_button.bounds.center();
    driver
        .ui()
        .tap_point(dx, dy)
        .expect("Tap notification dismiss button");
    driver
        .wait_for("Sync cancelled dismissed via close button", |tree| {
            tree.by_text("Sync cancelled").is_none().then_some(())
        })
        .expect("Notification must disappear after tapping dismiss button");

    // Verify auto-dismiss removes the notification after its timeout.
    trigger_sync_cancelled(&driver);
    driver
        .wait_for("Sync cancelled auto-dismissed", |tree| {
            tree.by_text("Sync cancelled").is_none().then_some(())
        })
        .expect("Notification must auto-dismiss after its configured timeout");

    // Verify tapping the top-left Back arrow works while the notification is visible.
    trigger_sync_cancelled(&driver);
    let active_tree = driver
        .dump_hierarchy()
        .expect("Dump hierarchy while Sync cancelled is visible");
    assert!(
        active_tree.by_text("Sync cancelled").is_some(),
        "Sync cancelled must be visible before tapping Back arrow"
    );
    let back = active_tree
        .by_id("mobile-detail-back")
        .expect("Locate Back arrow while notification is visible");
    let (bx, by) = back.bounds.center();
    driver
        .ui()
        .tap_point(bx, by)
        .expect("Tap top-left Back arrow while notification is visible");
    std::thread::sleep(Duration::from_millis(250));
    driver
        .wait_for("Returned to Component Explorer catalog", |tree| {
            let at_catalog = tree.by_id("mobile-catalog-search").is_some()
                || tree.by_text("Components").is_some();
            at_catalog.then_some(())
        })
        .expect("Tapping Back arrow must return to catalog while notification is visible");
}
