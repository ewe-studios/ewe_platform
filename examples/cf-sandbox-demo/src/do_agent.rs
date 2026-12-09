//! The Worker-to-Durable Object (DO) agent-rpc calls of the demo (spec 92
//! feature 06, issue #1368).
//!
//! WHY: a separate DO hosts the agent runtime, so the demo
//! reaches `GetCapabilities`, `CreateInstance` and `ChatStream` over the DO
//! stub. No container starts.
//!
//! WHAT: one call per procedure, over the typed `AgentService` messages.
//!
//! HOW: the Worker writes the forwarded principal that it checked, then sends
//! a Connect unary body or one Connect stream envelope. A streamed turn is read
//! frame by frame, so no body is buffered.

use std::pin::Pin;
use std::task::{Context, Poll};

use buffa::Message;
use foundation_ai::agentic::TextDelivery;
use foundation_ai_agentrpc::proto::v1 as pb;
use foundation_sandbox::shared::ids::SandboxId;
use futures::{Stream, StreamExt};
use serde_json::json;
use worker::{Env, Request, Response};

use crate::config::DemoConfig;

use sandbox_worker::AGENT_BINDING;
/// The internal header that carries the checked principal to the DO. The auth
/// crate defines the same name; HTTP header names are case-insensitive.
pub const FORWARDED_PRINCIPAL_HEADER: &str = "ewe-forwarded-principal";
/// The unary Connect content type.
const UNARY: &str = "application/proto";
/// The server-stream Connect content type.
const STREAM: &str = "application/connect+proto";

/// The checked route to one agent runtime.
#[derive(Clone, Copy)]
pub enum Target<'a> {
    /// The in-process agent Durable Object.
    Object(&'a str),
    /// The native agent of the selected sandbox.
    Container(&'a SandboxId),
}

/// One Connect unary call to the DO agent and its raw reply.
async fn unary_call(
    env: &Env,
    config: &DemoConfig,
    target: Target<'_>,
    procedure: &str,
    message: &impl Message,
) -> Result<Vec<u8>, String> {
    let mut response = send(
        env,
        config,
        target,
        procedure,
        UNARY,
        message.encode_to_vec(),
    )
    .await?;
    let status = response.status_code();
    if status != 200 {
        let body = bounded_text(response, config.error_text_max_bytes).await;
        return Err(format!("{procedure} answered {status}: {body}"));
    }
    response
        .bytes()
        .await
        .map_err(|error| format!("the {procedure} reply: {error}"))
}

/// One Connect unary call whose reply is a typed message.
async fn unary_typed<T: Message>(
    env: &Env,
    config: &DemoConfig,
    target: Target<'_>,
    procedure: &str,
    message: &impl Message,
) -> Result<T, String> {
    let bytes = unary_call(env, config, target, procedure, message).await?;
    T::decode_from_slice(&bytes).map_err(|error| format!("the {procedure} reply: {error}"))
}

/// `GetCapabilities` on the agent runtime of `do_name`.
///
/// # Errors
/// A message that names the failed call.
pub async fn capabilities(
    env: &Env,
    config: &DemoConfig,
    target: Target<'_>,
) -> Result<serde_json::Value, String> {
    let answer: pb::GetCapabilitiesResponse = unary_typed(
        env,
        config,
        target,
        "/ewe.agent_rpc.v1.AgentService/GetCapabilities",
        &pb::GetCapabilitiesRequest::default(),
    )
    .await?;
    if matches!(target, Target::Container(_))
        && (answer.host_kind != "native"
            || !answer.models.iter().any(|model| {
                model.name == crate::container_agent::MODEL_NAME
                    && model.kind == buffa::EnumValue::Known(pb::ModelKind::MODEL_KIND_GGUF)
            }))
    {
        return Err("the selected sandbox did not report the native GGUF model".into());
    }
    Ok(json!({
        "host_kind": answer.host_kind,
        "protocols": answer.protocols,
        "auth_modes": answer.auth_modes,
        "models": answer.models.iter().map(|model| json!({
            "name": model.name,
            "kind": format!("{:?}", model.kind),
            "device": format!("{:?}", model.device),
            "state": format!("{:?}", model.state),
        })).collect::<Vec<_>>(),
        "limits": answer.limits.map(|limits| json!({
            "max_instances": limits.max_instances,
            "max_name_len": limits.max_name_len,
            "max_prompt_bytes": limits.max_prompt_bytes,
        })),
    }))
}

/// `CreateInstance` on the agent runtime of `do_name`.
///
/// # Errors
/// A message that names the failed call.
pub async fn create(
    env: &Env,
    config: &DemoConfig,
    target: Target<'_>,
    instance: &str,
    model: &str,
    delivery: TextDelivery,
) -> Result<serde_json::Value, String> {
    let mut request = pb::CreateInstanceRequest {
        name: instance.to_string(),
        model: model.to_string(),
        text_delivery: wire_delivery(delivery),
        ..Default::default()
    };
    if matches!(target, Target::Container(_)) {
        request.system_prompt = Some(config.agent_system_prompt.clone());
        request.max_tokens = Some(config.local_model_reply_tokens);
        request.temperature = Some(0.0);
    }
    let answer: pb::InstanceInfo = unary_typed(
        env,
        config,
        target,
        "/ewe.agent_rpc.v1.AgentService/CreateInstance",
        &request,
    )
    .await?;
    Ok(json!({
        "name": answer.name,
        "model": answer.model,
        "created_unix_ms": answer.created_unix_ms,
        "turns": answer.turns,
    }))
}

/// `ChatStream` on the agent runtime of `do_name`. The text of each turn event
/// streams back to the caller.
///
/// # Errors
/// A message that names the failed call.
pub async fn chat(
    env: &Env,
    config: &DemoConfig,
    target: Target<'_>,
    instance: &str,
    prompt: &str,
) -> Result<Response, String> {
    let request = pb::ChatRequest {
        instance: instance.to_string(),
        prompt: prompt.to_string(),
        ..Default::default()
    };
    let payload_len = request.encoded_len();
    let mut envelope = Vec::with_capacity(5 + usize::try_from(payload_len).unwrap_or(usize::MAX));
    envelope.push(0);
    envelope.extend_from_slice(&payload_len.to_be_bytes());
    envelope.extend_from_slice(&request.encode_to_vec());
    let response = send(
        env,
        config,
        target,
        "/ewe.agent_rpc.v1.AgentService/ChatStream",
        STREAM,
        envelope,
    )
    .await?;
    let status = response.status_code();
    if status != 200 {
        let body = bounded_text(response, config.error_text_max_bytes).await;
        return Err(format!("ChatStream answered {status}: {body}"));
    }
    let frames = TurnFrames::new(response)?;
    Response::from_stream(frames).map_err(|error| format!("the ChatStream reply stream: {error}"))
}

/// The wire value of one text delivery.
fn wire_delivery(delivery: TextDelivery) -> buffa::EnumValue<pb::TextDelivery> {
    buffa::EnumValue::Known(match delivery {
        TextDelivery::Delta => pb::TextDelivery::TEXT_DELIVERY_DELTA,
        TextDelivery::Complete => pb::TextDelivery::TEXT_DELIVERY_COMPLETE,
        TextDelivery::Final => pb::TextDelivery::TEXT_DELIVERY_FINAL,
    })
}

/// Sends one request to the agent DO of `do_name`.
async fn send(
    env: &Env,
    config: &DemoConfig,
    target: Target<'_>,
    procedure: &str,
    content_type: &str,
    body: Vec<u8>,
) -> Result<Response, String> {
    let do_name = match target {
        Target::Object(name) => name,
        Target::Container(id) => {
            return crate::container_agent::send(env, config, id, procedure, content_type, body)
                .await;
        }
    };
    let stub = env
        .durable_object(AGENT_BINDING)
        .map_err(|error| format!("the {AGENT_BINDING} binding: {error}"))?
        .get_by_name(do_name)
        .map_err(|error| format!("the {do_name} Durable Object: {error}"))?;
    let headers = worker::Headers::new();
    headers
        .set("content-type", content_type)
        .map_err(|error| format!("the content type: {error}"))?;
    headers
        .set(FORWARDED_PRINCIPAL_HEADER, &config.agent_principal)
        .map_err(|error| format!("the forwarded principal header: {error}"))?;
    let mut init = worker::RequestInit::new();
    init.with_method(worker::Method::Post);
    init.with_headers(headers);
    let array = worker::js_sys::Uint8Array::from(body.as_slice());
    init.with_body(Some(worker::wasm_bindgen::JsValue::from(array)));
    let url = format!("https://agent-instance.internal{procedure}");
    let request =
        Request::new_with_init(&url, &init).map_err(|error| format!("the request: {error}"))?;
    stub.fetch_with_request(request)
        .await
        .map_err(|error| format!("the {procedure} call: {error}"))
}

/// The bounded text of one error body.
pub(crate) async fn bounded_text(mut response: Response, max: usize) -> String {
    let Ok(mut body) = response.stream() else {
        return String::new();
    };
    let mut bytes = Vec::new();
    while bytes.len() < max {
        let Some(Ok(chunk)) = body.next().await else {
            break;
        };
        let length = chunk.len().min(max - bytes.len());
        bytes.extend_from_slice(&chunk[..length]);
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The turn events of one Connect server stream, as one JSON line per event.
///
/// Each line is `{"text": "..."}`. A complete or final delivery needs the
/// event boundary, because the page replaces its text with each event; a raw
/// byte stream cannot carry that boundary. A delta row appends the decoded
/// text, so the boundary is harmless.
///
/// A frame is one flag byte, a big-endian `u32` length and the message. A flag
/// of `0x02` is the end of the stream. A terminal `failed` event becomes an
/// error, so the caller never reads a silent cut.
struct TurnFrames {
    inner: Pin<Box<worker::ByteStream>>,
    buffer: Vec<u8>,
    ended: bool,
}

impl TurnFrames {
    fn new(mut response: Response) -> Result<Self, String> {
        let inner = response
            .stream()
            .map_err(|error| format!("the ChatStream reply stream: {error}"))?;
        Ok(Self {
            inner: Box::pin(inner),
            buffer: Vec::new(),
            ended: false,
        })
    }
}

impl Stream for TurnFrames {
    type Item = Result<Vec<u8>, worker::Error>;

    fn poll_next(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if this.buffer.len() >= 5 {
                let flags = this.buffer[0];
                let length = u32::from_be_bytes([
                    this.buffer[1],
                    this.buffer[2],
                    this.buffer[3],
                    this.buffer[4],
                ]) as usize;
                if this.buffer.len() >= 5 + length {
                    let payload = this.buffer[5..5 + length].to_vec();
                    this.buffer.drain(..5 + length);
                    if flags & 0x02 != 0 {
                        this.ended = true;
                        return match end_stream_error(&payload) {
                            Some(message) => {
                                Poll::Ready(Some(Err(worker::Error::RustError(message))))
                            }
                            None => Poll::Ready(None),
                        };
                    }
                    if flags & 0x01 != 0 {
                        this.ended = true;
                        return Poll::Ready(Some(Err(worker::Error::RustError(
                            "the response used a compressed frame".to_string(),
                        ))));
                    }
                    match pb::TurnEvent::decode_from_slice(&payload) {
                        Ok(event) => match event.event {
                            Some(pb::__buffa::oneof::turn_event::Event::Text(text)) => {
                                let mut line = serde_json::to_vec(&json!({ "text": text }))
                                    .unwrap_or_default();
                                line.push(b'\n');
                                return Poll::Ready(Some(Ok(line)));
                            }
                            Some(pb::__buffa::oneof::turn_event::Event::Failed(failed)) => {
                                this.ended = true;
                                return Poll::Ready(Some(Err(worker::Error::RustError(
                                    failed.message,
                                ))));
                            }
                            _ => continue,
                        },
                        Err(error) => {
                            this.ended = true;
                            return Poll::Ready(Some(Err(worker::Error::RustError(format!(
                                "a turn event did not decode: {error}"
                            )))));
                        }
                    }
                }
            }
            if this.ended {
                return Poll::Ready(None);
            }
            match this.inner.as_mut().poll_next(context) {
                Poll::Ready(Some(Ok(chunk))) => this.buffer.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => {
                    this.ended = true;
                    return Poll::Ready(Some(Err(error)));
                }
                Poll::Ready(None) => {
                    this.ended = true;
                    let message = if this.buffer.is_empty() {
                        "the response ended without a Connect trailer"
                    } else {
                        "the response ended in the middle of a frame"
                    };
                    return Poll::Ready(Some(Err(worker::Error::RustError(message.into()))));
                }
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}

/// The message of a Connect end-stream frame, when it carries an error.
fn end_stream_error(payload: &[u8]) -> Option<String> {
    let value: serde_json::Value = serde_json::from_slice(payload).ok()?;
    value
        .get("error")
        .and_then(|error| error.get("message"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_string)
}
