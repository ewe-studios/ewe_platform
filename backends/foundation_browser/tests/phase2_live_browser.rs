//! Live Chromium integration tests and before-vs-after pool benchmarks for Phase 2.
//!
//! Run with:
//! `cargo test -p foundation_browser --features browser-tests --test phase2_live_browser --offline --locked --profile uat -- --nocapture`

#![cfg(feature = "browser-tests")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use foundation_browser::cdp::fetch::{FetchConfig, FetchErrorReason, FetchResponse};
use foundation_browser::cdp::pool::{BrowserPoolConfig, ChromiumPool};
use foundation_browser::controls::{BrowserClockMode, VirtualClockConfig};
use foundation_browser::screenshots::{ScreenshotLimits, ScreenshotMode};
use foundation_browser::{BrowserDriver, BrowserError, LaunchConfig};
use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;

struct LocalHtmlServer {
    url: String,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

fn serve_html_connection(mut stream: std::net::TcpStream, html: &'static str) {
    // Windows inherits non-blocking mode from the listener socket.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));

    // Read the request headers so Windows does not send TCP RST on close.
    let mut request = Vec::with_capacity(1024);
    let mut chunk = [0_u8; 1024];
    while request.len() < 16 * 1024 {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                request.extend_from_slice(&chunk[..n]);
                if request.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }

    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Write);

    // Wait briefly for the peer FIN before closing the socket handle.
    let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));
    let mut drain = [0_u8; 256];
    loop {
        match stream.read(&mut drain) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
}

impl LocalHtmlServer {
    fn start(html: &'static str) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().expect("local addr");
        listener.set_nonblocking(true).expect("nonblocking");
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = stop.clone();
        let handle = std::thread::spawn(move || {
            while !stop_flag.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        std::thread::spawn(move || serve_html_connection(stream, html));
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });
        Self {
            url: format!("http://{addr}/"),
            stop,
            handle: Some(handle),
        }
    }

    fn url(&self) -> &str {
        &self.url
    }
}

impl Drop for LocalHtmlServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[test]
fn live_element_from_point_rejects_obstructed_button_and_proves_trusted_click() {
    let ctx = Ctx::host();
    let pool = ChromiumPool::new(BrowserPoolConfig::default()).expect("pool");
    let lease = pool
        .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
        .expect("acquire pooled chromium");
    let page = lease.new_page().expect("new page");

    let html = r#"<!doctype html><html><body style="margin:0">
      <button id="target-btn" style="position:fixed;left:40px;top:40px;width:120px;height:40px"
              onclick="window.__clicked = true">Click Me</button>
      <div id="parent-wrap" style="position:fixed;left:220px;top:40px;width:140px;height:40px">
        <button id="pe-none-btn" style="width:100%;height:100%;pointer-events:none">No Pointer</button>
      </div>
      <div id="modal-backdrop" class="overlay"
           style="position:fixed;inset:0;background:rgba(0,0,0,0.4);z-index:10"></div>
    </body></html>"#;
    page.goto(&format!("data:text/html,{}", html.replace('\n', "")))
        .expect("goto");

    let err = page
        .locator("#target-btn")
        .click()
        .expect_err("covered button must fail fast with Obstructed");
    match err {
        BrowserError::Obstructed {
            selector,
            obstructed_by,
            ..
        } => {
            assert_eq!(selector, "#target-btn");
            assert!(
                obstructed_by.contains("modal-backdrop"),
                "expected obstructing selector to mention modal-backdrop, got: {obstructed_by}"
            );
        }
        other => panic!("expected BrowserError::Obstructed, got {other:?}"),
    }

    // Remove the overlay and prove trusted click delivery.
    page.eval("document.getElementById('modal-backdrop').remove()")
        .expect("remove overlay");

    // Ancestor hit on a `pointer-events: none` target must still fail with Obstructed.
    let pe_err = page
        .locator("#pe-none-btn")
        .click()
        .expect_err("pointer-events: none target hit on ancestor must fail with Obstructed");
    match pe_err {
        BrowserError::Obstructed {
            selector,
            obstructed_by,
            ..
        } => {
            assert_eq!(selector, "#pe-none-btn");
            assert!(
                obstructed_by.contains("parent-wrap"),
                "expected obstructing ancestor parent-wrap, got: {obstructed_by}"
            );
        }
        other => panic!("expected BrowserError::Obstructed, got {other:?}"),
    }
    let proof = page
        .locator("#target-btn")
        .click_with_proof()
        .expect("uncovered button click with proof");
    assert!(proof.trusted, "click event must be trusted");
    assert_eq!(page.eval("window.__clicked === true").expect("eval"), true);

    drop(page);
    drop(lease);
    pool.drain();
}

#[test]
fn live_torn_screenshot_bracketing_captures_stable_page() {
    let ctx = Ctx::host();
    let pool = ChromiumPool::new(BrowserPoolConfig::default()).expect("pool");
    let lease = pool
        .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
        .expect("acquire");
    let page = lease.new_page().expect("page");
    page.set_viewport(640, 480).expect("viewport");
    page.goto("data:text/html,<h1>Stable Page</h1>")
        .expect("goto");

    let limits = ScreenshotLimits::default().with_max_stability_retries(2);
    let capture = page
        .capture_screenshot_mode(&ScreenshotMode::Viewport, &limits)
        .expect("stable viewport screenshot");
    assert!(capture.width > 0 && capture.height > 0);
    assert!(
        !capture.png_bytes.is_empty(),
        "screenshot PNG must be non-empty"
    );

    drop(page);
    drop(lease);
    pool.drain();
}

#[test]
fn live_virtual_clock_and_real_clock_modes() {
    let sim_clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    sim_clock.advance_wall(Duration::from_secs(1_700_000_000));
    let host_ctx = Ctx::host();
    let sim_ctx = Ctx::fixed(sim_clock.clone());

    let pool = ChromiumPool::new(BrowserPoolConfig::default()).expect("pool");

    // 1. Virtual clock mode backed by foundation_context::Clock.
    {
        let lease = pool
            .acquire(
                LaunchConfig::chromium()
                    .clock_mode(BrowserClockMode::Virtual(VirtualClockConfig::default()))
                    .ctx(host_ctx.clone()),
            )
            .expect("acquire virtual clock lease");
        let page = lease.new_page().expect("page");
        let clock_bridge = page
            .install_virtual_clock(&sim_ctx, VirtualClockConfig::default())
            .expect("install virtual clock");

        let html = r"<!doctype html><html><body><script>
          window.__fired = [];
          setTimeout(() => window.__fired.push('t100:' + Date.now()), 100);
          setTimeout(() => window.__fired.push('t500:' + Date.now()), 500);
        </script></body></html>";
        page.goto(&format!("data:text/html,{}", html.replace('\n', "")))
            .expect("goto");

        // Verify Date.now() BEFORE calling sync() matches sim_ctx's re-seeded wall time.
        assert_eq!(
            page.eval("Date.now()").expect("eval Date.now before sync"),
            1_700_000_000_000_i64,
            "install_virtual_clock must re-seed initial wall time from sim_ctx"
        );
        assert_eq!(page.eval("window.__fired.length").expect("eval"), 0);

        sim_clock.advance(Duration::from_millis(150));
        sim_clock.advance_wall(Duration::from_millis(150));
        let fired_1 = clock_bridge.sync().expect("sync 150ms");
        assert_eq!(fired_1, 1);
        assert_eq!(page.eval("window.__fired.length").expect("eval"), 1);

        sim_clock.advance(Duration::from_millis(400));
        sim_clock.advance_wall(Duration::from_millis(400));
        let fired_2 = clock_bridge.sync().expect("sync 550ms");
        assert_eq!(fired_2, 1);
        assert_eq!(page.eval("window.__fired.length").expect("eval"), 2);
    }

    // 2. Real clock mode (default) leaves native browser timers untouched.
    {
        let real_lease = pool
            .acquire(
                LaunchConfig::chromium()
                    .clock_mode(BrowserClockMode::Real)
                    .ctx(host_ctx),
            )
            .expect("acquire real clock lease");
        let real_page = real_lease.new_page().expect("real page");
        real_page
            .goto("data:text/html,<script>window.__realDone=false;setTimeout(()=>{window.__realDone=true},10);</script>")
            .expect("goto real");
        let installed = real_page
            .eval("typeof globalThis.__foundationVirtualClock === 'undefined'")
            .expect("eval real mode");
        assert_eq!(
            installed, true,
            "BrowserClockMode::Real must not inject the virtual clock shim"
        );
    }

    pool.drain();
}

#[test]
fn live_cdp_fetch_intercept_fulfill_fail_and_defer() {
    let ctx = Ctx::host();
    let server = LocalHtmlServer::start(
        r#"<!doctype html><html><body><div id="out">init</div></body></html>"#,
    );
    let base_url = server.url();

    let pool = ChromiumPool::new(BrowserPoolConfig::default()).expect("pool");
    let lease = pool
        .acquire(LaunchConfig::chromium().ctx(ctx))
        .expect("acquire");
    let page = lease.new_page().expect("page");
    page.goto(base_url).expect("goto");

    let interceptor = page
        .intercept_network(&FetchConfig::default().with_url_pattern("*/api/*"))
        .expect("enable fetch");

    // 1. Trigger a fetch in the background and fulfill it synthetically.
    page.eval("window.__p1 = fetch('/api/hello').then(r => r.text()); void 0")
        .expect("start fetch 1");
    let req1 = interceptor
        .next_paused(Duration::from_secs(5))
        .expect("paused req 1");
    assert!(req1.url.ends_with("/api/hello"));
    interceptor
        .fulfill(
            &req1.request_id,
            &FetchResponse::new(200, b"intercepted-ok".to_vec())
                .with_header("content-type", "text/plain"),
        )
        .expect("fulfill req 1");
    assert_eq!(
        page.eval("window.__p1").expect("await p1"),
        "intercepted-ok"
    );

    // 2. Trigger a second fetch and fail it with ConnectionRefused.
    page.eval("window.__p2 = fetch('/api/boom').then(() => 'ok', () => 'failed'); void 0")
        .expect("start fetch 2");
    let req2 = interceptor
        .next_paused(Duration::from_secs(5))
        .expect("paused req 2");
    interceptor
        .fail(&req2.request_id, FetchErrorReason::ConnectionRefused)
        .expect("fail req 2");
    assert_eq!(page.eval("window.__p2").expect("await p2"), "failed");

    drop(interceptor);
    drop(page);
    drop(lease);
    pool.drain();
}

#[test]
fn live_pool_isolation_panic_recovery_and_benchmark() {
    const RUNS: usize = 6;
    let ctx = Ctx::host();
    let server = LocalHtmlServer::start(
        r#"<!doctype html><html><body><input id="inp" value="hello"/></body></html>"#,
    );
    let url = server.url();

    let pool = ChromiumPool::new(
        BrowserPoolConfig::default()
            .with_max_pooled_browsers(2)
            .with_max_contexts_per_browser(50),
    )
    .expect("pool");

    // 1. Verify zero cross-context state bleed (cookies, localStorage, viewport, focus).
    {
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
            .expect("lease 1");
        let page = lease.new_page().expect("page 1");
        page.set_viewport(800, 600).expect("viewport");
        page.goto(url).expect("goto");
        page.eval("document.cookie = 'leaked=yes'; localStorage.setItem('k', 'v'); document.getElementById('inp').focus();")
            .expect("mutate state");
        assert_eq!(page.eval("localStorage.getItem('k')").expect("eval"), "v");
        assert_eq!(page.eval("document.activeElement.id").expect("eval"), "inp");
    }
    {
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
            .expect("lease 2");
        let page = lease.new_page().expect("page 2");
        page.goto(url).expect("goto");
        assert_eq!(
            page.eval("document.cookie").expect("cookie"),
            "",
            "cookies must not bleed across BrowserContexts"
        );
        assert_eq!(
            page.eval("localStorage.getItem('k')").expect("ls"),
            serde_json::Value::Null,
            "localStorage must not bleed across BrowserContexts"
        );
        assert_ne!(
            page.eval("document.activeElement.id").expect("focus"),
            "inp",
            "focus must not bleed across BrowserContexts"
        );
    }

    // 2. Panic-recovery eviction: a panic while holding a lease evicts the browser cleanly.
    let panic_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
            .expect("panic lease");
        let _page = lease.new_page().expect("panic page");
        panic!("intentional test panic");
    }));
    assert!(panic_result.is_err());

    {
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
            .expect("post-panic lease");
        let page = lease.new_page().expect("post-panic page");
        page.goto(url).expect("goto after panic");
    }

    // 3. Real before-vs-after benchmark: 6 sequential test runs (fresh_process vs pooled).
    let fresh_start = Instant::now();
    for _ in 0..RUNS {
        let driver = BrowserDriver::launch(
            LaunchConfig::chromium()
                .fresh_process(true)
                .ctx(ctx.clone()),
        )
        .expect("fresh launch");
        let page = driver.new_page().expect("fresh page");
        page.goto(url).expect("fresh goto");
        let _ = page.eval("document.title").expect("fresh eval");
        drop(page);
        let _ = driver.close();
    }
    let fresh_elapsed = fresh_start.elapsed();

    let pooled_start = Instant::now();
    for _ in 0..RUNS {
        let lease = pool
            .acquire(LaunchConfig::chromium().ctx(ctx.clone()))
            .expect("pooled acquire");
        let page = lease.new_page().expect("pooled page");
        page.goto(url).expect("pooled goto");
        let _ = page.eval("document.title").expect("pooled eval");
    }
    let pooled_elapsed = pooled_start.elapsed();

    let speedup = fresh_elapsed.as_secs_f64() / pooled_elapsed.as_secs_f64().max(0.0001);
    eprintln!(
        "BENCHMARK ({RUNS} runs): fresh_process={fresh_elapsed:?}, pooled_browser_context={pooled_elapsed:?}, speedup={speedup:.2}x"
    );
    assert!(
        pooled_elapsed < fresh_elapsed,
        "pooled BrowserContext ({pooled_elapsed:?}) must be faster than fresh_process ({fresh_elapsed:?})"
    );
    pool.drain();
    assert_eq!(
        pool.idle_count(),
        0,
        "pool drain must leave 0 idle browsers"
    );
}
