//! Contract tests for Phase 2 `foundation_browser` hardening and determinism.
//!
//! These tests exercise the single-occupancy Chromium pool, RAII `BrowserContext`
//! teardown, compile-time `BrowserContextId` scoping, `evalRetry`, torn-screenshot
//! stability bracketing, virtual-clock bridge configuration, and CDP `Fetch.enable`
//! interception without requiring a live browser binary.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_browser::cdp::context::{
    grant_permissions_in_context, set_download_behavior_in_context, set_permission_in_context,
    BrowserContext, BrowserContextId, TargetGuard,
};
use foundation_browser::cdp::fetch::{
    FetchConfig, FetchErrorReason, FetchResponse, FetchStage, NetworkInterceptor,
};
use foundation_browser::cdp::launch::{Browser, LaunchConfig};
use foundation_browser::cdp::pool::{
    BrowserPoolConfig, PoolCore, PoolKey, PooledBrowserBackend, PooledBrowserFactory,
};
use foundation_browser::controls::{BrowserClockMode, VirtualClockConfig};
use foundation_browser::jsonrpc::EventSub;
use foundation_browser::screenshots::{
    capture_with_stability_bracket, LayoutSnapshot, ScreenshotLimits,
};
use foundation_browser::{BrowserError, EvalRetryConfig, Result, WireProtocol};
use foundation_context::Ctx;
use foundation_core::valtron::SimulatedClock;
use serde_json::{json, Value};

/// A deterministic in-memory [`WireProtocol`] mock for contract tests.
struct MockWire {
    calls: Mutex<Vec<(String, Value, Option<String>)>>,
    responses: Mutex<VecDeque<Result<Value>>>,
    events: Mutex<std::collections::HashMap<String, Vec<std::sync::mpsc::Sender<Value>>>>,
}

impl MockWire {
    fn new(responses: Vec<Result<Value>>) -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            responses: Mutex::new(responses.into()),
            events: Mutex::new(std::collections::HashMap::new()),
        }
    }

    fn calls(&self) -> Vec<(String, Value, Option<String>)> {
        self.calls.lock().expect("mock lock").clone()
    }

    fn emit(&self, method: &str, payload: &Value) {
        let guard = self.events.lock().expect("events lock");
        if let Some(senders) = guard.get(method) {
            for tx in senders {
                let _ = tx.send(payload.clone());
            }
        }
    }
}

impl WireProtocol for MockWire {
    fn call(&self, method: &str, params: Value, session: Option<&str>) -> Result<Value> {
        self.calls.lock().expect("mock lock").push((
            method.to_string(),
            params,
            session.map(ToString::to_string),
        ));
        self.responses
            .lock()
            .expect("responses lock")
            .pop_front()
            .unwrap_or_else(|| Ok(json!({})))
    }

    fn subscribe(&self, method: &str) -> EventSub {
        let (tx, rx) = std::sync::mpsc::channel();
        self.events
            .lock()
            .expect("events lock")
            .entry(method.to_string())
            .or_default()
            .push(tx);
        rx
    }
}

#[test]
fn browser_context_raii_disposes_on_drop_and_tracks_failure() {
    let wire = MockWire::new(vec![
        Ok(json!({ "browserContextId": "ctx-1" })),
        Ok(json!({})),
    ]);

    {
        let context = BrowserContext::create(&wire).expect("create context");
        assert_eq!(context.id().as_str(), "ctx-1");
    }

    let calls = wire.calls();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "Target.createBrowserContext");
    assert_eq!(calls[1].0, "Target.disposeBrowserContext");
    assert_eq!(calls[1].1["browserContextId"], json!("ctx-1"));

    // Disposal failure during drop marks the poisoned flag so the pool evicts the browser.
    let poisoned = Arc::new(AtomicBool::new(false));
    let failing_wire = MockWire::new(vec![
        Ok(json!({ "browserContextId": "ctx-2" })),
        Err(BrowserError::ConnectionLost {
            reason: "browser crashed".into(),
        }),
    ]);
    {
        let context = BrowserContext::create_with_poison_flag(&failing_wire, poisoned.clone())
            .expect("create context");
        assert_eq!(context.id().as_str(), "ctx-2");
    }
    assert!(
        poisoned.load(Ordering::Acquire),
        "disposal error must poison the browser slot"
    );
}

#[test]
fn cdp_target_guard_closes_target_on_drop_and_scopes_permissions() {
    let wire = MockWire::new(vec![
        Ok(json!({})),
        Ok(json!({})),
        Ok(json!({})),
        Ok(json!({})),
    ]);
    let ctx_id = BrowserContextId::new("ctx-scoped");

    grant_permissions_in_context(
        &wire,
        &ctx_id,
        Some("https://example.test"),
        &["clipboardReadWrite"],
    )
    .expect("grant permissions");
    set_permission_in_context(
        &wire,
        &ctx_id,
        Some("https://example.test"),
        &json!({ "name": "notifications" }),
        "granted",
    )
    .expect("set permission");
    set_download_behavior_in_context(&wire, &ctx_id, "deny", None).expect("set download behavior");

    {
        let _guard = TargetGuard::new(&wire, "target-99".to_string());
    }

    let calls = wire.calls();
    assert_eq!(calls.len(), 4);
    assert_eq!(calls[0].0, "Browser.grantPermissions");
    assert_eq!(calls[0].1["browserContextId"], json!("ctx-scoped"));
    assert_eq!(calls[1].0, "Browser.setPermission");
    assert_eq!(calls[1].1["browserContextId"], json!("ctx-scoped"));
    assert_eq!(calls[2].0, "Browser.setDownloadBehavior");
    assert_eq!(calls[2].1["browserContextId"], json!("ctx-scoped"));
    assert_eq!(calls[3].0, "Target.closeTarget");
    assert_eq!(calls[3].1["targetId"], json!("target-99"));
}

/// Fake pooled browser for deterministic pool-policy contract tests.
struct FakePooledBrowser {
    id: usize,
    fail_next_context: AtomicBool,
    fail_next_dispose: AtomicBool,
    alive: AtomicBool,
    disposed_count: Arc<AtomicUsize>,
    killed_count: Arc<AtomicUsize>,
    last_dispose_timeout: Arc<Mutex<Option<Duration>>>,
}

impl PooledBrowserBackend for FakePooledBrowser {
    fn create_browser_context(&self) -> Result<BrowserContextId> {
        if self.fail_next_context.swap(false, Ordering::AcqRel) {
            self.alive.store(false, Ordering::Release);
            return Err(BrowserError::ConnectionLost {
                reason: "simulated crash".into(),
            });
        }
        Ok(BrowserContextId::new(format!("fake-ctx-{}", self.id)))
    }

    fn dispose_browser_context(&self, _id: &BrowserContextId, timeout: Duration) -> Result<()> {
        *self.last_dispose_timeout.lock().expect("timeout lock") = Some(timeout);
        self.disposed_count.fetch_add(1, Ordering::AcqRel);
        if self.fail_next_dispose.swap(false, Ordering::AcqRel) {
            return Err(BrowserError::Timeout {
                op: "Target.disposeBrowserContext".into(),
                after_ms: u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX),
            });
        }
        Ok(())
    }

    fn is_alive(&self) -> bool {
        self.alive.load(Ordering::Acquire)
    }
}

impl Drop for FakePooledBrowser {
    fn drop(&mut self) {
        self.killed_count.fetch_add(1, Ordering::AcqRel);
    }
}

struct FakeFactory {
    launched: Arc<AtomicUsize>,
    disposed: Arc<AtomicUsize>,
    killed: Arc<AtomicUsize>,
    last_dispose_timeout: Arc<Mutex<Option<Duration>>>,
}

impl FakeFactory {
    fn new() -> Self {
        Self {
            launched: Arc::new(AtomicUsize::new(0)),
            disposed: Arc::new(AtomicUsize::new(0)),
            killed: Arc::new(AtomicUsize::new(0)),
            last_dispose_timeout: Arc::new(Mutex::new(None)),
        }
    }
}

impl PooledBrowserFactory for FakeFactory {
    type Backend = FakePooledBrowser;

    fn launch(&self, _key: &PoolKey, _ctx: &Ctx) -> Result<Self::Backend> {
        let id = self.launched.fetch_add(1, Ordering::AcqRel) + 1;
        Ok(FakePooledBrowser {
            id,
            fail_next_context: AtomicBool::new(false),
            fail_next_dispose: AtomicBool::new(false),
            alive: AtomicBool::new(true),
            disposed_count: self.disposed.clone(),
            killed_count: self.killed.clone(),
            last_dispose_timeout: self.last_dispose_timeout.clone(),
        })
    }
}

#[test]
fn launch_config_enforces_mandatory_fresh_process_opt_outs() {
    let base = LaunchConfig::chromium();
    assert!(base.requires_fresh_process().is_none());

    assert!(LaunchConfig::chromium()
        .fresh_process(true)
        .requires_fresh_process()
        .is_some());
    assert!(LaunchConfig::chromium()
        .headless(false)
        .requires_fresh_process()
        .is_some());
    assert!(LaunchConfig::firefox().requires_fresh_process().is_some());

    for flag in [
        "--enable-gpu",
        "--disable-gpu",
        "--force-prefers-color-scheme=dark",
        "--ignore-certificate-errors",
        "--allow-insecure-localhost",
        "--user-data-dir=/tmp/custom",
        "--window-size=800,600",
    ] {
        let mut cfg = LaunchConfig::chromium();
        cfg.extra_args.push(flag.into());
        assert!(
            cfg.requires_fresh_process().is_some(),
            "flag {flag} must force a fresh process"
        );
    }
}

#[test]
fn single_occupancy_pool_enforces_key_isolation_cap_recycle_and_crash_eviction() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::fixed(clock.clone());
    let factory = FakeFactory::new();
    let launched = factory.launched.clone();
    let killed = factory.killed.clone();

    let config = BrowserPoolConfig::default()
        .with_max_pooled_browsers(1)
        .with_max_contexts_per_browser(2)
        .with_acquire_timeout(Duration::from_millis(50));
    let pool = PoolCore::new(factory, config).expect("valid pool config");

    let key_a = PoolKey::new(Browser::Chromium, true, PathBuf::from("/bin/chrome"), &[]);
    let key_b = PoolKey::new(
        Browser::Chromium,
        true,
        PathBuf::from("/bin/chrome"),
        &["--lang=en-US".to_string()],
    );

    // 1. First acquire launches browser #1.
    let lease1 = pool.acquire(&key_a, &ctx).expect("first lease");
    assert_eq!(lease1.backend().id, 1);
    assert_eq!(launched.load(Ordering::Acquire), 1);

    // 2. Single-occupancy cap: second concurrent acquire times out with PoolExhausted.
    let clock_clone = clock.clone();
    let advancer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(10));
        clock_clone.advance(Duration::from_millis(100));
    });
    let exhausted = pool.acquire(&key_a, &ctx);
    advancer.join().expect("advancer joined");
    assert!(matches!(exhausted, Err(BrowserError::PoolExhausted { .. })));

    // Drop lease1 -> returns browser #1 to idle pool.
    drop(lease1);
    assert_eq!(killed.load(Ordering::Acquire), 0);

    // 3. Second acquire with same key reuses browser #1 (contexts_served reaches 2).
    let lease2 = pool.acquire(&key_a, &ctx).expect("second lease reuses #1");
    assert_eq!(lease2.backend().id, 1);
    assert_eq!(launched.load(Ordering::Acquire), 1);
    drop(lease2);
    // Recycle threshold (2) reached -> browser #1 is killed on return.
    assert_eq!(killed.load(Ordering::Acquire), 1);

    // 4. Third acquire launches fresh browser #2.
    let lease3 = pool.acquire(&key_a, &ctx).expect("third lease launches #2");
    assert_eq!(lease3.backend().id, 2);
    assert_eq!(launched.load(Ordering::Acquire), 2);
    // Simulate a crash on next context creation after returning to pool.
    lease3
        .backend()
        .fail_next_context
        .store(true, Ordering::Release);
    drop(lease3);

    // 5. Fourth acquire hits crashed browser #2, evicts it, and relaunches #3 once.
    let lease4 = pool
        .acquire(&key_a, &ctx)
        .expect("crash eviction relaunches once");
    assert_eq!(lease4.backend().id, 3);
    assert_eq!(launched.load(Ordering::Acquire), 3);
    assert_eq!(killed.load(Ordering::Acquire), 2);
    drop(lease4);

    // 6. Different PoolKey does not reuse key_a's idle browser #3; evicts idle to fit cap=1 and launches #4.
    let lease5 = pool
        .acquire(&key_b, &ctx)
        .expect("different key launches #4");
    assert_eq!(lease5.backend().id, 4);
    assert_eq!(launched.load(Ordering::Acquire), 4);
    drop(lease5);

    pool.drain();
    assert_eq!(killed.load(Ordering::Acquire), 4);
}

#[test]
fn pool_enforces_dispose_timeout_and_evicts_on_disposal_timeout() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::fixed(clock);
    let factory = FakeFactory::new();
    let killed = factory.killed.clone();
    let last_timeout = factory.last_dispose_timeout.clone();

    let dispose_timeout = Duration::from_millis(750);
    let config = BrowserPoolConfig::default()
        .with_max_pooled_browsers(1)
        .with_dispose_timeout(dispose_timeout);
    let pool = PoolCore::new(factory, config).expect("valid pool config");
    let key = PoolKey::new(Browser::Chromium, true, PathBuf::from("/bin/chrome"), &[]);

    let lease = pool.acquire(&key, &ctx).expect("acquire");
    lease
        .backend()
        .fail_next_dispose
        .store(true, Ordering::Release);
    drop(lease);

    assert_eq!(
        *last_timeout.lock().expect("timeout lock"),
        Some(dispose_timeout),
        "PoolLease::drop must forward config.dispose_timeout"
    );
    assert_eq!(
        killed.load(Ordering::Acquire),
        1,
        "disposal timeout must evict and kill the pooled browser"
    );
    assert_eq!(pool.idle_count(), 0);
}

#[test]
fn eval_retry_recovers_from_destroyed_execution_context() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let ctx = Ctx::fixed(clock.clone());
    let cfg = EvalRetryConfig::default()
        .with_max_retries(1)
        .with_retry_delay(Duration::ZERO);

    let attempts = AtomicUsize::new(0);
    let result = cfg.run(&ctx, || {
        let n = attempts.fetch_add(1, Ordering::AcqRel);
        if n == 0 {
            Err(BrowserError::Protocol {
                code: -32000,
                message: "Cannot find context with specified id".into(),
            })
        } else {
            Ok(json!("recovered"))
        }
    });
    assert_eq!(result.expect("should recover on retry"), json!("recovered"));
    assert_eq!(attempts.load(Ordering::Acquire), 2);

    // Non-transient errors must fail immediately without retry.
    let non_transient_attempts = AtomicUsize::new(0);
    let err = cfg
        .run::<Value>(&ctx, || {
            non_transient_attempts.fetch_add(1, Ordering::AcqRel);
            Err(BrowserError::Protocol {
                code: 0,
                message: "ReferenceError: x is not defined".into(),
            })
        })
        .expect_err("non-transient error must not retry");
    assert!(matches!(err, BrowserError::Protocol { .. }));
    assert_eq!(non_transient_attempts.load(Ordering::Acquire), 1);
}

#[test]
fn screenshot_stability_bracketing_retries_and_rejects_torn_frames() {
    let limits = ScreenshotLimits::default()
        .with_max_stability_retries(2)
        .with_stability_retry_delay(Duration::ZERO);

    let stable = LayoutSnapshot {
        scroll_x: 0.0,
        scroll_y: 0.0,
        doc_width: 1280.0,
        doc_height: 800.0,
        viewport_width: 1280.0,
        viewport_height: 800.0,
        frame_revision: 1,
    };
    let shifted = LayoutSnapshot {
        scroll_y: 120.0,
        frame_revision: 2,
        ..stable
    };

    // Case 1: Shifts on attempt 1, stabilizes on attempt 2.
    let reads = Mutex::new(VecDeque::from([
        stable, shifted, // attempt 1: before != after
        shifted, shifted, // attempt 2: stable!
    ]));
    let captures = AtomicUsize::new(0);
    let out = capture_with_stability_bracket(
        &limits,
        || Ok(reads.lock().expect("reads").pop_front().expect("snapshot")),
        || {
            captures.fetch_add(1, Ordering::AcqRel);
            Ok("png-ok")
        },
        |_| {},
    )
    .expect("should stabilize on second attempt");
    assert_eq!(out, "png-ok");
    assert_eq!(captures.load(Ordering::Acquire), 2);

    // Case 2: Keeps shifting beyond max_stability_retries -> UnstableScreenshot error.
    let tick = AtomicUsize::new(0);
    let err = capture_with_stability_bracket(
        &limits,
        || {
            let n = tick.fetch_add(1, Ordering::AcqRel) as u64;
            Ok(LayoutSnapshot {
                frame_revision: n,
                ..stable
            })
        },
        || Ok("torn"),
        |_| {},
    )
    .expect_err("continuously shifting layout must fail");
    assert!(matches!(
        err,
        BrowserError::UnstableScreenshot { attempts: 3, .. }
    ));
}

#[test]
fn cdp_fetch_interceptor_fulfill_fail_defer_and_disable_on_drop() {
    let wire = MockWire::new(vec![
        Ok(json!({})), // Fetch.enable
        Ok(json!({})), // Fetch.fulfillRequest
        Ok(json!({})), // Fetch.failRequest
        Ok(json!({})), // Fetch.continueRequest
        Ok(json!({})), // Fetch.disable on drop
    ]);
    let config = FetchConfig::default()
        .with_url_pattern("https://example.test/*")
        .with_stage(FetchStage::Request)
        .with_max_deferred_requests(1);

    {
        let mut interceptor =
            NetworkInterceptor::enable(&wire, Some("sess-1"), &config).expect("enable fetch");

        wire.emit(
            "Fetch.requestPaused",
            &json!({
                "requestId": "req-1",
                "request": { "url": "https://example.test/ok", "method": "GET" },
                "resourceType": "Fetch"
            }),
        );
        let paused1 = interceptor
            .next_paused(Duration::from_secs(1))
            .expect("first paused request");
        assert_eq!(paused1.request_id, "req-1");
        interceptor
            .fulfill(
                &paused1.request_id,
                &FetchResponse::new(200, b"{\"ok\":true}".to_vec())
                    .with_header("content-type", "application/json"),
            )
            .expect("fulfill");

        wire.emit(
            "Fetch.requestPaused",
            &json!({
                "requestId": "req-2",
                "request": { "url": "https://example.test/fail", "method": "GET" }
            }),
        );
        let paused2 = interceptor
            .next_paused(Duration::from_secs(1))
            .expect("second paused request");
        interceptor
            .fail(&paused2.request_id, FetchErrorReason::TimedOut)
            .expect("fail");

        wire.emit(
            "Fetch.requestPaused",
            &json!({
                "requestId": "req-3",
                "request": { "url": "https://example.test/defer", "method": "POST" }
            }),
        );
        let paused3 = interceptor
            .next_paused(Duration::from_secs(1))
            .expect("third paused request");
        let ticket = interceptor.defer(paused3).expect("defer request");

        // Second defer exceeds max_deferred_requests = 1.
        wire.emit(
            "Fetch.requestPaused",
            &json!({
                "requestId": "req-4",
                "request": { "url": "https://example.test/overflow", "method": "GET" }
            }),
        );
        let paused4 = interceptor
            .next_paused(Duration::from_secs(1))
            .expect("fourth paused request");
        assert!(interceptor.defer(paused4).is_err());

        interceptor
            .release_continue(ticket)
            .expect("release deferred ticket");
    }

    let calls = wire.calls();
    assert_eq!(calls.len(), 5);
    assert_eq!(calls[0].0, "Fetch.enable");
    assert_eq!(calls[0].2.as_deref(), Some("sess-1"));
    assert_eq!(calls[1].0, "Fetch.fulfillRequest");
    assert_eq!(calls[1].1["responseCode"], json!(200));
    assert_eq!(calls[2].0, "Fetch.failRequest");
    assert_eq!(calls[2].1["errorReason"], json!("TimedOut"));
    assert_eq!(calls[3].0, "Fetch.continueRequest");
    assert_eq!(calls[3].1["requestId"], json!("req-3"));
    assert_eq!(calls[4].0, "Fetch.disable");
}

#[test]
fn virtual_clock_config_defaults_modes_and_validation() {
    // LaunchConfig defaults to the real browser clock; virtual mode is opt-in per session.
    let default_launch = LaunchConfig::chromium();
    assert_eq!(default_launch.clock_mode, BrowserClockMode::Real);

    let virtual_launch = LaunchConfig::chromium()
        .clock_mode(BrowserClockMode::Virtual(VirtualClockConfig::default()));
    assert!(matches!(
        virtual_launch.clock_mode,
        BrowserClockMode::Virtual(_)
    ));

    let cfg = VirtualClockConfig::default();
    assert_eq!(cfg.max_settle_rounds, 16);
    assert!(cfg.validate().is_ok());

    let custom = VirtualClockConfig::new().with_max_settle_rounds(32);
    assert_eq!(custom.max_settle_rounds, 32);
    assert!(custom.validate().is_ok());

    assert!(VirtualClockConfig::new()
        .with_max_settle_rounds(0)
        .validate()
        .is_err());
}
