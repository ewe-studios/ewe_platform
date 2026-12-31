//! Deterministic clock, DNS resolver, network transport stubs, and async wait helpers.

use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::net::IpAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use async_trait::async_trait;
use foundation_ai_js_providers::{
    AbortToken, DnsResolver, HttpRequest, HttpResponse, NetworkTransport, StructuredError,
};
use foundation_compact::{Duration, Instant, SystemTime};
use foundation_context::{Clock, Ctx};

/// Deterministic manual clock injected into `foundation_context::Ctx`.
#[derive(Debug, Clone)]
pub struct ManualClock {
    origin: Instant,
    wall_origin: SystemTime,
    offset_ms: Arc<AtomicU64>,
}

impl ManualClock {
    /// Creates a manual clock starting at zero elapsed milliseconds (ms).
    #[must_use]
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
            wall_origin: SystemTime::now(),
            offset_ms: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Advances the manual clock by `delta_ms` milliseconds.
    pub fn advance_ms(&self, delta_ms: u64) {
        self.offset_ms.fetch_add(delta_ms, Ordering::SeqCst);
    }

    /// Builds a seeded `Ctx` backed by this manual clock.
    #[must_use]
    pub fn ctx(&self, seed: u64) -> Ctx {
        Ctx::with_seed(Arc::new(self.clone()), seed)
    }
}

impl Default for ManualClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Instant {
        self.origin + Duration::from_millis(self.offset_ms.load(Ordering::SeqCst))
    }

    fn elapsed(&self) -> Duration {
        Duration::from_millis(self.offset_ms.load(Ordering::SeqCst))
    }

    fn wall_now(&self) -> SystemTime {
        self.wall_origin + Duration::from_millis(self.offset_ms.load(Ordering::SeqCst))
    }
}

/// One-shot async notification gate used to coordinate concurrent steps without sleeping.
#[derive(Clone, Default)]
pub struct AsyncGate {
    inner: Arc<AsyncGateInner>,
}

#[derive(Default)]
struct AsyncGateInner {
    opened: AtomicBool,
    wakers: Mutex<Vec<Waker>>,
}

impl AsyncGate {
    /// Creates a closed async gate.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the gate and wakes all waiting tasks.
    pub fn open(&self) {
        if self.inner.opened.swap(true, Ordering::SeqCst) {
            return;
        }
        let wakers = {
            let mut guard = self
                .inner
                .wakers
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            std::mem::take(&mut *guard)
        };
        for waker in wakers {
            waker.wake();
        }
    }

    /// Returns `true` after `open` has been called.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.inner.opened.load(Ordering::SeqCst)
    }

    /// Returns a future that resolves when the gate opens.
    #[must_use]
    pub fn wait(&self) -> GateFuture {
        GateFuture { gate: self.clone() }
    }
}

/// Future resolved when its `AsyncGate` opens.
pub struct GateFuture {
    gate: AsyncGate,
}

impl Future for GateFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.gate.is_open() {
            return Poll::Ready(());
        }
        {
            let mut guard = self
                .gate
                .inner
                .wakers
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            guard.push(cx.waker().clone());
        }
        if self.gate.is_open() {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

type DnsRecordMap = BTreeMap<String, Result<Vec<IpAddr>, StructuredError>>;

/// Configurable Domain Name System (DNS) resolver stub for deterministic tests.
#[derive(Debug, Default, Clone)]
pub struct StubDnsResolver {
    records: Arc<Mutex<DnsRecordMap>>,
}

impl StubDnsResolver {
    /// Creates an empty DNS resolver stub.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Maps a lowercase hostname to a list of IP addresses.
    pub fn set_record(&self, host: &str, ips: Vec<IpAddr>) {
        let mut guard = self
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.insert(host.to_ascii_lowercase(), Ok(ips));
    }

    /// Clears all configured DNS records.
    pub fn clear(&self) {
        let mut guard = self
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.clear();
    }
}

#[async_trait]
impl DnsResolver for StubDnsResolver {
    async fn resolve(&self, host: &str, _port: u16) -> Result<Vec<IpAddr>, StructuredError> {
        let lower = host.to_ascii_lowercase();
        if let Ok(ip) = lower.parse::<IpAddr>() {
            return Ok(vec![ip]);
        }
        let guard = self
            .records
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(entry) = guard.get(&lower) {
            return entry.clone();
        }
        if lower == "localhost" {
            return Ok(vec![IpAddr::from([127, 0, 0, 1])]);
        }
        // Default public test IP (RFC 5737 TEST-NET-3) for declared test hosts.
        Ok(vec![IpAddr::from([93, 184, 216, 34])])
    }
}

/// Scripted action executed by `StubNetworkTransport`.
#[derive(Clone)]
pub enum StubTransportAction {
    /// Return a fixed Hypertext Transfer Protocol (HTTP) response.
    Respond(HttpResponse),
    /// Return a structured error (for example a network transport failure).
    Fail(StructuredError),
    /// Wait until `abort` fires, recording abort and returning a cancellation error.
    HangUntilAborted,
    /// Open `arrived`, wait for `release` or `abort`, then return `response`.
    WaitGateThenRespond {
        arrived: AsyncGate,
        release: AsyncGate,
        response: HttpResponse,
    },
}

/// Programmable HTTP transport stub recording every dispatched request.
#[derive(Clone, Default)]
pub struct StubNetworkTransport {
    requests: Arc<Mutex<Vec<HttpRequest>>>,
    queue: Arc<Mutex<VecDeque<StubTransportAction>>>,
    by_url: Arc<Mutex<BTreeMap<String, StubTransportAction>>>,
    aborted_count: Arc<AtomicUsize>,
}

impl StubNetworkTransport {
    /// Creates an empty transport stub.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Resets recorded requests, queued actions, and counters.
    pub fn reset(&self) {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.by_url
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.aborted_count.store(0, Ordering::SeqCst);
    }

    /// Pushes an action onto the FIFO response queue.
    pub fn push_action(&self, action: StubTransportAction) {
        self.queue
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push_back(action);
    }

    /// Registers a reusable action matched by exact URL.
    pub fn set_url_action(&self, url: impl Into<String>, action: StubTransportAction) {
        self.by_url
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(url.into(), action);
    }

    /// Returns a snapshot of all requests dispatched to this transport.
    #[must_use]
    pub fn recorded_requests(&self) -> Vec<HttpRequest> {
        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Returns how many in-flight requests observed an abort signal.
    #[must_use]
    pub fn aborted_count(&self) -> usize {
        self.aborted_count.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl NetworkTransport for StubNetworkTransport {
    async fn send(
        &self,
        request: HttpRequest,
        abort: AbortToken,
    ) -> Result<HttpResponse, StructuredError> {
        if abort.is_aborted() {
            self.aborted_count.fetch_add(1, Ordering::SeqCst);
            return Err(StructuredError::cancellation(
                "stub transport request aborted before send",
            ));
        }

        self.requests
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(request.clone());

        let action = {
            let mut q = self
                .queue
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            q.pop_front()
        }
        .or_else(|| {
            let map = self
                .by_url
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            map.get(&request.url).cloned()
        });

        match action {
            Some(StubTransportAction::Respond(resp)) => Ok(resp),
            Some(StubTransportAction::Fail(err)) => Err(err),
            Some(StubTransportAction::HangUntilAborted) => {
                abort.aborted().await;
                self.aborted_count.fetch_add(1, Ordering::SeqCst);
                Err(StructuredError::cancellation(
                    "stub transport aborted in-flight request",
                ))
            }
            Some(StubTransportAction::WaitGateThenRespond {
                arrived,
                release,
                response,
            }) => {
                arrived.open();
                let outcome = futures_lite::future::or(
                    async move {
                        release.wait().await;
                        Ok(response)
                    },
                    async move {
                        abort.aborted().await;
                        Err(())
                    },
                )
                .await;
                if let Ok(resp) = outcome {
                    Ok(resp)
                } else {
                    self.aborted_count.fetch_add(1, Ordering::SeqCst);
                    Err(StructuredError::cancellation(
                        "stub transport aborted while waiting on gate",
                    ))
                }
            }
            None => Ok(HttpResponse {
                status: 200,
                headers: vec![("content-type".to_string(), "application/json".to_string())],
                body: br#"{"ok":true}"#.to_vec(),
            }),
        }
    }
}

/// Yields cooperatively until `condition` returns `true` or `timeout` elapses.
pub async fn wait_until<F>(timeout: Duration, mut condition: F) -> bool
where
    F: FnMut() -> bool,
{
    let deadline = Instant::now() + timeout;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        futures_lite::future::yield_now().await;
        std::thread::yield_now();
    }
}
