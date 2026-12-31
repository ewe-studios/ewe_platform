//! Verify vertical scrolling on the live Android Component Explorer catalog does not fire accidental taps.

use std::thread;
use std::time::Duration;

use foundation_core::valtron::{block_on_future_scoped, valtron_test};
use foundation_ui_native::inspect::visual::VisualRenderMode;

use crate::support::android::AndroidExplorerDriver;

#[valtron_test]
fn catalog_scroll_starting_on_item_and_header_scrolls_without_opening_detail() {
    block_on_future_scoped(async move {
        run_catalog_scroll_check();
    });
}

fn run_catalog_scroll_check() {
    let driver = AndroidExplorerDriver::launch(VisualRenderMode::ServerRendered)
        .expect("Launch Component Explorer on Android emulator");

    let item = driver
        .wait_for_id("mobile-item-AlertDialog")
        .expect("Locate visible AlertDialog catalog row");
    let item_top_before = item.bounds.top;
    let (ix, iy) = item.bounds.center();

    // Drag vertically past touchSlop starting directly on top of a clickable catalog card.
    driver
        .ui()
        .swipe(ix, iy, ix, iy - 320, 250)
        .expect("Swipe vertically starting on catalog row");
    thread::sleep(Duration::from_millis(500));

    let after_item_drag = driver
        .dump_hierarchy()
        .expect("Dump Android hierarchy after item drag");
    assert!(
        after_item_drag.by_id("mobile-detail-back").is_none()
            && after_item_drag.by_id("panel-title").is_none(),
        "Scrolling over a catalog row must stay on the catalog and fire zero open events"
    );
    let scrolled_ok = after_item_drag
        .by_id("mobile-item-AlertDialog")
        .is_none_or(|node| node.bounds.top < item_top_before - 100);
    assert!(
        scrolled_ok,
        "Catalog list must scroll upward when dragging over a catalog row (before_top={item_top_before}, after={:?})",
        after_item_drag.by_id("mobile-item-AlertDialog").map(|n| n.bounds)
    );

    // Scroll back to the top so header category chips are visible, then drag vertically
    // starting on a header category chip and verify the catalog scrolls cleanly.
    driver
        .scroll_up()
        .expect("Scroll back up to reveal catalog header category chips");
    thread::sleep(Duration::from_millis(500));
    let header_ready = driver
        .dump_hierarchy()
        .expect("Dump Android hierarchy after scrolling back to header");
    let anchor_before = header_ready
        .nodes
        .iter()
        .find(|node| {
            node.id
                .as_deref()
                .is_some_and(|id| id.starts_with("mobile-item-"))
                && node.is_visible()
        })
        .cloned()
        .expect("Find visible catalog item before header drag");
    let chip = header_ready
        .by_text("Settings")
        .or_else(|| header_ready.by_text("Actions"))
        .or_else(|| header_ready.by_text("Forms"))
        .expect("Locate visible category chip");
    let (cx, cy) = chip.bounds.center();
    driver
        .ui()
        .swipe(cx, cy, cx, cy - 320, 250)
        .expect("Swipe vertically starting on category chip");
    thread::sleep(Duration::from_millis(500));

    let after_chip_drag = driver
        .dump_hierarchy()
        .expect("Dump Android hierarchy after category chip drag");
    assert!(
        after_chip_drag.by_id("mobile-detail-back").is_none(),
        "Scrolling over header controls must not open any detail screen"
    );
    let chip_scrolled = after_chip_drag
        .by_id(anchor_before.id.as_deref().unwrap())
        .is_none_or(|node| node.bounds.top < anchor_before.bounds.top - 100);
    assert!(
        chip_scrolled,
        "Vertical drag starting on catalog header controls must scroll the catalog (before={:?}, after={:?})",
        anchor_before.bounds,
        after_chip_drag.by_id(anchor_before.id.as_deref().unwrap()).map(|n| n.bounds)
    );
}
