use foundation_browser::Page;

use super::browser::{
    assert_focused, click, local_app, open_story, read, run_browser, wait_until_ready,
};

fn selected(page: &Page<'_>, name: &str) {
    let tab = page.locator(&format!("#{name}"));
    assert_eq!(
        tab.attribute("aria-pressed").unwrap().as_deref(),
        Some("true")
    );
}

fn open_menu(page: &Page<'_>) {
    click(page, "workspace-more");
    page.locator("#workspace-menu")
        .expect()
        .to_be_visible()
        .unwrap();
}

fn check_cases(page: &Page<'_>, open: impl Fn(&Page<'_>, &str)) {
    page.set_viewport(900, 720).unwrap();
    open(page, "workspace-return");
    read(page, "workspace-selections", "Tab changes: 0");
    selected(page, "workspace-tab-notes");
    let notes = page.locator("#workspace-notes-draft");
    let identity = notes.attribute("primal-id").unwrap().unwrap();
    notes.fill("Keep this note").unwrap();
    click(page, "workspace-tab-photos");
    read(page, "workspace-selections", "Tab changes: 1");
    selected(page, "workspace-tab-photos");
    assert!(!notes.is_visible().unwrap());
    click(page, "workspace-tab-notes");
    read(page, "workspace-selections", "Tab changes: 2");
    selected(page, "workspace-tab-notes");
    assert_focused(page, "workspace-tab-notes");
    assert_eq!(notes.attribute("primal-id").unwrap(), Some(identity));
    assert_eq!(
        page.eval("document.getElementById('workspace-notes-draft').value")
            .unwrap(),
        "Keep this note"
    );

    open(page, "workspace-overflow");
    read(page, "workspace-selections", "Tab changes: 0");
    click(page, "workspace-tab-photos");
    read(page, "workspace-selections", "Tab changes: 1");
    open_menu(page);
    click(page, "workspace-overflow-notes");
    read(page, "workspace-selections", "Tab changes: 2");
    assert!(page.locator("#workspace-notes-panel").is_visible().unwrap());
    assert!(!page.locator("#workspace-menu").is_visible().unwrap());
    open_menu(page);
    selected(page, "workspace-overflow-notes");

    open(page, "workspace-narrow");
    read(page, "workspace-selections", "Tab changes: 0");
    assert!(page.locator("#workspace-tab-notes").is_visible().unwrap());
    selected(page, "workspace-tab-notes");
    page.set_viewport(330, 720).unwrap();
    assert!(!page.locator("#workspace-tab-notes").is_visible().unwrap());
    assert!(page.locator("#workspace-notes-panel").is_visible().unwrap());
    open_menu(page);
    selected(page, "workspace-overflow-notes");
    click(page, "workspace-overflow-notes");
    read(page, "workspace-selections", "Tab changes: 0");
    assert!(page.locator("#workspace-notes-panel").is_visible().unwrap());
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn workspace_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, |page, case| {
            page.goto(&format!("{address}/workspace/{case}")).unwrap();
            wait_until_ready(page);
        });
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn workspace_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
    });
}
