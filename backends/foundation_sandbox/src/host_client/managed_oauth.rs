//! Native browser and virtual filesystem adapters for Cloudflare Access.

pub(crate) use super::personal_access::named_oauth_error;
pub use super::personal_access::ManagedAccessCredentials;
use super::FileHostCredentials;
use crate::shared::limits::SandboxLimits;
use crate::shared::managed_oauth::AccessClient;
use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use std::sync::Arc;
#[path = "managed_oauth_callback.rs"]
mod callback;
pub use callback::BrowserLogin;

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

impl ManagedAccessCredentials {
    pub(crate) fn native(ctx: &Ctx, files: NativeFs, limits: &SandboxLimits) -> Self {
        Self::new(
            ctx.clone(),
            Arc::new(FileHostCredentials::new(files, limits)),
            access_client(limits),
        )
    }
}
