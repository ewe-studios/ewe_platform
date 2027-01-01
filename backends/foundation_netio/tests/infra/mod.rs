//! Shared test infrastructure and stubs for Story 06 (`otel_and_netio`).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use foundation_compact::{Instant, SystemTime};
use foundation_context::env::{Env, Timer, TimerFuture};
use foundation_context::{Clock, Ctx};
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient,
};
use foundation_netio::shared::client::request::PreparedRequest;
use foundation_netio::shared::client::request_task::HttpExchangeClientTask;
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse,
    Status,
};

/// One recorded HTTP request observed by [`StubHttpClient`].
#[derive(Clone, Debug)]
pub struct RecordedRequest {
    /// Request HTTP method.
    pub method: SimpleMethod,
    /// Request URL string.
    pub url: String,
    /// Flattened `(name, value)` headers.
    pub headers: Vec<(String, String)>,
}

impl RecordedRequest {
    /// Look up the first header matching `name` (case-insensitive).
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// Programmed response outcome for [`StubHttpClient`].
pub enum StubOutcome {
    /// Return a status, headers, and body bytes.
    Response {
        status: Status,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    },
    /// Return a transport error.
    Error(HttpClientError),
}

/// Programmable [`HttpClient`] stub that records every outgoing request.
#[derive(Default)]
pub struct StubHttpClient {
    recorded: Mutex<Vec<RecordedRequest>>,
    outcomes: Mutex<VecDeque<StubOutcome>>,
}

impl StubHttpClient {
    /// Create an empty stub client.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueue a response outcome.
    pub fn push_response(
        &self,
        status: Status,
        headers: Vec<(&str, &str)>,
        body: impl Into<Vec<u8>>,
    ) {
        self.outcomes
            .lock()
            .expect("outcomes lock poisoned")
            .push_back(StubOutcome::Response {
                status,
                headers: headers
                    .into_iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
                body: body.into(),
            });
    }

    /// Enqueue a transport error outcome.
    pub fn push_error(&self, err: HttpClientError) {
        self.outcomes
            .lock()
            .expect("outcomes lock poisoned")
            .push_back(StubOutcome::Error(err));
    }

    /// Return all recorded outgoing requests.
    #[must_use]
    pub fn recorded(&self) -> Vec<RecordedRequest> {
        self.recorded
            .lock()
            .expect("recorded lock poisoned")
            .clone()
    }
}

#[async_trait::async_trait]
impl HttpClient for StubHttpClient {
    async fn send_async(
        &self,
        req: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        let mut flat_headers = Vec::new();
        for (k, vals) in &req.headers {
            let name = k.to_string();
            for v in vals {
                flat_headers.push((name.clone(), v.clone()));
            }
        }
        self.recorded
            .lock()
            .expect("recorded lock poisoned")
            .push(RecordedRequest {
                method: req.method,
                url: req.url.to_string(),
                headers: flat_headers,
            });

        let outcome = self
            .outcomes
            .lock()
            .expect("outcomes lock poisoned")
            .pop_front()
            .unwrap_or(StubOutcome::Response {
                status: Status::OK,
                headers: Vec::new(),
                body: Vec::new(),
            });

        match outcome {
            StubOutcome::Response {
                status,
                headers,
                body,
            } => {
                let mut map = SimpleHeaders::new();
                for (k, v) in headers {
                    map.entry(SimpleHeader::custom(&k)).or_default().push(v);
                }
                Ok(SimpleResponse::new(status, map, SendSafeBody::Bytes(body)))
            }
            StubOutcome::Error(err) => Err(err),
        }
    }

    async fn send_sse_async(
        &self,
        _req: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send(&self, req: PreparedRequest) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        futures_lite::future::block_on(self.send_async(req))
    }

    fn send_sse(&self, _req: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn open_exchange(&self, _req: PreparedRequest) -> HttpExchangeClientTask {
        unimplemented!("StubHttpClient does not implement open_exchange")
    }
}

/// Deterministic clock with a fixed controllable monotonic and wall time.
#[derive(Debug)]
pub struct FixedWallClock {
    fixed_instant: Instant,
    wall: SystemTime,
}

impl FixedWallClock {
    /// Create a clock anchored at `unix_secs` since the Unix epoch.
    #[must_use]
    pub fn at_unix_secs(unix_secs: u64) -> Self {
        Self {
            fixed_instant: Instant::now(),
            wall: SystemTime::UNIX_EPOCH + Duration::from_secs(unix_secs),
        }
    }
}

impl Clock for FixedWallClock {
    fn now(&self) -> Instant {
        self.fixed_instant
    }

    fn elapsed(&self) -> Duration {
        Duration::ZERO
    }

    fn wall_now(&self) -> SystemTime {
        self.wall
    }
}

/// Instant-resolving timer that records every requested sleep duration.
#[derive(Default)]
pub struct RecordingTimer {
    sleeps: Mutex<Vec<Duration>>,
}

impl RecordingTimer {
    /// Create a new recording timer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Return all recorded sleep durations.
    #[must_use]
    pub fn sleeps(&self) -> Vec<Duration> {
        self.sleeps.lock().expect("sleeps lock poisoned").clone()
    }
}

impl Timer for RecordingTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: Instant) -> TimerFuture {
        let now = ctx.clock().now();
        let dur = deadline.saturating_duration_since(now);
        self.sleeps
            .lock()
            .expect("sleeps lock poisoned")
            .push(dur);
        Box::pin(async {})
    }
}

/// Build a seeded [`Ctx`] with a [`FixedWallClock`] and [`RecordingTimer`].
#[must_use]
pub fn test_ctx_with_timer(seed: u64, unix_secs: u64) -> (Ctx, Arc<RecordingTimer>) {
    let clock = Arc::new(FixedWallClock::at_unix_secs(unix_secs));
    let ctx = Ctx::with_seed(clock, seed);
    let timer = Arc::new(RecordingTimer::new());
    let env = ctx.env().expect("seeded ctx has default Env");
    let updated: Env = (*env).clone().with_timer(Arc::clone(&timer) as Arc<dyn Timer>);
    ctx.store(updated);
    (ctx, timer)
}
