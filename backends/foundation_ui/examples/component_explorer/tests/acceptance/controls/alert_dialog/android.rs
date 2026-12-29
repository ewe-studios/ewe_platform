//! Verify `AlertDialog` floating notification behavior on Android.
//!
//! Checks that `"Sync cancelled"` renders inside a bounded card below the `TopAppBar`,
//! does not overlap the `TopAppBar` or back arrow, dismisses via its close button and
//! auto-dismiss timeout, and never blocks tapping the `←` Back arrow button.

use std::time::Duration;

use foundation_core::valtron::valtron_test;
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::android::AndroidExplorerDriver;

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

    // 1. Trigger "Sync cancelled" and verify bounded card placement strictly below TopAppBar.
    trigger_sync_cancelled(&driver);
    eprintln!("[alert_dialog android] step 1: Sync cancelled visible");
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

    // 2. Manual dismiss button removes the notification cleanly.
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

    // 3. Auto-dismiss removes the notification automatically after its timeout.
    trigger_sync_cancelled(&driver);
    driver
        .wait_for("Sync cancelled auto-dismissed", |tree| {
            tree.by_text("Sync cancelled").is_none().then_some(())
        })
        .expect("Notification must auto-dismiss after its configured timeout");

    // 4. Tapping the top-left Back arrow works immediately even while the notification is visible.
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
