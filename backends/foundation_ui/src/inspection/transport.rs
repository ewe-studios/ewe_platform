//! Private newline-delimited JSON session transport for external inspection callers.

use core::future::Future;
#[cfg(unix)]
use std::io::BufReader;
use std::io::{self, BufRead, Write};
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex};

use foundation_inspect::driver::{
    ActionReceipt, Capabilities, ControlTree, DriverError, DriverLimits, InspectionSession,
    ObservationRequest, Scope, TargetedAction,
};
use foundation_inspect::shared::Snapshot;
use serde::{Deserialize, Serialize};

use crate::inspection::{InspectionBackend, SharedInspectionHandler};

/// Typed request frame sent over the private external session transport.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum DriverRequest {
    /// Request host protocol version, capabilities, and allowed operations.
    Capabilities,
    /// Discover controls within the given scope.
    Discover {
        /// Discovery boundaries for one named window.
        scope: Scope,
    },
    /// Execute one targeted control action.
    Perform {
        /// Target, input payload, and foreground policy.
        action: TargetedAction,
    },
    /// Collect versioned observations for rule evaluation.
    Observe {
        /// Observation request with evidence families and limits.
        request: ObservationRequest,
    },
    /// Close the active inspection session cleanly.
    Close,
}

/// Typed response frame returned by the private external session transport.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum DriverResponse {
    /// Capability reply for [`DriverRequest::Capabilities`].
    Capabilities {
        /// Host capabilities reported for this session.
        capabilities: Capabilities,
    },
    /// Discovery reply for [`DriverRequest::Discover`].
    ControlTree {
        /// Discovered controls, focus order, and semantic mismatches.
        tree: ControlTree,
    },
    /// Action reply for [`DriverRequest::Perform`].
    ActionReceipt {
        /// Measured outcome of the executed action.
        receipt: ActionReceipt,
    },
    /// Observation reply for [`DriverRequest::Observe`].
    Snapshot {
        /// Versioned snapshot for rule evaluation.
        snapshot: Snapshot,
    },
    /// Confirmation reply for [`DriverRequest::Close`].
    Closed,
    /// Typed driver error returned for a failed request.
    Error {
        /// Driver error describing why the request failed.
        error: DriverError,
    },
}

/// Serve one private newline-delimited JSON session until close, end of stream, or I/O failure.
///
/// Calls [`SharedInspectionHandler::disconnect`] before returning on every exit path.
///
/// # Errors
/// Returns [`DriverError::LimitExceeded`] when an incoming frame exceeds `max_snapshot_bytes`.
/// Returns [`DriverError::Transport`] when reading or writing the stream fails.
pub async fn serve_ndjson_session<B, R, W>(
    handler: Arc<SharedInspectionHandler<B>>,
    mut reader: R,
    mut writer: W,
) -> Result<(), DriverError>
where
    B: InspectionBackend,
    R: BufRead,
    W: Write,
{
    let max_frame_bytes = handler.limits().max_snapshot_bytes;
    let outcome = loop {
        let Some(line) = (match read_bounded_line(&mut reader, max_frame_bytes) {
            Ok(line) => line,
            Err(error) => break Err(error),
        }) else {
            break Ok(());
        };

        if line.is_empty() {
            continue;
        }

        let request: DriverRequest = match serde_json::from_str(&line) {
            Ok(request) => request,
            Err(error) => {
                let response = DriverResponse::Error {
                    error: DriverError::Transport(format!("invalid request frame: {error}")),
                };
                if let Err(write_error) =
                    write_bounded_line(&mut writer, &response, max_frame_bytes)
                {
                    break Err(write_error);
                }
                continue;
            }
        };

        let is_close = matches!(request, DriverRequest::Close);
        let response = dispatch_request(&handler, request).await;
        match write_bounded_line(&mut writer, &response, max_frame_bytes) {
            Ok(()) => {}
            Err(DriverError::LimitExceeded) => {
                let fallback = DriverResponse::Error {
                    error: DriverError::LimitExceeded,
                };
                if let Err(write_error) =
                    write_bounded_line(&mut writer, &fallback, max_frame_bytes)
                {
                    break Err(write_error);
                }
            }
            Err(write_error) => break Err(write_error),
        }

        if is_close {
            break Ok(());
        }
    };

    handler.disconnect().await;
    outcome
}

async fn dispatch_request<B: InspectionBackend>(
    handler: &SharedInspectionHandler<B>,
    request: DriverRequest,
) -> DriverResponse {
    match request {
        DriverRequest::Capabilities => match handler.capabilities().await {
            Ok(capabilities) => DriverResponse::Capabilities { capabilities },
            Err(error) => DriverResponse::Error { error },
        },
        DriverRequest::Discover { scope } => match handler.discover(scope).await {
            Ok(tree) => DriverResponse::ControlTree { tree },
            Err(error) => DriverResponse::Error { error },
        },
        DriverRequest::Perform { action } => match handler.perform(action).await {
            Ok(receipt) => DriverResponse::ActionReceipt { receipt },
            Err(error) => DriverResponse::Error { error },
        },
        DriverRequest::Observe { request } => match handler.observe(request).await {
            Ok(snapshot) => DriverResponse::Snapshot { snapshot },
            Err(error) => DriverResponse::Error { error },
        },
        DriverRequest::Close => {
            handler.disconnect().await;
            DriverResponse::Closed
        }
    }
}

struct TransportIo<R, W> {
    reader: R,
    writer: W,
}

/// Client session that speaks typed newline-delimited JSON frames over a private stream.
pub struct ExternalTransportSession<R, W> {
    io: Mutex<Option<TransportIo<R, W>>>,
    limits: DriverLimits,
}

impl<R, W> ExternalTransportSession<R, W>
where
    R: BufRead + Send,
    W: Write + Send,
{
    /// Create a private external session client from a buffered reader, writer, and limits.
    #[must_use]
    pub fn new(reader: R, writer: W, limits: DriverLimits) -> Self {
        Self {
            io: Mutex::new(Some(TransportIo { reader, writer })),
            limits,
        }
    }

    fn round_trip(&self, request: &DriverRequest) -> Result<DriverResponse, DriverError> {
        let mut guard = self
            .io
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(io) = guard.as_mut() else {
            return Err(DriverError::Disconnected);
        };
        let max_bytes = self.limits.max_snapshot_bytes;
        write_bounded_line(&mut io.writer, request, max_bytes)?;
        let Some(line) = read_bounded_line(&mut io.reader, max_bytes)? else {
            *guard = None;
            return Err(DriverError::Disconnected);
        };
        serde_json::from_str(&line)
            .map_err(|error| DriverError::Transport(format!("invalid response frame: {error}")))
    }
}

impl<R, W> InspectionSession for ExternalTransportSession<R, W>
where
    R: BufRead + Send,
    W: Write + Send,
{
    fn capabilities(&self) -> impl Future<Output = Result<Capabilities, DriverError>> + Send {
        core::future::ready(
            self.round_trip(&DriverRequest::Capabilities)
                .and_then(|response| match response {
                    DriverResponse::Capabilities { capabilities } => Ok(capabilities),
                    DriverResponse::Error { error } => Err(error),
                    other => Err(unexpected_response("capabilities", &other)),
                }),
        )
    }

    fn discover(
        &self,
        scope: Scope,
    ) -> impl Future<Output = Result<ControlTree, DriverError>> + Send {
        core::future::ready(
            self.round_trip(&DriverRequest::Discover { scope })
                .and_then(|response| match response {
                    DriverResponse::ControlTree { tree } => Ok(tree),
                    DriverResponse::Error { error } => Err(error),
                    other => Err(unexpected_response("control-tree", &other)),
                }),
        )
    }

    fn perform(
        &self,
        action: TargetedAction,
    ) -> impl Future<Output = Result<ActionReceipt, DriverError>> + Send {
        core::future::ready(
            self.round_trip(&DriverRequest::Perform { action })
                .and_then(|response| match response {
                    DriverResponse::ActionReceipt { receipt } => Ok(receipt),
                    DriverResponse::Error { error } => Err(error),
                    other => Err(unexpected_response("action-receipt", &other)),
                }),
        )
    }

    fn observe(
        &self,
        request: ObservationRequest,
    ) -> impl Future<Output = Result<Snapshot, DriverError>> + Send {
        core::future::ready(
            self.round_trip(&DriverRequest::Observe { request })
                .and_then(|response| match response {
                    DriverResponse::Snapshot { snapshot } => Ok(snapshot),
                    DriverResponse::Error { error } => Err(error),
                    other => Err(unexpected_response("snapshot", &other)),
                }),
        )
    }

    fn close(self) -> impl Future<Output = Result<(), DriverError>> + Send {
        let response = self.round_trip(&DriverRequest::Close);
        let mut guard = self
            .io
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        *guard = None;
        drop(guard);

        core::future::ready(response.and_then(|reply| match reply {
            DriverResponse::Closed => Ok(()),
            DriverResponse::Error { error } => Err(error),
            other => Err(unexpected_response("closed", &other)),
        }))
    }
}

/// Serve one private Unix domain socket stream through [`SharedInspectionHandler`].
///
/// # Errors
/// Returns [`DriverError::Transport`] when cloning the socket handle or performing stream I/O fails.
/// Returns [`DriverError::LimitExceeded`] when a frame exceeds `max_snapshot_bytes`.
#[cfg(unix)]
pub async fn serve_unix_session<B: InspectionBackend>(
    handler: Arc<SharedInspectionHandler<B>>,
    stream: UnixStream,
) -> Result<(), DriverError> {
    let reader_stream = stream
        .try_clone()
        .map_err(|error| DriverError::Transport(format!("failed to clone unix stream: {error}")))?;
    serve_ndjson_session(handler, BufReader::new(reader_stream), stream).await
}

/// Create an external session client over one private Unix domain socket stream.
///
/// # Errors
/// Returns [`DriverError::Transport`] when cloning the socket handle fails.
#[cfg(unix)]
pub fn external_unix_session(
    stream: UnixStream,
    limits: DriverLimits,
) -> Result<ExternalTransportSession<BufReader<UnixStream>, UnixStream>, DriverError> {
    let reader_stream = stream
        .try_clone()
        .map_err(|error| DriverError::Transport(format!("failed to clone unix stream: {error}")))?;
    Ok(ExternalTransportSession::new(
        BufReader::new(reader_stream),
        stream,
        limits,
    ))
}

fn unexpected_response(expected: &str, actual: &DriverResponse) -> DriverError {
    let actual_kind = match actual {
        DriverResponse::Capabilities { .. } => "capabilities",
        DriverResponse::ControlTree { .. } => "control-tree",
        DriverResponse::ActionReceipt { .. } => "action-receipt",
        DriverResponse::Snapshot { .. } => "snapshot",
        DriverResponse::Closed => "closed",
        DriverResponse::Error { .. } => "error",
    };
    DriverError::Transport(format!(
        "unexpected response frame: expected {expected}, received {actual_kind}"
    ))
}

fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    max_bytes: usize,
) -> Result<Option<String>, DriverError> {
    let mut bytes = Vec::new();
    loop {
        let available = match reader.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::BrokenPipe
                        | io::ErrorKind::ConnectionReset
                        | io::ErrorKind::UnexpectedEof
                ) =>
            {
                return Ok(None);
            }
            Err(error) => {
                return Err(DriverError::Transport(format!(
                    "failed to read transport frame: {error}"
                )));
            }
        };

        if available.is_empty() {
            if bytes.is_empty() {
                return Ok(None);
            }
            break;
        }

        if let Some(newline_pos) = available.iter().position(|byte| *byte == b'\n') {
            if bytes.len().saturating_add(newline_pos) > max_bytes {
                reader.consume(newline_pos + 1);
                return Err(DriverError::LimitExceeded);
            }
            bytes.extend_from_slice(&available[..newline_pos]);
            reader.consume(newline_pos + 1);
            break;
        }

        let chunk_len = available.len();
        if bytes.len().saturating_add(chunk_len) > max_bytes {
            reader.consume(chunk_len);
            return Err(DriverError::LimitExceeded);
        }
        bytes.extend_from_slice(available);
        reader.consume(chunk_len);
    }

    if bytes.last() == Some(&b'\r') {
        bytes.pop();
    }

    String::from_utf8(bytes)
        .map(Some)
        .map_err(|error| DriverError::Transport(format!("invalid UTF-8 frame: {error}")))
}

fn write_bounded_line<W: Write, T: Serialize>(
    writer: &mut W,
    value: &T,
    max_bytes: usize,
) -> Result<(), DriverError> {
    let encoded = serde_json::to_vec(value)
        .map_err(|error| DriverError::Transport(format!("failed to encode frame: {error}")))?;
    if encoded.len() > max_bytes {
        return Err(DriverError::LimitExceeded);
    }
    writer
        .write_all(&encoded)
        .and_then(|()| writer.write_all(b"\n"))
        .and_then(|()| writer.flush())
        .map_err(|error| {
            if matches!(
                error.kind(),
                io::ErrorKind::BrokenPipe | io::ErrorKind::ConnectionReset
            ) {
                DriverError::Disconnected
            } else {
                DriverError::Transport(format!("failed to write transport frame: {error}"))
            }
        })
}
