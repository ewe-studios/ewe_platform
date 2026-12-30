//! Chrome `DevTools` Protocol (CDP) `Fetch.enable` network fault injection and deferral.
//!
//! Enables deterministic network testing by pausing matching browser requests
//! and letting the test fulfill, fail, continue, or defer and release them.

use std::collections::HashMap;
use std::time::Duration;

use base64::Engine as _;
use serde_json::{json, Value};

use crate::error::{BrowserError, Result};
use crate::jsonrpc::{EventSub, RpcEngine, SessionEventSub, WireProtocol};

/// The CDP `Fetch` request interception stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FetchStage {
    /// Pause before the browser sends the request on the network.
    #[default]
    Request,
    /// Pause after the server returns response headers.
    Response,
}

impl FetchStage {
    fn as_cdp(self) -> &'static str {
        match self {
            Self::Request => "Request",
            Self::Response => "Response",
        }
    }
}

/// Configuration for [`NetworkInterceptor`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchConfig {
    /// Glob URL pattern passed to `Fetch.enable` (default: `"*"`).
    pub url_pattern: String,
    /// Stage at which matching requests pause (default: [`FetchStage::Request`]).
    pub stage: FetchStage,
    /// Maximum number of simultaneously deferred requests (default: `64`).
    pub max_deferred_requests: usize,
}

impl Default for FetchConfig {
    fn default() -> Self {
        Self {
            url_pattern: "*".to_string(),
            stage: FetchStage::Request,
            max_deferred_requests: 64,
        }
    }
}

impl FetchConfig {
    /// Set the URL pattern matched by `Fetch.enable`.
    #[must_use]
    pub fn with_url_pattern(mut self, pattern: impl Into<String>) -> Self {
        self.url_pattern = pattern.into();
        self
    }

    /// Set the interception stage.
    #[must_use]
    pub const fn with_stage(mut self, stage: FetchStage) -> Self {
        self.stage = stage;
        self
    }

    /// Set the maximum number of simultaneously deferred requests.
    #[must_use]
    pub const fn with_max_deferred_requests(mut self, limit: usize) -> Self {
        self.max_deferred_requests = limit;
        self
    }
}

/// Standard CDP `Network.ErrorReason` values for `Fetch.failRequest`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FetchErrorReason {
    /// Generic network failure.
    Failed,
    /// Request aborted.
    Aborted,
    /// Request timed out.
    TimedOut,
    /// Access denied.
    AccessDenied,
    /// Remote peer closed the connection.
    ConnectionClosed,
    /// Connection reset by peer.
    ConnectionReset,
    /// Connection refused.
    ConnectionRefused,
    /// Connection aborted.
    ConnectionAborted,
    /// Connection failed.
    ConnectionFailed,
    /// Domain Name System (DNS) resolution failed.
    NameNotResolved,
    /// Host has no network connectivity.
    InternetDisconnected,
    /// Blocked by client policy.
    BlockedByClient,
}

impl FetchErrorReason {
    fn as_cdp(self) -> &'static str {
        match self {
            Self::Failed => "Failed",
            Self::Aborted => "Aborted",
            Self::TimedOut => "TimedOut",
            Self::AccessDenied => "AccessDenied",
            Self::ConnectionClosed => "ConnectionClosed",
            Self::ConnectionReset => "ConnectionReset",
            Self::ConnectionRefused => "ConnectionRefused",
            Self::ConnectionAborted => "ConnectionAborted",
            Self::ConnectionFailed => "ConnectionFailed",
            Self::NameNotResolved => "NameNotResolved",
            Self::InternetDisconnected => "InternetDisconnected",
            Self::BlockedByClient => "BlockedByClient",
        }
    }
}

/// Synthetic Hypertext Transfer Protocol (HTTP) response for `Fetch.fulfillRequest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchResponse {
    /// HTTP status code (for example, `200` or `503`).
    pub status: u16,
    /// Response headers as `(name, value)` pairs.
    pub headers: Vec<(String, String)>,
    /// Raw response body bytes.
    pub body: Vec<u8>,
}

impl FetchResponse {
    /// Build a synthetic HTTP response with status and body bytes.
    #[must_use]
    pub fn new(status: u16, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body,
        }
    }

    /// Append a response header.
    #[must_use]
    pub fn with_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }
}

/// One network request paused by CDP `Fetch.requestPaused`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PausedRequest {
    /// The CDP `requestId` required by fulfill, fail, or continue commands.
    pub request_id: String,
    /// The request Uniform Resource Locator (URL).
    pub url: String,
    /// The HTTP method.
    pub method: String,
    /// Optional CDP resource type (such as `Fetch`, `XHR`, or `Document`).
    pub resource_type: Option<String>,
}

/// An opaque ticket representing a deferred paused request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeferredTicket(u64);

enum FetchEvents<'e> {
    Unscoped(EventSub),
    Session(SessionEventSub<'e>),
}

impl FetchEvents<'_> {
    fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> std::result::Result<Value, std::sync::mpsc::RecvTimeoutError> {
        match self {
            Self::Unscoped(rx) => rx.recv_timeout(timeout),
            Self::Session(sub) => sub.receiver.recv_timeout(timeout),
        }
    }
}

/// Session-scoped CDP `Fetch.enable` network interceptor.
///
/// Calls `Fetch.disable` automatically when dropped.
pub struct NetworkInterceptor<'e, P: WireProtocol = RpcEngine> {
    proto: &'e P,
    session: Option<String>,
    events: FetchEvents<'e>,
    max_deferred_requests: usize,
    next_ticket: u64,
    deferred: HashMap<DeferredTicket, PausedRequest>,
    disabled: bool,
}

impl<'e, P: WireProtocol> NetworkInterceptor<'e, P> {
    /// Enable CDP `Fetch` interception on `proto` (and optional `session`).
    ///
    /// # Errors
    /// Returns a protocol error if `Fetch.enable` fails or the config is invalid.
    pub fn enable(proto: &'e P, session: Option<&str>, config: &FetchConfig) -> Result<Self> {
        if config.max_deferred_requests == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "FetchConfig.max_deferred_requests must be greater than zero".into(),
            });
        }
        let events = FetchEvents::Unscoped(proto.subscribe("Fetch.requestPaused"));
        Self::enable_inner(proto, session, config, events)
    }

    fn enable_inner(
        proto: &'e P,
        session: Option<&str>,
        config: &FetchConfig,
        events: FetchEvents<'e>,
    ) -> Result<Self> {
        proto.call(
            "Fetch.enable",
            json!({
                "patterns": [{
                    "urlPattern": config.url_pattern,
                    "requestStage": config.stage.as_cdp(),
                }]
            }),
            session,
        )?;
        Ok(Self {
            proto,
            session: session.map(ToOwned::to_owned),
            events,
            max_deferred_requests: config.max_deferred_requests,
            next_ticket: 1,
            deferred: HashMap::new(),
            disabled: false,
        })
    }

    /// Wait for the next paused request up to `timeout`.
    ///
    /// # Errors
    /// Returns [`BrowserError::Timeout`] if no matching request arrives in time,
    /// or [`BrowserError::Protocol`] if the event payload is malformed.
    pub fn next_paused(&self, timeout: Duration) -> Result<PausedRequest> {
        let payload = self
            .events
            .recv_timeout(timeout)
            .map_err(|_| BrowserError::Timeout {
                op: "wait for Fetch.requestPaused".into(),
                after_ms: u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX),
            })?;
        parse_paused_request(&payload)
    }

    /// Fulfill a paused request with a synthetic HTTP response.
    ///
    /// # Errors
    /// Returns a protocol or transport error when CDP rejects the command.
    pub fn fulfill(&self, request_id: &str, response: &FetchResponse) -> Result<()> {
        let headers: Vec<Value> = response
            .headers
            .iter()
            .map(|(name, value)| json!({ "name": name, "value": value }))
            .collect();
        let body = base64::engine::general_purpose::STANDARD.encode(&response.body);
        self.proto.call(
            "Fetch.fulfillRequest",
            json!({
                "requestId": request_id,
                "responseCode": response.status,
                "responseHeaders": headers,
                "body": body,
            }),
            self.session.as_deref(),
        )?;
        Ok(())
    }

    /// Fail a paused request with a CDP network error reason.
    ///
    /// # Errors
    /// Returns a protocol or transport error when CDP rejects the command.
    pub fn fail(&self, request_id: &str, reason: FetchErrorReason) -> Result<()> {
        self.proto.call(
            "Fetch.failRequest",
            json!({
                "requestId": request_id,
                "errorReason": reason.as_cdp(),
            }),
            self.session.as_deref(),
        )?;
        Ok(())
    }

    /// Let a paused request proceed normally.
    ///
    /// # Errors
    /// Returns a protocol or transport error when CDP rejects the command.
    pub fn continue_request(&self, request_id: &str) -> Result<()> {
        self.proto.call(
            "Fetch.continueRequest",
            json!({ "requestId": request_id }),
            self.session.as_deref(),
        )?;
        Ok(())
    }

    /// Hold a paused request in the deferred map and return its release ticket.
    ///
    /// # Errors
    /// Returns [`BrowserError::Protocol`] when `max_deferred_requests` is reached.
    pub fn defer(&mut self, request: PausedRequest) -> Result<DeferredTicket> {
        if self.deferred.len() >= self.max_deferred_requests {
            return Err(BrowserError::Protocol {
                code: 0,
                message: format!(
                    "deferred request limit {} exceeded",
                    self.max_deferred_requests
                ),
            });
        }
        let ticket = DeferredTicket(self.next_ticket);
        self.next_ticket = self.next_ticket.saturating_add(1);
        self.deferred.insert(ticket, request);
        Ok(ticket)
    }

    /// Release a deferred ticket by continuing the request.
    ///
    /// # Errors
    /// Returns an error if the ticket is unknown or CDP rejects the command.
    pub fn release_continue(&mut self, ticket: DeferredTicket) -> Result<()> {
        let req = self.take_deferred(ticket)?;
        self.continue_request(&req.request_id)
    }

    /// Release a deferred ticket by fulfilling the request with `response`.
    ///
    /// # Errors
    /// Returns an error if the ticket is unknown or CDP rejects the command.
    pub fn release_fulfill(
        &mut self,
        ticket: DeferredTicket,
        response: &FetchResponse,
    ) -> Result<()> {
        let req = self.take_deferred(ticket)?;
        self.fulfill(&req.request_id, response)
    }

    /// Release a deferred ticket by failing the request with `reason`.
    ///
    /// # Errors
    /// Returns an error if the ticket is unknown or CDP rejects the command.
    pub fn release_fail(&mut self, ticket: DeferredTicket, reason: FetchErrorReason) -> Result<()> {
        let req = self.take_deferred(ticket)?;
        self.fail(&req.request_id, reason)
    }

    fn take_deferred(&mut self, ticket: DeferredTicket) -> Result<PausedRequest> {
        self.deferred
            .remove(&ticket)
            .ok_or_else(|| BrowserError::Protocol {
                code: 0,
                message: format!("unknown deferred request ticket {}", ticket.0),
            })
    }
}

impl<'e> NetworkInterceptor<'e, RpcEngine> {
    /// Enable session-scoped CDP `Fetch` interception on an [`RpcEngine`].
    ///
    /// # Errors
    /// Returns a protocol error if `Fetch.enable` fails or `config` is invalid.
    pub(crate) fn enable_session(
        engine: &'e RpcEngine,
        session: &str,
        config: &FetchConfig,
    ) -> Result<Self> {
        if config.max_deferred_requests == 0 {
            return Err(BrowserError::Protocol {
                code: 0,
                message: "FetchConfig.max_deferred_requests must be greater than zero".into(),
            });
        }
        let sub = engine.subscribe_session("Fetch.requestPaused", session);
        Self::enable_inner(engine, Some(session), config, FetchEvents::Session(sub))
    }
}

impl<P: WireProtocol> Drop for NetworkInterceptor<'_, P> {
    fn drop(&mut self) {
        if self.disabled {
            return;
        }
        self.disabled = true;
        let _ = self
            .proto
            .call("Fetch.disable", json!({}), self.session.as_deref());
    }
}

fn parse_paused_request(payload: &Value) -> Result<PausedRequest> {
    let request_id = payload
        .get("requestId")
        .and_then(Value::as_str)
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "Fetch.requestPaused missing requestId".into(),
        })?
        .to_string();
    let request = payload
        .get("request")
        .ok_or_else(|| BrowserError::Protocol {
            code: 0,
            message: "Fetch.requestPaused missing request object".into(),
        })?;
    let url = request
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let method = request
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or("GET")
        .to_string();
    let resource_type = payload
        .get("resourceType")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    Ok(PausedRequest {
        request_id,
        url,
        method,
        resource_type,
    })
}
