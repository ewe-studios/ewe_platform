//! The per-call context model (Decision 04): [`RpcCtx`], [`RequestContext`],
//! [`CancelSignal`], and the extensions travel pathway.
//!
//! WHY: Every handler and client method receives a [`RpcCtx`] **by value**. It is
//! owned + cheaply-`Clone` (Arc-backed internals): a clone is a handful of
//! refcount bumps and `'static`, which is what lets streaming handlers return
//! `impl Stream + Send + 'static`. **Write = rebuild-and-move, read = share** —
//! after construction the shared parts are immutable; a layer that changes
//! something calls a `with_*` method (copy-on-write) and passes the new `RpcCtx`
//! forward, so two clones can never silently diverge on shared state. The only
//! cross-clone mutable object is the [`CancelSignal`].
//!
//! WHAT: [`StreamType`], [`IdempotencyLevel`], [`Spec`], [`Peer`],
//! [`RequestContext`], [`RpcCtx`], and [`CancelSignal`].
//!
//! **Extensions travel pathway (Decision 04):** HTTP middleware `&mut`-inserts on
//! the owned `SimpleIncomingRequest`; dispatch **moves** the map into
//! `RequestContext` (`take()`); post-construction writers use COW
//! `with_extension` — visibility is **downstream-only** (a layer holding an
//! earlier clone never sees a later insert), because each `RpcCtx` clone owns its
//! own extensions map (the `Arc`-valued entries are shared, the map is not).

mod cancel;

pub use cancel::CancelSignal;

use std::sync::Arc;
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::Clock;
use foundation_http::shared::context::Ctx;
use foundation_netio::netcap::ConnectionContext;
use foundation_netio::shared::http::{Extensions, SimpleHeader, SimpleHeaders};

/// The RPC's streaming shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StreamType {
    /// One request, one response.
    Unary,
    /// A stream of requests, one response.
    ClientStream,
    /// One request, a stream of responses.
    ServerStream,
    /// Bidirectional streams.
    BidiStream,
}

/// How safe a procedure is to replay (drives HTTP GET eligibility / retries).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdempotencyLevel {
    /// Unknown — assume side effects.
    Unknown,
    /// No side effects — safe for HTTP GET.
    NoSideEffects,
    /// Idempotent — safe to retry.
    Idempotent,
}

/// Static description of a procedure.
#[derive(Debug, Clone)]
pub struct Spec {
    /// The RPC's streaming shape.
    pub stream_type: StreamType,
    /// Fully-qualified procedure, e.g. `"connectrpc.greet.v1.GreetService/Greet"`.
    pub procedure: String,
    /// True on the client side, false on the handler side.
    pub is_client: bool,
    /// Replay safety.
    pub idempotency: IdempotencyLevel,
}

impl Spec {
    /// An empty spec for a base/background context.
    #[must_use]
    pub fn empty(is_client: bool) -> Self {
        Self {
            stream_type: StreamType::Unary,
            procedure: String::new(),
            is_client,
            idempotency: IdempotencyLevel::Unknown,
        }
    }
}

/// The remote peer of a call.
#[derive(Debug, Clone)]
pub struct Peer {
    /// Remote address (`IP:port` on the server, `host:port` on the client).
    pub addr: String,
    /// Protocol name: `"connect"`, `"grpc"`, `"grpc-web"`.
    pub protocol: String,
}

impl Peer {
    /// An empty peer for a base/background context.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            addr: String::new(),
            protocol: String::new(),
        }
    }
}

/// Per-RPC state (owned, itself cheap-`Clone` with Arc'd internals). The shared
/// parts are immutable after construction; the only cross-clone mutable object
/// is the [`CancelSignal`].
#[derive(Clone)]
pub struct RequestContext {
    /// The procedure spec.
    pub spec: Arc<Spec>,
    /// The remote peer.
    pub peer: Arc<Peer>,
    /// Request headers.
    pub headers: Arc<SimpleHeaders>,
    /// Absolute deadline, if any (Copy).
    pub deadline: Option<Instant>,
    /// Type-map for untyped user/middleware data — Arc-valued, itself cheap-Clone
    /// (Decision 12 §13); each `RpcCtx` clone owns its own map.
    pub extensions: Extensions,
    /// Connection-scoped metadata (peer, TLS, ALPN, …) shared across the
    /// connection's requests (Decision 04 Q13 / Decision 12 §13).
    pub connection: Arc<ConnectionContext>,
    cancel: CancelSignal,
    /// The context whose clock measures the deadline and the remaining timeout.
    pub ctx: Ctx,
}

impl RequestContext {
    /// An empty per-call state (base/background context).
    #[must_use]
    pub fn empty(is_client: bool, ctx: Ctx) -> Self {
        Self {
            spec: Arc::new(Spec::empty(is_client)),
            peer: Arc::new(Peer::empty()),
            headers: Arc::new(SimpleHeaders::new()),
            deadline: None,
            extensions: Extensions::new(),
            connection: Arc::new(ConnectionContext::default()),
            cancel: CancelSignal::new(),
            ctx,
        }
    }

    /// Assemble a per-call state from the parts the dispatcher resolved
    /// (Decision 08 dispatch flow / Decision 04 extensions travel pathway: the
    /// extensions map is **moved** in from the owned request). The transport holds
    /// a clone of `cancel` and fires it on RST/close/deadline.
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn for_dispatch(
        spec: Spec,
        peer: Peer,
        headers: SimpleHeaders,
        deadline: Option<Instant>,
        extensions: Extensions,
        connection: Arc<ConnectionContext>,
        cancel: CancelSignal,
        ctx: Ctx,
    ) -> Self {
        Self {
            spec: Arc::new(spec),
            peer: Arc::new(peer),
            headers: Arc::new(headers),
            deadline,
            extensions,
            connection,
            cancel,
            ctx,
        }
    }

    /// Whether the call has been canceled (sync poll — escape hatch).
    #[must_use]
    pub fn is_canceled(&self) -> bool {
        self.cancel.is_canceled()
    }

    /// Resolve once the call is canceled (race against unrelated work in `select!`).
    pub async fn cancelled(&self) {
        self.cancel.cancelled().await;
    }

    /// Time left until the deadline, if one is set.
    #[must_use]
    pub fn remaining_timeout(&self) -> Option<Duration> {
        self.deadline
            .map(|d| d.saturating_duration_since(self.ctx.clock().now()))
    }

    /// The call's cancel signal — the transport holds a clone and fires it on
    /// RST/close/deadline.
    #[must_use]
    pub fn cancel_signal(&self) -> &CancelSignal {
        &self.cancel
    }
}

/// The context parameter every handler and client method receives, **by value,
/// in all four RPC kinds** (Decision 04). Owned + cheap-`Clone`.
#[derive(Clone)]
pub struct RpcCtx {
    /// App-scoped shared dependencies (DB pools, config, caches, …) and the
    /// injected clock and RNG — the same context the HTTP layer hands `Serve`
    /// handlers.
    pub ctx: Ctx,
    /// Per-RPC state.
    pub request: RequestContext,
}

impl RpcCtx {
    /// Client-side base context: app deps only, empty per-call state.
    #[must_use]
    pub fn client(ctx: Ctx) -> RpcCtx {
        let request = RequestContext::empty(true, ctx.clone());
        RpcCtx { ctx, request }
    }

    /// Server-side base context: app deps and injected clock/RNG with empty per-call state.
    #[must_use]
    pub fn server(ctx: Ctx) -> RpcCtx {
        let request = RequestContext::empty(false, ctx.clone());
        RpcCtx { ctx, request }
    }

    /// Empty-context base — tests, CLIs, wasm entry points.
    ///
    /// This is a host entry point. It calls `foundation_core::env::host()`, so
    /// the context uses the real clock and the effects of the target. Library
    /// code must call [`RpcCtx::client`] with the [`Ctx`] it was given.
    ///
    /// # Panics
    /// Panics when the host effect environment cannot be built.
    #[must_use]
    pub fn background() -> RpcCtx {
        let ctx = foundation_core::env::host();
        let request = RequestContext::empty(false, ctx.clone());
        RpcCtx { ctx, request }
    }

    /// The engine clock carried by this call context.
    #[must_use]
    pub fn clock(&self) -> Arc<dyn Clock> {
        self.ctx.clock()
    }

    // ── COW derivations: rebuild-and-move; the original is untouched ──

    /// Return a new `RpcCtx` with the given deadline (`now + d`). The original is
    /// unchanged; downstream layers receive the new context.
    #[must_use]
    pub fn with_deadline(mut self, d: Duration) -> RpcCtx {
        self.request.deadline = Some(self.ctx.clock().now() + d);
        self
    }

    /// Return a new `RpcCtx` with an extension inserted. Visibility is
    /// **downstream-only**: a layer holding an earlier clone does not see it,
    /// because each `RpcCtx` clone owns its own extensions map.
    #[must_use]
    pub fn with_extension<T: Send + Sync + 'static>(mut self, v: T) -> RpcCtx {
        self.request.extensions.insert(v);
        self
    }

    /// Return a new `RpcCtx` with a request header appended (copy-on-write).
    #[must_use]
    pub fn with_header(
        mut self,
        key: impl Into<SimpleHeader>,
        value: impl Into<String>,
    ) -> RpcCtx {
        let mut headers = (*self.request.headers).clone();
        headers.entry(key.into()).or_default().push(value.into());
        self.request.headers = Arc::new(headers);
        self
    }

    /// Return a new `RpcCtx` with the cancel signal replaced — detach
    /// (`CancelSignal::new()`) or opt-in link (`CancelSignal::linked(&parent)`).
    /// Plain `clone()` always **shares** the current signal.
    #[must_use]
    pub fn with_cancellation(mut self, signal: CancelSignal) -> RpcCtx {
        self.request.cancel = signal;
        self
    }

    // ── Delegates for the common surface ──

    /// The procedure spec.
    #[must_use]
    pub fn spec(&self) -> &Spec {
        &self.request.spec
    }

    /// The remote peer.
    #[must_use]
    pub fn peer(&self) -> &Peer {
        &self.request.peer
    }

    /// Read an extension by type.
    #[must_use]
    pub fn extension<T: 'static>(&self) -> Option<&T> {
        self.request.extensions.get::<T>()
    }

    /// Whether the call has been canceled (sync poll).
    #[must_use]
    pub fn is_canceled(&self) -> bool {
        self.request.is_canceled()
    }

    /// Resolve once the call is canceled.
    pub async fn cancelled(&self) {
        self.request.cancelled().await;
    }

    /// Time left until the deadline, if any.
    #[must_use]
    pub fn remaining_timeout(&self) -> Option<Duration> {
        self.request.remaining_timeout()
    }

    /// The call's cancel signal.
    #[must_use]
    pub fn cancel_signal(&self) -> &CancelSignal {
        self.request.cancel_signal()
    }
}

impl core::fmt::Debug for RpcCtx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("RpcCtx")
            .field("spec", &self.request.spec)
            .field("peer", &self.request.peer)
            .field("deadline", &self.request.deadline)
            .field("canceled", &self.request.is_canceled())
            .finish_non_exhaustive()
    }
}
