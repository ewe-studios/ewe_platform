//! The control API's client of the sandbox Durable Objects (DOs).
//!
//! The demo Worker holds the DO classes of `infrastructure/sandbox_worker`.
//! This module sends the Connect JSON calls that the classes answer and turns
//! their streamed frames into plain text for the page and the live test. It
//! never reads a whole stream into memory.

use std::pin::Pin;
use std::task::{Context, Poll};

use foundation_ai::agentic::TextDelivery;
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::rpc::messages::{
    CreateEvent, CreateRequest, ExecEventKind, ExecEventMsg, FileChunk, FileReadRequest,
    FileWriteBeginRequest, FileWriteChunkRequest, FileWriteCommitRequest, ListResponse, SandboxRef,
    Scoped,
};
use foundation_sandbox::shared::spec::{RootFs, SandboxSpec, SubstrateKind};
use futures::{Stream, StreamExt};
use serde::de::DeserializeOwned;
use worker::{Env, Request, Response, ResponseBody};

use crate::config::DemoConfig;

/// The binding of the sandbox DO.
pub const SANDBOX_BINDING: &str = "SANDBOX";
/// The binding of the index DO.
pub const INDEX_BINDING: &str = "SANDBOX_INDEX";
/// The internal header that names the sandbox of a scoped call.
pub const SANDBOX_ID_HEADER: &str = "x-ewe-sandbox-id";
/// The `SandboxService` prefix.
const SANDBOX_PREFIX: &str = "/ewe.sandbox.control.v1.SandboxService/";
/// The Connect streaming content type.
const CONNECT_JSON: &str = "application/connect+json";
/// The Connect unary content type.
const JSON: &str = "application/json";

/// The sandbox spec label that holds the model path of the demo tab.
pub const MODEL_PATH_LABEL: &str = "model_path";
/// The sandbox spec label that holds the deployment option of the demo tab.
pub const DEPLOYMENT_LABEL: &str = "deployment";
/// The sandbox spec label that holds the text delivery of the demo tab.
pub const TEXT_DELIVERY_LABEL: &str = "text_delivery";

/// The deployment option of one demo row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deployment {
    /// A Durable Object (DO) with no container. The agent runtime runs in the
    /// DO.
    Do,
    /// A Durable Object with a container. Commands and files run in the
    /// container.
    Container,
    /// A record in the Worker isolate. No DO and no container.
    WorkerLocal,
}

impl Deployment {
    /// The text delivery of one demo row.
    ///
    /// The OpenRouter + DO row streams snapshots from the model, and its page
    /// tab replaces the answer text on each event. Every other row keeps the
    /// append behavior.
    #[must_use]
    pub fn text_delivery(self, model_path: crate::agent::ModelPath) -> TextDelivery {
        match (self, model_path) {
            (Self::Do, crate::agent::ModelPath::OpenRouter) => TextDelivery::Complete,
            _ => TextDelivery::Delta,
        }
    }

    /// The stable name that the API and the live test read.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Do => "do",
            Self::Container => "container",
            Self::WorkerLocal => "worker-local",
        }
    }

    /// The label that the page shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Do => "DO only",
            Self::Container => "container",
            Self::WorkerLocal => "Worker only",
        }
    }
}

/// One sandbox of the index, as the page shows it.
#[derive(Clone, Debug)]
pub struct Sandbox {
    /// The identifier.
    pub id: SandboxId,
    /// The state text.
    pub state: String,
    /// When the sandbox was created (Unix milliseconds).
    pub created_unix_ms: u64,
    /// The model path that the create chose.
    pub model_path: crate::agent::ModelPath,
    /// The deployment option that the create chose.
    pub deployment: Deployment,
    /// How `ChatStream` sends the text of this row.
    pub text_delivery: TextDelivery,
}

/// The sandboxes of the index, in creation order.
///
/// # Errors
/// The text of a failed call.
pub async fn list(env: &Env, config: &DemoConfig) -> Result<Vec<Sandbox>, String> {
    let response = forward(
        env,
        INDEX_BINDING,
        "index",
        &format!("{SANDBOX_PREFIX}List"),
        JSON,
        b"{}",
        None,
        false,
    )
    .await?;
    let response = unary_value(response, config.error_text_max_bytes).await?;
    let listed: ListResponse = serde_json::from_value(response)
        .map_err(|error| format!("the List answer is not a sandbox list: {error}"))?;
    let mut sandboxes: Vec<Sandbox> = listed
        .sandboxes
        .into_iter()
        .filter_map(|info| {
            let id = info.id.parse::<SandboxId>().ok()?;
            // The model path is a stored label, so a destroy or an out-of-order
            // list never moves a tab to the other path.
            let model_path = info
                .labels
                .get(MODEL_PATH_LABEL)
                .and_then(|label| crate::agent::ModelPath::from_label(label))
                .unwrap_or(crate::agent::ModelPath::WorkersAi);
            let deployment = match info.labels.get(DEPLOYMENT_LABEL).map(String::as_str) {
                Some("do") => Deployment::Do,
                Some("worker-local") => Deployment::WorkerLocal,
                _ => Deployment::Container,
            };
            // The delivery is a stored label, so a row keeps its mode across a
            // restore. An older row without the label follows its row rule.
            let text_delivery = info
                .labels
                .get(TEXT_DELIVERY_LABEL)
                .and_then(|label| text_delivery_from_label(label))
                .unwrap_or_else(|| deployment.text_delivery(model_path));
            Some(Sandbox {
                id,
                state: state_text(&info.state),
                created_unix_ms: info.created_unix_ms,
                model_path,
                deployment,
                text_delivery,
            })
        })
        .collect();
    sandboxes.sort_by(|left, right| {
        left.created_unix_ms
            .cmp(&right.created_unix_ms)
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(sandboxes)
}

/// The text delivery of a stored label.
fn text_delivery_from_label(label: &str) -> Option<TextDelivery> {
    match label {
        "delta" => Some(TextDelivery::Delta),
        "complete" => Some(TextDelivery::Complete),
        "final" => Some(TextDelivery::Final),
        _ => None,
    }
}

/// One new container sandbox. It returns when the sandbox is ready.
///
/// # Errors
/// The text of a failed create.
pub async fn create(
    env: &Env,
    config: &DemoConfig,
    model_path: crate::agent::ModelPath,
    deployment: Deployment,
) -> Result<SandboxId, String> {
    let id = SandboxId::generate(&crate::ctx());
    let mut spec = SandboxSpec::new(RootFs::ContainerImage("sandbox".to_string()));
    spec.substrate = match deployment {
        Deployment::Do => SubstrateKind::None,
        Deployment::Container | Deployment::WorkerLocal => SubstrateKind::Container,
    };
    spec.labels.insert(
        MODEL_PATH_LABEL.to_string(),
        model_path.as_str().to_string(),
    );
    spec.labels.insert(
        DEPLOYMENT_LABEL.to_string(),
        deployment.as_str().to_string(),
    );
    spec.labels.insert(
        TEXT_DELIVERY_LABEL.to_string(),
        deployment.text_delivery(model_path).as_str().to_string(),
    );
    let body = serde_json::to_vec(&CreateRequest { spec })
        .map_err(|error| format!("the create body: {error}"))?;
    let response = forward(
        env,
        SANDBOX_BINDING,
        id.as_str(),
        &format!("{SANDBOX_PREFIX}Create"),
        CONNECT_JSON,
        &body,
        Some(&id),
        true,
    )
    .await?;
    if response.status_code() != 200 {
        return Err(format!(
            "the create answered status {}: {}",
            response.status_code(),
            bounded_body(response, config.error_text_max_bytes).await
        ));
    }
    let mut frames = Box::pin(ConnectFrames::new(response)?);
    while let Some(item) = frames.next().await {
        let value = item?;
        match serde_json::from_value::<CreateEvent>(value) {
            Ok(CreateEvent::Progress(_)) => {}
            Ok(CreateEvent::Created(_)) => return Ok(id),
            Err(error) => return Err(format!("the create event: {error}")),
        }
    }
    Err("the create ended before the sandbox was ready".to_string())
}

/// One command in one sandbox, as a stream of standard output and standard
/// error text. The last line names the exit code.
///
/// # Errors
/// The text of a failed call.
pub async fn exec(
    env: &Env,
    id: &SandboxId,
    argv: Vec<String>,
    config: &DemoConfig,
) -> Result<Response, String> {
    let exec_id = foundation_sandbox::shared::ids::ExecId::generate(&crate::ctx()).to_string();
    let body = serde_json::to_vec(&Scoped {
        sandbox_id: id.to_string(),
        inner: foundation_sandbox::shared::rpc::messages::ExecRequest {
            background: false,
            exec_id,
            argv,
            env: Vec::new(),
            cwd: None,
            stdin: false,
            timeout_ms: Some(config.exec_timeout_ms),
            user: None,
        },
    })
    .map_err(|error| format!("the exec body: {error}"))?;
    let response = forward(
        env,
        SANDBOX_BINDING,
        id.as_str(),
        &format!("{SANDBOX_PREFIX}Exec"),
        CONNECT_JSON,
        &body,
        Some(id),
        true,
    )
    .await?;
    if response.status_code() != 200 {
        return Err(format!(
            "the exec answered status {}: {}",
            response.status_code(),
            bounded_body(response, config.error_text_max_bytes).await
        ));
    }
    let frames = ConnectFrames::new(response)?;
    let stream = frames.map(|item| -> Result<Vec<u8>, worker::Error> {
        match item {
            Ok(value) => Ok(exec_text(value)),
            Err(message) => Ok(format!("\n[error: {message}]\n").into_bytes()),
        }
    });
    text_response(stream)
}

/// Write one small file in one sandbox.
///
/// # Errors
/// The text of a failed call.
pub async fn write_file(
    env: &Env,
    id: &SandboxId,
    path: &str,
    data: Vec<u8>,
    config: &DemoConfig,
) -> Result<u64, String> {
    let begin: serde_json::Value = unary_typed(
        env,
        id,
        "FileWriteBegin",
        &Scoped {
            sandbox_id: id.to_string(),
            inner: FileWriteBeginRequest {
                path: path.to_string(),
                mode: 0o644,
            },
        },
        config,
    )
    .await?;
    let upload_id = begin
        .get("upload_id")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the FileWriteBegin answer has no upload_id".to_string())?
        .to_string();
    let _: serde_json::Value = unary_typed(
        env,
        id,
        "FileWriteChunk",
        &Scoped {
            sandbox_id: id.to_string(),
            inner: FileWriteChunkRequest {
                upload_id: upload_id.clone(),
                offset: 0,
                data: data.clone(),
            },
        },
        config,
    )
    .await?;
    let committed: serde_json::Value = unary_typed(
        env,
        id,
        "FileWriteCommit",
        &Scoped {
            sandbox_id: id.to_string(),
            inner: FileWriteCommitRequest {
                upload_id,
                size: u64::try_from(data.len()).unwrap_or(u64::MAX),
            },
        },
        config,
    )
    .await?;
    Ok(committed
        .get("size")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(0))
}

/// Read one file in one sandbox, as a stream of bytes.
///
/// # Errors
/// The text of a failed call.
pub async fn read_file(
    env: &Env,
    id: &SandboxId,
    path: &str,
    config: &DemoConfig,
) -> Result<Response, String> {
    let body = serde_json::to_vec(&Scoped {
        sandbox_id: id.to_string(),
        inner: FileReadRequest {
            path: path.to_string(),
        },
    })
    .map_err(|error| format!("the file read body: {error}"))?;
    let response = forward(
        env,
        SANDBOX_BINDING,
        id.as_str(),
        &format!("{SANDBOX_PREFIX}FileRead"),
        CONNECT_JSON,
        &body,
        Some(id),
        true,
    )
    .await?;
    if response.status_code() != 200 {
        return Err(format!(
            "the file read answered status {}: {}",
            response.status_code(),
            bounded_body(response, config.error_text_max_bytes).await
        ));
    }
    let frames = ConnectFrames::new(response)?;
    let stream = frames.map(|item| -> Result<Vec<u8>, worker::Error> {
        match item {
            Ok(value) => match serde_json::from_value::<FileChunk>(value) {
                Ok(chunk) => Ok(chunk.data),
                Err(error) => Ok(format!("\n[decode error: {error}]\n").into_bytes()),
            },
            Err(message) => Ok(format!("\n[error: {message}]\n").into_bytes()),
        }
    });
    text_response(stream)
}

/// Stop one sandbox and destroy its container.
///
/// # Errors
/// The text of a failed call.
pub async fn stop(env: &Env, id: &SandboxId, config: &DemoConfig) -> Result<(), String> {
    let body = serde_json::to_vec(&SandboxRef {
        sandbox_id: id.to_string(),
    })
    .map_err(|error| format!("the stop body: {error}"))?;
    let response = forward(
        env,
        SANDBOX_BINDING,
        id.as_str(),
        &format!("{SANDBOX_PREFIX}Stop"),
        JSON,
        &body,
        Some(id),
        false,
    )
    .await?;
    let status = response.status_code();
    if (200..300).contains(&status) {
        Ok(())
    } else if status == 404 {
        // A sandbox that is already gone is stopped. The page's Destroy all
        // then clears a stale index entry without an error.
        Ok(())
    } else {
        let body = bounded_body(response, config.error_text_max_bytes).await;
        Err(format!("the stop answered status {status}: {body}"))
    }
}

/// Keeps one sandbox alive with a `Get` call.
///
/// A model turn never reaches the sandbox Durable Object, so without this call
/// a tab chat does not postpone the idle stop. `Get` runs the restore and moves
/// the idle deadline; a slept container starts again there.
///
/// # Errors
/// The text of a failed call, which names a stopped sandbox.
pub async fn touch(env: &Env, id: &SandboxId, config: &DemoConfig) -> Result<(), String> {
    let _: serde_json::Value = unary_typed(
        env,
        id,
        "Get",
        &SandboxRef {
            sandbox_id: id.to_string(),
        },
        config,
    )
    .await?;
    Ok(())
}

/// One streamed response with a text content type.
pub(crate) fn text_response<S>(stream: S) -> Result<Response, String>
where
    S: Stream<Item = Result<Vec<u8>, worker::Error>> + 'static,
{
    stream_response(stream, "text/plain; charset=utf-8")
}

/// One streamed response with a status of 200.
fn stream_response<S>(stream: S, content_type: &str) -> Result<Response, String>
where
    S: Stream<Item = Result<Vec<u8>, worker::Error>> + 'static,
{
    let response = Response::from_stream(stream)
        .map_err(|error| format!("the response stream: {error}"))?
        .with_status(200);
    let headers = worker::Headers::new();
    headers
        .set("content-type", content_type)
        .map_err(|error| format!("the content type: {error}"))?;
    Ok(response.with_headers(headers))
}

/// The text of one `Exec` event.
fn exec_text(value: serde_json::Value) -> Vec<u8> {
    let Ok(message) = serde_json::from_value::<ExecEventMsg>(value) else {
        return b"\n[decode error: the exec event]\n".to_vec();
    };
    match message.event {
        ExecEventKind::Started { .. } => Vec::new(),
        ExecEventKind::Stdout { data } | ExecEventKind::Stderr { data } => data,
        ExecEventKind::Exit { code, signal } => {
            let exit = code.map_or_else(
                || {
                    signal.map_or_else(
                        || "unknown".to_string(),
                        |signal| format!("signal {signal}"),
                    )
                },
                |code| code.to_string(),
            );
            format!("\n[exit {exit}]\n").into_bytes()
        }
    }
}

/// One unary call with a JSON request and a JSON answer.
async fn unary_typed<S, T>(
    env: &Env,
    id: &SandboxId,
    method: &str,
    body: &S,
    config: &DemoConfig,
) -> Result<T, String>
where
    S: serde::Serialize,
    T: DeserializeOwned,
{
    let bytes = serde_json::to_vec(body).map_err(|error| format!("the {method} body: {error}"))?;
    let response = forward(
        env,
        SANDBOX_BINDING,
        id.as_str(),
        &format!("{SANDBOX_PREFIX}{method}"),
        JSON,
        &bytes,
        Some(id),
        false,
    )
    .await?;
    let value = unary_value(response, config.error_text_max_bytes).await?;
    serde_json::from_value(value).map_err(|error| format!("the {method} answer: {error}"))
}

/// One unary response as a JSON value, with a status check.
async fn unary_value(response: Response, max: usize) -> Result<serde_json::Value, String> {
    let status = response.status_code();
    if !(200..300).contains(&status) {
        let body = bounded_body(response, max).await;
        return Err(format!("the call answered status {status}: {body}"));
    }
    let body = response_prefix(response, max.saturating_add(1))
        .await
        .map_err(|error| format!("the JSON answer could not be read: {error}"))?;
    if body.len() > max {
        return Err(format!("the JSON answer exceeds {max} bytes"));
    }
    serde_json::from_slice(&body).map_err(|error| format!("the JSON answer: {error}"))
}

/// Read the configured prefix of a control error.
async fn bounded_body(response: Response, max: usize) -> String {
    match response_prefix(response, max).await {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => format!("(the body could not be read: {error})"),
    }
}

/// Stop polling a response stream as soon as the prefix is complete.
async fn response_prefix(mut response: Response, max: usize) -> worker::Result<Vec<u8>> {
    match response.body() {
        ResponseBody::Empty => return Ok(Vec::new()),
        ResponseBody::Body(bytes) => return Ok(bytes[..bytes.len().min(max)].to_vec()),
        ResponseBody::Stream(_) => {}
    }
    let mut stream = response.stream()?;
    let mut prefix = Vec::new();
    while prefix.len() < max {
        let Some(chunk) = stream.next().await else {
            break;
        };
        let chunk = chunk?;
        let length = chunk.len().min(max - prefix.len());
        prefix.extend_from_slice(&chunk[..length]);
    }
    Ok(prefix)
}

/// Sends one request to a DO and returns its response.
pub(crate) async fn forward(
    env: &Env,
    binding: &str,
    name: &str,
    path: &str,
    content_type: &str,
    body: &[u8],
    sandbox_id: Option<&SandboxId>,
    framed: bool,
) -> Result<Response, String> {
    let stub = if binding == SANDBOX_BINDING {
        foundation_sandbox::cloudflare::sandbox_object_stub(env, binding, name)
    } else {
        env.durable_object(binding)
            .and_then(|namespace| namespace.get_by_name(name))
    }
    .map_err(|error| format!("the {name} Durable Object: {error}"))?;
    let headers = worker::Headers::new();
    headers
        .set("content-type", content_type)
        .map_err(|error| format!("the content type: {error}"))?;
    if let Some(id) = sandbox_id {
        headers
            .set(SANDBOX_ID_HEADER, id.as_str())
            .map_err(|error| format!("the sandbox identifier header: {error}"))?;
    }
    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::Post);
    init.with_headers(headers);
    // A Connect *server-streaming* call carries an enveloped request body:
    // flags(1) | len(4) | payload. A *unary* call carries the bare JSON body.
    // A plain JSON body on a streaming call makes the server read `{"spe` as a
    // length; an envelope on a unary call makes the JSON decoder fail.
    let request_body = if framed {
        let mut envelope = Vec::with_capacity(5 + body.len());
        envelope.push(0);
        envelope.extend_from_slice(&(u32::try_from(body.len()).unwrap_or(u32::MAX)).to_be_bytes());
        envelope.extend_from_slice(body);
        envelope
    } else {
        body.to_vec()
    };
    let array = worker::js_sys::Uint8Array::from(request_body.as_slice());
    init.with_body(Some(worker::wasm_bindgen::JsValue::from(array)));
    let url = format!("https://sandbox.rpc{path}");
    let request =
        Request::new_with_init(&url, &init).map_err(|error| format!("the request: {error}"))?;
    stub.fetch_with_request(request)
        .await
        .map_err(|error| format!("the {path} call: {error}"))
}

/// The state of one sandbox as text.
fn state_text(state: &foundation_sandbox::shared::control::SandboxState) -> String {
    serde_json::to_value(state)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_else(|| format!("{state:?}"))
}

/// A byte stream on the current Worker request.
pub(crate) type WorkerBytes = Pin<Box<dyn Stream<Item = worker::Result<Vec<u8>>>>>;

/// The Connect frames of one streamed response.
///
/// The wire frame is `flags(1) | len(4, big endian) | payload(len)`. The codec
/// is JSON, so each data frame is one JSON message. The end-stream frame
/// (`flags & 0x02`) carries an optional error and is not a message.
pub struct ConnectFrames {
    inner: WorkerBytes,
    buffer: Vec<u8>,
    max_frame_bytes: usize,
    ended: bool,
}

impl ConnectFrames {
    /// The frames of one response.
    ///
    /// # Errors
    /// The error of the response body stream.
    pub fn new(mut response: Response) -> Result<Self, String> {
        let inner = response
            .stream()
            .map_err(|error| format!("the response stream: {error}"))?;
        Ok(Self::from_stream(Box::pin(inner)))
    }

    /// Decodes the framed bytes in a nested container response.
    pub(crate) fn from_stream(inner: WorkerBytes) -> Self {
        Self {
            inner,
            buffer: Vec::new(),
            max_frame_bytes: foundation_sandbox::shared::limits::SandboxLimits::default()
                .max_message_bytes,
            ended: false,
        }
    }
}

impl Stream for ConnectFrames {
    type Item = Result<serde_json::Value, String>;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if this.buffer.len() >= 5 {
                let length = u32::from_be_bytes([
                    this.buffer[1],
                    this.buffer[2],
                    this.buffer[3],
                    this.buffer[4],
                ]) as usize;
                if length > this.max_frame_bytes {
                    this.ended = true;
                    return Poll::Ready(Some(Err(format!(
                        "the Connect frame exceeds {} bytes",
                        this.max_frame_bytes
                    ))));
                }
                if this.buffer.len() >= 5 + length {
                    let flags = this.buffer[0];
                    let payload = this.buffer[5..5 + length].to_vec();
                    this.buffer.drain(..5 + length);
                    if flags & 0x01 != 0 {
                        this.ended = true;
                        return Poll::Ready(Some(Err(
                            "the response used a compressed frame; this demo reads plain JSON"
                                .to_string(),
                        )));
                    }
                    if flags & 0x02 != 0 {
                        this.ended = true;
                        let error = serde_json::from_slice::<serde_json::Value>(&payload)
                            .ok()
                            .and_then(|value| {
                                value.get("error").map(|error| {
                                    error
                                        .get("message")
                                        .and_then(serde_json::Value::as_str)
                                        .unwrap_or("the call failed")
                                        .to_string()
                                })
                            });
                        return match error {
                            Some(message) => Poll::Ready(Some(Err(message))),
                            None => Poll::Ready(None),
                        };
                    }
                    return match serde_json::from_slice::<serde_json::Value>(&payload) {
                        Ok(value) => Poll::Ready(Some(Ok(value))),
                        Err(error) => {
                            Poll::Ready(Some(Err(format!("the frame is not JSON: {error}"))))
                        }
                    };
                }
            }
            if this.ended {
                return Poll::Ready(None);
            }
            match this.inner.as_mut().poll_next(context) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => {
                    this.ended = true;
                    return Poll::Ready(Some(Err(format!("the response body: {error}"))));
                }
                Poll::Ready(None) => {
                    this.ended = true;
                    if this.buffer.is_empty() {
                        return Poll::Ready(None);
                    }
                    return Poll::Ready(Some(Err(
                        "the response ended in the middle of a frame".to_string()
                    )));
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}
