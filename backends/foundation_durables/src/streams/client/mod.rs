//! Unified Durable Streams client builder and WebAssembly (Wasm) transports.

use crate::streams::core::{
    ClientConfig, ClientTransport, DurableClient, DynamicHeaders, RetryPolicy,
};
use foundation_context::Ctx;
use std::sync::Arc;

#[cfg(not(target_family = "wasm"))]
use core::time::Duration;

#[cfg(target_family = "wasm")]
use foundation_core::durable::streams::client::{
    ClientFuture, ClientRequest, ClientResponse, TransportError,
};

#[cfg(any(
    all(target_family = "wasm", feature = "wasm-client"),
    all(target_family = "wasm", feature = "worker")
))]
use foundation_core::durable::streams::client::{ClientSseStream, SseEvent, SseOpen};

/// Default native HTTP connect timeout (10 seconds).
#[cfg(not(target_family = "wasm"))]
pub const DEFAULT_NATIVE_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Default native HTTP read timeout (60 seconds).
#[cfg(not(target_family = "wasm"))]
pub const DEFAULT_NATIVE_READ_TIMEOUT: Duration = Duration::from_secs(60);

#[cfg(any(
    all(target_family = "wasm", feature = "wasm-client"),
    all(target_family = "wasm", feature = "worker")
))]
mod wasm_helpers {
    use super::{
        ClientRequest, ClientResponse, ClientSseStream, SseEvent, SseOpen, TransportError,
    };
    use foundation_compact::SendWrapper;
    use futures::stream;
    use js_sys::Uint8Array;
    use std::collections::{BTreeMap, VecDeque};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    pub(super) fn build_web_request(
        request: &ClientRequest,
        accept_sse: bool,
    ) -> Result<web_sys::Request, TransportError> {
        let headers = web_sys::Headers::new()
            .map_err(|err| TransportError::new(format!("failed to create headers: {err:?}")))?;
        let mut has_accept = false;
        for (name, value) in &request.headers {
            if name.eq_ignore_ascii_case("accept") {
                has_accept = true;
            }
            headers.append(name, value).map_err(|err| {
                TransportError::new(format!("failed to set header {name}: {err:?}"))
            })?;
        }
        if accept_sse && !has_accept {
            headers
                .append("Accept", "text/event-stream")
                .map_err(|err| {
                    TransportError::new(format!("failed to set Accept header: {err:?}"))
                })?;
        }

        let init = web_sys::RequestInit::new();
        init.set_method(request.method.as_str());
        init.set_headers(&headers);
        if !request.body.is_empty() {
            let bytes = Uint8Array::from(request.body.as_slice());
            init.set_body(&bytes.into());
        }

        web_sys::Request::new_with_str_and_init(&request.url, &init).map_err(|err| {
            TransportError::new(format!(
                "failed to build fetch request for {}: {err:?}",
                request.url
            ))
        })
    }

    pub(super) fn headers_map_from_web(
        headers: &web_sys::Headers,
    ) -> BTreeMap<String, Vec<String>> {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let entries = js_sys::Array::from(&headers.entries());
        for entry in entries.iter() {
            let pair = js_sys::Array::from(&entry);
            if let (Some(key), Some(value)) = (pair.get(0).as_string(), pair.get(1).as_string()) {
                map.entry(key).or_default().push(value);
            }
        }
        map
    }

    pub(super) async fn web_response_to_client_response(
        web_resp: web_sys::Response,
    ) -> Result<ClientResponse, TransportError> {
        let status = web_resp.status();
        let headers = headers_map_from_web(&web_resp.headers());
        let promise = web_resp
            .array_buffer()
            .map_err(|err| TransportError::new(format!("failed to read response body: {err:?}")))?;
        let array_buf = JsFuture::from(promise).await.map_err(|err| {
            TransportError::new(format!("failed to await response body: {err:?}"))
        })?;
        let body = Uint8Array::new(&array_buf).to_vec();
        Ok(ClientResponse {
            status,
            headers,
            body,
        })
    }

    struct SseReaderState {
        reader: SendWrapper<web_sys::ReadableStreamDefaultReader>,
        buffer: Vec<u8>,
        event_type: Option<String>,
        data_lines: Vec<String>,
        pending: VecDeque<SseEvent>,
        eof: bool,
    }

    impl SseReaderState {
        fn new(reader: web_sys::ReadableStreamDefaultReader) -> Self {
            Self {
                reader: SendWrapper::new(reader),
                buffer: Vec::new(),
                event_type: None,
                data_lines: Vec::new(),
                pending: VecDeque::new(),
                eof: false,
            }
        }

        fn process_line(&mut self, line: &str) {
            if line.is_empty() {
                self.flush_event();
                return;
            }
            if line.starts_with(':') {
                return;
            }
            let (field, value) = match line.split_once(':') {
                Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
                None => (line, ""),
            };
            match field {
                "event" => {
                    self.event_type = Some(value.to_owned());
                }
                "data" => {
                    self.data_lines.push(value.to_owned());
                }
                _ => {}
            }
        }

        fn flush_event(&mut self) {
            if self.data_lines.is_empty() && self.event_type.is_none() {
                return;
            }
            let event_type = self.event_type.take();
            let data = self.data_lines.join("\n");
            self.data_lines.clear();
            self.pending.push_back(SseEvent { event_type, data });
        }

        fn drain_lines(&mut self) {
            while let Some(pos) = self.buffer.iter().position(|&b| b == b'\n') {
                let mut line_bytes: Vec<u8> = self.buffer.drain(..=pos).collect();
                if line_bytes.last() == Some(&b'\n') {
                    line_bytes.pop();
                }
                if line_bytes.last() == Some(&b'\r') {
                    line_bytes.pop();
                }
                let line = String::from_utf8_lossy(&line_bytes);
                self.process_line(&line);
            }
        }
    }

    pub(super) fn web_response_to_sse_open(web_resp: web_sys::Response) -> SseOpen {
        let status = web_resp.status();
        let headers = headers_map_from_web(&web_resp.headers());

        let stream: ClientSseStream = if status == 200 {
            if let Some(body) = web_resp.body() {
                let reader = body
                    .get_reader()
                    .unchecked_into::<web_sys::ReadableStreamDefaultReader>();
                Box::pin(stream::try_unfold(
                    SseReaderState::new(reader),
                    |mut state| async move {
                        loop {
                            if let Some(event) = state.pending.pop_front() {
                                return Ok(Some((event, state)));
                            }
                            if state.eof {
                                return Ok(None);
                            }

                            let item = SendWrapper::new(JsFuture::from(state.reader.read()))
                                .await
                                .map_err(|err| {
                                    TransportError::new(format!("SSE stream read failed: {err:?}"))
                                })?;
                            let done = js_sys::Reflect::get(&item, &JsValue::from_str("done"))
                                .ok()
                                .and_then(|v| v.as_bool())
                                .unwrap_or(true);
                            if done {
                                state.eof = true;
                                if !state.buffer.is_empty() {
                                    let rest = core::mem::take(&mut state.buffer);
                                    let line = String::from_utf8_lossy(&rest);
                                    state.process_line(line.trim_end_matches('\r'));
                                }
                                state.flush_event();
                                continue;
                            }
                            let value = js_sys::Reflect::get(&item, &JsValue::from_str("value"))
                                .map_err(|err| {
                                    TransportError::new(format!(
                                        "SSE chunk missing value property: {err:?}"
                                    ))
                                })?;
                            let bytes = Uint8Array::new(&value).to_vec();
                            if !bytes.is_empty() {
                                state.buffer.extend_from_slice(&bytes);
                                state.drain_lines();
                            }
                        }
                    },
                ))
            } else {
                Box::pin(stream::empty())
            }
        } else {
            Box::pin(stream::empty())
        };

        SseOpen {
            status,
            headers,
            stream,
        }
    }
}

/// Browser and Cloudflare Worker Fetch transport implementing [`ClientTransport`].
#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
#[derive(Clone, Copy, Debug, Default)]
pub struct WasmFetchStreamTransport;

#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
impl WasmFetchStreamTransport {
    /// Creates a new [`WasmFetchStreamTransport`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    fn global_fetch(web_req: &web_sys::Request) -> Result<js_sys::Promise, TransportError> {
        use wasm_bindgen::{JsCast, JsValue};
        let fetch_val = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("fetch"))
            .map_err(|err| TransportError::new(format!("global fetch lookup failed: {err:?}")))?;
        let fetch_fn: js_sys::Function = fetch_val
            .dyn_into()
            .map_err(|_| TransportError::new("global fetch is not a function"))?;
        let promise = fetch_fn
            .call1(&JsValue::UNDEFINED, web_req)
            .map_err(|err| TransportError::new(format!("fetch invocation failed: {err:?}")))?;
        promise
            .dyn_into::<js_sys::Promise>()
            .map_err(|_| TransportError::new("fetch did not return a Promise"))
    }
}

#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
impl ClientTransport for WasmFetchStreamTransport {
    fn send(&self, request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        use foundation_compact::SendWrapper;
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;

        Box::pin(SendWrapper::new(async move {
            let web_req = wasm_helpers::build_web_request(&request, false)?;
            let promise = Self::global_fetch(&web_req)?;
            let resp_val = JsFuture::from(promise)
                .await
                .map_err(|err| TransportError::new(format!("fetch failed: {err:?}")))?;
            let web_resp: web_sys::Response = resp_val
                .dyn_into()
                .map_err(|_| TransportError::new("fetch resolved to a non-Response value"))?;
            wasm_helpers::web_response_to_client_response(web_resp).await
        }))
    }

    fn open_sse(&self, request: ClientRequest) -> ClientFuture<'_, SseOpen> {
        use foundation_compact::SendWrapper;
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;

        Box::pin(SendWrapper::new(async move {
            let web_req = wasm_helpers::build_web_request(&request, true)?;
            let promise = Self::global_fetch(&web_req)?;
            let resp_val = JsFuture::from(promise)
                .await
                .map_err(|err| TransportError::new(format!("SSE fetch failed: {err:?}")))?;
            let web_resp: web_sys::Response = resp_val
                .dyn_into()
                .map_err(|_| TransportError::new("SSE fetch resolved to a non-Response value"))?;
            Ok(wasm_helpers::web_response_to_sse_open(web_resp))
        }))
    }
}

/// Cloudflare Durable Object (DO) stub transport implementing [`ClientTransport`].
#[cfg(all(target_family = "wasm", feature = "worker"))]
pub struct StubStreamTransport {
    stub: foundation_compact::SendWrapper<worker::Stub>,
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
impl StubStreamTransport {
    /// Wraps a `worker::Stub` as a [`ClientTransport`].
    #[must_use]
    pub fn new(stub: worker::Stub) -> Self {
        Self {
            stub: foundation_compact::SendWrapper::new(stub),
        }
    }
}

#[cfg(all(target_family = "wasm", feature = "worker"))]
impl ClientTransport for StubStreamTransport {
    fn send(&self, request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        use foundation_compact::SendWrapper;

        Box::pin(SendWrapper::new(async move {
            let web_req = wasm_helpers::build_web_request(&request, false)?;
            let worker_req = worker::Request::from(web_req);
            let worker_resp = self
                .stub
                .fetch_with_request(worker_req)
                .await
                .map_err(|err| TransportError::new(format!("DO stub fetch failed: {err}")))?;
            let web_resp: web_sys::Response = worker_resp.into();
            wasm_helpers::web_response_to_client_response(web_resp).await
        }))
    }

    fn open_sse(&self, request: ClientRequest) -> ClientFuture<'_, SseOpen> {
        use foundation_compact::SendWrapper;

        Box::pin(SendWrapper::new(async move {
            let web_req = wasm_helpers::build_web_request(&request, true)?;
            let worker_req = worker::Request::from(web_req);
            let worker_resp = self
                .stub
                .fetch_with_request(worker_req)
                .await
                .map_err(|err| TransportError::new(format!("DO stub SSE fetch failed: {err}")))?;
            let web_resp: web_sys::Response = worker_resp.into();
            Ok(wasm_helpers::web_response_to_sse_open(web_resp))
        }))
    }
}

/// Fallback WebAssembly transport used when neither `wasm-client` nor an explicit transport is set.
#[cfg(all(target_family = "wasm", not(feature = "wasm-client")))]
struct UnconfiguredWasmTransport;

#[cfg(all(target_family = "wasm", not(feature = "wasm-client")))]
impl ClientTransport for UnconfiguredWasmTransport {
    fn send(&self, _request: ClientRequest) -> ClientFuture<'_, ClientResponse> {
        Box::pin(async {
            Err(TransportError::new(
                "no default WebAssembly transport enabled; enable feature `wasm-client` or supply a transport with `with_transport`",
            ))
        })
    }
}

/// Fluent builder for [`DurableClient`] across native, browser WebAssembly, and Cloudflare Workers.
pub struct StreamClientBuilder {
    streams_url: String,
    default_headers: Vec<(String, String)>,
    dynamic_headers: Option<Arc<dyn DynamicHeaders>>,
    retry_policy: RetryPolicy,
    ctx: Option<Ctx>,
    #[cfg(not(target_family = "wasm"))]
    connect_timeout: Duration,
    #[cfg(not(target_family = "wasm"))]
    read_timeout: Duration,
    transport: Option<Arc<dyn ClientTransport>>,
}

impl StreamClientBuilder {
    /// Creates a builder targeting `streams_url` (for example `"http://127.0.0.1:4437/v1/streams"`).
    #[must_use]
    pub fn new(streams_url: impl Into<String>) -> Self {
        Self {
            streams_url: streams_url.into(),
            default_headers: Vec::new(),
            dynamic_headers: None,
            retry_policy: RetryPolicy::default(),
            ctx: None,
            #[cfg(not(target_family = "wasm"))]
            connect_timeout: DEFAULT_NATIVE_CONNECT_TIMEOUT,
            #[cfg(not(target_family = "wasm"))]
            read_timeout: DEFAULT_NATIVE_READ_TIMEOUT,
            transport: None,
        }
    }

    /// Adds a default header sent on every request.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.default_headers.push((name.into(), value.into()));
        self
    }

    /// Attaches dynamic per-attempt headers and query parameters.
    #[must_use]
    pub fn with_dynamic_headers(mut self, headers: Arc<dyn DynamicHeaders>) -> Self {
        self.dynamic_headers = Some(headers);
        self
    }

    /// Overrides the client [`RetryPolicy`].
    #[must_use]
    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.retry_policy = policy;
        self
    }

    /// Overrides the runtime [`Ctx`] (clock and entropy).
    #[must_use]
    pub fn with_ctx(mut self, ctx: Ctx) -> Self {
        self.ctx = Some(ctx);
        self
    }

    /// Overrides native HTTP connect and read timeouts.
    #[cfg(not(target_family = "wasm"))]
    #[must_use]
    pub const fn with_timeouts(mut self, connect: Duration, read: Duration) -> Self {
        self.connect_timeout = connect;
        self.read_timeout = read;
        self
    }

    /// Injects an explicit [`ClientTransport`] instead of the platform default.
    #[must_use]
    pub fn with_transport(mut self, transport: Arc<dyn ClientTransport>) -> Self {
        self.transport = Some(transport);
        self
    }

    /// Creates a builder wired to a Cloudflare Durable Object stub via [`StubStreamTransport`].
    #[cfg(all(target_family = "wasm", feature = "worker"))]
    #[must_use]
    pub fn from_do_stub(stub: worker::Stub, streams_url: impl Into<String>) -> Self {
        Self::new(streams_url).with_transport(Arc::new(StubStreamTransport::new(stub)))
    }

    /// Builds the configured [`DurableClient`].
    #[must_use]
    pub fn build(self) -> DurableClient {
        let transport: Arc<dyn ClientTransport> = match self.transport {
            Some(transport) => transport,
            None => default_transport(
                #[cfg(not(target_family = "wasm"))]
                self.connect_timeout,
                #[cfg(not(target_family = "wasm"))]
                self.read_timeout,
            ),
        };
        let config = ClientConfig {
            base_url: self.streams_url,
            default_headers: self.default_headers,
        };
        let mut client = DurableClient::new(transport, config).with_retry_policy(self.retry_policy);
        if let Some(ctx) = self.ctx {
            client = client.with_ctx(ctx);
        }
        if let Some(dynamic) = self.dynamic_headers {
            client = client.with_dynamic_headers(dynamic);
        }
        client
    }
}

#[cfg(not(target_family = "wasm"))]
fn default_transport(connect: Duration, read: Duration) -> Arc<dyn ClientTransport> {
    Arc::new(foundation_netio::native::durable::NetioTransport::with_timeouts(connect, read))
}

#[cfg(all(target_family = "wasm", feature = "wasm-client"))]
fn default_transport() -> Arc<dyn ClientTransport> {
    Arc::new(WasmFetchStreamTransport::new())
}

#[cfg(all(target_family = "wasm", not(feature = "wasm-client")))]
fn default_transport() -> Arc<dyn ClientTransport> {
    Arc::new(UnconfiguredWasmTransport)
}
