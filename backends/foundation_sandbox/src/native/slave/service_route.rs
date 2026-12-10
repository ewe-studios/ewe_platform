//! Relay an authenticated call to the loopback endpoint from the guest manifest.

use std::pin::Pin;
use std::sync::Arc;

use foundation_connectrpc::{ConnectError, ConnectResult, Request, RpcCtx};
use foundation_core::valtron::{execute, StreamIteratorExt};
use foundation_errstacks::ErrorTrace;
use foundation_netio::shared::client::request_task::HttpExchange;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::{DynNetClient, HttpClientBuilder, PreparedRequestBuilder};
use futures::{stream, Stream, StreamExt};

use crate::shared::container::PortRequest;
use crate::shared::error::SandboxError;
use crate::shared::limits::SandboxLimits;
use crate::shared::rpc::guest_services::GuestServiceRoute;
use crate::shared::rpc::messages::ContainerFetchEvent;
use crate::shared::Secret;

use super::services::GuestServices;

/// The generated route uses one network client for all declared services.
pub(super) struct ServiceRoute {
    services: Arc<GuestServices>,
    client: DynNetClient,
    limits: SandboxLimits,
}

impl ServiceRoute {
    pub(super) fn new(services: Arc<GuestServices>, limits: SandboxLimits) -> Self {
        let client = HttpClientBuilder::new()
            .ttfb_timeout(services.response_head_timeout())
            .max_redirects(0)
            .build();
        Self {
            services,
            client,
            limits,
        }
    }

    fn connect_error(&self, error: &SandboxError) -> ErrorTrace<ConnectError> {
        ErrorTrace::new(error.to_connect(self.limits.max_error_message))
    }
}

type ResponseStream =
    Pin<Box<dyn Stream<Item = ConnectResult<ContainerFetchEvent>> + Send + 'static>>;

impl GuestServiceRoute for ServiceRoute {
    fn fetch(
        &self,
        _ctx: RpcCtx,
        request: Request<PortRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<ResponseStream>> + Send {
        self.fetch_inner(request)
    }
}

impl ServiceRoute {
    async fn fetch_inner(&self, request: Request<PortRequest>) -> ConnectResult<ResponseStream> {
        let token = Secret::from_bearer(
            request
                .headers()
                .get(&SimpleHeader::AUTHORIZATION)
                .and_then(|values| values.first())
                .map(String::as_str),
        );
        if !token.is_some_and(|token| token.ct_eq(self.services.credential())) {
            return Err(self.connect_error(&SandboxError::Unauthorized));
        }
        let message = request.into_message();
        if message.body.len() > self.limits.max_message_bytes {
            return Err(self.connect_error(&SandboxError::ArtifactTooLarge {
                limit: self.limits.max_message_bytes as u64,
                message: "the guest request exceeds the message limit".into(),
            }));
        }
        let endpoint = self
            .services
            .declarations()
            .find(|service| service.rpc_paths().contains(&message.path))
            .and_then(crate::shared::services::GuestService::endpoint);
        let Some(endpoint) = endpoint.filter(|_| message.method == "POST") else {
            return Err(self.connect_error(&SandboxError::NotFound {
                what: "guest service route".into(),
            }));
        };
        let url = format!("http://{endpoint}{}", message.path);
        let mut builder = PreparedRequestBuilder::post(&url)
            .map_err(|error| self.connect_error(&io_error(error)))?;
        for (name, value) in message.headers {
            if matches!(
                name.to_ascii_lowercase().as_str(),
                "content-type" | "connect-protocol-version" | "connect-timeout-ms"
            ) && value
                .bytes()
                .all(|byte| byte == b' ' || byte.is_ascii_graphic())
            {
                builder = builder.header(name, value);
            }
        }
        let task = self
            .client
            .open_exchange(builder.body_bytes(message.body).build());
        let exchange = execute(task, None).map_err(|error| self.connect_error(&io_error(error)))?;
        let mut events: Pin<Box<dyn Stream<Item = HttpExchange> + Send + 'static>> =
            Box::pin(exchange.into_next_stream());
        let (status, headers) = match events.next().await {
            Some(HttpExchange::Head { status, headers }) => (status, headers),
            Some(HttpExchange::Failed(error)) => return Err(self.connect_error(&io_error(error))),
            _ => return Err(self.connect_error(&io_error("the local service did not answer"))),
        };
        let status = u16::try_from(status.into_usize()).unwrap_or(502);
        if !(200..300).contains(&status) {
            return Err(
                self.connect_error(&io_error(format!("the local service returned {status}")))
            );
        }
        let headers = headers
            .into_iter()
            .filter(|(name, _)| *name == SimpleHeader::CONTENT_TYPE)
            .flat_map(|(name, values)| {
                values
                    .into_iter()
                    .map(move |value| (name.to_string(), value))
            })
            .collect();
        let error_max = self.limits.max_error_message;
        let body = events.map(move |event| match event {
            HttpExchange::BodyChunk(data) => Ok(ContainerFetchEvent::Chunk {
                data: data.to_vec(),
            }),
            HttpExchange::Failed(error) => {
                Err(ErrorTrace::new(io_error(error).to_connect(error_max)))
            }
            HttpExchange::Head { .. } => Err(ErrorTrace::new(
                SandboxError::StreamLost.to_connect(error_max),
            )),
        });
        let head = stream::once(std::future::ready(Ok(ContainerFetchEvent::Head {
            status,
            headers,
        })));
        Ok(Box::pin(head.chain(body)))
    }
}

fn io_error(error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: "forward to the guest service".into(),
        message: error.to_string(),
    }
}
