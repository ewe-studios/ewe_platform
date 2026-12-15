//! Destination checks for providers that intercept every outbound request.

use super::{CloudflareHost, ContainerStart, PortResponse};
use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::BoxFuture;
use url::Url;

/// A transport that performs a single request. It must disable automatic redirects.
pub trait OutboundTransport: Send + Sync {
    /// Fetch the exact address without forwarding any credentials.
    fn get_once(&self, destination: Url) -> BoxFuture<'_, SandboxResult<PortResponse>>;
}

/// Allowed secure web origins. Each origin includes the scheme, host and port.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutboundPolicy {
    origins: Vec<url::Origin>,
    redirects: usize,
}

impl OutboundPolicy {
    /// No redirects follow unless the caller explicitly permits them.
    ///
    /// # Errors
    /// Reject credentials, paths, queries, fragments and insecure origins.
    pub fn new(origins: &[&str]) -> SandboxResult<Self> {
        let mut allowed = Vec::new();
        for origin in origins {
            let url = Url::parse(origin).map_err(|_| invalid())?;
            if !secure(&url)
                || url.path() != "/"
                || url.query().is_some()
                || url.fragment().is_some()
            {
                return Err(invalid().into());
            }
            allowed.push(url.origin());
        }
        Ok(Self {
            origins: allowed,
            redirects: 0,
        })
    }

    /// Permit at most this many checked redirects.
    #[must_use]
    pub fn with_redirects(mut self, count: usize) -> Self {
        self.redirects = count;
        self
    }

    /// Check each destination before sending any request bytes.
    ///
    /// # Errors
    /// Reject malformed addresses, credentials and foreign origins.
    pub fn authorize(&self, destination: &Url) -> SandboxResult<()> {
        if !secure(destination) || !self.origins.contains(&destination.origin()) {
            return Err(SandboxError::Unauthorized.into());
        }
        Ok(())
    }

    /// Follow only permitted redirects. Stream the final response to the caller.
    ///
    /// # Errors
    /// Reject an unapproved destination, ambiguous redirect or exhausted redirect budget.
    pub async fn get(
        &self,
        transport: &dyn OutboundTransport,
        address: &str,
    ) -> SandboxResult<PortResponse> {
        let mut url = Url::parse(address).map_err(|_| invalid())?;
        let mut remaining = self.redirects;
        loop {
            self.authorize(&url)?;
            let response = transport.get_once(url.clone()).await?;
            if !matches!(response.status, 301 | 302 | 303 | 307 | 308) {
                return Ok(response);
            }
            let mut locations = response
                .headers
                .iter()
                .filter(|(name, _)| name.eq_ignore_ascii_case("location"));
            let (_, location) = locations.next().ok_or_else(invalid)?;
            if locations.next().is_some() || remaining == 0 {
                return Err(SandboxError::Unauthorized.into());
            }
            remaining -= 1;
            url = url.join(location).map_err(|_| invalid())?;
        }
    }
}

fn secure(url: &Url) -> bool {
    url.scheme() == "https"
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
}

fn invalid() -> SandboxError {
    SandboxError::InvalidSpec {
        field: "outbound".into(),
        reason: "expected a secure web destination".into(),
    }
}

impl CloudflareHost {
    pub(super) fn start_container(&self, mut start: ContainerStart) -> SandboxResult<()> {
        if let Some(policy) = &self.config.outbound {
            if start.enable_internet {
                start.enable_internet = false;
                return self.container.start_restricted(start, policy);
            }
        }
        self.container.start(start)
    }
}
