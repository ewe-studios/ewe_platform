//! ConnectRPC over WebSocket metadata framing (`0x04`) and Durable Object
//! hibernation attachment types.

use bytes::{BufMut, Bytes, BytesMut};
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders};

use crate::shared::error::{ConnectError, ConnectResult};
use crate::shared::transport::ProtocolKind;

/// Connect envelope flag byte for UTF-8 JSON metadata frames over WebSocket.
pub const WS_METADATA_FLAG: u8 = 0x04;

/// Metadata envelope carried in a `0x04` Connect WebSocket binary frame.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct WsMetadataFrame {
    /// Request HTTP method (e.g. `"POST"` or `"GET"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
    /// Request procedure path (e.g. `"/pkg.Svc/Method"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Response HTTP status code (e.g. `200`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
    /// Request or response headers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<(String, String)>,
    /// Response trailers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trailers: Vec<(String, String)>,
    /// True when the sender half-closes its direction of the stream.
    #[serde(default, skip_serializing_if = "is_false")]
    pub end_stream: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_false(v: &bool) -> bool {
    !*v
}

/// Serializable WebSocket connection state for Durable Object hibernation.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConnectWsAttachment {
    /// Procedure path (e.g. `"/pkg.Svc/Method"`).
    pub procedure: String,
    /// Negotiated wire protocol family.
    pub protocol: ProtocolKind,
    /// Negotiated codec wire name (e.g. `"json"`, `"proto"`).
    pub codec_name: String,
    /// Optional compression algorithm name.
    pub compression: Option<String>,
    /// Saved request headers.
    pub headers: Vec<(String, String)>,
}

/// Returns `true` when `frame` starts with a `0x04` metadata envelope header.
#[must_use]
pub fn is_ws_metadata_frame(frame: &[u8]) -> bool {
    frame.len() >= 5 && frame[0] == WS_METADATA_FLAG
}

/// Encode a [`WsMetadataFrame`] into a 5-byte Connect envelope with flag `0x04`.
///
/// # Errors
/// Returns [`Code::Internal`](crate::Code::Internal) if JSON serialization fails
/// or if the encoded length exceeds `u32::MAX`.
pub fn encode_ws_metadata(meta: &WsMetadataFrame) -> ConnectResult<Bytes> {
    let json = serde_json::to_vec(meta)
        .map_err(|e| ConnectError::internal(format!("failed to encode ws metadata: {e}")))?;
    let len = u32::try_from(json.len())
        .map_err(|_| ConnectError::resource_exhausted("ws metadata frame exceeds u32::MAX"))?;
    let mut buf = BytesMut::with_capacity(5 + json.len());
    buf.put_u8(WS_METADATA_FLAG);
    buf.put_u32(len);
    buf.put_slice(&json);
    Ok(buf.freeze())
}

/// Decode a `0x04` Connect WebSocket metadata frame.
///
/// # Errors
/// Returns [`Code::InvalidArgument`](crate::Code::InvalidArgument) when the
/// frame header is truncated, has the wrong flag, or contains invalid JSON.
pub fn decode_ws_metadata(frame: &[u8]) -> ConnectResult<WsMetadataFrame> {
    if frame.len() < 5 {
        return Err(ConnectError::invalid_argument("truncated ws metadata frame").into());
    }
    if frame[0] != WS_METADATA_FLAG {
        return Err(ConnectError::invalid_argument(format!(
            "expected ws metadata flag 0x04, got 0x{:02x}",
            frame[0]
        ))
        .into());
    }
    let len = u32::from_be_bytes([frame[1], frame[2], frame[3], frame[4]]) as usize;
    if frame.len() < 5 + len {
        return Err(ConnectError::invalid_argument(format!(
            "truncated ws metadata payload: expected {len} bytes, got {}",
            frame.len() - 5
        ))
        .into());
    }
    serde_json::from_slice(&frame[5..5 + len])
        .map_err(|e| ConnectError::invalid_argument(format!("invalid ws metadata json: {e}")).into())
}

/// Convert [`SimpleHeaders`] into flat `(name, value)` pairs for metadata framing.
#[must_use]
pub fn headers_to_pairs(headers: &SimpleHeaders) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (key, values) in headers {
        let name = format!("{key}");
        for value in values {
            out.push((name.clone(), value.clone()));
        }
    }
    out
}

/// Convert flat `(name, value)` pairs into [`SimpleHeaders`].
#[must_use]
pub fn pairs_to_headers(pairs: &[(String, String)]) -> SimpleHeaders {
    let mut headers = SimpleHeaders::new();
    for (name, value) in pairs {
        headers
            .entry(SimpleHeader::from(name.clone()))
            .or_default()
            .push(value.clone());
    }
    headers
}
