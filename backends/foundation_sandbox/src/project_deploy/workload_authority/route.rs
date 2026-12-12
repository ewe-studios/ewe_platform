//! Verify that the public route reaches a staged Worker.

use foundation_connectrpc::{Code, ConnectError, ConnectResult, RpcCtx};
use foundation_netio::shared::client::{
    request::NoRedirects, request_builder::PreparedRequestBuilder,
};
use foundation_netio::shared::http::{HttpClientError, SimpleHeader};
use futures::{FutureExt as _, StreamExt as _};

use super::WorkerPublicationAuthority;
use crate::shared::control::wait_until;

impl WorkerPublicationAuthority {
    pub(super) async fn wait_for_route(
        &self,
        call: &RpcCtx,
        address: &str,
        response_closed: impl std::future::Future<Output = ()>,
    ) -> ConnectResult<()> {
        if self.limits.cloudflare_route_poll_interval.is_zero() {
            return Err(ConnectError::new(
                Code::FailedPrecondition,
                "the publisher needs a positive Worker route polling interval",
            )
            .into());
        }
        let clock = call.ctx.clock();
        let budget = self.limits.cloudflare_route_timeout.min(
            call.remaining_timeout()
                .unwrap_or(self.limits.cloudflare_route_timeout),
        );
        let end = clock.now() + budget;
        let probe = async {
            while !self.route_responds(address).await? {
                let next = (clock.now() + self.limits.cloudflare_route_poll_interval).min(end);
                wait_until(next, &call.ctx).await.map_err(|_| {
                    ConnectError::new(Code::FailedPrecondition, "the publisher has no timer")
                })?;
            }
            Ok(())
        };
        let deadline = wait_until(end, &call.ctx).fuse();
        let canceled = call.cancelled().fuse();
        let response_closed = response_closed.fuse();
        let probe = probe.fuse();
        futures::pin_mut!(deadline, canceled, response_closed, probe);
        futures::select_biased! {
            () = canceled => Err(ConnectError::new(Code::Canceled, "the publication was canceled").into()),
            () = response_closed => Err(ConnectError::new(Code::Canceled, "the publication caller disconnected").into()),
            elapsed = deadline => {
                elapsed.map_err(|_| {
                    ConnectError::new(Code::FailedPrecondition, "the publisher has no timer")
                })?;
                Err(ConnectError::deadline_exceeded("the published Worker route did not become ready").into())
            }
            result = probe => result,
        }
    }

    async fn route_responds(&self, address: &str) -> ConnectResult<bool> {
        let mut request = PreparedRequestBuilder::get(address)
            .map_err(|_| ConnectError::new(Code::Internal, "the Worker route is invalid"))?
            .header(SimpleHeader::CACHE_CONTROL, "no-cache")
            .header(SimpleHeader::USER_AGENT, "ewe-sandbox-publisher")
            .build();
        request.extensions.insert(NoRedirects);
        let response = match self.http.send_async(request).await {
            Ok(response) => response,
            // The original route returned a redirect. Do not contact its destination.
            Err(HttpClientError::TooManyRedirects) => return Ok(true),
            Err(_) => {
                return Err(ConnectError::new(
                    Code::Unavailable,
                    "the publisher could not check the Worker route",
                )
                .into());
            }
        };
        let (status, headers, mut body) = response.into_async_parts();
        if let Some(code) = headers
            .get(&SimpleHeader::custom("cf-error-type"))
            .and_then(|values| values.first())
        {
            return match code.as_str() {
                "1022" | "1042" => Ok(false),
                _ => Err(ConnectError::new(
                    Code::Unavailable,
                    "Cloudflare rejected the Worker route check",
                )
                .into()),
            };
        }
        if status.into_usize() != 404 || !headers.contains_key(&SimpleHeader::custom("cf-ray")) {
            return Ok(true);
        }
        // The public route can report an initial 404 without its diagnostic header.
        // Read only the configured error limit and match the complete provider message.
        let mut message = Vec::new();
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(|_| {
                ConnectError::new(
                    Code::Unavailable,
                    "the publisher could not read the route error",
                )
            })?;
            if chunk.len() > self.limits.max_error_message.saturating_sub(message.len()) {
                return Ok(true);
            }
            message.extend_from_slice(&chunk);
        }
        Ok(!matches!(
            String::from_utf8_lossy(&message).trim(),
            "error code: 1022" | "error code: 1042"
        ))
    }
}
