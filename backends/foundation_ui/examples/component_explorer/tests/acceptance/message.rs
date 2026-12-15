use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;

use super::browser::{
    capture, click, local_app, open_story, read, run_browser, wait_until_ready, POLL, TIMEOUT,
};

fn check_messages(page: &Page<'_>, mode: &str, open: impl Fn(&Page<'_>, &str)) {
    for case in ["message-retry", "message-remove", "message-held-retry"] {
        open(page, case);
        read(page, "message-attachment-status", "Attachment failed");
        let draft = page.locator("#message-draft");
        let identity = draft.attribute("primal-id").unwrap();
        draft.fill("A private draft").unwrap();
        match case {
            "message-retry" => {
                click(page, "message-retry-attachment");
                read(page, "message-attachment-status", "One file attached");
                read(page, "message-successes", "Attachments completed: 1");
                read(page, "message-retries", "Retries accepted: 1");
                assert_eq!(
                    page.eval("document.querySelectorAll('#message-file-name').length")
                        .unwrap(),
                    1
                );
            }
            "message-remove" => {
                click(page, "message-remove-attachment");
                read(page, "message-attachment-status", "No attachment");
                assert!(!page.locator("#message-file-name").is_visible().unwrap());
            }
            _ => {
                click(page, "message-retry-attachment");
                read(page, "message-attachment-status", "Retry in progress");
                click(page, "message-remove-attachment");
                read(page, "message-attachment-status", "No attachment");
                click(page, "message-complete-held");
                let completion = page.locator("#message-complete-held");
                block_on_future_scoped(page.wait_for_observation(
                    "held result delivered",
                    TIMEOUT,
                    POLL,
                    || {
                        completion
                            .is_visible()
                            .map(|visible| (!visible).then_some(()))
                    },
                ))
                .unwrap();
                read(page, "message-attachment-status", "No attachment");
                read(page, "message-successes", "Attachments completed: 0");
                read(page, "message-retries", "Retries accepted: 1");
                assert!(!page.locator("#message-file-name").is_visible().unwrap());
            }
        }
        assert_eq!(draft.attribute("primal-id").unwrap(), identity);
        capture(page, mode, case);
        assert_eq!(
            page.eval("document.getElementById('message-draft').value")
                .unwrap(),
            "A private draft"
        );
        draft.fill(" stays editable").unwrap();
        assert_eq!(
            page.eval("document.getElementById('message-draft').value")
                .unwrap(),
            "A private draft stays editable"
        );
    }
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn message_cases_use_the_server_document_and_actions() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |_, page, address| {
        check_messages(page, "server", |page, case| {
            page.goto(&format!("{address}/messages/{case}")).unwrap();
            wait_until_ready(page);
        });
    });
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn message_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_messages(page, "local", |page, case| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, case);
        });
    });
}
