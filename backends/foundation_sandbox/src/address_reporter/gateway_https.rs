use std::net::IpAddr;
use std::num::NonZeroUsize;
use std::sync::Arc;

use async_trait::async_trait;
use foundation_netio::shared::client::HttpClient;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::PreparedRequestBuilder;
use futures::StreamExt;

use super::manifest::validate_endpoint;
use super::{AddressDiscovery, Discovery, EffectError};

/// Discover the public address from the configured gateway endpoint.
///
/// The gateway serves one Internet Protocol (IP) address as plain text.
/// The host supplies the Hypertext Transfer Protocol Secure (HTTPS) client.
/// Configure that client with a trust store, timeouts, and no redirects.
/// This adapter serves only [`Discovery::GatewayHttps`].
pub struct GatewayHttpsDiscovery {
    http: Arc<dyn HttpClient>,
    maximum_body_size: NonZeroUsize,
}

impl GatewayHttpsDiscovery {
    /// Use the supplied client and allow up to 128 bytes of response data.
    /// This fits the longest address text and optional surrounding whitespace.
    #[must_use]
    pub fn new(http: Arc<dyn HttpClient>) -> Self {
        Self {
            http,
            maximum_body_size: const { NonZeroUsize::new(128).expect("positive default") },
        }
    }

    /// Set the maximum byte count for the gateway's address response.
    #[must_use]
    pub fn with_maximum_body_size(mut self, maximum_body_size: NonZeroUsize) -> Self {
        self.maximum_body_size = maximum_body_size;
        self
    }
}

#[async_trait]
impl AddressDiscovery for GatewayHttpsDiscovery {
    async fn discover(&self, source: &Discovery) -> Result<IpAddr, EffectError> {
        let Discovery::GatewayHttps { url, .. } = source else {
            return Err(EffectError::Invalid);
        };
        let endpoint = validate_endpoint(url).map_err(|_| EffectError::Invalid)?;
        let request = PreparedRequestBuilder::get(endpoint.as_str())
            .map_err(|_| EffectError::Invalid)?
            .header(SimpleHeader::ACCEPT, "text/plain")
            .build();
        let response = self
            .http
            .send_async(request)
            .await
            .map_err(|_| EffectError::Unavailable)?;
        match response.get_status().into_usize() {
            200..=299 => {}
            404 => return Err(EffectError::Missing),
            400..=499 => return Err(EffectError::Refused),
            _ => return Err(EffectError::Unavailable),
        }

        let mut body = response.take_async_body();
        let mut bytes = Vec::new();
        while let Some(chunk) = body.next().await {
            let chunk = chunk.map_err(|_| EffectError::Unavailable)?;
            if chunk.len() > self.maximum_body_size.get() - bytes.len() {
                return Err(EffectError::Invalid);
            }
            bytes.extend_from_slice(&chunk);
        }
        std::str::from_utf8(&bytes)
            .map_err(|_| EffectError::Invalid)?
            .trim()
            .parse()
            .map_err(|_| EffectError::Invalid)
    }
}
