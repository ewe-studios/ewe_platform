//! A local service controls the order in which two Chromium tabs finish loading.

#![cfg(feature = "browser-tests")]

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use foundation_browser::{web, BrowserDriver, BrowserError, LaunchConfig, TestBrowserProfile};
use foundation_context::Ctx;

fn reply(stream: &mut TcpStream, content_type: &str, body: &str) {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len(),
    )
    .expect("write the fixture response");
}

struct ScratchService {
    address: SocketAddr,
    requests: mpsc::Receiver<(String, TcpStream)>,
    shutdown: mpsc::Sender<()>,
    service: Option<JoinHandle<()>>,
}

impl ScratchService {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind the fixture service");
        let address = listener.local_addr().unwrap();
        let (requested, requests) = mpsc::channel();
        let (shutdown, stop) = mpsc::channel();
        let service = std::thread::spawn(move || {
            for stream in listener.incoming().map(Result::unwrap) {
                if stop.try_recv().is_ok() {
                    break;
                }
                let requested = requested.clone();
                std::thread::spawn(move || serve(stream, &requested));
            }
        });
        Self {
            address,
            requests,
            shutdown,
            service: Some(service),
        }
    }

    fn receive_request(&self) -> (String, TcpStream) {
        self.requests
            .recv_timeout(Duration::from_secs(15))
            .expect("the browser requests a fixture path")
    }

    fn url(&self, path: &str) -> String {
        format!("http://{}{path}", self.address)
    }
}

impl Drop for ScratchService {
    fn drop(&mut self) {
        if self.shutdown.send(()).is_ok() && TcpStream::connect(self.address).is_ok() {
            self.service.take().unwrap().join().unwrap();
        }
    }
}

#[test]
fn a_sibling_tab_cannot_finish_a_pending_document() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host())
            .navigate_timeout(Duration::from_secs(5)),
    )
    .expect("launch Chromium");
    let peer = driver.new_page().expect("attach peer tab");
    let result = std::thread::scope(|scope| {
        let driver = &driver;
        let slow_url = service.url("/slow");
        let slow = scope.spawn(move || driver.new_page().unwrap().goto(&slow_url));
        let (path, gate) = service.receive_request();
        assert_eq!(path, "/gate");
        peer.goto(&service.url("/peer")).expect("load the peer tab");
        assert_eq!(peer.eval("document.title").unwrap(), "Peer");

        let result = slow.join().unwrap();
        drop(gate);
        result
    });
    assert!(
        matches!(result, Err(BrowserError::Timeout { .. })),
        "the service holds the slow tab's script while the peer loads: {result:?}"
    );
}

#[test]
fn a_new_document_in_the_same_tab_cannot_finish_the_requested_document() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host())
            .navigate_timeout(Duration::from_secs(5)),
    )
    .expect("launch Chromium");
    std::thread::scope(|scope| {
        let driver = &driver;
        let url = service.url("/redirect-before-load");
        let navigation = scope.spawn(move || driver.new_page().unwrap().goto(&url));
        // Release the in-page redirect only after Chromium requests the blocked script.
        let first = service.receive_request();
        let second = service.receive_request();
        let mut requests = std::collections::HashMap::from([first, second]);
        let blocked_script = requests
            .remove("/gate")
            .expect("the first document requests the script");
        reply(
            &mut requests
                .remove("/redirect")
                .expect("the first document requests permission to redirect"),
            "text/plain",
            "go",
        );
        let (path, mut beacon) = service.receive_request();
        assert_eq!(path, "/replacement-loaded");
        reply(&mut beacon, "text/plain", "");

        let result = navigation.join().unwrap();
        drop(blocked_script);
        assert!(
            matches!(result, Err(BrowserError::Timeout { .. })),
            "the replacement document completes with a different loader: {result:?}"
        );
    });
}

#[test]
fn reload_fragment_navigation_and_connection_failure() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host())
            .navigate_timeout(Duration::from_secs(5)),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach the page");
    let url = service.url("/peer");
    page.goto(&url).expect("load the first document");
    page.eval("window.navigationMarker = 17").unwrap();

    page.goto(&url)
        .expect("load a new document at the same address");
    assert_eq!(
        page.eval("typeof window.navigationMarker").unwrap(),
        "undefined"
    );
    page.eval("window.navigationMarker = 23").unwrap();

    page.goto(&format!("{url}#section"))
        .expect("navigate within the document");
    assert_eq!(page.eval("location.hash").unwrap(), "#section");
    assert_eq!(page.eval("window.navigationMarker").unwrap(), 23);

    let error = page
        .goto(&service.url("/abort"))
        .expect_err("the service closes without a response");
    assert!(
        matches!(error, BrowserError::Protocol { ref message, .. } if message.contains("net::ERR_")),
        "expected Chromium's navigation error, got {error:?}"
    );

    page.goto(&url).expect("recover after a failed navigation");
    assert_eq!(page.eval("document.title").unwrap(), "Peer");
}

#[test]
fn request_recording_and_init_script_stay_with_the_page() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach the observed tab");
    let peer = driver.new_page().expect("attach the peer tab");
    page.add_init_script("globalThis.fixtureStarted = true")
        .expect("install the initialization script");
    let recording = page.record_requests().expect("record the page requests");
    let first = service.url("/first");
    let second = service.url("/second");
    let peer_url = service.url("/peer");

    page.goto(&first).expect("load the first document");
    assert!(!page.is_cross_origin_isolated().unwrap());
    assert!(!web::has_observation_tools(&page).unwrap());
    assert_eq!(page.eval("globalThis.fixtureStarted").unwrap(), true);
    peer.goto(&peer_url).expect("load the peer tab");
    assert_eq!(
        peer.eval("Boolean(globalThis.fixtureStarted)").unwrap(),
        false
    );
    page.eval("fetch('/first', {method:'POST', body:'fixture'}).then(response => response.ok)")
        .expect("send a request with a body");
    page.goto(&second).expect("load the next document");
    assert_eq!(page.eval("globalThis.fixtureStarted").unwrap(), true);

    let requests = recording.finish().expect("read the recorded requests");
    assert!(requests
        .iter()
        .any(|request| request.url == first && request.method == "GET"));
    assert!(requests.iter().any(|request| {
        request.url == first && request.method == "POST" && request.has_post_data
    }));
    assert!(requests
        .iter()
        .any(|request| request.url == second && request.method == "GET"));
    assert!(requests.iter().all(|request| request.url != peer_url));
}

#[test]
fn observes_named_items_images_and_a_paused_animation() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach the observed tab");
    page.goto(&service.url("/observe")).expect("load the tools");
    assert!(web::has_observation_tools(&page).unwrap());
    page.decode_images("img").expect("decode the fixture image");
    let images = page.observe_images("img", true).expect("read image facts");
    assert_eq!(images.len(), 1);
    assert!(images[0].decoded);
    assert_eq!(
        (images[0].natural_width, images[0].natural_height),
        (16, 16)
    );
    assert_eq!(images[0].bounds.width, 16.0);
    assert_eq!(
        images[0].pixels.as_ref().expect("read the pixels").len(),
        256
    );

    let items = page
        .observe_collection("button", "[aria-current=true]")
        .expect("read the collection");
    assert_eq!(items.selected, Some(1));
    assert_eq!(items.elements[0].name, "First");
    assert_eq!(items.elements[1].name, "Second");
    assert!(page
        .pause_animations(
            ".moving",
            2,
            Duration::from_millis(85),
            Duration::from_secs(2)
        )
        .expect("pause both animations"));
    assert_eq!(
        page.eval("document.getAnimations().map(animation => animation.currentTime)")
            .unwrap(),
        serde_json::json!([85, 85])
    );
    page.resume_animations().expect("resume both animations");
}

#[test]
fn origin_storage_can_prepare_and_remove_private_test_data() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach the observed tab");
    page.goto(&service.url("/isolated"))
        .expect("load the isolated document");
    assert!(page.is_cross_origin_isolated().unwrap());

    let storage = page.origin_storage();
    let directory = "my files";
    let file = r#"quoted".txt"#;
    storage
        .write_file_from_url(directory, file, "/resource")
        .expect("stream the resource into private storage");
    page.eval("globalThis.originalDirectoryPicker = window.showDirectoryPicker")
        .unwrap();
    assert!(storage
        .provide_picker_directory("missing directory")
        .is_err());
    storage
        .provide_picker_directory(directory)
        .expect("provide the private directory handle");
    assert_eq!(
        page.eval("showDirectoryPicker().then(async directory => (await directory.getFileHandle('quoted\".txt')).name)")
            .unwrap(),
        file
    );
    assert_eq!(
        page.eval("window.showDirectoryPicker === globalThis.originalDirectoryPicker")
            .unwrap(),
        true
    );
    storage
        .provide_picker_files(directory, &[file])
        .expect("provide the private handle");
    assert_eq!(
        page.eval("showOpenFilePicker().then(async ([handle]) => (await handle.getFile()).text())")
            .unwrap(),
        "fixture data"
    );
    storage
        .remove_file(directory, file)
        .expect("remove the file");
    assert!(storage.provide_picker_files(directory, &[file]).is_err());

    page.eval(
        r"new Promise((resolve, reject) => {
            const open = indexedDB.open('records', 1);
            open.onerror = () => reject(open.error);
            open.onupgradeneeded = () => open.result.createObjectStore('entries').put('value', 'key');
            open.onsuccess = () => { open.result.close(); resolve(); };
        })",
    )
    .expect("create a fixture record");
    assert!(storage
        .delete_indexed_db_record("records", 1, "entries", "key")
        .unwrap());
    assert!(!storage
        .delete_indexed_db_record("records", 1, "entries", "key")
        .unwrap());
    assert!(storage
        .delete_indexed_db_record("records", 1, "missing", "key")
        .is_err());
}

#[test]
fn test_controls_hold_a_file_read_and_advance_selected_timers() {
    let service = ScratchService::start();
    let driver = BrowserDriver::launch(
        LaunchConfig::chromium()
            .headless(!web::is_headful())
            .ctx(Ctx::host()),
    )
    .expect("launch Chromium");
    let page = driver.new_page().expect("attach the observed tab");
    let clock = page
        .control_timers(Duration::from_secs(30)..=Duration::from_secs(60))
        .expect("install the test clock");
    page.goto(&service.url("/peer")).expect("load the fixture");
    page.eval(
        r"globalThis.fired = [];
        setTimeout(() => fired.push('first'), 30000);
        const cancelled = setTimeout(() => fired.push('cancelled'), 45000);
        clearTimeout(cancelled);
        setTimeout(() => fired.push('last'), 60000);",
    )
    .unwrap();
    assert_eq!(clock.advance(Duration::from_secs(29)).unwrap(), 0);
    assert_eq!(clock.advance(Duration::from_secs(1)).unwrap(), 1);
    assert_eq!(clock.advance(Duration::from_secs(30)).unwrap(), 1);
    assert_eq!(
        page.eval("fired").unwrap(),
        serde_json::json!(["first", "last"])
    );

    let delay = page.defer_file_read("delayed.txt").expect("hold the read");
    page.eval(
        r"{
            const file = new File(['test bytes'], 'delayed.txt');
            void (globalThis.readComplete = new Response(file.stream()).text());
        }",
    )
    .expect("start a read");
    delay.wait_until_started().expect("observe the held chunk");
    assert_eq!(
        page.eval("Promise.race([readComplete, Promise.resolve('waiting')])")
            .unwrap(),
        "waiting"
    );
    delay.release().expect("release the read");
    assert_eq!(page.eval("readComplete").unwrap(), "test bytes");
}

#[test]
fn a_fixture_profile_survives_restart_and_excludes_other_launches() {
    let service = ScratchService::start();
    let ctx = Ctx::host();
    let parent = env!("CARGO_TARGET_TMPDIR");
    std::fs::create_dir_all(parent).unwrap();
    let profile = TestBrowserProfile::create(parent, &ctx).unwrap();
    let path = profile.path().to_owned();
    let fresh = LaunchConfig::chromium()
        .headless(!web::is_headful())
        .ctx(ctx);
    let config = fresh.clone().test_profile(profile.clone());
    let url = service.url("/peer");

    let driver = BrowserDriver::launch(config.clone()).unwrap();
    assert!(matches!(
        BrowserDriver::launch(config.clone()),
        Err(BrowserError::Launch(reason)) if reason.contains("in use")
    ));
    {
        let page = driver.new_page().unwrap();
        page.goto(&url).unwrap();
        page.eval("localStorage.setItem('fixture', 'retained')")
            .unwrap();
    }
    driver.close().unwrap();
    assert!(path.is_dir());

    let driver = BrowserDriver::launch(config).unwrap();
    {
        let page = driver.new_page().unwrap();
        page.goto(&url).unwrap();
        assert_eq!(
            page.eval("localStorage.getItem('fixture')").unwrap(),
            "retained"
        );
    }
    driver.close().unwrap();
    drop(profile);
    assert!(!path.exists());

    let driver = BrowserDriver::launch(fresh).unwrap();
    let page = driver.new_page().unwrap();
    page.goto(&url).unwrap();
    assert_eq!(
        page.eval("localStorage.getItem('fixture')").unwrap(),
        serde_json::Value::Null
    );
}

fn serve(mut stream: TcpStream, requested: &mpsc::Sender<(String, TcpStream)>) {
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut line = String::new();
    let mut reader = BufReader::new(&stream);
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) if line == "\r\n" => break,
            Ok(_) => {}
        }
    }
    match path.as_str() {
        "/isolated" => write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 0\r\nCross-Origin-Opener-Policy: same-origin\r\nCross-Origin-Embedder-Policy: require-corp\r\nConnection: close\r\n\r\n"
        )
        .expect("write the isolated fixture response"),
        "/resource" => reply(&mut stream, "text/plain", "fixture data"),
        "/observe" => reply(
            &mut stream,
            "text/html",
            r#"<script src="/observe-tools.js"></script>
                <style>
                  @keyframes motion { to { transform: translateX(20px) } }
                  .moving { animation: motion 30s linear both; }
                </style>
                <button class="moving" aria-label="First"></button>
                <button class="moving" aria-label="Second" aria-current="true"></button>
                <img src="/observe-image.svg">"#,
        ),
        "/observe-tools.js" => reply(
            &mut stream,
            "text/javascript",
            std::str::from_utf8(web::runtime_source(web::Runtime::Tools)).expect("read the tools"),
        ),
        "/observe-image.svg" => reply(
            &mut stream,
            "image/svg+xml",
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="red"/></svg>"#,
        ),
        "/slow" => reply(&mut stream, "text/html", "<script src='/gate'></script>"),
        "/redirect-before-load" => reply(
            &mut stream,
            "text/html",
            "<script>fetch('/redirect').then(() => location.href = '/replacement')</script><script src='/gate'></script>",
        ),
        "/replacement" => reply(
            &mut stream,
            "text/html",
            "<script>addEventListener('load', () => fetch('/replacement-loaded'))</script>",
        ),
        "/gate" | "/redirect" | "/replacement-loaded" => requested.send((path, stream)).unwrap(),
        "/abort" => {}
        _ => reply(&mut stream, "text/html", "<title>Peer</title>"),
    }
}
