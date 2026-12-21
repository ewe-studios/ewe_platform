//! Carry the authenticated owner to the guest's command result store.

use foundation_connectrpc::RpcCtx;

/// A caller identity established by the control plane's authentication layer.
#[derive(Clone, PartialEq, Eq)]
pub struct BackgroundExecCaller(String);

impl BackgroundExecCaller {
    /// Wrap the identity supplied by a trusted authentication layer.
    #[must_use]
    pub fn verified(identity: String) -> Self {
        Self(identity)
    }

    /// The verified identity to forward on the private guest transport.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(super) fn from_rpc(ctx: &RpcCtx) -> Option<Self> {
        ctx.request
            .extensions
            .get::<Self>()
            .cloned()
            .or_else(|| ctx.ctx.get::<Self>().map(|caller| (*caller).clone()))
    }
}
