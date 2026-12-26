//! Serve and drive the browser Turso contract through a real browser.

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
<button id="check-expiry">Check the expired cursor</button>
<script type="module">
import init from "/app/turso_contract.js";
await init();
</script>"#;

const LEGACY_DATABASE: &str = r#"
PRAGMA journal_mode = DELETE;
CREATE TABLE gallery_order (
    gallery TEXT PRIMARY KEY,
    revision INTEGER NOT NULL,
    snapshot_generation INTEGER NOT NULL DEFAULT 0,
    validator TEXT
);
CREATE TABLE gallery_image (
    gallery TEXT NOT NULL,
    origin INTEGER NOT NULL,
    id TEXT NOT NULL,
    ordinal INTEGER NOT NULL,
    name TEXT NOT NULL,
    version TEXT,
    location TEXT,
    asset TEXT,
    ready_version TEXT,
    exhausted INTEGER NOT NULL DEFAULT 0,
    epoch INTEGER NOT NULL DEFAULT 0,
    local_data TEXT,
    PRIMARY KEY (gallery, origin, id)
);
CREATE INDEX gallery_image_order ON gallery_image (gallery, origin, ordinal);
CREATE TABLE gallery_view (gallery TEXT PRIMARY KEY, state TEXT NOT NULL);
INSERT INTO gallery_order (gallery, revision) VALUES ('legacy', 1);
INSERT INTO gallery_image (gallery, origin, id, ordinal, name)
    VALUES ('legacy', 1, 'local-image', 0, 'Private Coast');
INSERT INTO gallery_view VALUES ('legacy', '{"selected":"local-image","position":0,"theme":"dark"}');
"#;

#[test]
fn typed_queries_rollback_and_reopen_an_earlier_gallery_database() {
    let context = host();
    let mut server = serve_contract(context.clone());
    let fixture = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("Create the browser profile fixture directory");
    let profile = TestBrowserProfile::create(fixture.path(), &context)
        .expect("Reserve a private browser profile");
    let browser = chromium_config(context, profile);
    let driver =
        BrowserDriver::launch(browser.clone()).expect("Launch Chromium for the Turso contract");
    {
        let page = driver.new_page().expect("Create the first test document");
        page.goto(server.endpoint()).expect("Open the test origin");
        assert!(page
            .is_cross_origin_isolated()
            .expect("Check document isolation"));
        page.origin_storage()
            .write_file_from_url("", "ewe-gallery.sqlite3", "/legacy-database")
            .expect("Seed the earlier Gallery database");
        read_receipt(&page, &format!("{}/write", server.endpoint()));
    }
    driver.close().expect("Stop the first Chromium process");
    let driver = BrowserDriver::launch(browser).expect("Reopen Chromium with the same profile");
    {
        let page = driver.new_page().expect("Open a fresh test document");
        read_receipt(&page, &format!("{}/reopen", server.endpoint()));
    }
    driver.close().expect("Stop the second Chromium process");
    block_on_future_scoped(server.shutdown()).expect("Shut down the Turso fixture server");
}

#[test]
fn two_tabs_share_the_database_and_release_cursors() {
    let context = host();
    let mut server = serve_contract(context.clone());
    let fixture = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("Create the browser profile fixture directory");
    let profile = TestBrowserProfile::create(fixture.path(), &context)
        .expect("Reserve a private browser profile");
    let browser = chromium_config(context, profile);
    let origin = server.endpoint();
    let driver = BrowserDriver::launch(browser.clone()).expect("Launch isolated Chromium");
    {
        let first = driver.new_page().expect("Open the first tab");
        let second = driver.new_page().expect("Open the second tab");
        read_receipt(&first, &format!("{origin}/tabs/init"));

        // A tab with an open cursor holds both the file and the write-ahead log.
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
    block_on_future_scoped(server.shutdown()).expect("Shut down the Turso fixture server");
}

fn chromium_config(
    context: foundation_core::valtron::Ctx,
    profile: TestBrowserProfile,
) -> LaunchConfig {
    let mut browser = LaunchConfig::chromium()
        .ctx(context)
        .headless(!web::is_headful())
        .test_profile(profile);
    // Keep background tabs from throttling the idle cursor timer.
    browser.extra_args = vec![
        "--disable-background-timer-throttling".into(),
        "--disable-renderer-backgrounding".into(),
        "--disable-backgrounding-occluded-windows".into(),
    ];
    browser
}

fn serve_contract(context: foundation_core::valtron::Ctx) -> ServerStub {
    let server = ServerStub::start(context, None).expect("Start the Turso fixture server");
    let guest = env::var_os("FOUNDATION_DB_TURSO_GUEST").expect("Set FOUNDATION_DB_TURSO_GUEST");
    let module = env::var_os("FOUNDATION_DB_TURSO_MODULE").expect("Set FOUNDATION_DB_TURSO_MODULE");
    register_guest(&server, Path::new(&guest), Path::new(""));
    register(&server, "/", "text/html", b"<!doctype html>".as_slice());
    register(&server, "/write", "text/html", GUEST);
    register(&server, "/reopen", "text/html", GUEST);
    register(
        &server,
        "/turso/main.es.js",
        "text/javascript",
        fs::read(module).expect("Read the verified Turso bundle"),
    );
    register(
        &server,
        "/legacy-database",
        "application/octet-stream",
        legacy_database(),
    );
    for path in [
        "init", "idle", "hold", "timeout", "first", "second", "recover",
    ] {
        register(&server, &format!("/tabs/{path}"), "text/html", GUEST);
    }
    server
}

fn read_receipt(page: &Page<'_>, url: &str) {
    page.goto(url).expect("Open the Turso contract document");
    wait_for_receipt(page, "passed");
}

fn wait_for_receipt(page: &Page<'_>, expected: &str) {
    let receipt = block_on_future_scoped(page.wait_for_observation(
        "the Rust Turso contract result",
        Duration::from_secs(60),
        Duration::from_millis(50),
        || {
            let text = page.locator("#receipt").text()?;
            Ok((text == expected || text.starts_with("failed:")).then_some(text))
        },
    ))
    .expect("Read the Rust Turso contract result");
    assert_eq!(receipt, expected);
}

fn legacy_database() -> Vec<u8> {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR"))
        .expect("Create the SQLite fixture directory");
    let path = directory.path().join("ewe-gallery.sqlite3");
    block_on_future_scoped(async {
        let database = libsql_backend::Builder::new_local(&path)
            .build()
            .await
            .expect("Open the earlier SQLite database format");
        let connection = database.connect().expect("Connect to the SQLite file");
        connection
            .execute_batch(LEGACY_DATABASE)
            .await
            .expect("Save the earlier Gallery schema and records");
    });
    let bytes = fs::read(path).expect("Read the closed SQLite fixture");
    assert!(bytes.starts_with(b"SQLite format 3\0"));
    bytes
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
        .expect("Register a Turso fixture route");
}
