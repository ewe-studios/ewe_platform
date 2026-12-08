//! The agent call over the selected sandbox's authenticated container route.

use std::time::Duration;

use foundation_connectrpc::Envelope;
use foundation_sandbox::shared::container::PortRequest;
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::rpc::messages::{ContainerFetchEvent, ContainerFetchRequest};
use foundation_sandbox::shared::rpc::{container, guest_services};
use futures::{stream, StreamExt};
use worker::{Env, Response};

use crate::config::DemoConfig;
use crate::sandbox::{self, ConnectFrames, WorkerBytes, SANDBOX_BINDING};

const CONNECT_JSON: &str = "application/connect+json";

/// The registered name of the native model in the demo container.
pub(crate) const MODEL_NAME: &str = "smollm2-135m-instruct";

/// Waits until the selected guest reports the pinned model as available.
pub(crate) async fn wait_ready(
    env: &Env,
    config: &crate::config::DemoConfig,
    id: &SandboxId,
) -> Result<(), String> {
    let ctx = crate::ctx();
    let timer = ctx
        .require_env()
        .map_err(|error| error.to_string())?
        .timer();
    let deadline = ctx.clock().now() + Duration::from_millis(config.model_ready_timeout_ms);
    let retry = Duration::from_millis(config.model_ready_retry_ms.max(1));
    loop {
        let result =
            crate::do_agent::capabilities(env, config, crate::do_agent::Target::Container(id))
                .await;
        match result {
            Ok(capabilities)
                if capabilities["models"].as_array().is_some_and(|models| {
                    models
                        .iter()
                        .any(|model| model["name"].as_str() == Some(MODEL_NAME))
                }) =>
            {
                return Ok(())
            }
            Ok(_) => return Err("the local agent did not report the configured model".into()),
            Err(error) if ctx.clock().now() >= deadline => return Err(error),
            Err(_) => {
                timer
                    .sleep_until(ctx.clone(), (ctx.clock().now() + retry).min(deadline))
                    .await
            }
        }
    }
}

/// Forwards one agent call on the Worker request that selected the sandbox.
pub(crate) async fn send(
    env: &Env,
    config: &DemoConfig,
    id: &SandboxId,
    path: &str,
    content_type: &str,
    body: Vec<u8>,
) -> Result<Response, String> {
    let agent_request = PortRequest {
        method: "POST".into(),
        path: path.into(),
        headers: vec![
            ("content-type".into(), content_type.into()),
            ("connect-protocol-version".into(), "1".into()),
        ],
        body,
    };
    let data = serde_json::to_vec(&agent_request).map_err(|error| error.to_string())?;
    let mut body = Vec::new();
    Envelope {
        flags: 0,
        data: data.into(),
    }
    .encode_into(&mut body);
    let request = ContainerFetchRequest {
        container_id: id.to_string(),
        port: foundation_sandbox::shared::cloudflare::CloudflareConfig::default().slave_port,
        request: PortRequest {
            method: "POST".into(),
            path: guest_services::procedure::FETCH.into(),
            headers: vec![("content-type".into(), CONNECT_JSON.into())],
            body,
        },
    };
    let body = serde_json::to_vec(&request).map_err(|error| error.to_string())?;
    let response = sandbox::forward(
        env,
        SANDBOX_BINDING,
        id.as_str(),
        container::procedure::FETCH,
        CONNECT_JSON,
        &body,
        Some(id),
        true,
    )
    .await?;
    if response.status_code() != 200 {
        let status = response.status_code();
        let error = crate::do_agent::bounded_text(response, config.error_text_max_bytes).await;
        return Err(format!("the container fetch answered {status}: {error}"));
    }
    let (status, _, guest_body) = read_fetch(ConnectFrames::new(response)?).await?;
    if status != 200 {
        return Err(format!("the guest route answered {status}"));
    }
    let (status, headers, agent_body) = read_fetch(ConnectFrames::from_stream(guest_body)).await?;
    Response::from_stream(agent_body)
        .map(|response| response.with_status(status).with_headers(headers))
        .map_err(|error| error.to_string())
}

/// Reads the response head and exposes the typed chunk events as body bytes.
async fn read_fetch(
    mut frames: ConnectFrames,
) -> Result<(u16, worker::Headers, WorkerBytes), String> {
    let Some(ContainerFetchEvent::Head { status, headers }) = fetch_event(&mut frames).await?
    else {
        return Err("the container fetch has no response head".into());
    };
    let headers = headers
        .into_iter()
        .try_fold(worker::Headers::new(), |headers, (name, value)| {
            headers.append(&name, &value)?;
            Ok::<_, worker::Error>(headers)
        })
        .map_err(|error| error.to_string())?;
    let body = Box::pin(stream::unfold(Some(frames), |state| async move {
        let mut frames = state?;
        match fetch_event(&mut frames).await {
            Ok(Some(ContainerFetchEvent::Chunk { data })) => Some((Ok(data), Some(frames))),
            Ok(None) => None,
            Ok(Some(ContainerFetchEvent::Head { .. })) => Some((
                Err(worker::Error::RustError(
                    "the container fetch repeated its response head".into(),
                )),
                None,
            )),
            Err(error) => Some((Err(worker::Error::RustError(error)), None)),
        }
    }));
    Ok((status, headers, body))
}

async fn fetch_event(frames: &mut ConnectFrames) -> Result<Option<ContainerFetchEvent>, String> {
    frames
        .next()
        .await
        .transpose()?
        .map(|value| serde_json::from_value(value).map_err(|error| error.to_string()))
        .transpose()
}
