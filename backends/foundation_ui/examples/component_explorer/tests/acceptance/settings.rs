use foundation_browser::Page;

use super::browser::{
    assert_focused, click, local_app, open_story, read, run_browser, wait_until_ready,
};

const SWITCH: &str = "product-updates-switch";
const COUNT: &str = "accepted-setting-changes";

fn assert_switch(page: &Page<'_>, name: &str, checked: bool, disabled: bool) {
    let control = page.locator(&format!("#{name}"));
    assert_eq!(
        control.attribute("role").unwrap().as_deref(),
        Some("switch")
    );
    assert_eq!(
        page.eval(&format!("document.getElementById('{name}').checked"))
            .unwrap(),
        checked
    );
    assert_eq!(
        page.eval(&format!("document.getElementById('{name}').disabled"))
            .unwrap(),
        disabled
    );
}

fn check_cases(page: &Page<'_>, open: impl Fn(&Page<'_>, &str)) {
    open(page, "product-updates");
    read(page, COUNT, "Accepted changes: 0");
    let switch = page.locator("#product-updates-switch");
    assert_eq!(
        switch.attribute("aria-label").unwrap().as_deref(),
        Some("Product updates")
    );
    let identity = switch.attribute("primal-id").unwrap().unwrap();
    assert_ne!(
        page.locator("#locked-preference")
            .attribute("primal-id")
            .unwrap()
            .as_deref(),
        Some(identity.as_str())
    );
    assert_switch(page, SWITCH, false, false);
    assert_switch(page, "locked-preference", true, true);
    click(page, SWITCH);
    read(page, COUNT, "Accepted changes: 1");
    assert_switch(page, SWITCH, true, false);
    assert_focused(page, SWITCH);
    switch.press(" ").unwrap();
    read(page, COUNT, "Accepted changes: 2");
    assert_switch(page, SWITCH, false, false);
    assert_focused(page, SWITCH);
    assert_eq!(switch.attribute("primal-id").unwrap(), Some(identity));
    click(page, "reset-settings");
    read(page, COUNT, "Accepted changes: 0");
    assert_switch(page, SWITCH, false, false);

    for (case, checked) in [("locked-updates-off", false), ("locked-updates-on", true)] {
        open(page, case);
        read(page, COUNT, "Accepted changes: 0");
        assert_switch(page, SWITCH, checked, true);
        page.locator("#show-catalog").press("Tab").unwrap();
        assert_focused(page, "reset-settings");
        click(page, SWITCH);
        assert_switch(page, SWITCH, checked, true);
        read(page, COUNT, "Accepted changes: 0");
    }
}

fn check_translated_settings(page: &Page<'_>, root: &str) {
    page.goto(root).unwrap();
    wait_until_ready(page);
    open_story(page, "focused-command");
    read(page, "language-navigation", "Language");
    click(page, "language-fr");
    read(page, "language-navigation", "Langue");
    click(page, "show-catalog");
    read(
        page,
        "product-updates",
        "Modifier les mises à jour du produit",
    );
    click(page, "product-updates");
    read(page, COUNT, "Modifications acceptées : 0");
    assert_eq!(
        page.locator("#product-updates-switch")
            .attribute("aria-label")
            .unwrap()
            .as_deref(),
        Some("Mises à jour du produit")
    );
    click(page, SWITCH);
    read(page, COUNT, "Modifications acceptées : 1");
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn settings_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |browser, page, address| {
        let open = |page: &Page<'_>, case: &str| {
            page.goto(&format!("{address}/settings/{case}")).unwrap();
            wait_until_ready(page);
        };
        check_cases(page, open);
        let second = browser.new_page().unwrap();
        open(page, "product-updates");
        open(&second, "product-updates");
        read(&second, COUNT, "Accepted changes: 0");
        second
            .locator("#product-updates-switch")
            .press(" ")
            .unwrap();
        read(&second, COUNT, "Accepted changes: 1");
        assert_switch(&second, SWITCH, true, false);
        assert_switch(page, SWITCH, false, false);
        read(page, COUNT, "Accepted changes: 0");
        drop(second);
        check_translated_settings(page, address);
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn settings_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
        check_translated_settings(page, address);
    });
}
