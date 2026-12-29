//! Verify URL routing, reload persistence, and browser history in the web explorer.

use super::{click, read, run_browser, wait_until_ready, POLL, TIMEOUT};
use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

fn wait_for_pathname(page: &Page<'_>, expected: &str) {
    block_on_future_scoped(page.wait_for_observation(expected, TIMEOUT, POLL, || {
        page.eval("window.location.pathname")
            .map(|value| (value.as_str() == Some(expected)).then_some(()))
    }))
    .unwrap_or_else(|error| {
        panic!(
            "Wait for pathname {expected}: {error}. Observed: {:?}",
            page.eval("window.location.pathname")
        )
    });
}

fn wait_for_catalog_home(page: &Page<'_>) {
    block_on_future_scoped(page.wait_for_observation(
        "component panel closes",
        TIMEOUT,
        POLL,
        || {
            page.eval(
                "document.getElementById('panel-detail-layout') === null \
                 && document.getElementById('component-panel') === null",
            )
            .map(|closed| (closed.as_bool() == Some(true)).then_some(()))
        },
    ))
    .expect("The catalog home view must restore without an open detail panel");
}

// Why: Switching components on the web must update the URL and survive page reloads.
// What: Select components, reload the page, visit a deep link, and use browser Back and Forward.
#[test]
fn server_component_urls_persist_across_reload_and_history() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        page.set_viewport(1280, 900).unwrap();
        page.goto(address).unwrap();
        wait_until_ready(page);
        wait_for_pathname(page, "/");

        click(page, "Combobox");
        read(page, "panel-title", "Combobox");
        wait_for_pathname(page, "/components/combobox");

        click(page, "panel-side-Chart");
        read(page, "panel-title", "Chart");
        wait_for_pathname(page, "/components/chart");

        page.eval("history.back()").unwrap();
        wait_for_pathname(page, "/components/combobox");
        read(page, "panel-title", "Combobox");

        page.eval("history.back()").unwrap();
        wait_for_pathname(page, "/");
        wait_for_catalog_home(page);
        read(page, "catalog-section-title", "Components");

        page.eval("history.forward()").unwrap();
        wait_for_pathname(page, "/components/combobox");
        read(page, "panel-title", "Combobox");

        page.eval("window.location.reload()").unwrap();
        wait_until_ready(page);
        wait_for_pathname(page, "/components/combobox");
        read(page, "panel-title", "Combobox");

        click(page, "panel-back");
        wait_for_catalog_home(page);
        wait_for_pathname(page, "/");

        page.goto(&format!("{address}/components/virtual-list"))
            .unwrap();
        wait_until_ready(page);
        wait_for_pathname(page, "/components/virtual-list");
        read(page, "panel-title", "VirtualList");
    });
}
