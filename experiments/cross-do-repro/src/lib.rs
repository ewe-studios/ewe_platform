//! A minimal two-container Worker, to reproduce the local `TcpPortState` limit.
//!
//! Two Durable Objects, `DO_A` and `DO_B`, share one container class. The entry
//! calls both at the same time. Each answers `GET /?mode=direct|pool&port=N`:
//!
//! - `direct`: `container.get_tcp_port(port).fetch_request(...)` runs inside
//!   the Durable Object's own request.
//! - `pool`: the same future is sent to one shared valtron pool, and the
//!   request waits on a channel for its result. This is the shape of the
//!   sandbox Worker, which keeps `Ctx` and the pool in isolate-wide statics.
//!
//! In `wrangler dev --local`, both Durable Objects share one isolate. A pool
//! task for one object can be polled while the other object's request context
//! is active. If `direct` passes and `pool` fails with `TcpPortState`, the
//! shared executor is the cause.

use std::future::Future as _;
use std::sync::OnceLock;
use std::time::Duration;

use foundation_compact::SendWrapper;
use foundation_context::env::{Timer, TimerFuture};
use foundation_context::Ctx;
use foundation_core::valtron::{execute, from_future, initialize_pool, send, PoolGuard, StreamIteratorExt as _};
use worker::wasm_bindgen::{JsCast as _, JsValue};
use worker::*;

/// The one valtron pool of the isolate, as the sandbox Worker keeps it.
static POOL: OnceLock<PoolGuard> = OnceLock::new();

/// The effect bundle of the isolate, as the sandbox Worker keeps it.
static CTX: OnceLock<Ctx> = OnceLock::new();

/// Starts the pool and the effect bundle once.
fn ctx() -> Ctx {
    CTX.get_or_init(|| {
        POOL.get_or_init(|| initialize_pool(42, None));
        let ctx = Ctx::host();
        let env = foundation_core::env::wasm(&ctx)
            .expect("the effect environment of the Worker builds")
            .with_timer(std::sync::Arc::new(JsTimer) as std::sync::Arc<dyn Timer>);
        ctx.store(env);
        ctx
    })
    .clone()
}

/// The timer of the Worker: one JavaScript `setTimeout`.
struct JsTimer;

impl Timer for JsTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: foundation_compact::Instant) -> TimerFuture {
        let wait = deadline.saturating_duration_since(ctx.clock().now());
        Box::pin(SendWrapper::new(async move {
            let global = worker::js_sys::global();
            let promise = worker::js_sys::Promise::new(&mut |resolve, _reject| {
                let Some(set_timeout) = worker::js_sys::Reflect::get(
                    &global,
                    &JsValue::from_str("setTimeout"),
                )
                .ok()
                .and_then(|value| value.dyn_into::<worker::js_sys::Function>().ok())
                else {
                    let _ = resolve.call0(&JsValue::UNDEFINED);
                    return;
                };
                let millis = u32::try_from(wait.as_millis())
                    .unwrap_or(u32::MAX)
                    .min(u32::try_from(i32::MAX).unwrap_or(u32::MAX));
                let _ = set_timeout.call2(
                    &global,
                    &resolve,
                    &JsValue::from_f64(f64::from(millis)),
                );
            });
            let _ = worker::js_sys::futures::JsFuture::from(promise).await;
        }))
    }
}

/// Reads one query value, or the fallback.
fn query_value(url: &Url, key: &str, fallback: &str) -> String {
    url.query_pairs()
        .find(|(name, _)| name == key)
        .map_or_else(|| fallback.to_string(), |(_, value)| value.to_string())
}

/// Makes a `GET` request for the container's own HTTP server.
fn container_request() -> Result<Request> {
    let mut init = RequestInit::new();
    init.with_method(Method::Get);
    Request::new_with_init("http://container.local/", &init)
}

/// Reads the container of a Durable Object state.
fn container(state: &State) -> Result<Container> {
    state
        .container()
        .ok_or_else(|| Error::RustError("this object has no container".to_string()))
}

/// Starts the container and waits briefly for its HTTP server.
async fn started_container(state: &State) -> Result<Container> {
    let container = container(state)?;
    if !container.running() {
        container.start(None)?;
        Delay::from(Duration::from_secs(3)).await;
    }
    Ok(container)
}

/// One container Durable Object.
#[durable_object]
pub struct ReproDo {
    state: State,
    _env: Env,
}

impl DurableObject for ReproDo {
    fn new(state: State, env: Env) -> Self {
        Self { state, _env: env }
    }

    async fn fetch(&self, request: Request) -> Result<Response> {
        let url = request.url()?;
        let mode = query_value(&url, "mode", "direct");
        let port = query_value(&url, "port", "8080")
            .parse::<u16>()
            .unwrap_or(8080);

        if mode == "direct" {
            let container = started_container(&self.state).await?;
            let fetcher = container.get_tcp_port(port)?;
            let response = fetcher
                .fetch_request(container_request()?)
                .await
                .map_err(|error| Error::RustError(format!("direct fetch: {error}")))?;
            return Response::ok(format!("direct {}", response.status_code()));
        }

        if mode == "started" {
            ctx();
            let container = started_container(&self.state).await?;
            // The future owns the container and creates the TCP fetcher on its
            // first poll, so the kick poll below is the one that starts the
            // JavaScript request, under this object's request.
            let fetch = async move {
                let fetcher = container.get_tcp_port(port)?;
                fetcher.fetch_request(container_request()?).await
            };
            let mut future = Box::pin(fetch);
            // One kick poll in the owning request: the JavaScript request
            // starts here. The no-op waker drops the later wake; the shared
            // pool polls the same future again with its own waker.
            {
                let waker = std::task::Waker::noop();
                let mut poll_ctx = std::task::Context::from_waker(waker);
                let _ = future.as_mut().poll(&mut poll_ctx);
            }
            let (sender, receiver) = futures::channel::oneshot::channel();
            let task = SendWrapper::new(async move {
                let outcome = future
                    .await
                    .map(|response| response.status_code())
                    .map_err(|error| error.to_string());
                let _ = sender.send(outcome);
            });
            send(from_future(task))
                .map_err(|error| Error::RustError(format!("pool send: {error}")))?;
            return match receiver.await {
                Ok(Ok(status)) => Response::ok(format!("started {status}")),
                Ok(Err(error)) => Response::ok(format!("started error {error}")),
                Err(error) => Response::ok(format!("started dropped {error}")),
            };
        }

        if mode == "detached" {
            ctx();
            let container = started_container(&self.state).await?;
            // The fetcher is created under this object's request. The fetch
            // task runs on the shared pool, where another object's request can
            // drive it.
            let fetcher = container.get_tcp_port(port)?;
            let (sender, receiver) = futures::channel::oneshot::channel();
            let task = SendWrapper::new(async move {
                let outcome = fetcher
                    .fetch_request(container_request().expect("the container request"))
                    .await
                    .map(|response| response.status_code())
                    .map_err(|error| error.to_string());
                let _ = sender.send(outcome);
            });
            send(from_future(task))
                .map_err(|error| Error::RustError(format!("pool send: {error}")))?;
            return match receiver.await {
                Ok(Ok(status)) => Response::ok(format!("detached {status}")),
                Ok(Err(error)) => Response::ok(format!("detached error {error}")),
                Err(error) => Response::ok(format!("detached dropped {error}")),
            };
        }

        ctx();
        let container = started_container(&self.state).await?;
        let task = SendWrapper::new(async move {
            match container.get_tcp_port(port) {
                Ok(fetcher) => fetcher
                    .fetch_request(container_request().expect("the container request"))
                    .await
                    .map(|response| response.status_code())
                    .map_err(|error| error.to_string()),
                Err(error) => Err(error.to_string()),
            }
        });
        let stream =
            execute(from_future(task), None).map_err(|error| Error::RustError(format!("pool: {error}")))?;
        let outcome = stream
            .into_ready_future()
            .await
            .map(|(value, _rest)| value);
        match outcome {
            Some(Ok(status)) => Response::ok(format!("pool {status}")),
            Some(Err(error)) => Response::ok(format!("pool fetch error: {error}")),
            None => Response::ok("pool ended without a value".to_string()),
        }
    }
}

/// Calls one container Durable Object.
async fn call_do(env: &Env, binding: &str, name: &str, target: &str) -> Result<Response> {
    let namespace = env.durable_object(binding)?;
    let id = namespace.id_from_name(name)?;
    let stub = id.get_stub()?;
    let mut init = RequestInit::new();
    init.with_method(Method::Get);
    let request = Request::new_with_init(target, &init)?;
    stub.fetch_with_request(request).await
}

/// Calls both container Durable Objects at the same time.
#[event(fetch)]
async fn fetch(request: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = request.url()?;
    let mode = query_value(&url, "mode", "direct");
    let port = query_value(&url, "port", "8080");
    let (a_mode, b_mode) = match mode.as_str() {
        "mixed" => ("detached", "pool"),
        "started" => ("started", "pool"),
        _ => (mode.as_str(), mode.as_str()),
    };
    let a_target = format!("http://do.local/?mode={a_mode}&port={port}");
    let b_target = format!("http://do.local/?mode={b_mode}&port={port}");

    let (a, b) = futures::join!(
        call_do(&env, "DO_A", "a", &a_target),
        call_do(&env, "DO_B", "b", &b_target)
    );
    async fn describe(label: &str, result: Result<Response>) -> String {
        match result {
            Ok(mut response) => {
                let status = response.status_code();
                let body = response.text().await.unwrap_or_default();
                format!("{label} [{status}] {body}")
            }
            Err(error) => format!("{label} error {error}"),
        }
    }
    let (a, b) = futures::join!(describe("A", a), describe("B", b));
    Response::ok(format!("{a}; {b}"))
}
