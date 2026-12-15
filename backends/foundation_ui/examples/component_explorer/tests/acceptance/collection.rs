use foundation_browser::Page;

use super::browser::{capture, click, local_app, open_story, read, run_browser, wait_until_ready};

fn selected(page: &Page<'_>, name: &str) {
    let row = page.locator(&format!("#{name}"));
    row.expect().to_be_visible().unwrap();
    assert_eq!(
        row.attribute("aria-pressed").unwrap().as_deref(),
        Some("true")
    );
}

fn page_has_rows(page: &Page<'_>, count: u64) {
    assert_eq!(
        page.eval("document.querySelectorAll('#collection-visible button').length")
            .unwrap(),
        count
    );
}

fn check_cases(page: &Page<'_>, mode: &str, open: impl Fn(&Page<'_>, &str)) {
    open(page, "collection-long");
    read(page, "collection-selection", "No row selected");
    page_has_rows(page, 10);
    click(page, "collection-row-50");
    read(page, "collection-selection", "Selected: Row 50");
    selected(page, "collection-row-50");
    click(page, "collection-first");
    page.locator("#collection-row-1")
        .expect()
        .to_be_visible()
        .unwrap();
    page_has_rows(page, 10);
    read(page, "collection-selection", "Selected: Row 50");
    click(page, "collection-reveal");
    selected(page, "collection-row-50");
    click(page, "collection-move");
    read(page, "collection-selection", "Selected: Row 51");
    selected(page, "collection-row-51");
    capture(page, mode, "collection-long");

    open(page, "collection-empty");
    read(page, "collection-empty-message", "No rows");
    read(page, "collection-selection", "No row selected");
    page_has_rows(page, 0);
    capture(page, mode, "collection-empty");

    open(page, "collection-insert");
    read(page, "collection-selection", "No row selected");
    click(page, "collection-row-50");
    read(page, "collection-selection", "Selected: Row 50");
    click(page, "collection-first");
    page.locator("#collection-row-1")
        .expect()
        .to_be_visible()
        .unwrap();
    click(page, "collection-insert-row");
    read(page, "collection-inserted", "Inserted row");
    read(page, "collection-selection", "Selected: Row 50");
    click(page, "collection-reveal");
    selected(page, "collection-row-50");
    click(page, "collection-move");
    read(page, "collection-selection", "Selected: Row 51");
    selected(page, "collection-row-51");
    capture(page, mode, "collection-insert");
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn collection_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, "server", |page, case| {
            page.goto(&format!("{address}/collections/{case}")).unwrap();
            wait_until_ready(page);
        });
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn collection_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, "local", |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
    });
}
