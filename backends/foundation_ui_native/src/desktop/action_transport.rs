//! Send native action frames through a Hypertext Transfer Protocol (HTTP) service.

use std::sync::{Arc, Mutex, PoisonError};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_netio::{shared::client::HttpClient, PreparedRequestBuilder};
use foundation_ui_wire::{AsyncFrameReader, WireLimits};

use crate::{CoreError, HostTransport};

/// A client connection to an action route that returns one length-prefixed frame.
pub struct HttpActionTransport {
    endpoint: String,
    client: Arc<dyn HttpClient>,
    limits: WireLimits,
    hello: Mutex<Option<Vec<u8>>>,
}

impl HttpActionTransport {
    /// Select the action route, network client, and frame limits.
    #[must_use]
    pub fn new(endpoint: String, client: Arc<dyn HttpClient>, limits: WireLimits) -> Self {
        Self {
            endpoint,
            client,
            limits,
            hello: Mutex::new(None),
        }
    }
}

fn transport_error(detail: impl Into<String>) -> CoreError {
    CoreError::Transport {
        detail: detail.into(),
    }
}

#[async_trait::async_trait]
impl HostTransport for HttpActionTransport {
    async fn send(&self, request: Vec<u8>) -> Result<Option<Vec<u8>>, CoreError> {
        let frame = foundation_ui_wire::read_frame(&request, &self.limits)
            .map_err(|error| transport_error(error.to_string()))?;
        let body = frame
            .kind_as_frame_request()
            .ok_or_else(|| transport_error("Expected an action request frame"))?;
        let hello = body.hello().is_some();
        let mut builder = PreparedRequestBuilder::post(&self.endpoint)
            .map_err(|error| transport_error(error.to_string()))?
            .header(
                foundation_netio::shared::http::SimpleHeader::custom("content-type"),
                "application/vnd.ewe.frame",
            )
            .body_bytes(request.clone());
        if !hello {
            let attachment = self
                .hello
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
                .ok_or_else(|| transport_error("The action connection has no hello"))?;
            builder = builder.header(
                foundation_netio::shared::http::SimpleHeader::custom("x-ewe-hello"),
                URL_SAFE_NO_PAD.encode(attachment),
            );
        }
        let response = self
            .client
            .send_async(builder.build())
            .await
            .map_err(|error| transport_error(error.to_string()))?;
        if !(200..300).contains(&response.get_status().into_usize()) {
            return Err(CoreError::Transport {
                detail: format!("The action route returned {}", response.get_status()),
            });
        }
        let mut reader = AsyncFrameReader::length_prefixed(response.take_async_body(), self.limits);
        let frame = reader
            .next_frame()
            .await
            .map_err(|error| transport_error(error.to_string()))?
            .ok_or_else(|| transport_error("The action route returned no frame"))?;
        if reader
            .next_frame()
            .await
            .map_err(|error| transport_error(error.to_string()))?
            .is_some()
        {
            return Err(transport_error("The action route returned multiple frames"));
        }
        if hello {
            *self.hello.lock().unwrap_or_else(PoisonError::into_inner) = Some(request);
        }
        Ok(Some(frame.into_bytes()))
    }
}
