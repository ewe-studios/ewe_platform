use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::browser::{
    assert_focused, capture, click, local_app, open_story, read, run_browser, wait_until_ready,
    POLL, TIMEOUT,
};

fn open_dialog(page: &Page<'_>) {
    click(page, "interrupt-open");
    page.locator("#interrupt-dialog")
        .expect()
        .to_be_visible()
        .unwrap();
    assert_eq!(
        page.eval("document.getElementById('interrupt-dialog').contains(document.activeElement)")
            .unwrap(),
        true
    );
}

fn dialog_closed(page: &Page<'_>) {
    let dialog = page.locator("#interrupt-dialog");
    block_on_future_scoped(
        page.wait_for_observation("dialog closed", TIMEOUT, POLL, || {
            dialog.is_visible().map(|visible| (!visible).then_some(()))
        }),
    )
    .unwrap();
    assert_focused(page, "interrupt-open");
    assert_eq!(
        page.eval("document.getElementById('interrupt-draft-input').value")
            .unwrap(),
        "Keep the draft"
    );
}

fn check_dialogs(page: &Page<'_>, mode: &str, open: impl Fn(&Page<'_>, &str)) {
    for case in [
        "interrupt-draft",
        "interrupt-cancel-task",
        "interrupt-announcement",
    ] {
        open(page, case);
        read(page, "interrupt-status", "Task in progress");
        let draft = page.locator("#interrupt-draft-input");
        draft.fill("Keep the draft").unwrap();
        let identity = draft.attribute("primal-id").unwrap();
        open_dialog(page);
        match case {
            "interrupt-draft" => {
                page.locator("#interrupt-dismiss").press("Escape").unwrap();
                dialog_closed(page);
                read(page, "interrupt-announcements", "Task reports: 0");
            }
            "interrupt-cancel-task" => {
                click(page, "interrupt-cancel-task");
                dialog_closed(page);
                read(page, "interrupt-status", "Task cancelled");
                read(page, "interrupt-announcements", "Task reports: 1");
                open_dialog(page);
                assert_eq!(
                    page.eval("document.getElementById('interrupt-cancel-task').disabled")
                        .unwrap(),
                    true
                );
                click(page, "interrupt-dismiss");
                dialog_closed(page);
                read(page, "interrupt-announcements", "Task reports: 1");
            }
            _ => {
                page.locator("#interrupt-finish").press("Tab").unwrap();
                assert_focused(page, "interrupt-dismiss");
                page.eval("document.getElementById('interrupt-finish').click()")
                    .unwrap();
                read(page, "interrupt-dialog-status", "Task completed");
                assert_focused(page, "interrupt-dismiss");
                page.locator("#interrupt-dismiss").press(" ").unwrap();
                dialog_closed(page);
                read(page, "interrupt-announcements", "Task reports: 1");
            }
        }
        assert_eq!(draft.attribute("primal-id").unwrap(), identity);
        capture(page, mode, case);
    }
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn interruption_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_dialogs(page, "server", |page, case| {
            page.goto(&format!("{address}/dialogs/{case}")).unwrap();
            wait_until_ready(page);
        });
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn interruption_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_dialogs(page, "local", |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
    });
}
