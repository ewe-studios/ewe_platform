//! Open Foundation frame streams for mounted desktop views.

use std::{borrow::Cow, sync::Arc};

use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use foundation_core::valtron::Stream;
use foundation_netio::{
    event_source::{Event, ParseResult},
    shared::{
        client::{BoxedSseFutureStream, HttpClient, SseProgress},
        http::SimpleHeader,
    },
    PreparedRequest, PreparedRequestBuilder,
};
use foundation_ui_runtime::network::client_hello;
use foundation_ui_wire::{
    writer::ClientCaps, AsyncFrameReader, ConnectionSharing, LiveKind, LiveMountT, LiveTransport,
    OwnedFrame, Platform, WireLimits,
};
use url::Url;

use super::DesktopError;

const FRAME_MEDIA_TYPE: &str = "application/vnd.ewe.frame";

/// The network client, service address, and frame limits for desktop streams.
pub struct DesktopStreams {
    base: Url,
    client: Arc<dyn HttpClient>,
    limits: WireLimits,
}

impl DesktopStreams {
    /// Use the application service as the origin of relative stream addresses.
    /// # Errors
    /// Returns an error when the service address cannot open an HTTP stream.
    pub fn new(
        base: &str,
        client: Arc<dyn HttpClient>,
        limits: WireLimits,
    ) -> Result<Self, DesktopError> {
        let base = Url::parse(base).map_err(stream_error)?;
        if !matches!(base.scheme(), "http" | "https") || base.host().is_none() {
            return Err(stream_error("The desktop service requires an HTTP address"));
        }
        Ok(Self {
            base,
            client,
            limits,
        })
    }

    pub(super) fn fresh_transport(
        &self,
        action: &str,
    ) -> Result<super::HttpActionTransport, DesktopError> {
        Ok(super::HttpActionTransport::new(
            self.service_url(action)?.into(),
            Arc::clone(&self.client),
            self.limits,
        ))
    }

    pub(super) async fn subscribe_root(
        &self,
        endpoint: &str,
    ) -> Result<BoxedSseFutureStream, DesktopError> {
        let request = native_get(&self.service_url(endpoint)?, "text/event-stream")?;
        self.client
            .send_sse_async(request)
            .await
            .map_err(stream_error)
    }

    pub(crate) async fn initial_view(&self, endpoint: &str) -> Result<OwnedFrame, DesktopError> {
        let request = native_get(&self.service_url(endpoint)?, FRAME_MEDIA_TYPE)?;
        let response = self
            .client
            .send_async(request)
            .await
            .map_err(stream_error)?;
        let status = response.get_status().into_usize();
        if !(200..300).contains(&status) {
            return Err(stream_error(format!(
                "The initial desktop view returned HTTP {status}"
            )));
        }
        let media = response
            .get_headers_ref()
            .get(&SimpleHeader::CONTENT_TYPE)
            .and_then(|values| values.first());
        if !media.is_some_and(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|media| media.trim().eq_ignore_ascii_case(FRAME_MEDIA_TYPE))
        }) {
            return Err(stream_error(
                "The initial desktop view has an unsupported media type",
            ));
        }
        let mut reader = AsyncFrameReader::raw(response.take_async_body(), self.limits);
        reader
            .next_frame()
            .await
            .map_err(stream_error)?
            .ok_or(DesktopError::MissingFrame)
    }

    fn service_url(&self, endpoint: &str) -> Result<Url, DesktopError> {
        let url = self.base.join(endpoint).map_err(stream_error)?;
        if url.origin() != self.base.origin() {
            return Err(stream_error(
                "The desktop view must use the application service origin",
            ));
        }
        Ok(url)
    }

    pub(crate) async fn open(
        &self,
        mount: &LiveMountT,
    ) -> Result<BoxedSseFutureStream, DesktopError> {
        if mount.kind != LiveKind::Stream
            || mount.transport != LiveTransport::Sse
            || mount.keep_alive
            || !matches!(
                mount.sharing,
                ConnectionSharing::Dedicated | ConnectionSharing::TransportDefault
            )
        {
            return Err(DesktopError::Unsupported {
                operation: "Desktop mounts require a dedicated server-sent event stream",
            });
        }
        let endpoint = mount
            .endpoint
            .as_deref()
            .ok_or_else(|| stream_error("Missing desktop stream address"))?;
        let mut url = self.service_url(endpoint)?;
        let query = url
            .query_pairs()
            .filter(|(name, _)| name != "stream_id" && name != "resume_from")
            .map(|(name, value)| (name.into_owned(), value.into_owned()))
            .collect::<Vec<_>>();
        url.query_pairs_mut()
            .clear()
            .extend_pairs(query)
            .append_pair("stream_id", &mount.channel_id.to_string())
            .append_pair("resume_from", &mount.resume_from.to_string());
        let request = native_get(&url, "text/event-stream")?;
        self.client
            .send_sse_async(request)
            .await
            .map_err(stream_error)
    }

    pub(crate) fn decode(
        &self,
        item: Stream<ParseResult, SseProgress>,
    ) -> Result<Option<OwnedFrame>, DesktopError> {
        match item {
            Stream::Next(parsed) => match parsed.event {
                Event::Message { data, .. } => self.decode_payload(&data).map(Some),
                Event::Comment(_) | Event::Reconnect => Ok(None),
            },
            Stream::Pending(SseProgress::Failed(detail)) => Err(stream_error(detail)),
            _ => Ok(None),
        }
    }

    pub(crate) fn limits(&self) -> &WireLimits {
        &self.limits
    }

    fn decode_payload(&self, payload: &str) -> Result<OwnedFrame, DesktopError> {
        let encoded_limit = self.limits.frame_bytes().div_ceil(3).saturating_mul(4);
        if payload.len() > encoded_limit {
            return Err(stream_error(
                "The encoded desktop frame exceeds its size limit",
            ));
        }
        let base64 = if payload.bytes().any(|byte| byte.is_ascii_whitespace()) {
            Cow::Owned(payload.split_ascii_whitespace().collect::<String>())
        } else {
            Cow::Borrowed(payload)
        };
        let bytes = STANDARD.decode(base64.as_bytes()).map_err(stream_error)?;
        OwnedFrame::new(bytes, &self.limits).map_err(stream_error)
    }
}

fn native_get(url: &Url, media_type: &str) -> Result<PreparedRequest, DesktopError> {
    let hello = client_hello(&ClientCaps::native_current(Platform::Desktop));
    Ok(PreparedRequestBuilder::get(url.as_str())
        .map_err(stream_error)?
        .header(SimpleHeader::ACCEPT, media_type.to_owned())
        .header("X-Ewe-Hello".to_owned(), URL_SAFE_NO_PAD.encode(hello))
        .build())
}

pub(crate) fn stream_error(error: impl std::fmt::Display) -> DesktopError {
    DesktopError::Stream {
        detail: error.to_string(),
    }
}
