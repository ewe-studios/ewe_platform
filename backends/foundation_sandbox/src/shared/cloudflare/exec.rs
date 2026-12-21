//! Direct execution and file-read calls on the host coroutine.
//!
//! The typed `SlaveClient` drives a container fetch through valtron. On wasm
//! the workerd promise wake does not reach the valtron queue, so a streaming
//! call parks (#1301, #1319). This caller sends the same Connect requests with
//! a direct `ContainerApi::fetch` on the host coroutine, where the promise
//! settles, and parses the Connect frames from the response body.
//!
//! Every exec and file call is direct: the streaming calls parse Connect
//! frames, and the unary calls send one JSON request and read one JSON answer.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use foundation_connectrpc::{Code, ConnectError, EndStreamResponse};
use foundation_errstacks::ErrorTrace;
use futures::{Stream, StreamExt};

use crate::shared::cloudflare::{port_fetch_error, ContainerApi, PortRequest, ServiceBinding};
use crate::shared::container::PortResponse;
use crate::shared::control::BackgroundExecCaller;
use crate::shared::driver::SlaveEndpoint;
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::handles::ExecFileCalls;
use crate::shared::rpc::messages::{
    ExecEventMsg, ExecInputRequest, ExecInputResponse, ExecRequest, ExecResultEvent,
    ExecResultRequest, ExecSignalRequest, FileChunk, FileReadRequest, FileWriteAbortRequest,
    FileWriteBeginRequest, FileWriteBeginResponse, FileWriteChunkRequest, FileWriteChunkResponse,
    FileWriteCommitRequest, FileWriteCommitResponse, ShutdownRequest, UnpackAbortRequest,
    UnpackBeginRequest, UnpackBeginResponse, UnpackChunkRequest, UnpackChunkResponse,
    UnpackCommitRequest, UnpackCommitResponse,
};
use crate::shared::{BoxByteStream, BoxFuture, ExecEventStream, ExecResultStream, FileChunkStream};

/// The path of the slave `Exec` call.
const EXEC_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/Exec";
/// The path of the slave `FileRead` call.
const FILE_READ_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/FileRead";
/// The path of the slave `Shutdown` call.
const SHUTDOWN_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/Shutdown";
/// The path of the slave `ExecInput` call.
const EXEC_INPUT_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/ExecInput";
/// The path of the slave `ExecSignal` call.
const EXEC_SIGNAL_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/ExecSignal";
/// The path of the slave `FileWriteBegin` call.
const FILE_WRITE_BEGIN_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/FileWriteBegin";
/// The path of the slave `FileWriteChunk` call.
const FILE_WRITE_CHUNK_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/FileWriteChunk";
/// The path of the slave `FileWriteCommit` call.
const FILE_WRITE_COMMIT_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/FileWriteCommit";
/// The path of the slave `FileWriteAbort` call.
const FILE_WRITE_ABORT_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/FileWriteAbort";
/// The path of the slave `UnpackBegin` call.
const UNPACK_BEGIN_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/UnpackBegin";
/// The path of the slave `UnpackChunk` call.
const UNPACK_CHUNK_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/UnpackChunk";
/// The path of the slave `UnpackCommit` call.
const UNPACK_COMMIT_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/UnpackCommit";
/// The path of the slave `UnpackAbort` call.
const UNPACK_ABORT_PATH: &str = "/ewe.sandbox.slave.v1.SlaveService/UnpackAbort";
/// The Connect streaming content type.
const CONNECT_JSON: &str = "application/connect+json";

/// Direct exec and file calls over the container port.
pub struct DirectExecFileCalls {
    container: Arc<dyn ContainerApi>,
    service: Option<Arc<dyn ServiceBinding>>,
    endpoint: SlaveEndpoint,
    max_answer_bytes: usize,
}

/// One server-streaming call, parsed into `T`.
type StreamCall<'a, T> =
    BoxFuture<'a, SandboxResult<Pin<Box<dyn Stream<Item = SandboxResult<T>> + Send>>>>;

impl DirectExecFileCalls {
    /// A direct caller over one container and its optional service binding.
    #[must_use]
    pub fn new(
        container: Arc<dyn ContainerApi>,
        service: Option<Arc<dyn ServiceBinding>>,
        endpoint: SlaveEndpoint,
        max_answer_bytes: usize,
    ) -> Self {
        Self {
            container,
            service,
            endpoint,
            max_answer_bytes,
        }
    }

    /// One unary request over the container port.
    async fn unary<Req, Res>(&self, path: &'static str, request: &Req) -> SandboxResult<Res>
    where
        Req: serde::Serialize,
        Res: serde::de::DeserializeOwned,
    {
        self.unary_with_owner(path, request, None).await
    }

    async fn unary_with_owner<Req, Res>(
        &self,
        path: &'static str,
        request: &Req,
        owner: Option<&BackgroundExecCaller>,
    ) -> SandboxResult<Res>
    where
        Req: serde::Serialize,
        Res: serde::de::DeserializeOwned,
    {
        let body = serde_json::to_vec(request).map_err(|error| {
            ErrorTrace::new(SandboxError::Io {
                op: "slave request".to_string(),
                message: error.to_string(),
            })
        })?;
        let request = PortRequest {
            method: "POST".to_string(),
            path: path.to_string(),
            headers: command_headers("application/json", owner),
            body,
        };
        let response = self.fetch_request(request).await?;
        if response.status == 401 {
            return Err(SandboxError::Unauthorized.into());
        }
        if response.status != 200 {
            let answered = read_bounded(response.body, self.max_answer_bytes).await?;
            return Err(ErrorTrace::new(SandboxError::Rpc {
                code: "unavailable".to_string(),
                message: format!(
                    "the slave answered status {}: {}",
                    response.status,
                    String::from_utf8_lossy(&answered)
                ),
            }));
        }
        let answered = read_bounded(response.body, self.max_answer_bytes).await?;
        serde_json::from_slice(&answered).map_err(|error| {
            ErrorTrace::new(SandboxError::Io {
                op: "slave answer".to_string(),
                message: error.to_string(),
            })
        })
    }

    /// Sends one port request to the container or the service binding.
    async fn fetch_request(&self, request: PortRequest) -> SandboxResult<PortResponse> {
        match &self.endpoint {
            SlaveEndpoint::CloudflarePort { port } => self
                .container
                .fetch(*port, request)
                .await
                .map_err(|error| port_fetch_error(&error)),
            SlaveEndpoint::CloudflareDo { binding, name } => {
                let Some(service) = &self.service else {
                    return Err(ErrorTrace::new(SandboxError::InvalidSpec {
                        field: "endpoint".to_string(),
                        reason: "this host has no service binding for a Durable Object slave"
                            .to_string(),
                    }));
                };
                service
                    .fetch(binding, name, request)
                    .await
                    .map_err(|error| port_fetch_error(&error))
            }
            other => Err(ErrorTrace::new(SandboxError::InvalidSpec {
                field: "endpoint".to_string(),
                reason: format!("the direct caller does not reach {other:?}"),
            })),
        }
    }

    /// One server-streaming call, parsed into `T`.
    fn stream<T>(&self, path: &'static str, body: &[u8]) -> StreamCall<'_, T>
    where
        T: serde::de::DeserializeOwned + Send + 'static,
    {
        self.stream_with_owner(path, body, None)
    }

    fn stream_with_owner<T>(
        &self,
        path: &'static str,
        body: &[u8],
        owner: Option<&BackgroundExecCaller>,
    ) -> StreamCall<'_, T>
    where
        T: serde::de::DeserializeOwned + Send + 'static,
    {
        let headers = command_headers(CONNECT_JSON, owner);
        let container = Arc::clone(&self.container);
        let service = self.service.clone();
        let endpoint = self.endpoint.clone();
        let max = self.max_answer_bytes;
        let request_body = connect_envelope(body);
        Box::pin(async move {
            let request = PortRequest {
                method: "POST".to_string(),
                path: path.to_string(),
                headers,
                body: request_body,
            };
            let response = match endpoint {
                SlaveEndpoint::CloudflarePort { port } => container
                    .fetch(port, request)
                    .await
                    .map_err(|error| port_fetch_error(&error))?,
                SlaveEndpoint::CloudflareDo { binding, name } => {
                    let Some(service) = service else {
                        return Err(ErrorTrace::new(SandboxError::InvalidSpec {
                            field: "endpoint".to_string(),
                            reason: "this host has no service binding for a Durable Object slave"
                                .to_string(),
                        }));
                    };
                    service
                        .fetch(&binding, &name, request)
                        .await
                        .map_err(|error| port_fetch_error(&error))?
                }
                other => {
                    return Err(ErrorTrace::new(SandboxError::InvalidSpec {
                        field: "endpoint".to_string(),
                        reason: format!("the direct caller does not reach {other:?}"),
                    }));
                }
            };
            if response.status == 401 {
                return Err(SandboxError::Unauthorized.into());
            }
            if response.status != 200 {
                let mut body = response.body;
                let mut out = Vec::new();
                while let Some(chunk) = body.next().await {
                    let Ok(chunk) = chunk else {
                        break;
                    };
                    let room = max.saturating_sub(out.len());
                    if chunk.len() >= room {
                        out.extend_from_slice(&chunk[..room]);
                        break;
                    }
                    out.extend_from_slice(&chunk);
                }
                return Err(ErrorTrace::new(SandboxError::Rpc {
                    code: "unavailable".to_string(),
                    message: format!(
                        "the slave answered status {}: {}",
                        response.status,
                        String::from_utf8_lossy(&out)
                    ),
                }));
            }
            let frames = ConnectFrames::new(response.body);
            let stream = frames.map(|item| {
                let value = item?;
                serde_json::from_value::<T>(value).map_err(|error| {
                    ErrorTrace::new(SandboxError::Io {
                        op: "connect frame".to_string(),
                        message: error.to_string(),
                    })
                })
            });
            Ok(Box::pin(stream) as Pin<Box<dyn Stream<Item = SandboxResult<T>> + Send>>)
        })
    }
}

fn command_headers(
    content_type: &str,
    owner: Option<&BackgroundExecCaller>,
) -> Vec<(String, String)> {
    let mut headers = vec![("content-type".to_string(), content_type.to_string())];
    if let Some(owner) = owner {
        headers.push((
            crate::shared::rpc::slave::BACKGROUND_OWNER_HEADER.to_string(),
            crate::shared::rpc::slave::background_owner_header_value(owner.as_str()),
        ));
    }
    headers
}

/// Builds one [`DirectExecFileCalls`] for each ready record.
pub struct DirectCallsFactory {
    container: Arc<dyn ContainerApi>,
    service: Option<Arc<dyn ServiceBinding>>,
    endpoint: SlaveEndpoint,
    max_answer_bytes: usize,
}

impl DirectCallsFactory {
    /// A factory over one container and its optional service binding.
    #[must_use]
    pub fn new(
        container: Arc<dyn ContainerApi>,
        service: Option<Arc<dyn ServiceBinding>>,
        endpoint: SlaveEndpoint,
        max_answer_bytes: usize,
    ) -> Self {
        Self {
            container,
            service,
            endpoint,
            max_answer_bytes,
        }
    }
}

impl crate::shared::control::CallsFactory for DirectCallsFactory {
    fn calls(&self, _client: Arc<dyn ExecFileCalls>) -> Arc<dyn ExecFileCalls> {
        Arc::new(DirectExecFileCalls::new(
            Arc::clone(&self.container),
            self.service.clone(),
            self.endpoint.clone(),
            self.max_answer_bytes,
        ))
    }
}

impl ExecFileCalls for DirectExecFileCalls {
    fn exec(&self, request: ExecRequest) -> BoxFuture<'_, SandboxResult<ExecEventStream>> {
        let body = match serde_json::to_vec(&request) {
            Ok(body) => body,
            Err(error) => {
                return Box::pin(async move {
                    Err(ErrorTrace::new(SandboxError::Io {
                        op: "exec request".to_string(),
                        message: error.to_string(),
                    }))
                });
            }
        };
        let stream = self.stream::<ExecEventMsg>(EXEC_PATH, &body);
        Box::pin(async move {
            let stream = stream.await?;
            Ok(stream as ExecEventStream)
        })
    }

    fn exec_result(
        &self,
        request: ExecResultRequest,
    ) -> BoxFuture<'_, SandboxResult<ExecResultStream>> {
        Box::pin(async move {
            let body = serde_json::to_vec(&request).map_err(|error| SandboxError::Io {
                op: "encode command result request".to_string(),
                message: error.to_string(),
            })?;
            let stream = self
                .stream::<ExecResultEvent>(crate::shared::rpc::slave::procedure::EXEC_RESULT, &body)
                .await?;
            Ok(stream as ExecResultStream)
        })
    }

    fn exec_owned(
        &self,
        request: ExecRequest,
        owner: BackgroundExecCaller,
    ) -> BoxFuture<'_, SandboxResult<ExecEventStream>> {
        Box::pin(async move {
            let body = serde_json::to_vec(&request).map_err(|error| SandboxError::Io {
                op: "encode background command request".to_string(),
                message: error.to_string(),
            })?;
            self.stream_with_owner::<ExecEventMsg>(EXEC_PATH, &body, Some(&owner))
                .await
        })
    }

    fn exec_result_owned(
        &self,
        request: ExecResultRequest,
        owner: BackgroundExecCaller,
    ) -> BoxFuture<'_, SandboxResult<ExecResultStream>> {
        Box::pin(async move {
            let body = serde_json::to_vec(&request).map_err(|error| SandboxError::Io {
                op: "encode command result request".to_string(),
                message: error.to_string(),
            })?;
            self.stream_with_owner::<ExecResultEvent>(
                crate::shared::rpc::slave::procedure::EXEC_RESULT,
                &body,
                Some(&owner),
            )
            .await
        })
    }

    fn exec_input_owned(
        &self,
        request: ExecInputRequest,
        owner: BackgroundExecCaller,
    ) -> BoxFuture<'_, SandboxResult<ExecInputResponse>> {
        Box::pin(async move {
            self.unary_with_owner(EXEC_INPUT_PATH, &request, Some(&owner))
                .await
        })
    }

    fn exec_signal_owned(
        &self,
        request: ExecSignalRequest,
        owner: BackgroundExecCaller,
    ) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let _: serde_json::Value = self
                .unary_with_owner(EXEC_SIGNAL_PATH, &request, Some(&owner))
                .await?;
            Ok(())
        })
    }

    fn file_read(&self, request: FileReadRequest) -> BoxFuture<'_, SandboxResult<FileChunkStream>> {
        let body = match serde_json::to_vec(&request) {
            Ok(body) => body,
            Err(error) => {
                return Box::pin(async move {
                    Err(ErrorTrace::new(SandboxError::Io {
                        op: "file read request".to_string(),
                        message: error.to_string(),
                    }))
                });
            }
        };
        let stream = self.stream::<FileChunk>(FILE_READ_PATH, &body);
        Box::pin(async move {
            let stream = stream.await?;
            Ok(stream as FileChunkStream)
        })
    }

    fn start_workload_program(&self, request: ExecRequest) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let _: crate::shared::rpc::messages::Empty = self
                .unary(
                    crate::shared::rpc::slave::procedure::START_WORKLOAD_PROGRAM,
                    &request,
                )
                .await?;
            Ok(())
        })
    }

    fn exec_input(
        &self,
        request: ExecInputRequest,
    ) -> BoxFuture<'_, SandboxResult<ExecInputResponse>> {
        Box::pin(async move { self.unary(EXEC_INPUT_PATH, &request).await })
    }

    fn exec_signal(&self, request: ExecSignalRequest) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let _: serde_json::Value = self.unary(EXEC_SIGNAL_PATH, &request).await?;
            Ok(())
        })
    }

    fn file_write_begin(
        &self,
        request: FileWriteBeginRequest,
    ) -> BoxFuture<'_, SandboxResult<FileWriteBeginResponse>> {
        Box::pin(async move { self.unary(FILE_WRITE_BEGIN_PATH, &request).await })
    }

    fn file_write_chunk(
        &self,
        request: FileWriteChunkRequest,
    ) -> BoxFuture<'_, SandboxResult<FileWriteChunkResponse>> {
        Box::pin(async move { self.unary(FILE_WRITE_CHUNK_PATH, &request).await })
    }

    fn file_write_commit(
        &self,
        request: FileWriteCommitRequest,
    ) -> BoxFuture<'_, SandboxResult<FileWriteCommitResponse>> {
        Box::pin(async move { self.unary(FILE_WRITE_COMMIT_PATH, &request).await })
    }

    fn file_write_abort(&self, request: FileWriteAbortRequest) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let _: serde_json::Value = self.unary(FILE_WRITE_ABORT_PATH, &request).await?;
            Ok(())
        })
    }

    fn unpack_begin(
        &self,
        request: UnpackBeginRequest,
    ) -> BoxFuture<'_, SandboxResult<UnpackBeginResponse>> {
        Box::pin(async move { self.unary(UNPACK_BEGIN_PATH, &request).await })
    }

    fn unpack_chunk(
        &self,
        request: UnpackChunkRequest,
    ) -> BoxFuture<'_, SandboxResult<UnpackChunkResponse>> {
        Box::pin(async move { self.unary(UNPACK_CHUNK_PATH, &request).await })
    }

    fn unpack_commit(
        &self,
        request: UnpackCommitRequest,
    ) -> BoxFuture<'_, SandboxResult<UnpackCommitResponse>> {
        Box::pin(async move { self.unary(UNPACK_COMMIT_PATH, &request).await })
    }

    fn unpack_abort(&self, request: UnpackAbortRequest) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let _: serde_json::Value = self.unary(UNPACK_ABORT_PATH, &request).await?;
            Ok(())
        })
    }

    fn shutdown(&self, grace_ms: u32) -> BoxFuture<'_, SandboxResult<()>> {
        Box::pin(async move {
            let _: serde_json::Value = self
                .unary(SHUTDOWN_PATH, &ShutdownRequest { grace_ms })
                .await?;
            Ok(())
        })
    }
}

/// Reads at most `max` bytes of a response body.
async fn read_bounded(mut body: BoxByteStream, max: usize) -> SandboxResult<Vec<u8>> {
    let mut out = Vec::new();
    while let Some(chunk) = body.next().await {
        let chunk = chunk?;
        let room = max.saturating_sub(out.len());
        if chunk.len() >= room {
            out.extend_from_slice(&chunk[..room]);
            break;
        }
        out.extend_from_slice(&chunk);
    }
    Ok(out)
}

/// One Connect message in an envelope: flags(1) | len(4) | payload.
fn connect_envelope(body: &[u8]) -> Vec<u8> {
    let mut envelope = Vec::with_capacity(5 + body.len());
    envelope.push(0);
    envelope.extend_from_slice(&(u32::try_from(body.len()).unwrap_or(u32::MAX)).to_be_bytes());
    envelope.extend_from_slice(body);
    envelope
}

/// Parses the Connect frames of one streamed response.
pub struct ConnectFrames {
    inner: BoxByteStream,
    buffer: Vec<u8>,
    ended: bool,
}

impl ConnectFrames {
    /// The frames of one response body.
    #[must_use]
    pub fn new(inner: BoxByteStream) -> Self {
        Self {
            inner,
            buffer: Vec::new(),
            ended: false,
        }
    }
}

impl Stream for ConnectFrames {
    type Item = SandboxResult<serde_json::Value>;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if this.ended {
                return Poll::Ready(None);
            }
            if this.buffer.len() >= 5 {
                let length = u32::from_be_bytes([
                    this.buffer[1],
                    this.buffer[2],
                    this.buffer[3],
                    this.buffer[4],
                ]) as usize;
                if this.buffer.len() >= 5 + length {
                    let flags = this.buffer[0];
                    let payload = this.buffer[5..5 + length].to_vec();
                    this.buffer.drain(..5 + length);
                    if flags & 0x01 != 0 {
                        this.ended = true;
                        return Poll::Ready(Some(Err(ErrorTrace::new(SandboxError::Io {
                            op: "connect frame".to_string(),
                            message: "the response used a compressed frame".to_string(),
                        }))));
                    }
                    if flags & 0x02 != 0 {
                        this.ended = true;
                        return Poll::Ready(decode_terminal_error(&payload).map(Err));
                    }
                    return match serde_json::from_slice::<serde_json::Value>(&payload) {
                        Ok(value) => Poll::Ready(Some(Ok(value))),
                        Err(error) => Poll::Ready(Some(Err(ErrorTrace::new(SandboxError::Io {
                            op: "connect frame".to_string(),
                            message: error.to_string(),
                        })))),
                    };
                }
            }
            match this.inner.as_mut().poll_next(context) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => return Poll::Ready(Some(Err(error))),
                Poll::Ready(None) => {
                    this.ended = true;
                    return Poll::Ready(None);
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// Restores the status and structured sandbox detail from a Connect terminal frame.
fn decode_terminal_error(payload: &[u8]) -> Option<ErrorTrace<SandboxError>> {
    let response = match serde_json::from_slice::<EndStreamResponse>(payload) {
        Ok(response) => response,
        Err(error) => {
            return Some(ErrorTrace::new(SandboxError::Io {
                op: "connect end stream".to_string(),
                message: error.to_string(),
            }));
        }
    };
    let wire = response.error?;
    let code = Code::from_str(&wire.code).unwrap_or(Code::Unknown);
    let mut error = ConnectError::wire(code, wire.message.unwrap_or_default());
    for detail in wire.details.unwrap_or_default() {
        error.add_detail(detail.to_detail());
    }
    Some(SandboxError::from_connect(&error).into())
}
