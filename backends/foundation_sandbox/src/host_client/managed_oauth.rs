//! Native browser and virtual filesystem adapters for Cloudflare Access.

// The operator sign-in role reads these items. A standalone `native-lan`
// library build compiles no role, so it does not compile them.
#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) use super::personal_access::named_oauth_error;
pub use super::personal_access::ManagedAccessCredentials;
#[cfg(feature = "deploy-cloudflare-cli")]
use super::FileHostCredentials;
#[cfg(feature = "deploy-cloudflare-cli")]
use crate::shared::limits::SandboxLimits;
#[cfg(feature = "deploy-cloudflare-cli")]
use crate::shared::managed_oauth::AccessClient;
#[cfg(feature = "deploy-cloudflare-cli")]
use foundation_context::Ctx;
#[cfg(feature = "deploy-cloudflare-cli")]
use foundation_nativeapis::native::vfs::NativeFs;
#[cfg(feature = "deploy-cloudflare-cli")]
use std::sync::Arc;
#[path = "managed_oauth_callback.rs"]
mod callback;
pub use callback::BrowserLogin;

#[cfg(feature = "deploy-cloudflare-cli")]
pub(crate) fn access_client(limits: &SandboxLimits) -> AccessClient {
    use foundation_netio::HttpClientBuilder;

    let http = HttpClientBuilder::new()
        .expect_continue(false)
        .default_header("User-Agent", super::CLOUDFLARE_USER_AGENT)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .build();
    AccessClient::new(http, limits.max_error_message)
}

#[cfg(feature = "deploy-cloudflare-cli")]
impl ManagedAccessCredentials {
    pub(crate) fn native(ctx: &Ctx, files: NativeFs, limits: &SandboxLimits) -> Self {
        Self::new(
            ctx.clone(),
            Arc::new(FileHostCredentials::new(files, limits)),
            access_client(limits),
        )
    }
}
