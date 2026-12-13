//! Serve and drive the browser SQLite contract through a real browser.

#![cfg(not(target_family = "wasm"))]

use std::{env, fs, path::Path, sync::Arc, time::Duration};

use foundation_browser::{web, BrowserDriver, LaunchConfig, Page, TestBrowserProfile};
use foundation_core::{env::host, valtron::block_on_future_scoped};
use foundation_ui_native::infrastructure::testing::{
    ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};

const GUEST: &[u8] = br#"<!doctype html>
<meta charset="utf-8">
<output id="receipt">pending</output>
<button id="check-expiry">Continue</button>
<script type="module">
import init from "/app/rusqlite_contract.js";
await init();
</script>"#;

#[test]
fn typed_queries_rollback_and_restart() {
    let context = host();
    let mut server = serve_contract(context.clone());
    let fixture = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("Create the browser profile fixture directory");
    let profile = TestBrowserProfile::create(fixture.path(), &context)
        .expect("Reserve a private browser profile");
    let browser = LaunchConfig::chromium()
        .ctx(context)
        .headless(!web::is_headful())
        .test_profile(profile);
    let driver =
        BrowserDriver::launch(browser.clone()).expect("Launch Chromium for the SQLite contract");
    {
        let page = driver.new_page().expect("Create the first test document");
        page.goto(server.endpoint()).expect("Open the test origin");
        assert!(page
            .is_cross_origin_isolated()
            .expect("Check document isolation"));
        read_receipt(&page, &format!("{}/tabs/memory", server.endpoint()));
        read_receipt(&page, &format!("{}/write", server.endpoint()));
        let mut other = serve_contract(host());
        read_receipt(&page, &format!("{}/tabs/check", other.endpoint()));
        read_receipt(&page, &format!("{}/tabs/corrupt", other.endpoint()));
        block_on_future_scoped(other.shutdown()).expect("Close the second site");
    }
    driver.close().expect("Stop the first Chromium process");
    let driver = BrowserDriver::launch(browser).expect("Reopen Chromium with the same profile");
    {
        let page = driver.new_page().expect("Open a fresh test document");
        read_receipt(&page, &format!("{}/reopen", server.endpoint()));
    }
    driver.close().expect("Stop the second Chromium process");
    block_on_future_scoped(server.shutdown()).expect("Shut down the SQLite fixture server");
}

#[test]
fn two_tabs_share_the_database_and_release_cursors() {
    let context = host();
    let clock = context.clock();
    let mut server = serve_contract(context.clone());
    let fixture = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("Create the browser profile fixture directory");
    let profile = TestBrowserProfile::create(fixture.path(), &context)
        .expect("Reserve a private browser profile");
    let browser = LaunchConfig::chromium()
        .ctx(context)
        .headless(!web::is_headful())
        .test_profile(profile);
    let origin = server.endpoint();
    let driver = BrowserDriver::launch(browser.clone()).expect("Launch isolated Chromium");
    {
        let first = driver.new_page().expect("Open the first tab");
        let second = driver.new_page().expect("Open the second tab");
        read_receipt(&first, &format!("{origin}/tabs/init"));
        first
            .goto(&format!("{origin}/tabs/owner"))
            .expect("Launch the owner");
        wait_for_receipt(&first, "owner");
        second
            .goto(&format!("{origin}/tabs/follower"))
            .expect("Launch the follower");
        wait_for_receipt(&second, "follower");
        first
            .locator("#check-expiry")
            .click()
            .expect("Queue the owner write");
        wait_for_receipt(&first, "waiting");
        second
            .locator("#check-expiry")
            .click()
            .expect("Queue the follower write");
        wait_for_receipt(&second, "waiting");
        first
            .locator("#check-expiry")
            .click()
            .expect("Release the cursor");
        wait_for_receipt(&first, "committed");
        wait_for_receipt(&second, "holding");
        let start = clock.now();
        first
            .goto("about:blank")
            .expect("Stop the owner during a write");
        second
            .locator("#check-expiry")
            .click()
            .expect("Read the interrupted write");
        wait_for_receipt(&second, "passed");
        println!(
            "Owner exit through recovery and integrity check takes {:?}",
            clock.now().saturating_duration_since(start)
        );

        // An open cursor keeps the connection busy.
        first
            .goto(&format!("{origin}/tabs/hold"))
            .expect("Load the live cursor fixture");
        wait_for_receipt(&first, "holding");
        read_receipt(&second, &format!("{origin}/tabs/timeout"));
        first
            .goto("about:blank")
            .expect("Leave the document with a live cursor");
        read_receipt(&second, &format!("{origin}/tabs/first"));

        first
            .goto(&format!("{origin}/tabs/idle"))
            .expect("Load the idle cursor fixture");
        wait_for_receipt(&first, "holding");
        read_receipt(&second, &format!("{origin}/tabs/second"));
        first
            .locator("#check-expiry")
            .click()
            .expect("Read from the expired cursor");
        wait_for_receipt(&first, "passed");

        first
            .goto(&format!("{origin}/tabs/hold"))
            .expect("Hold a cursor before stopping the browser");
        wait_for_receipt(&first, "holding");
    }
    // Dropping the driver stops only its fixture process, without a graceful close.
    drop(driver);

    let driver = BrowserDriver::launch(browser).expect("Restart Chromium with the same profile");
    {
        let page = driver.new_page().expect("Open the recovered tab");
        read_receipt(&page, &format!("{origin}/tabs/recover"));
    }
    driver
        .close()
        .expect("Close the recovered Chromium process");
    block_on_future_scoped(server.shutdown()).expect("Shut down the SQLite fixture server");
}

fn serve_contract(context: foundation_core::valtron::Ctx) -> ServerStub {
    let server = ServerStub::start(context, None).expect("Start the SQLite fixture server");
    let guest =
        env::var_os("FOUNDATION_DB_RUSQLITE_GUEST").expect("Set FOUNDATION_DB_RUSQLITE_GUEST");
    register_guest(&server, Path::new(&guest), Path::new(""));
    register(&server, "/", "text/html", b"<!doctype html>".as_slice());
    register(&server, "/write", "text/html", GUEST);
    register(&server, "/reopen", "text/html", GUEST);
    for path in [
        "init", "idle", "hold", "timeout", "first", "second", "recover", "owner", "follower",
        "check", "memory", "corrupt",
    ] {
        register(&server, &format!("/tabs/{path}"), "text/html", GUEST);
    }
    server
}

fn read_receipt(page: &Page<'_>, url: &str) {
    page.goto(url).expect("Open the SQLite contract document");
    wait_for_receipt(page, "passed");
}

fn wait_for_receipt(page: &Page<'_>, expected: &str) {
    let receipt = block_on_future_scoped(page.wait_for_observation(
        "the Rust SQLite contract result",
        Duration::from_secs(60),
        Duration::from_millis(50),
        || {
            let text = page.locator("#receipt").text()?;
            Ok((text == expected || text.starts_with("failed:")).then_some(text))
        },
    ))
    .expect("Read the Rust SQLite contract result");
    assert_eq!(receipt, expected);
}

fn register_guest(server: &ServerStub, root: &Path, relative: &Path) {
    for entry in fs::read_dir(root.join(relative)).expect("Read the generated Wasm guest directory")
    {
        let entry = entry.expect("Read a generated Wasm guest path");
        let path = relative.join(entry.file_name());
        if entry
            .file_type()
            .expect("Read the guest asset type")
            .is_dir()
        {
            register_guest(server, root, &path);
            continue;
        }
        let content_type = match path.extension().and_then(|value| value.to_str()) {
            Some("js") => "text/javascript",
            Some("wasm") => "application/wasm",
            _ => continue,
        };
        let route = format!("/app/{}", path.to_string_lossy().replace('\\', "/"));
        register(
            server,
            &route,
            content_type,
            fs::read(entry.path()).expect("Read a generated Wasm guest asset"),
        );
    }
}

fn register(server: &ServerStub, path: &str, content_type: &str, body: impl Into<Arc<[u8]>>) {
    let headers = SimpleHeaders::from([
        (SimpleHeader::CONTENT_TYPE, vec![content_type.into()]),
        (
            SimpleHeader::custom("Cross-Origin-Opener-Policy"),
            vec!["same-origin".into()],
        ),
        (
            SimpleHeader::custom("Cross-Origin-Embedder-Policy"),
            vec!["require-corp".into()],
        ),
    ]);
    server
        .register_response(
            SimpleMethod::GET,
            path,
            SimpleResponse::new(Status::OK, headers, body.into()),
            false,
        )
        .expect("Register a SQLite fixture route");
}
