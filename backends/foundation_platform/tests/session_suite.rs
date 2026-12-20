//! Tests for `PlatformSession` — the central coordination bus.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use foundation_platform::*;

fn session() -> Arc<PlatformSession> {
    PlatformSession::new_test(
        std::path::PathBuf::from("."),
        foundation_context::Ctx::fixed(std::sync::Arc::new(
            foundation_context::MonotonicClock::new(),
        )),
    )
}

/// A handler that answers `/app/` routes.
struct A;

impl RouteHandler for A {
    fn resolve(&self, i: &NavigationIntent, _: &PlatformSession) -> Option<RouteDecision> {
        if i.url.contains("/app/") {
            Some(webview_app())
        } else {
            None
        }
    }
}

/// A handler that must never be reached after `A` matched.
struct B;

impl RouteHandler for B {
    fn resolve(&self, _: &NavigationIntent, _: &PlatformSession) -> Option<RouteDecision> {
        panic!("B should never be called");
    }
}

fn intent(url: &str) -> NavigationIntent {
    NavigationIntent {
        url: url.to_string(),
        method: Method::Get,
        source: IntentSource::LinkClick,
        referrer: None,
    }
}

// ── Initialization ──────────────────────────────────────────────

#[test]
fn starts_with_valid_state() {
    let s = session();
    assert_eq!(s.visit_count(), 0);
    assert!(s.is_online());
    assert!(s.active_page_identity().is_none());
}

// ── Handler chain ───────────────────────────────────────────────

#[test]
fn first_match_wins() {
    let s = session();

    s.register_handler(A);
    s.register_handler(B);
    let d = s.resolve_route(&intent("/app/items"));
    assert_eq!(d.source, RouteSource::WebviewApp);
}

#[test]
fn falls_through_to_default() {
    let s = session();
    let d = s.resolve_route(&intent("/remote/dashboard"));
    assert_eq!(d.profile, Profile::UntrustedRemote);
}

#[test]
fn respects_registration_order() {
    let s = session();
    s.register_handler(FnRouteHandler::new(|i, _| {
        if i.url.contains("/app/") {
            Some(webview_app())
        } else {
            None
        }
    }));
    s.register_handler(FnRouteHandler::new(|i, _| {
        if i.url.contains("/app/") {
            Some(remote_fetch())
        } else {
            None
        }
    }));
    let d = s.resolve_route(&intent("/app/items"));
    assert_eq!(d.source, RouteSource::WebviewApp);
}

#[test]
fn closure_captures_state() {
    let s = session();
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    s.register_handler(FnRouteHandler::new(move |i, _| {
        if i.url.contains("/auth/") && f.load(Ordering::SeqCst) {
            Some(webview_app())
        } else {
            None
        }
    }));
    assert_eq!(
        s.resolve_route(&intent("/auth/login")).profile,
        Profile::UntrustedRemote
    );
    flag.store(true, Ordering::SeqCst);
    assert_eq!(
        s.resolve_route(&intent("/auth/login")).source,
        RouteSource::WebviewApp
    );
}

#[test]
fn none_falls_through() {
    let s = session();
    s.register_handler(FnRouteHandler::new(|_, _| None));
    assert_eq!(
        s.resolve_route(&intent("/app/items")).profile,
        Profile::UntrustedRemote
    );
}

#[test]
fn multi_handler_fallthrough() {
    let s = session();
    s.register_handler(FnRouteHandler::new(|i, _| {
        if i.url.contains("/auth/") {
            Some(remote_fetch().with_profile(Profile::Auth))
        } else {
            None
        }
    }));
    s.register_handler(FnRouteHandler::new(|i, _| {
        if i.url.contains("/app/") {
            Some(webview_app())
        } else {
            None
        }
    }));
    assert_eq!(
        s.resolve_route(&intent("/app/items")).source,
        RouteSource::WebviewApp
    );
    assert_eq!(
        s.resolve_route(&intent("/auth/login")).profile,
        Profile::Auth
    );
    assert_eq!(
        s.resolve_route(&intent("/other/path")).profile,
        Profile::UntrustedRemote
    );
}

// ── Page identity ───────────────────────────────────────────────

#[test]
fn visit_counter_increments() {
    let s = session();
    let p1 = s.record_navigation("/app/home");
    let p2 = s.record_navigation("/app/items");
    assert_eq!(p1.visit_id, 0);
    assert_eq!(p2.visit_id, 1);
}

#[test]
fn active_page_tracks_current() {
    let s = session();
    let p1 = s.record_navigation("/app/home");
    assert_eq!(s.active_page_identity(), Some(p1));
}

#[test]
fn stale_page_guard_rejects_old() {
    let s = session();
    let p1 = s.record_navigation("/app/home");
    s.record_navigation("/app/items");
    assert!(!s.is_active_page(&p1));
}

// ── Connectivity ────────────────────────────────────────────────

#[test]
fn starts_online() {
    assert!(session().is_online());
}

#[test]
fn toggle_connectivity() {
    let s = session();
    // set_online returns the PREVIOUS state, not whether it changed
    assert!(s.set_online(false)); // was true -> returns true
    assert!(!s.is_online());
    assert!(!s.set_online(true)); // was false -> returns false
    assert!(s.is_online());
    assert!(s.set_online(false)); // was true -> returns true
}

#[test]
fn update_online_emits_event_only_on_change() {
    let s = session();
    let events = Arc::new(RwLock::new(Vec::new()));
    let e = events.clone();
    s.on_event(move |ev| {
        e.write().unwrap().push(ev.clone());
        true
    });

    assert!(s.update_online(false)); // online -> offline: fired
    assert!(!s.update_online(false)); // offline -> offline: no fire
    assert!(s.update_online(true)); // offline -> online: fired

    let fired = events.read().unwrap();
    assert_eq!(fired.len(), 2);
    assert_eq!(fired[0], SessionEvent::OnlineChanged(false));
    assert_eq!(fired[1], SessionEvent::OnlineChanged(true));
}

// ── Lifecycle events ────────────────────────────────────────────

#[test]
fn lifecycle_events_fire_to_listeners() {
    let s = session();
    let events = Arc::new(RwLock::new(Vec::new()));
    let e = events.clone();
    s.on_event(move |ev| {
        e.write().unwrap().push(ev.clone());
        true
    });

    s.on_suspend();
    s.on_resume();
    s.on_shutdown();

    let fired = events.read().unwrap();
    assert_eq!(fired.len(), 3);
    assert_eq!(fired[0], SessionEvent::Background);
    assert_eq!(fired[1], SessionEvent::Foreground);
    assert_eq!(fired[2], SessionEvent::Shutdown);
}

#[test]
fn listener_can_unsubscribe() {
    let s = session();
    let count = Arc::new(AtomicU64::new(0));
    let c = count.clone();
    s.on_event(move |_| {
        c.fetch_add(1, Ordering::SeqCst);
        false // unsubscribe after first event
    });

    s.on_suspend(); // fires -> count = 1, listener removed
    s.on_resume(); // fires -> no listener, count stays 1

    assert_eq!(count.load(Ordering::SeqCst), 1);
}

#[test]
fn multiple_listeners_fire_in_order() {
    let s = session();
    let order = Arc::new(RwLock::new(Vec::new()));
    let o1 = order.clone();
    let o2 = order.clone();
    s.on_event(move |_| {
        o1.write().unwrap().push(1);
        true
    });
    s.on_event(move |_| {
        o2.write().unwrap().push(2);
        true
    });

    s.on_suspend();
    assert_eq!(*order.read().unwrap(), vec![1, 2]);
}

#[test]
fn empty_listeners_does_not_panic() {
    let s = session();
    s.on_suspend(); // no listeners, should not panic
    s.on_resume();
    s.on_shutdown();
}

#[foundation_macros::platform_test]
fn platform_test_defaults_to_an_in_memory_session() {
    assert!(session.is_online());
    assert_eq!(session.visit_count(), 0);
}

#[foundation_macros::platform_test(docker = "ewe-platform-test-live-http")]
#[ignore = "start the named Docker service fixture"]
fn platform_test_reads_the_named_docker_service() {
    assert!(session.is_online());
    assert_eq!(docker.container, "ewe-platform-test-live-http");
    let body = docker
        .exec("wget -qO- http://127.0.0.1/host-test")
        .expect("read the service response inside the named container");
    assert_eq!(body, "platform test from Docker");
}

#[foundation_macros::platform_test(docker = "ewe-platform-test-live")]
#[ignore = "run with only the longer-name Docker service fixture started"]
#[should_panic(
    expected = "Platform test Docker container 'ewe-platform-test-live': Docker container 'ewe-platform-test-live' not found"
)]
fn platform_test_rejects_a_container_name_prefix_before_the_body() {
    panic!("the Docker test body ran after host setup failed");
}

#[foundation_macros::platform_test(headless)]
fn platform_test_runs_javascript_in_a_headless_page() {
    assert!(session.is_online());
    page.goto("data:text/html,<title>Platform host</title><output id=result></output>")
        .expect("load the fixture document in Chromium");
    page.eval("document.querySelector('#result').textContent = 6 * 7")
        .expect("run JavaScript in Chromium");
    assert_eq!(
        page.eval("document.title + ': ' + document.querySelector('#result').textContent")
            .expect("read the page result"),
        "Platform host: 42"
    );
}

#[test]
fn platform_test_rejects_an_unavailable_browser_before_the_body() {
    // Only the child process uses a file that the operating system cannot execute.
    let output =
        std::process::Command::new(std::env::current_exe().expect("Locate the test runner"))
            .args([
                "--exact",
                "platform_test_runs_javascript_in_a_headless_page",
                "--nocapture",
            ])
            .env(
                "PRIMAL_TEST_CHROMIUM_BIN",
                concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"),
            )
            .output()
            .expect("Run the browser test in a child process");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "The browser launch must fail");
    assert!(
        error.contains("Platform test headless Chromium launch:"),
        "{error}"
    );
}
