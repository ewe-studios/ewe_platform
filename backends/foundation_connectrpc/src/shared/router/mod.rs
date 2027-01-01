//! Router, registration, and multi-protocol dispatch (Decision 08).
//!
//! WHY: The server spine. One [`Router`] holds every procedure keyed by its
//! full leading-slash path (R1) and serves all three protocols (Connect, gRPC,
//! gRPC-Web) from a **single** `foundation_http` prefix route — protocol is
//! detected per request from `Content-Type`, never per registration. Type
//! erasure at the byte boundary (see [`erased`]) keeps the map generic-free.
//!
//! WHAT: [`Router`] + its four registration methods (`unary`/`server_stream`/
//! `client_stream`/`bidi_stream`), [`HandlerOptions`], the [`ProcedureMeta`]
//! dispatch view, and [`ConnectRpcHandler`] (the frozen prefix route — see
//! [`dispatch`]). Generated code (Decision 10) calls the registration methods.
//!
//! HOW: registration builds the innermost erased func, composes the interceptor
//! chain (global ++ per-procedure) around it **once**, and freezes it into a
//! [`HandlerEntry`]. [`Router::into_handler`] consumes the router (Q10 — no
//! post-build mutation).

pub(crate) mod dispatch;
pub(crate) mod erased;
pub mod ws;

use std::future::Future;
use std::sync::Arc;

use foundation_netio::shared::http::SimpleHeaders;
use std::any::Any;
use std::collections::HashMap;

use crate::shared::codec::ProcedureCodecs;
use crate::shared::compression::{CompressionRegistry, Compressor, SizeLimits};
use crate::shared::context::{IdempotencyLevel, RpcCtx, Spec, StreamType};
use crate::shared::error::{ConnectError, ConnectResult};
use crate::shared::interceptor::{
    Interceptor, InterceptorChain, RecoverInterceptor, StreamingHandlerFunc, UnaryFunc,
};
use crate::shared::message::{Request, Response};
use crate::shared::protocol::{
    connect::ConnectHandler, grpc::GrpcHandler, grpc_web::GrpcWebHandler, ProtocolHandler,
};
use crate::shared::transport::{FrameMiddleware, TypedMiddleware, DEFAULT_PIPE_DEPTH};

use erased::{
    bidi_stream_handler, client_stream_handler, codec_meta, server_stream_handler, unary_handler,
    ErasedStreamHandler, ErasedUnaryHandler, StreamHandlerImpl, UnaryHandlerImpl,
};

pub use dispatch::{
    extract_path, in_memory_body, CallHooks, CollectingSink, ConnectRpcHandler, DeadlineTimer,
    RequestBody, ResponseSink,
};
pub(crate) use erased::ProcedureMeta;
pub use erased::RequestStream;

/// Per-procedure (and global) handler configuration (Decision 08 §`HandlerOptions`).
/// Codecs are **not** here — they are installed only through the registration
/// `ProcedureCodecs` parameter (Decision 02); the client picks per request.
pub struct HandlerOptions {
    /// Seam interceptors (bytes + metadata), composed closest to the handler.
    pub interceptors: Vec<Arc<dyn Interceptor>>,
    /// Per-procedure frame middlewares (encoded bytes + headers).
    pub frame_middlewares: Vec<Arc<dyn FrameMiddleware>>,
    /// Per-procedure compression registry (overrides the router's global one).
    pub compression: Option<CompressionRegistry>,
    /// Read/send/compress size policy (reads default to 4 MiB per message; see
    /// [`SizeLimits`]).
    pub limits: SizeLimits,
    /// Replay safety (drives GET eligibility).
    pub idempotency: IdempotencyLevel,
    /// Require `Connect-Protocol-Version: 1` on unary POST (Decision 05 P7).
    pub require_connect_protocol_header: bool,
    /// Seam pipe depth (Decision 11; default [`DEFAULT_PIPE_DEPTH`]).
    pub pipe_depth: usize,
}

impl Default for HandlerOptions {
    fn default() -> Self {
        Self {
            interceptors: Vec::new(),
            frame_middlewares: Vec::new(),
            compression: None,
            limits: SizeLimits::default(),
            idempotency: IdempotencyLevel::Unknown,
            require_connect_protocol_header: false,
            pipe_depth: DEFAULT_PIPE_DEPTH,
        }
    }
}

impl HandlerOptions {
    /// New options with framework defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replace the interceptor list.
    #[must_use]
    pub fn with_interceptors(mut self, interceptors: Vec<Arc<dyn Interceptor>>) -> Self {
        self.interceptors = interceptors;
        self
    }

    /// Add one per-procedure frame middleware.
    #[must_use]
    pub fn with_frame_middleware(mut self, middleware: Arc<dyn FrameMiddleware>) -> Self {
        self.frame_middlewares.push(middleware);
        self
    }

    /// Replace the per-procedure frame middleware list.
    #[must_use]
    pub fn with_frame_middlewares(mut self, middlewares: Vec<Arc<dyn FrameMiddleware>>) -> Self {
        self.frame_middlewares = middlewares;
        self
    }

    /// Set the max decompressed request message size (`0` = unlimited;
    /// default 4 MiB, see [`SizeLimits`]).
    #[must_use]
    pub fn with_read_max_bytes(mut self, n: usize) -> Self {
        self.limits.read_max_bytes = n;
        self
    }

    /// Set the max (post-compression) response size (`0` = unlimited).
    #[must_use]
    pub fn with_send_max_bytes(mut self, n: usize) -> Self {
        self.limits.send_max_bytes = n;
        self
    }

    /// Set the procedure's replay safety.
    #[must_use]
    pub fn with_idempotency(mut self, level: IdempotencyLevel) -> Self {
        self.idempotency = level;
        self
    }

    /// Require the `Connect-Protocol-Version` header on unary POST (P7).
    #[must_use]
    pub fn with_require_connect_protocol_header(mut self, required: bool) -> Self {
        self.require_connect_protocol_header = required;
        self
    }

    /// Register a compressor on this procedure's registry (creating it, seeded
    /// with gzip, if absent).
    #[must_use]
    pub fn with_compression(mut self, _name: &str, compressor: Arc<dyn Compressor>) -> Self {
        let mut registry = self.compression.take().unwrap_or_default();
        registry.register(compressor);
        self.compression = Some(registry);
        self
    }

    /// Set the seam pipe depth (Decision 11; default 4).
    #[must_use]
    pub fn with_pipe_depth(mut self, n: usize) -> Self {
        self.pipe_depth = n;
        self
    }

    /// Install a panic-recovery interceptor (Decision 08 R? / Decision 04 RS4):
    /// the handler runs under `catch_unwind`; on panic `handler` maps the payload
    /// to a [`ConnectError`].
    #[must_use]
    pub fn with_recover<F>(mut self, handler: F) -> Self
    where
        F: Fn(&RpcCtx, &Spec, &SimpleHeaders, Box<dyn Any + Send>) -> ConnectError
            + Clone
            + Send
            + Sync
            + 'static,
    {
        self.interceptors
            .push(Arc::new(RecoverInterceptor::new(handler)));
        self
    }
}

/// Which streaming shape an entry drives (the erased handler is byte-level; the
/// `Spec`'s `StreamType` selects the dispatch/validation path).
pub(crate) enum HandlerKind {
    Unary(Arc<dyn ErasedUnaryHandler>),
    ServerStream(Arc<dyn ErasedStreamHandler>),
    ClientStream(Arc<dyn ErasedStreamHandler>),
    BidiStream(Arc<dyn ErasedStreamHandler>),
}

/// One registered procedure (Decision 08).
pub(crate) struct HandlerEntry {
    pub(crate) spec: Spec,
    pub(crate) handler: HandlerKind,
    pub(crate) options: HandlerOptions,
    pub(crate) protocol_handlers: Vec<Box<dyn ProtocolHandler>>,
    pub(crate) codec_meta: Arc<dyn ProcedureMeta>,
}

/// Path-keyed multi-protocol router (Decision 08). Holds no codec state — each
/// procedure's [`ProcedureCodecs`] table lives inside its erased wrapper.
pub struct Router {
    handlers: HashMap<String, HandlerEntry>,
    compression: Arc<CompressionRegistry>,
    global_options: Vec<Arc<dyn Interceptor>>,
    global_frame_middlewares: Vec<Arc<dyn FrameMiddleware>>,
    mcp_scope: foundation_mcp::McpServiceScope,
}

impl Default for Router {
    fn default() -> Self {
        Self::new()
    }
}

impl Router {
    /// A router with the default compression registry (gzip) and no global
    /// interceptors.
    #[must_use]
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            compression: Arc::new(CompressionRegistry::new()),
            global_options: Vec::new(),
            global_frame_middlewares: Vec::new(),
            mcp_scope: foundation_mcp::McpServiceScope::new(
                foundation_mcp::McpScopeConfig::default(),
            ),
        }
    }

    /// Returns a read-only reference to the embedded Model Context Protocol (MCP) scope.
    #[must_use]
    pub fn mcp_scope(&self) -> &foundation_mcp::McpServiceScope {
        &self.mcp_scope
    }

    /// Returns a mutable reference to the embedded Model Context Protocol (MCP) scope.
    pub fn mcp_scope_mut(&mut self) -> &mut foundation_mcp::McpServiceScope {
        &mut self.mcp_scope
    }

    /// Consumes the router and returns its embedded Model Context Protocol (MCP) scope.
    #[must_use]
    pub fn into_mcp_scope(self) -> foundation_mcp::McpServiceScope {
        self.mcp_scope
    }

    /// Registers one [`McpTool`](foundation_mcp::McpTool) on this router's MCP scope.
    ///
    /// # Errors
    /// Returns [`foundation_mcp::McpError`] when the tool schema is invalid or duplicated.
    pub fn register_mcp_tool(
        &mut self,
        tool: Arc<dyn foundation_mcp::McpTool>,
    ) -> foundation_mcp::McpResult<&mut Self> {
        self.mcp_scope.register_tool(tool)?;
        Ok(self)
    }

    /// Registers one MCP tool during macro-generated service registration, logging any error.
    #[doc(hidden)]
    pub fn register_mcp_tool_best_effort(&mut self, tool: Arc<dyn foundation_mcp::McpTool>) {
        if let Err(err) = self.mcp_scope.register_tool(tool) {
            tracing::warn!(
                error = %err,
                "failed to auto-register ConnectRPC MCP tool"
            );
        }
    }

    /// Override the shared compression registry all procedures inherit.
    #[must_use]
    pub fn with_compression(mut self, compression: Arc<CompressionRegistry>) -> Self {
        self.compression = compression;
        self
    }

    /// Install interceptors that wrap **every** procedure (composed outside the
    /// per-procedure ones).
    #[must_use]
    pub fn with_global_interceptors(mut self, interceptors: Vec<Arc<dyn Interceptor>>) -> Self {
        self.global_options = interceptors;
        self
    }

    /// Add one frame middleware that runs on **every** procedure.
    #[must_use]
    pub fn with_frame_middleware(mut self, middleware: Arc<dyn FrameMiddleware>) -> Self {
        self.global_frame_middlewares.push(middleware);
        self
    }

    /// Register a unary procedure (Decision 04 unary shape).
    ///
    /// `procedure` is the full `/package.Service/Method` path (R1, leading slash).
    pub fn unary<Req, Res, F, Fut>(
        &mut self,
        procedure: &str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) where
        Req: Send + 'static,
        Res: Send + 'static,
        F: Fn(RpcCtx, Request<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<Response<Res>>> + Send + 'static,
    {
        self.procedure_unary(procedure, codecs, handler, options)
            .register();
    }

    /// Start registering a unary procedure with typed and frame middleware builders.
    #[must_use]
    pub fn procedure_unary<'a, Req, Res, F, Fut>(
        &'a mut self,
        procedure: &'a str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) -> UnaryProcedureBuilder<'a, Req, Res, F>
    where
        Req: Send + 'static,
        Res: Send + 'static,
        F: Fn(RpcCtx, Request<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<Response<Res>>> + Send + 'static,
    {
        UnaryProcedureBuilder {
            router: self,
            procedure,
            codecs,
            handler,
            options,
            typed_req_mw: Vec::new(),
            typed_res_mw: Vec::new(),
        }
    }

    /// Register a server-streaming procedure (one request, a `Stream` of responses).
    pub fn server_stream<Req, Res, S, F, Fut>(
        &mut self,
        procedure: &str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) where
        Req: Send + 'static,
        Res: Send + 'static,
        S: futures::Stream<Item = ConnectResult<Res>> + Send + 'static,
        F: Fn(RpcCtx, Request<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<S>> + Send + 'static,
    {
        self.procedure_server_stream(procedure, codecs, handler, options)
            .register();
    }

    /// Start registering a server-streaming procedure with typed and frame middleware builders.
    #[must_use]
    pub fn procedure_server_stream<'a, Req, Res, S, F, Fut>(
        &'a mut self,
        procedure: &'a str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) -> ServerStreamProcedureBuilder<'a, Req, Res, S, F>
    where
        Req: Send + 'static,
        Res: Send + 'static,
        S: futures::Stream<Item = ConnectResult<Res>> + Send + 'static,
        F: Fn(RpcCtx, Request<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<S>> + Send + 'static,
    {
        ServerStreamProcedureBuilder {
            router: self,
            procedure,
            codecs,
            handler,
            options,
            typed_req_mw: Vec::new(),
            typed_res_mw: Vec::new(),
            _stream: std::marker::PhantomData,
        }
    }

    /// Register a client-streaming procedure (a `Stream` of requests, one response).
    pub fn client_stream<Req, Res, F, Fut>(
        &mut self,
        procedure: &str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) where
        Req: Send + 'static,
        Res: Send + 'static,
        F: Fn(RpcCtx, RequestStream<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<Response<Res>>> + Send + 'static,
    {
        self.procedure_client_stream(procedure, codecs, handler, options)
            .register();
    }

    /// Start registering a client-streaming procedure with typed and frame middleware builders.
    #[must_use]
    pub fn procedure_client_stream<'a, Req, Res, F, Fut>(
        &'a mut self,
        procedure: &'a str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) -> ClientStreamProcedureBuilder<'a, Req, Res, F>
    where
        Req: Send + 'static,
        Res: Send + 'static,
        F: Fn(RpcCtx, RequestStream<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<Response<Res>>> + Send + 'static,
    {
        ClientStreamProcedureBuilder {
            router: self,
            procedure,
            codecs,
            handler,
            options,
            typed_req_mw: Vec::new(),
            typed_res_mw: Vec::new(),
        }
    }

    /// Register a bidi-streaming procedure (a `Stream` in, a `Stream` out).
    pub fn bidi_stream<Req, Res, S, F, Fut>(
        &mut self,
        procedure: &str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) where
        Req: Send + 'static,
        Res: Send + 'static,
        S: futures::Stream<Item = ConnectResult<Res>> + Send + 'static,
        F: Fn(RpcCtx, RequestStream<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<S>> + Send + 'static,
    {
        self.procedure_bidi_stream(procedure, codecs, handler, options)
            .register();
    }

    /// Start registering a bidi-streaming procedure with typed and frame middleware builders.
    #[must_use]
    pub fn procedure_bidi_stream<'a, Req, Res, S, F, Fut>(
        &'a mut self,
        procedure: &'a str,
        codecs: ProcedureCodecs<Req, Res>,
        handler: F,
        options: HandlerOptions,
    ) -> BidiStreamProcedureBuilder<'a, Req, Res, S, F>
    where
        Req: Send + 'static,
        Res: Send + 'static,
        S: futures::Stream<Item = ConnectResult<Res>> + Send + 'static,
        F: Fn(RpcCtx, RequestStream<Req>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ConnectResult<S>> + Send + 'static,
    {
        BidiStreamProcedureBuilder {
            router: self,
            procedure,
            codecs,
            handler,
            options,
            typed_req_mw: Vec::new(),
            typed_res_mw: Vec::new(),
            _stream: std::marker::PhantomData,
        }
    }

    /// Consume the router, producing the frozen `foundation_http` prefix handler
    /// (Q10 — no post-build mutation).
    #[must_use]
    pub fn into_handler(self) -> ConnectRpcHandler {
        ConnectRpcHandler::new(self)
    }

    /// Number of registered procedures.
    #[must_use]
    pub fn len(&self) -> usize {
        self.handlers.len()
    }

    /// Whether no procedure is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.handlers.is_empty()
    }

    // ── internals ──

    pub(crate) fn lookup(&self, path: &str) -> Option<&HandlerEntry> {
        self.handlers.get(path)
    }

    pub(crate) fn global_compression(&self) -> &Arc<CompressionRegistry> {
        &self.compression
    }

    fn compose_unary(&self, options: &HandlerOptions, inner: UnaryFunc) -> UnaryFunc {
        InterceptorChain::new(self.merged_interceptors(options)).wrap_unary(inner)
    }

    fn compose_streaming(
        &self,
        options: &HandlerOptions,
        inner: StreamingHandlerFunc,
    ) -> StreamingHandlerFunc {
        InterceptorChain::new(self.merged_interceptors(options)).wrap_streaming_handler(inner)
    }

    /// Global interceptors first (outermost), then per-procedure (innermost) —
    /// the chain applies them in reverse so the first listed executes first.
    fn merged_interceptors(&self, options: &HandlerOptions) -> Vec<Arc<dyn Interceptor>> {
        let mut all = self.global_options.clone();
        all.extend(options.interceptors.iter().cloned());
        all
    }

    fn merged_frame_middlewares(&self, options: &HandlerOptions) -> Vec<Arc<dyn FrameMiddleware>> {
        let mut all = self.global_frame_middlewares.clone();
        all.extend(options.frame_middlewares.iter().cloned());
        all
    }

    fn build_entry(
        procedure: &str,
        stream_type: StreamType,
        handler: HandlerKind,
        codec_meta: Arc<dyn ProcedureMeta>,
        options: HandlerOptions,
    ) -> HandlerEntry {
        HandlerEntry {
            spec: Spec {
                stream_type,
                procedure: procedure.to_string(),
                is_client: false,
                idempotency: options.idempotency,
            },
            handler,
            protocol_handlers: default_protocol_handlers(),
            codec_meta,
            options,
        }
    }
}

/// The HTTP/1.1 protocol handlers every procedure serves (Connect + gRPC-Web).
/// gRPC (HTTP/2) is added by a later feature; the router is protocol-agnostic.
fn default_protocol_handlers() -> Vec<Box<dyn ProtocolHandler>> {
    vec![
        Box::new(ConnectHandler),
        Box::new(GrpcHandler),
        Box::new(GrpcWebHandler),
    ]
}

/// Builder for registering a unary procedure with typed and frame middlewares.
pub struct UnaryProcedureBuilder<'a, Req, Res, F> {
    router: &'a mut Router,
    procedure: &'a str,
    codecs: ProcedureCodecs<Req, Res>,
    handler: F,
    options: HandlerOptions,
    typed_req_mw: Vec<Arc<dyn TypedMiddleware<Req>>>,
    typed_res_mw: Vec<Arc<dyn TypedMiddleware<Res>>>,
}

impl<'a, Req, Res, F, Fut> UnaryProcedureBuilder<'a, Req, Res, F>
where
    Req: Send + 'static,
    Res: Send + 'static,
    F: Fn(RpcCtx, Request<Req>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ConnectResult<Response<Res>>> + Send + 'static,
{
    /// Attach a frame middleware to this procedure.
    #[must_use]
    pub fn with_frame_middleware(mut self, middleware: Arc<dyn FrameMiddleware>) -> Self {
        self.options.frame_middlewares.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_middleware(mut self, middleware: Arc<dyn TypedMiddleware<Req>>) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_request_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Req>>,
    ) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for outgoing responses.
    #[must_use]
    pub fn with_typed_response_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Res>>,
    ) -> Self {
        self.typed_res_mw.push(middleware);
        self
    }

    /// Finalize and register the procedure on the router.
    pub fn register(self) {
        let codecs = Arc::new(self.codecs);
        let frame_mw = self.router.merged_frame_middlewares(&self.options);
        let inner = unary_handler(
            codecs.clone(),
            self.handler,
            frame_mw,
            self.typed_req_mw,
            self.typed_res_mw,
        );
        let func = self.router.compose_unary(&self.options, inner);
        let entry = Router::build_entry(
            self.procedure,
            StreamType::Unary,
            HandlerKind::Unary(Arc::new(UnaryHandlerImpl::new(func))),
            codec_meta(codecs),
            self.options,
        );
        self.router
            .handlers
            .insert(self.procedure.to_string(), entry);
    }
}

/// Builder for registering a server-streaming procedure with typed and frame middlewares.
pub struct ServerStreamProcedureBuilder<'a, Req, Res, S, F> {
    router: &'a mut Router,
    procedure: &'a str,
    codecs: ProcedureCodecs<Req, Res>,
    handler: F,
    options: HandlerOptions,
    typed_req_mw: Vec<Arc<dyn TypedMiddleware<Req>>>,
    typed_res_mw: Vec<Arc<dyn TypedMiddleware<Res>>>,
    _stream: std::marker::PhantomData<fn() -> S>,
}

impl<'a, Req, Res, S, F, Fut> ServerStreamProcedureBuilder<'a, Req, Res, S, F>
where
    Req: Send + 'static,
    Res: Send + 'static,
    S: futures::Stream<Item = ConnectResult<Res>> + Send + 'static,
    F: Fn(RpcCtx, Request<Req>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ConnectResult<S>> + Send + 'static,
{
    /// Attach a frame middleware to this procedure.
    #[must_use]
    pub fn with_frame_middleware(mut self, middleware: Arc<dyn FrameMiddleware>) -> Self {
        self.options.frame_middlewares.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_middleware(mut self, middleware: Arc<dyn TypedMiddleware<Req>>) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_request_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Req>>,
    ) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for outgoing responses.
    #[must_use]
    pub fn with_typed_response_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Res>>,
    ) -> Self {
        self.typed_res_mw.push(middleware);
        self
    }

    /// Finalize and register the procedure on the router.
    pub fn register(self) {
        let codecs = Arc::new(self.codecs);
        let frame_mw = self.router.merged_frame_middlewares(&self.options);
        let inner = server_stream_handler(
            codecs.clone(),
            self.handler,
            frame_mw,
            self.typed_req_mw,
            self.typed_res_mw,
        );
        let func = self.router.compose_streaming(&self.options, inner);
        let entry = Router::build_entry(
            self.procedure,
            StreamType::ServerStream,
            HandlerKind::ServerStream(Arc::new(StreamHandlerImpl::new(func))),
            codec_meta(codecs),
            self.options,
        );
        self.router
            .handlers
            .insert(self.procedure.to_string(), entry);
    }
}

/// Builder for registering a client-streaming procedure with typed and frame middlewares.
pub struct ClientStreamProcedureBuilder<'a, Req, Res, F> {
    router: &'a mut Router,
    procedure: &'a str,
    codecs: ProcedureCodecs<Req, Res>,
    handler: F,
    options: HandlerOptions,
    typed_req_mw: Vec<Arc<dyn TypedMiddleware<Req>>>,
    typed_res_mw: Vec<Arc<dyn TypedMiddleware<Res>>>,
}

impl<'a, Req, Res, F, Fut> ClientStreamProcedureBuilder<'a, Req, Res, F>
where
    Req: Send + 'static,
    Res: Send + 'static,
    F: Fn(RpcCtx, RequestStream<Req>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ConnectResult<Response<Res>>> + Send + 'static,
{
    /// Attach a frame middleware to this procedure.
    #[must_use]
    pub fn with_frame_middleware(mut self, middleware: Arc<dyn FrameMiddleware>) -> Self {
        self.options.frame_middlewares.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_middleware(mut self, middleware: Arc<dyn TypedMiddleware<Req>>) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_request_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Req>>,
    ) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for outgoing responses.
    #[must_use]
    pub fn with_typed_response_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Res>>,
    ) -> Self {
        self.typed_res_mw.push(middleware);
        self
    }

    /// Finalize and register the procedure on the router.
    pub fn register(self) {
        let codecs = Arc::new(self.codecs);
        let frame_mw = self.router.merged_frame_middlewares(&self.options);
        let inner = client_stream_handler(
            codecs.clone(),
            self.handler,
            frame_mw,
            self.typed_req_mw,
            self.typed_res_mw,
        );
        let func = self.router.compose_streaming(&self.options, inner);
        let entry = Router::build_entry(
            self.procedure,
            StreamType::ClientStream,
            HandlerKind::ClientStream(Arc::new(StreamHandlerImpl::new(func))),
            codec_meta(codecs),
            self.options,
        );
        self.router
            .handlers
            .insert(self.procedure.to_string(), entry);
    }
}

/// Builder for registering a bidi-streaming procedure with typed and frame middlewares.
pub struct BidiStreamProcedureBuilder<'a, Req, Res, S, F> {
    router: &'a mut Router,
    procedure: &'a str,
    codecs: ProcedureCodecs<Req, Res>,
    handler: F,
    options: HandlerOptions,
    typed_req_mw: Vec<Arc<dyn TypedMiddleware<Req>>>,
    typed_res_mw: Vec<Arc<dyn TypedMiddleware<Res>>>,
    _stream: std::marker::PhantomData<fn() -> S>,
}

impl<'a, Req, Res, S, F, Fut> BidiStreamProcedureBuilder<'a, Req, Res, S, F>
where
    Req: Send + 'static,
    Res: Send + 'static,
    S: futures::Stream<Item = ConnectResult<Res>> + Send + 'static,
    F: Fn(RpcCtx, RequestStream<Req>) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = ConnectResult<S>> + Send + 'static,
{
    /// Attach a frame middleware to this procedure.
    #[must_use]
    pub fn with_frame_middleware(mut self, middleware: Arc<dyn FrameMiddleware>) -> Self {
        self.options.frame_middlewares.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_middleware(mut self, middleware: Arc<dyn TypedMiddleware<Req>>) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for incoming requests.
    #[must_use]
    pub fn with_typed_request_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Req>>,
    ) -> Self {
        self.typed_req_mw.push(middleware);
        self
    }

    /// Attach a typed middleware for outgoing responses.
    #[must_use]
    pub fn with_typed_response_middleware(
        mut self,
        middleware: Arc<dyn TypedMiddleware<Res>>,
    ) -> Self {
        self.typed_res_mw.push(middleware);
        self
    }

    /// Finalize and register the procedure on the router.
    pub fn register(self) {
        let codecs = Arc::new(self.codecs);
        let frame_mw = self.router.merged_frame_middlewares(&self.options);
        let inner = bidi_stream_handler(
            codecs.clone(),
            self.handler,
            frame_mw,
            self.typed_req_mw,
            self.typed_res_mw,
        );
        let func = self.router.compose_streaming(&self.options, inner);
        let entry = Router::build_entry(
            self.procedure,
            StreamType::BidiStream,
            HandlerKind::BidiStream(Arc::new(StreamHandlerImpl::new(func))),
            codec_meta(codecs),
            self.options,
        );
        self.router
            .handlers
            .insert(self.procedure.to_string(), entry);
    }
}
