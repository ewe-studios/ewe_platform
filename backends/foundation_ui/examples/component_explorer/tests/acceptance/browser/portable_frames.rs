//! Check portable drawing and viewport actions through a signed browser view.

use super::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};
use foundation_core::valtron::block_on_future_scoped;

#[test]
#[ignore = "Requires Chromium and the signed Explorer service"]
fn tabs_paint_their_inline_marks() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "Tabs");
        read(page, "panel-title", "Tabs");
        block_on_future_scoped(page.wait_for_observation(
            "An inline Tabs icon paints nontransparent pixels",
            TIMEOUT,
            POLL,
            || {
                page.eval(
                    r"Array.from(document.querySelectorAll('#panel-content canvas')).some(canvas =>
                        canvas.width && canvas.height && canvas.getContext('2d')
                            .getImageData(0, 0, canvas.width, canvas.height).data
                            .some((channel, index) => index % 4 === 3 && channel > 0))",
                )
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap();
    });
}

#[test]
#[ignore = "Requires Chromium and the signed Explorer service"]
fn scrolling_the_virtual_list_replaces_the_row_range() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.goto(address).unwrap();
        wait_until_ready(page);
        click(page, "VirtualList");
        read(page, "virtual-list-row-1", "Row 1");
        block_on_future_scoped(page.wait_for_observation(
            "The virtual list has a scroll range",
            TIMEOUT,
            POLL,
            || {
                page.eval("document.getElementById('virtual-list-rows')?.scrollHeight >= 50 * 28")
                    .map(|value| (value.as_bool() == Some(true)).then_some(()))
            },
        ))
        .unwrap();
        page.eval("document.getElementById('virtual-list-rows').scrollTop = 49 * 28")
            .unwrap();
        read(page, "virtual-list-row-50", "Row 50");
        assert_eq!(
            page.eval("document.getElementById('virtual-list-row-1') === null")
                .unwrap(),
            true
        );
    });
}
