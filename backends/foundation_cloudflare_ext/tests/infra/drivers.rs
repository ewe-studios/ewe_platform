//! Protocol trait and native driver for `foundation_cloudflare_ext` acceptance tests.

use std::sync::Arc;

use foundation_cloudflare_ext::d1_sessions::{
    ActiveD1Session, D1BatchResult, D1Binding, D1BookmarkState, D1SessionConfig, D1SessionError,
    D1SessionMiddleware,
};
use foundation_cloudflare_ext::hibernation::{
    ConnectWsAttachment, HibernatingWsHub, HibernationConfig, HibernationError,
    MockHibernatingSocket, MockHibernatingState,
};
use foundation_cloudflare_ext::signalr::{SignalrAttachment, SignalrWsHub};
use foundation_context::Ctx;
use foundation_http::shared::middleware::{HttpMiddleware, RequestMeta, ResponseHead};
use foundation_netio::shared::http::{
    Proto, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod, Status,
};

use super::stubs::D1BindingStub;

/// Typed observation returned from an HTTP request processed by `D1SessionMiddleware`.
#[derive(Clone, Debug)]
pub struct D1HttpObservation {
    pub has_active_session: bool,
    pub opened_constraint: Option<String>,
    pub batch_result: Option<Result<D1BatchResult, D1SessionError>>,
    pub response_bookmark_header: Option<String>,
    pub committed_statements: Vec<String>,
}

/// Domain protocol for Story 04 acceptance tests.
pub trait CloudflareExtProtocol {
    /// Configure the hibernation attachment byte limit.
    fn configure_max_attachment_bytes(&mut self, max_bytes: usize);

    /// Accept a `ConnectRPC` WebSocket with an initial attachment and tags.
    fn accept_connect_socket(
        &mut self,
        tags: &[&str],
        attachment: &ConnectWsAttachment,
    ) -> Result<(), HibernationError>;

    /// Update the active `ConnectRPC` socket attachment.
    fn save_connect_attachment(
        &mut self,
        attachment: &ConnectWsAttachment,
    ) -> Result<(), HibernationError>;

    /// Simulate sleep and wake, then deserialize the active `ConnectRPC` attachment.
    fn wake_and_read_connect_attachment(
        &self,
    ) -> Result<Option<ConnectWsAttachment>, HibernationError>;

    /// Inject corrupt attachment bytes directly into the active socket.
    fn corrupt_active_socket_attachment(&mut self, raw_bytes: &[u8]);

    /// Configure an automatic edge request-response pair.
    fn set_auto_response(&mut self, request: &str, response: &str)
        -> Result<(), HibernationError>;

    /// Inspect the recorded automatic edge response pair.
    fn recorded_auto_response(&self) -> Option<(String, String)>;

    /// Simulate an edge incoming frame and return any automatic edge reply.
    fn simulate_edge_frame(&self, frame: &str) -> Option<String>;

    /// Accept a `SignalR` WebSocket with handshake state and restore it after wake.
    fn roundtrip_signalr_attachment(
        &mut self,
        attachment: &SignalrAttachment,
    ) -> Result<Option<SignalrAttachment>, HibernationError>;

    /// Enable or disable the D1 binding in the environment.
    fn set_d1_binding_present(&mut self, present: bool);

    /// Send an HTTP request through `D1SessionMiddleware` and run optional SQL statements.
    fn send_d1_request(
        &mut self,
        incoming_bookmark: Option<&str>,
        statements: &[String],
    ) -> D1HttpObservation;
}

/// Native in-memory driver exercising the real `foundation_cloudflare_ext` crate.
pub struct NativeCloudflareExtDriver {
    ws_state: MockHibernatingState,
    ws_config: HibernationConfig,
    active_socket: MockHibernatingSocket,
    d1_binding: Option<D1BindingStub>,
    d1_config: D1SessionConfig,
}

impl Default for NativeCloudflareExtDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl NativeCloudflareExtDriver {
    /// Create a fresh native driver with isolated Durable Object and D1 state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            ws_state: MockHibernatingState::new(),
            ws_config: HibernationConfig::default(),
            active_socket: MockHibernatingSocket::new("sock-1"),
            d1_binding: Some(D1BindingStub::new()),
            d1_config: D1SessionConfig::default(),
        }
    }
}

impl CloudflareExtProtocol for NativeCloudflareExtDriver {
    fn configure_max_attachment_bytes(&mut self, max_bytes: usize) {
        self.ws_config = HibernationConfig::default().with_max_attachment_bytes(max_bytes);
    }

    fn accept_connect_socket(
        &mut self,
        tags: &[&str],
        attachment: &ConnectWsAttachment,
    ) -> Result<(), HibernationError> {
        let hub = HibernatingWsHub::<_, ConnectWsAttachment>::with_config(
            &self.ws_state,
            self.ws_config.clone(),
        );
        hub.accept_with_attachment(&self.active_socket, tags, attachment)
    }

    fn save_connect_attachment(
        &mut self,
        attachment: &ConnectWsAttachment,
    ) -> Result<(), HibernationError> {
        let hub = HibernatingWsHub::<_, ConnectWsAttachment>::with_config(
            &self.ws_state,
            self.ws_config.clone(),
        );
        hub.save_attachment(&self.active_socket, attachment)
    }

    fn wake_and_read_connect_attachment(
        &self,
    ) -> Result<Option<ConnectWsAttachment>, HibernationError> {
        // Construct a fresh hub instance to simulate wake after isolate eviction.
        let hub = HibernatingWsHub::<_, ConnectWsAttachment>::with_config(
            &self.ws_state,
            self.ws_config.clone(),
        );
        hub.attachment(&self.active_socket)
    }

    fn corrupt_active_socket_attachment(&mut self, raw_bytes: &[u8]) {
        self.active_socket.overwrite_raw_attachment(raw_bytes);
    }

    fn set_auto_response(
        &mut self,
        request: &str,
        response: &str,
    ) -> Result<(), HibernationError> {
        let hub = HibernatingWsHub::<_, ConnectWsAttachment>::with_config(
            &self.ws_state,
            self.ws_config.clone(),
        );
        hub.set_auto_response(request, response)
    }

    fn recorded_auto_response(&self) -> Option<(String, String)> {
        self.ws_state.auto_response()
    }

    fn simulate_edge_frame(&self, frame: &str) -> Option<String> {
        self.ws_state.simulate_incoming_text(frame)
    }

    fn roundtrip_signalr_attachment(
        &mut self,
        attachment: &SignalrAttachment,
    ) -> Result<Option<SignalrAttachment>, HibernationError> {
        let socket = MockHibernatingSocket::new("signalr-1");
        let hub = SignalrWsHub::with_config(&self.ws_state, self.ws_config.clone());
        hub.accept_with_attachment(&socket, &["signalr"], attachment)?;
        // Recreate hub to simulate wake after hibernation eviction.
        let woken_hub = SignalrWsHub::with_config(&self.ws_state, self.ws_config.clone());
        woken_hub.attachment(&socket)
    }

    fn set_d1_binding_present(&mut self, present: bool) {
        self.d1_binding = if present {
            Some(D1BindingStub::new())
        } else {
            None
        };
    }

    fn send_d1_request(
        &mut self,
        incoming_bookmark: Option<&str>,
        statements: &[String],
    ) -> D1HttpObservation {
        let middleware = D1SessionMiddleware::new(self.d1_config.clone());
        let ctx = Ctx::host();
        if let Some(binding) = &self.d1_binding {
            ctx.insert(Arc::new(D1Binding::new(Arc::new(binding.clone()))));
        }

        let mut headers = SimpleHeaders::new();
        if let Some(bm) = incoming_bookmark {
            headers.insert(
                SimpleHeader::custom(&self.d1_config.header_name),
                vec![bm.to_string()],
            );
        }

        let mut req = SimpleIncomingRequest::builder()
            .with_proto(Proto::HTTP11)
            .with_method(SimpleMethod::POST)
            .with_parsed_url("/api/items")
            .with_headers(headers)
            .build()
            .expect("valid test request");

        let _action = futures_lite::future::block_on(middleware.on_request(&ctx, &mut req));

        let active_session = ctx.get::<ActiveD1Session>();
        let has_active_session = active_session.is_some();
        let opened_constraint = self
            .d1_binding
            .as_ref()
            .and_then(|binding| binding.opened_constraints().last().cloned())
            .or_else(|| {
                ctx.get::<D1BookmarkState>()
                    .map(|state| state.session_constraint().to_string())
            });

        let batch_result = if statements.is_empty() {
            None
        } else {
            active_session.as_ref().map(|session| {
                futures_lite::future::block_on(session.batch(statements))
            })
        };

        let meta = RequestMeta::from_request(&req);
        let mut head = ResponseHead {
            status: Status::OK,
            headers: SimpleHeaders::new(),
        };
        let _transform = middleware.on_response_head(&ctx, &meta, &mut head);

        let response_bookmark_header = head
            .headers
            .iter()
            .find(|(k, _)| format!("{k}").eq_ignore_ascii_case(&self.d1_config.header_name))
            .and_then(|(_, vals)| vals.first().cloned());

        let committed_statements = self
            .d1_binding
            .as_ref()
            .map_or_default(D1BindingStub::committed_statements);

        D1HttpObservation {
            has_active_session,
            opened_constraint,
            batch_result,
            response_bookmark_header,
            committed_statements,
        }
    }
}
