//! Shared test helpers: message types, codec tables, and recording interceptors.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use bytes::Bytes;
use foundation_connectrpc::shared::context::{RpcCtx, Spec};
use foundation_connectrpc::shared::interceptor::{
    CallLifecycleHooks, Interceptor, StreamingClientFunc, StreamingHandlerFunc, UnaryCall, UnaryFunc,
};
use foundation_connectrpc::shared::transport::{FrameMiddleware, TypedMiddleware};
use foundation_connectrpc::{ConnectError, ConnectResult, JsonCodec, ProcedureCodecs};
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders};

/// Simple JSON message used across acceptance and unit tests.
#[derive(Clone, Default, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EchoMsg {
    pub text: String,
}

impl EchoMsg {
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

/// JSON-only codec table for [`EchoMsg`].
#[must_use]
pub fn echo_codecs() -> ProcedureCodecs<EchoMsg, EchoMsg> {
    ProcedureCodecs::<EchoMsg, EchoMsg>::of((JsonCodec,))
}

/// Client interceptor that injects a header on unary and streaming calls and records invocations.
pub struct HeaderInjectingInterceptor {
    pub header_name: &'static str,
    pub header_value: &'static str,
    pub unary_calls: Arc<Mutex<Vec<String>>>,
    pub streaming_client_calls: Arc<Mutex<Vec<String>>>,
}

impl HeaderInjectingInterceptor {
    #[must_use]
    pub fn new(header_name: &'static str, header_value: &'static str) -> Self {
        Self {
            header_name,
            header_value,
            unary_calls: Arc::new(Mutex::new(Vec::new())),
            streaming_client_calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl Interceptor for HeaderInjectingInterceptor {
    fn wrap_unary(&self, next: UnaryFunc) -> UnaryFunc {
        let name = self.header_name;
        let value = self.header_value;
        let log = Arc::clone(&self.unary_calls);
        Arc::new(move |ctx: RpcCtx, mut call: UnaryCall| {
            let next = Arc::clone(&next);
            let log = Arc::clone(&log);
            Box::pin(async move {
                log.lock().expect("lock").push(ctx.spec().procedure.clone());
                call.headers
                    .entry(SimpleHeader::custom(name))
                    .or_default()
                    .push(value.to_string());
                next(ctx, call).await
            })
        })
    }

    fn wrap_streaming_client(&self, next: StreamingClientFunc) -> StreamingClientFunc {
        let name = self.header_name;
        let value = self.header_value;
        let log = Arc::clone(&self.streaming_client_calls);
        Arc::new(move |ctx: RpcCtx, spec: Spec| {
            let next = Arc::clone(&next);
            let log = Arc::clone(&log);
            Box::pin(async move {
                log.lock().expect("lock").push(spec.procedure.clone());
                let ctx = ctx.with_header(SimpleHeader::custom(name), value);
                next(ctx, spec).await
            })
        })
    }

    fn wrap_streaming_handler(&self, next: StreamingHandlerFunc) -> StreamingHandlerFunc {
        next
    }
}

/// Recorded lifecycle events from [`CallLifecycleHooks`].
#[derive(Default)]
pub struct RecordingHooks {
    pub events: Arc<Mutex<Vec<String>>>,
}

impl RecordingHooks {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn snapshot(&self) -> Vec<String> {
        self.events.lock().expect("lock").clone()
    }
}

impl CallLifecycleHooks for RecordingHooks {
    fn on_start(&self, _ctx: &RpcCtx, spec: &Spec) {
        self.events
            .lock()
            .expect("lock")
            .push(format!("start:{:?}", spec.stream_type));
    }

    fn on_success(&self, _ctx: &RpcCtx, spec: &Spec, _duration: Duration) {
        self.events
            .lock()
            .expect("lock")
            .push(format!("success:{:?}", spec.stream_type));
    }

    fn on_error(&self, _ctx: &RpcCtx, spec: &Spec, err: &ConnectError, _duration: Duration) {
        self.events
            .lock()
            .expect("lock")
            .push(format!("error:{:?}:{}", spec.stream_type, err.code()));
    }

    fn on_finish(&self, _ctx: &RpcCtx, spec: &Spec, _duration: Duration) {
        self.events
            .lock()
            .expect("lock")
            .push(format!("finish:{:?}", spec.stream_type));
    }
}

/// Frame middleware that records header keys observed on send and receive.
#[derive(Default)]
pub struct RecordingFrameMiddleware {
    pub send_headers: Arc<Mutex<Vec<SimpleHeaders>>>,
    pub receive_headers: Arc<Mutex<Vec<SimpleHeaders>>>,
}

impl RecordingFrameMiddleware {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl FrameMiddleware for RecordingFrameMiddleware {
    fn on_send(&self, frame: Bytes, headers: &SimpleHeaders) -> ConnectResult<Bytes> {
        self.send_headers.lock().expect("lock").push(headers.clone());
        Ok(frame)
    }

    fn on_receive(&self, frame: Bytes, headers: &SimpleHeaders) -> ConnectResult<Bytes> {
        self.receive_headers
            .lock()
            .expect("lock")
            .push(headers.clone());
        Ok(frame)
    }
}

/// Typed middleware that records outbound messages and tags inbound messages.
pub struct RecordingTypedMiddleware {
    pub tag: &'static str,
    pub sent: Arc<Mutex<Vec<String>>>,
    pub received: Arc<Mutex<Vec<String>>>,
}

impl RecordingTypedMiddleware {
    #[must_use]
    pub fn new(tag: &'static str) -> Self {
        Self {
            tag,
            sent: Arc::new(Mutex::new(Vec::new())),
            received: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl TypedMiddleware<EchoMsg> for RecordingTypedMiddleware {
    fn on_send(&self, msg: &EchoMsg) -> ConnectResult<()> {
        self.sent.lock().expect("lock").push(msg.text.clone());
        Ok(())
    }

    fn on_receive(&self, msg: &mut EchoMsg) -> ConnectResult<()> {
        self.received.lock().expect("lock").push(msg.text.clone());
        msg.text = format!("{}:{}", self.tag, msg.text);
        Ok(())
    }
}
