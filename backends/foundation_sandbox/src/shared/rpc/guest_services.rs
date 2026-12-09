//! The authenticated guest service route.

#![allow(
    unused_variables,
    reason = "the service macro generates default bodies that ignore their parameters"
)]

use foundation_connectrpc::{service, Request, RpcCtx};

use crate::shared::container::PortRequest;

use super::messages::ContainerFetchEvent;

/// Forwards one bounded message to a declared service inside the guest.
#[service(package = "ewe.sandbox.guest.v1", codecs(json))]
pub trait GuestServiceRoute {
    /// Checks the route and streams its response.
    async fn fetch(
        &self,
        ctx: RpcCtx,
        request: Request<PortRequest>,
    ) -> foundation_connectrpc::ConnectResult<
        impl futures::Stream<Item = foundation_connectrpc::ConnectResult<ContainerFetchEvent>>,
    >;
}
