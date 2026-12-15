use foundation_browser::Page;

use super::browser::{
    assert_focused, click, local_app, open_story, read, run_browser, wait_until_ready,
};

fn check_drafts(page: &Page<'_>, quantity: &str) {
    let form = page.form("#quantity-form");
    let name = form.observe("#customer-name", "#submit-order").unwrap();
    let field = form.observe("#order-quantity", "#submit-order").unwrap();
    assert_eq!(name.value, "Ada {private}");
    assert_eq!(field.value, quantity);
}

fn check_cases(page: &Page<'_>, server: bool, open: impl Fn(&Page<'_>, &str)) {
    for (case, invalid, error) in [
        (
            "quantity-range",
            "2001",
            "Quantity must be between 1 and 2000.",
        ),
        (
            "quantity-correction",
            "2001",
            "Quantity must be between 1 and 2000.",
        ),
        (
            "quantity-trailing-text",
            "2x",
            "Quantity must contain a whole number.",
        ),
    ] {
        open(page, case);
        read(page, "accepted-order-count", "Accepted orders: 0");
        let name = page.locator("#customer-name");
        let quantity = page.locator("#order-quantity");
        let ids = [
            name.attribute("primal-id").unwrap(),
            quantity.attribute("primal-id").unwrap(),
        ];
        let requests = page.record_requests().unwrap();
        name.fill("Ada {private}").unwrap();
        quantity.fill(invalid).unwrap();
        if case == "quantity-range" {
            click(page, "submit-order");
        } else {
            quantity.press("Enter").unwrap();
        }
        read(page, "quantity-feedback", error);
        let posts = requests
            .finish()
            .unwrap()
            .into_iter()
            .filter(|request| request.method == "POST" && request.url.ends_with("/action"))
            .count();
        assert_eq!(posts, usize::from(server));
        check_drafts(page, invalid);
        read(page, "accepted-order-count", "Accepted orders: 0");
        assert_eq!(name.attribute("primal-id").unwrap(), ids[0]);
        assert_eq!(quantity.attribute("primal-id").unwrap(), ids[1]);
        if case != "quantity-range" {
            assert_focused(page, "order-quantity");
            quantity.press("Backspace").unwrap();
            quantity.press("Enter").unwrap();
            read(page, "accepted-order-count", "Accepted orders: 1");
            let corrected = &invalid[..invalid.len() - 1];
            check_drafts(page, corrected);
            read(
                page,
                "order-receipt",
                &format!("Order quantity: {corrected}"),
            );
            quantity.press("Enter").unwrap();
            read(page, "accepted-order-count", "Accepted orders: 1");
        }
    }
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn order_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, true, |page, case| {
            page.goto(&format!("{address}/forms/{case}")).unwrap();
            wait_until_ready(page);
        });
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn order_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, false, |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
    });
}
