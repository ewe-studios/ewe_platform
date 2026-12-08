//! The agent call over the selected sandbox's authenticated container route.

use std::sync::Arc;
use std::time::Duration;

use foundation_connectrpc::{ClientOptions, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_sandbox::cloudflare::WorkerServiceBinding;
use foundation_sandbox::shared::cloudflare::transport::{BindingSource, PortSource};
use foundation_sandbox::shared::cloudflare::{
    CloudflareConfig, ContainerPortTransport, DoContainerClient, PortError, PortRequest,
    PortResponse,
};
use foundation_sandbox::shared::container::{ContainerId, ContainerOps};
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::rpc::guest_services::GuestServiceRouteClient;
use foundation_sandbox::shared::rpc::messages::ContainerFetchEvent;
use foundation_sandbox::shared::BoxFuture;
use futures::stream;
use worker::{Env, Response};

use crate::sandbox::{SANDBOX_BINDING, SANDBOX_ID_HEADER};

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

struct ContainerPort {
    client: DoContainerClient,
    port: u16,
}

impl PortSource for ContainerPort {
    fn fetch(
        &self,
        _ctx: &Ctx,
        request: PortRequest,
    ) -> BoxFuture<'_, Result<PortResponse, PortError>> {
        Box::pin(async move {
            self.client
                .fetch(self.port, request)
                .await
                .map_err(|error| PortError::Other(error.to_string()))
        })
    }
}

/// Forwards one agent request through the selected sandbox's container.
pub(crate) async fn send(
    env: &Env,
    id: &SandboxId,
    path: &str,
    content_type: &str,
    body: Vec<u8>,
) -> Result<Response, String> {
    let ctx = crate::ctx();
    let config = CloudflareConfig::default();
    let limits = SandboxLimits::default().for_cloudflare();
    let binding = Arc::new(WorkerServiceBinding::new(
        env.clone(),
        SANDBOX_ID_HEADER,
        limits.max_error_message,
    ));
    let source = BindingSource::new(SANDBOX_BINDING.into(), id.clone(), binding);
    let transport = Arc::new(ContainerPortTransport::new(Arc::new(source)));
    let container = ContainerId::new(id.to_string()).map_err(|error| error.to_string())?;
    let client = DoContainerClient::new(ctx.clone(), transport, limits).with_id(container);
    let source = ContainerPort {
        client,
        port: config.slave_port,
    };
    let transport = Arc::new(ContainerPortTransport::new(Arc::new(source)));
    let service = GuestServiceRouteClient::new(
        transport,
        "http://guest.local",
        ClientOptions::new().with_codec("json"),
    )
    .map_err(|error| error.to_string())?;
    let mut response = service
        .fetch(
            RpcCtx::client(ctx),
            Request::new(PortRequest {
                method: "POST".into(),
                path: path.into(),
                headers: vec![
                    ("content-type".into(), content_type.into()),
                    ("connect-protocol-version".into(), "1".into()),
                ],
                body,
            }),
        )
        .await
        .map_err(|error| error.to_string())?;
    let head = response
        .receive()
        .await
        .map_err(|error| error.to_string())?;
    let Some(ContainerFetchEvent::Head { status, headers }) = head else {
        return Err("the guest service response has no head".into());
    };
    let headers = headers
        .into_iter()
        .try_fold(worker::Headers::new(), |headers, (name, value)| {
            headers.append(&name, &value)?;
            Ok::<_, worker::Error>(headers)
        })
        .map_err(|error| error.to_string())?;
    let body = stream::unfold(Some(response), |state| async move {
        let mut response = state?;
        match response.receive().await {
            Ok(Some(ContainerFetchEvent::Chunk { data })) => Some((Ok(data), Some(response))),
            Ok(None) => None,
            Ok(Some(ContainerFetchEvent::Head { .. })) => Some((
                Err(worker::Error::RustError(
                    "the guest service repeated its response head".into(),
                )),
                None,
            )),
            Err(error) => Some((Err(worker::Error::RustError(error.to_string())), None)),
        }
    });
    Response::from_stream(body)
        .map(|response| response.with_status(status).with_headers(headers))
        .map_err(|error| error.to_string())
}
