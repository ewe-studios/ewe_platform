use std::net::IpAddr;
use std::num::NonZeroUsize;
use std::sync::Arc;

use async_trait::async_trait;
use foundation_auth::{bearer_header, Secret};
use foundation_netio::shared::client::HttpClient;
use foundation_netio::shared::http::{SendSafeBody, SimpleHeader, SimpleResponse};
use foundation_netio::PreparedRequestBuilder;
use futures::StreamExt;

use super::super::manifest::validate_endpoint;
use super::super::{
    is_public_unicast, valid_bearer_token, AddressFamily, Credentials, Destination, EffectError,
    Publication, ReportingDestination,
};

/// Report an address to an authenticated Hypertext Transfer Protocol Secure (HTTPS) endpoint.
///
/// A successful GET returns one address as plain text. A 404 response means the
/// endpoint has no address. PUT sends one address as plain text. A successful
/// PUT echoes that address. Repeating a PUT has the same result.
pub struct HttpsAddressDestination {
    http: Arc<dyn HttpClient>,
    maximum_body_size: NonZeroUsize,
}

impl HttpsAddressDestination {
    /// Use a client with certificate validation, timeouts, and redirects disabled.
    /// Accept up to 128 bytes per response. This fits an address and whitespace.
    #[must_use]
    pub fn new(http: Arc<dyn HttpClient>) -> Self {
        Self {
            http,
            maximum_body_size: const { NonZeroUsize::new(128).expect("positive default") },
        }
    }

    /// Set the maximum byte count for each response.
    #[must_use]
    pub fn with_maximum_body_size(mut self, maximum_body_size: NonZeroUsize) -> Self {
        self.maximum_body_size = maximum_body_size;
        self
    }

    async fn exchange(
        &self,
        request: PreparedRequestBuilder,
        token: &Secret,
    ) -> Result<SimpleResponse<SendSafeBody>, EffectError> {
        let request = request
            .header(SimpleHeader::ACCEPT, "text/plain")
            .header(SimpleHeader::AUTHORIZATION, bearer_header(token))
            .build();
        self.http
            .send_async(request)
            .await
            .map_err(|_| EffectError::Unavailable)
    }

    async fn address(
        &self,
        response: SimpleResponse<SendSafeBody>,
    ) -> Result<Publication, EffectError> {
        match response.get_status().into_usize() {
            200..=299 => {}
            404 => return Err(EffectError::Missing),
            429 => return Err(EffectError::Unavailable),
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
        let address = std::str::from_utf8(&bytes)
            .map_err(|_| EffectError::Invalid)?
            .trim()
            .parse::<IpAddr>()
            .map_err(|_| EffectError::Invalid)?;
        Ok(Publication {
            address,
            proxied: false,
        })
    }
}

#[async_trait]
impl ReportingDestination for HttpsAddressDestination {
    async fn read(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        family: AddressFamily,
    ) -> Result<Option<Publication>, EffectError> {
        let (endpoint, token) = endpoint(destination, credentials)?;
        let request =
            PreparedRequestBuilder::get(endpoint.as_str()).map_err(|_| EffectError::Invalid)?;
        match self.address(self.exchange(request, token).await?).await {
            Ok(publication) if family.matches(publication.address) => Ok(Some(publication)),
            Ok(_) => Err(EffectError::Invalid),
            Err(EffectError::Missing) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn publish(
        &self,
        destination: &Destination,
        credentials: &Credentials,
        desired: Publication,
    ) -> Result<Publication, EffectError> {
        if desired.proxied || !is_public_unicast(desired.address) {
            return Err(EffectError::Invalid);
        }
        let (endpoint, token) = endpoint(destination, credentials)?;
        let request = PreparedRequestBuilder::put(endpoint.as_str())
            .map_err(|_| EffectError::Invalid)?
            .body_text(desired.address.to_string());
        let acknowledged = self.address(self.exchange(request, token).await?).await?;
        if acknowledged != desired {
            return Err(EffectError::Invalid);
        }
        Ok(acknowledged)
    }
}

fn endpoint<'a>(
    destination: &Destination,
    credentials: &'a Credentials,
) -> Result<(url::Url, &'a Secret), EffectError> {
    let (Destination::Https { url, .. }, Credentials::Https { token }) = (destination, credentials)
    else {
        return Err(EffectError::Invalid);
    };
    if !valid_bearer_token(token) {
        return Err(EffectError::Invalid);
    }
    Ok((
        validate_endpoint(url).map_err(|_| EffectError::Invalid)?,
        token,
    ))
}
