//! Verify the arrival order with the generated local WebAssembly application.

use std::sync::Arc;

use foundation_browser::Page;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui_http::http::{
    get,
    native::handlers::static_file::{StaticFileConfig, StaticFileHandler},
    shared::app::HttpApp,
    Serve,
};

use super::browser::{
    assert_focused, check_direction, click, command, read, run_browser, wait_until_ready, POLL,
    TIMEOUT,
};

#[test]
#[ignore = "Uses the generated local overlap fixture and installed Chromium"]
fn local_browser_delivers_each_overlap_order() {
    let dist = std::path::PathBuf::from(
        std::env::var_os("EWE_OVERLAP_BROWSER_DIST").expect("Run prepare_local_overlap.py"),
    );
    let ctx = foundation_core::env::host();
    let mut app: HttpApp<Arc<dyn Serve>> = HttpApp::with_context(ctx.clone());
    app.router
        .at(
            "/",
            get(StaticFileHandler::file(
                dist.join("index.html"),
                StaticFileConfig::default(),
            )),
        )
        .unwrap();
    app.router
        .at("/*", get(StaticFileHandler::new(dist)))
        .unwrap();
    run_browser(app, ctx, |_, page, address| {
        for files_first in [false, true] {
            for (locale, label) in [("fr", "Fichier"), ("ar", "ملف")] {
                page.goto(address).unwrap();
                wait_until_ready(page);
                click(page, "concurrent-list");
                command(page, "File");
                read(page, "next-file", "Notes");
                page.locator("#show-catalog").press("Tab").unwrap();
                assert_focused(page, "file-command");
                if files_first {
                    assert_eq!(
                        page.eval("window.eweOverlap('hold-language')").unwrap(),
                        true
                    );
                }
                page.eval(
                    "document.getElementById('refresh-file-list').dispatchEvent(\
                     new CustomEvent('ewe:data', { bubbles: true, detail: { bytes: new Uint8Array() } }))",
                )
                .unwrap();
                wait_for_local_gate(page, "file-waiting");
                page.eval(&format!(
                    "document.getElementById('language-{locale}').click()"
                ))
                .unwrap();
                if files_first {
                    wait_for_local_gate(page, "language-waiting");
                    command(page, "File");
                } else {
                    command(page, label);
                    read(page, "next-file", "Notes");
                }

                assert_eq!(
                    page.eval("window.eweOverlap('release-files')").unwrap(),
                    true
                );
                read(page, "next-file", "Archive");
                if files_first {
                    command(page, "File");
                    assert_eq!(
                        page.eval("window.eweOverlap('release-language')").unwrap(),
                        true
                    );
                }
                command(page, label);
                read(page, "next-file", "Archive");
                read(page, "private-file-name", "File");
                check_direction(page, "language-case", locale);
                assert_focused(page, "file-command");
            }
        }
    });
}

fn wait_for_local_gate(page: &Page<'_>, name: &str) {
    let gate = format!("window.eweOverlap('{name}')");
    block_on_future_scoped(page.wait_for_observation(name, TIMEOUT, POLL, || {
        page.eval(&gate)
            .map(|value| (value.as_bool() == Some(true)).then_some(()))
    }))
    .unwrap();
}
